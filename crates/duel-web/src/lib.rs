//! Puntea dintre motorul DUEL și browser. Fără wasm-bindgen: câteva funcții
//! exportate cu ABI C și două zone de memorie (intrare și ieșire) prin care
//! JavaScript schimbă octeți cu modulul.
//!
//! Tot ce vine din pagină este tratat ca nesigur: lungimile se verifică, iar
//! pachetele, replay-urile, scripturile și fantomele trec prin aceleași
//! decodoare stricte ca în `duel-core`.

use duel_core::analysis;
use duel_core::bot::bot_input;
use duel_core::game::{self, Duel, Rules};
use duel_core::ghost::{AnyGhost, Ghost};
use duel_core::net;
use duel_core::replay::{Replay, MAX_FRAMES};
use duel_core::rollback::{Game, Session};
use duel_core::script::{Script, ScriptBot};
use duel_core::sha256;
use duel_core::shadow;
use std::sync::Mutex;

const IN_CAP: usize = 4 * 1024 * 1024 + 64;
const MAX_BULLETS_SHOWN: usize = 64;

enum Pilot {
    None,
    Script(Box<ScriptBot>),
    Ghost(Box<AnyGhost>),
}

enum Mode {
    None,
    Local {
        seed: u64,
        target: u8,
        game: Duel,
        inputs: Vec<[u8; 2]>,
        /// „Duel cu umbra”: intrările înregistrate ale unei părți, redate orbește.
        tape: Option<(usize, Vec<u8>)>,
    },
    Net {
        seed: u64,
        target: u8,
        session: Box<Session<Duel>>,
    },
    Replay {
        rep: Box<Replay>,
        game: Duel,
        pos: usize,
    },
    /// Spectator: primește doar intrările confirmate și simulează singur.
    Watch {
        game: Duel,
        queue: Vec<[u8; 2]>,
        pos: usize,
    },
}

struct State {
    mode: Mode,
    pilots: [Pilot; 2],
    inbuf: Vec<u8>,
    out: Vec<u8>,
    view: Vec<i32>,
}

static STATE: Mutex<State> = Mutex::new(State {
    mode: Mode::None,
    pilots: [Pilot::None, Pilot::None],
    inbuf: Vec::new(),
    out: Vec::new(),
    view: Vec::new(),
});

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    let mut g = match STATE.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    f(&mut g)
}

fn seed_of(lo: u32, hi: u32) -> u64 {
    (hi as u64) << 32 | lo as u64
}

fn rules_of(code: u32) -> Rules {
    Rules::from_code(code as u16)
}

impl State {
    fn game(&self) -> Option<&Duel> {
        match &self.mode {
            Mode::None => None,
            Mode::Local { game, .. } | Mode::Replay { game, .. } | Mode::Watch { game, .. } => {
                Some(game)
            }
            Mode::Net { session, .. } => Some(session.head()),
        }
    }
    fn input_len(&self, len: u32) -> usize {
        (len as usize).min(self.inbuf.len())
    }
}

/// Rezervă zona de intrare; pagina scrie acolo până la `len` octeți.
#[no_mangle]
pub extern "C" fn duel_in(len: u32) -> *mut u8 {
    with(|s| {
        let len = (len as usize).min(IN_CAP);
        s.inbuf.clear();
        s.inbuf.resize(len, 0);
        s.inbuf.as_mut_ptr()
    })
}

/// Adresa zonei de ieșire (valabilă până la următorul apel care scrie în ea).
#[no_mangle]
pub extern "C" fn duel_out() -> *const u8 {
    with(|s| s.out.as_ptr())
}

/// Constantele jocului, ca întregi pe 32 de biți: lățime, înălțime, raza
/// jucătorului, raza proiectilului, viață maximă, cadre pe rundă, răgazul eschivei.
#[no_mangle]
pub extern "C" fn duel_consts() -> u32 {
    with(|s| {
        s.view = vec![
            game::ARENA_W,
            game::ARENA_H,
            game::PLAYER_R,
            game::BULLET_R,
            game::MAX_HP as i32,
            game::ROUND_FRAMES as i32,
            game::DASH_COOLDOWN as i32,
        ];
        s.view.len() as u32
    })
}

/// Actualizează imaginea stării curente; întoarce numărul de întregi (0 = niciun joc).
///
/// Așezare: 0 cadru, 1 încheiat, 2 câștigător (-1 în joc, 2 egal), 3–4 scor,
/// 5 pauză, 6 cadrul rundei, 7 țintă, 8 runde jucate; 9–24 jucătorii (câte 8:
/// x, y, fx, fy, viață, răgaz foc, răgaz eschivă, eschivă în curs); 25 mutații,
/// 26 cine alege, 27 evenimente, 28 număr de obstacole, apoi dreptunghiurile;
/// după ele numărul de proiectile și (x, y, proprietar) pentru fiecare.
#[no_mangle]
pub extern "C" fn duel_view() -> u32 {
    with(|s| {
        let Some(g) = s.game().cloned() else {
            s.view.clear();
            return 0;
        };
        // Aceeași așezare primesc și boții .wasm din linia de comandă.
        let v = duel_core::wasm::view(&g, MAX_BULLETS_SHOWN);
        s.view = v;
        s.view.len() as u32
    })
}

#[no_mangle]
pub extern "C" fn duel_view_ptr() -> *const i32 {
    with(|s| s.view.as_ptr())
}

/// Codul regulilor jocului curent.
#[no_mangle]
pub extern "C" fn duel_rules() -> u32 {
    with(|s| s.game().map(|g| g.rules.code() as u32).unwrap_or(0))
}

// ---------- piloți: bot standard, script sau fantomă ----------

fn error_out(s: &mut State, e: String) -> i32 {
    s.out = e.into_bytes();
    s.out.len() as i32
}

/// Încarcă în locul `slot` un script de bot din zona de intrare. Întoarce 0 sau
/// lungimea mesajului de eroare pus în zona de ieșire.
#[no_mangle]
pub extern "C" fn duel_pilot_script(slot: u32, len: u32) -> i32 {
    with(|s| {
        let n = s.input_len(len);
        let text = String::from_utf8_lossy(&s.inbuf[..n]).into_owned();
        match Script::parse(&text) {
            Ok(sc) => {
                s.pilots[(slot & 1) as usize] = Pilot::Script(Box::new(ScriptBot::new(sc)));
                0
            }
            Err(e) => error_out(s, e),
        }
    })
}

/// La fel, pentru o fantomă.
#[no_mangle]
pub extern "C" fn duel_pilot_ghost(slot: u32, len: u32) -> i32 {
    with(|s| {
        let n = s.input_len(len);
        let text = String::from_utf8_lossy(&s.inbuf[..n]).into_owned();
        match AnyGhost::from_text(&text) {
            Ok(g) => {
                s.out = g.name().as_bytes().to_vec();
                s.pilots[(slot & 1) as usize] = Pilot::Ghost(Box::new(g));
                0
            }
            Err(e) => error_out(s, e),
        }
    })
}

#[no_mangle]
pub extern "C" fn duel_pilot_clear(slot: u32) {
    with(|s| s.pilots[(slot & 1) as usize] = Pilot::None)
}

/// Intrarea pilotului din `slot` pentru jucătorul `player`; fără pilot, botul standard cu `style`.
#[no_mangle]
pub extern "C" fn duel_pilot(player: u32, slot: u32, style: u32) -> u32 {
    with(|s| {
        let me = (player & 1) as usize;
        // Scripturile au memorie, deci pilotul se schimbă în timp ce citește starea: lucrăm pe o copie.
        let Some(g) = s.game().cloned() else { return 0 };
        (match &mut s.pilots[(slot & 1) as usize] {
            Pilot::None => bot_input(&g, me, style as u8),
            Pilot::Script(sc) => sc.input(&g, me),
            Pilot::Ghost(gh) => gh.input(&g, me),
        }) as u32
    })
}

// ---------- joc local ----------

#[no_mangle]
pub extern "C" fn duel_local_new(seed_lo: u32, seed_hi: u32, target: u32, rules: u32) {
    with(|s| {
        let seed = seed_of(seed_lo, seed_hi);
        let target = target.clamp(1, 50) as u8;
        let game = Duel::with_rules(seed, target, rules_of(rules));
        s.mode = Mode::Local {
            seed,
            target,
            game,
            inputs: Vec::new(),
            tape: None,
        };
    })
}

/// Pornește un meci contra benzii uneia dintre părți din replay-ul încărcat:
/// aceeași sămânță și aceleași reguli, iar partea `side` își repetă orbește
/// intrările înregistrate. Întoarce 1 dacă a pornit.
#[no_mangle]
pub extern "C" fn duel_local_tape(side: u32) -> u32 {
    with(|s| {
        let Mode::Replay { rep, .. } = &s.mode else {
            return 0;
        };
        let side = (side & 1) as usize;
        let tape: Vec<u8> = rep.inputs.iter().map(|i| i[side]).collect();
        let (seed, target, game) = (rep.seed, rep.target, rep.start());
        s.mode = Mode::Local {
            seed,
            target,
            game,
            inputs: Vec::new(),
            tape: Some((side, tape)),
        };
        1
    })
}

/// „Preia controlul”: din cadrul curent al replay-ului încărcat, partea `side`
/// trece la jucător, iar cealaltă își repetă intrările înregistrate (și stă pe
/// loc după capătul lor). Replay-ul rezultat este o ramură verificabilă a celui
/// de bază. Întoarce 1 dacă a pornit.
#[no_mangle]
pub extern "C" fn duel_takeover(side: u32) -> u32 {
    with(|s| {
        let Mode::Replay { rep, game, pos } = &s.mode else {
            return 0;
        };
        if game.over {
            return 0;
        }
        let other = 1 - (side & 1) as usize;
        let tape: Vec<u8> = rep.inputs.iter().map(|i| i[other]).collect();
        let next = Mode::Local {
            seed: rep.seed,
            target: rep.target,
            game: game.clone(),
            inputs: rep.inputs[..*pos].to_vec(),
            tape: Some((other, tape)),
        };
        s.mode = next;
        1
    })
}

/// Pornește manșa oficială a duelului cu umbra: replay-ul încărcat este banda
/// adversarului. Cu `live` = 0, partea B repetă banda în oglindă; altfel pilotul
/// din locul 1 devine umbra vie (fantoma benzii) și pagina îi cere intrările cu
/// `duel_pilot(1, 1, …)`. Întoarce 1 dacă a pornit.
#[no_mangle]
pub extern "C" fn duel_leg_new(live: u32) -> u32 {
    with(|s| {
        let Mode::Replay { rep, .. } = &s.mode else {
            return 0;
        };
        let (seed, target, game) = (rep.seed, rep.target, rep.start());
        let tape = if live != 0 {
            s.pilots[1] = Pilot::Ghost(Box::new(AnyGhost::Table(shadow::live_shadow(rep))));
            None
        } else {
            Some((
                1,
                (0..rep.inputs.len())
                    .map(|f| shadow::tape_input(rep, f))
                    .collect(),
            ))
        };
        s.mode = Mode::Local {
            seed,
            target,
            game,
            inputs: Vec::new(),
            tape,
        };
        1
    })
}

/// Avansează un cadru; întoarce 1 dacă meciul s-a încheiat.
#[no_mangle]
pub extern "C" fn duel_local_step(in0: u32, in1: u32) -> u32 {
    with(|s| match &mut s.mode {
        Mode::Local {
            game, inputs, tape, ..
        } => {
            if !game.over && inputs.len() < MAX_FRAMES {
                let mut i = [(in0 & 0x3F) as u8, (in1 & 0x3F) as u8];
                if let Some((side, t)) = tape {
                    // După capătul benzii, umbra stă pe loc.
                    i[*side] = t.get(inputs.len()).copied().unwrap_or(0) & 0x3F;
                }
                inputs.push(i);
                game.step(i);
            }
            game.over as u32
        }
        _ => 1,
    })
}

// ---------- meci în rețea ----------

#[no_mangle]
pub extern "C" fn duel_net_new(
    seed_lo: u32,
    seed_hi: u32,
    target: u32,
    local: u32,
    delay: u32,
    rules: u32,
) {
    with(|s| {
        let seed = seed_of(seed_lo, seed_hi);
        let target = target.clamp(1, 50) as u8;
        let game = Duel::with_rules(seed, target, rules_of(rules));
        let session = Session::new(game, (local & 1) as usize, delay.min(30), 12);
        s.mode = Mode::Net {
            seed,
            target,
            session: Box::new(session),
        };
    })
}

/// Un cadru de rețea cu intrarea locală; întoarce 1 dacă a avansat, 0 dacă așteaptă adversarul.
#[no_mangle]
pub extern "C" fn duel_net_tick(input: u32) -> u32 {
    with(|s| match &mut s.mode {
        Mode::Net { session, .. } if !session.done() => session.tick((input & 0x3F) as u8) as u32,
        _ => 0,
    })
}

/// Procesează un pachet aflat în zona de intrare (primii `len` octeți).
#[no_mangle]
pub extern "C" fn duel_net_recv(len: u32) {
    with(|s| {
        let len = s.input_len(len);
        if let (Mode::Net { session, .. }, Some(m)) = (&mut s.mode, net::decode(&s.inbuf[..len])) {
            session.on_msg(&m);
        }
    })
}

/// Scrie pachetul de trimis în zona de ieșire; întoarce lungimea lui.
#[no_mangle]
pub extern "C" fn duel_net_send() -> u32 {
    with(|s| match &s.mode {
        Mode::Net { session, .. } => {
            s.out = net::encode(&session.outgoing());
            s.out.len() as u32
        }
        _ => 0,
    })
}

/// Starea sesiunii: 0 = în joc, 1 = încheiat, 2 = încheiat și adversarul are tot, 3 = desincronizare.
#[no_mangle]
pub extern "C" fn duel_net_status() -> u32 {
    with(|s| match &s.mode {
        Mode::Net { session, .. } => {
            if session.desync.is_some() {
                3
            } else if session.peer_caught_up() {
                2
            } else {
                session.done() as u32
            }
        }
        _ => 0,
    })
}

/// Statistici: 0 = rollback-uri, 1 = adâncime maximă, 2 = cadre de așteptare, 3 = cadre confirmate.
#[no_mangle]
pub extern "C" fn duel_net_stat(which: u32) -> u32 {
    with(|s| match &s.mode {
        Mode::Net { session, .. } => match which {
            0 => session.stats.rollbacks,
            1 => session.stats.max_depth,
            2 => session.stats.stalls,
            _ => session.confirmed_frame(),
        },
        _ => 0,
    })
}

/// Intrările confirmate de la cadrul `from` încolo (cel mult 4 096 de cadre), câte
/// doi octeți pe cadru, în zona de ieșire. Din ele se hrănesc spectatorii.
#[no_mangle]
pub extern "C" fn duel_net_confirmed(from: u32) -> u32 {
    with(|s| match &s.mode {
        Mode::Net { session, .. } => {
            let all = session.confirmed_inputs();
            let from = (from as usize).min(all.len());
            s.out = all[from..(from + 4096).min(all.len())]
                .iter()
                .flatten()
                .copied()
                .collect();
            s.out.len() as u32
        }
        _ => 0,
    })
}

// ---------- spectator ----------

#[no_mangle]
pub extern "C" fn duel_watch_new(seed_lo: u32, seed_hi: u32, target: u32, rules: u32) {
    with(|s| {
        let game = Duel::with_rules(
            seed_of(seed_lo, seed_hi),
            target.clamp(1, 50) as u8,
            rules_of(rules),
        );
        s.mode = Mode::Watch {
            game,
            queue: Vec::new(),
            pos: 0,
        };
    })
}

/// Adaugă intrări confirmate (perechi de octeți din zona de intrare); întoarce totalul primit.
#[no_mangle]
pub extern "C" fn duel_watch_push(len: u32) -> u32 {
    with(|s| {
        let len = s.input_len(len) & !1;
        let (inbuf, mode) = (&s.inbuf, &mut s.mode);
        match mode {
            Mode::Watch { queue, .. } => {
                for c in inbuf[..len].chunks(2) {
                    if queue.len() >= MAX_FRAMES {
                        break;
                    }
                    queue.push([c[0] & 0x3F, c[1] & 0x3F]);
                }
                queue.len() as u32
            }
            _ => 0,
        }
    })
}

/// Avansează un cadru: 0 = a avansat, 1 = așteaptă date, 2 = meci încheiat.
#[no_mangle]
pub extern "C" fn duel_watch_step() -> u32 {
    with(|s| match &mut s.mode {
        Mode::Watch { game, queue, pos } => {
            if game.over {
                2
            } else if *pos < queue.len() {
                game.step(queue[*pos]);
                *pos += 1;
                0
            } else {
                1
            }
        }
        _ => 2,
    })
}

/// Câte cadre primite nu au fost încă redate.
#[no_mangle]
pub extern "C" fn duel_watch_buffered() -> u32 {
    with(|s| match &s.mode {
        Mode::Watch { queue, pos, .. } => (queue.len() - pos) as u32,
        _ => 0,
    })
}

// ---------- replay ----------

/// Salvează replay-ul meciului încheiat. Numele stau în zona de intrare, unul după
/// altul (`len0` și `len1` octeți UTF-8). Întoarce lungimea fișierului din zona de
/// ieșire sau 0 dacă meciul nu s-a încheiat.
#[no_mangle]
pub extern "C" fn duel_replay_save(len0: u32, len1: u32) -> u32 {
    with(|s| {
        let (l0, l1) = (len0 as usize, len1 as usize);
        if l0.saturating_add(l1) > s.inbuf.len() {
            return 0;
        }
        let name = |b: &[u8]| net::clean_name(&String::from_utf8_lossy(b));
        let names = [name(&s.inbuf[..l0]), name(&s.inbuf[l0..l0 + l1])];
        let rep = match &s.mode {
            Mode::Local {
                seed,
                target,
                game,
                inputs,
                ..
            } if game.over => {
                Replay::record_with(*seed, *target, game.rules, names, inputs.clone())
            }
            Mode::Net {
                seed,
                target,
                session,
            } if session.done() => Replay::record_with(
                *seed,
                *target,
                session.confirmed().rules,
                names,
                session.confirmed_inputs(),
            ),
            Mode::Replay { rep, .. } => (**rep).clone(),
            _ => return 0,
        };
        s.out = rep.to_bytes();
        s.out.len() as u32
    })
}

/// Încarcă și verifică replay-ul din zona de intrare. Întoarce numărul de cadre,
/// -1 pentru fișier invalid, -2 dacă resimularea nu confirmă ce pretinde fișierul.
#[no_mangle]
pub extern "C" fn duel_replay_load(len: u32) -> i32 {
    with(|s| {
        let len = s.input_len(len);
        let Ok(rep) = Replay::from_bytes(&s.inbuf[..len]) else {
            return -1;
        };
        if rep.verify().is_err() {
            return -2;
        }
        let frames = rep.inputs.len() as i32;
        let game = rep.start();
        s.mode = Mode::Replay {
            rep: Box::new(rep),
            game,
            pos: 0,
        };
        frames
    })
}

/// Avansează redarea cu un cadru; întoarce 1 la final.
#[no_mangle]
pub extern "C" fn duel_replay_step() -> u32 {
    with(|s| match &mut s.mode {
        Mode::Replay { rep, game, pos } => {
            if *pos < rep.inputs.len() && !game.over {
                game.step(rep.inputs[*pos]);
                *pos += 1;
            }
            (game.over || *pos >= rep.inputs.len()) as u32
        }
        _ => 1,
    })
}

/// Sare la cadrul `frame` al replay-ului (resimulând de la început).
#[no_mangle]
pub extern "C" fn duel_replay_seek(frame: u32) {
    with(|s| {
        if let Mode::Replay { rep, game, pos } = &mut s.mode {
            let to = (frame as usize).min(rep.inputs.len());
            *game = rep.start();
            for i in &rep.inputs[..to] {
                game.step(*i);
            }
            *pos = to;
        }
    })
}

/// Numele jucătorului `i` din replay-ul încărcat, în zona de ieșire; întoarce lungimea.
#[no_mangle]
pub extern "C" fn duel_replay_name(i: u32) -> u32 {
    with(|s| match &s.mode {
        Mode::Replay { rep, .. } => {
            s.out = rep.names[(i & 1) as usize].as_bytes().to_vec();
            s.out.len() as u32
        }
        _ => 0,
    })
}

/// Statisticile și momentele-cheie ale replay-ului încărcat, ca text în zona de
/// ieșire: prima linie „focuriA|lovituriA|eschiveA|focuriB|lovituriB|eschiveB”,
/// apoi câte o linie „cadru|jucător|etichetă” pe moment.
#[no_mangle]
pub extern "C" fn duel_highlights() -> u32 {
    with(|s| match &s.mode {
        Mode::Replay { rep, .. } => {
            let (st, moments) = analysis::analyse(rep);
            let mut t = format!(
                "{}|{}|{}|{}|{}|{}\n",
                st.shots[0], st.hits[0], st.dodges[0], st.shots[1], st.hits[1], st.dodges[1]
            );
            for m in moments.iter().take(12) {
                t.push_str(&format!("{}|{}|{}\n", m.frame, m.player, m.kind.label()));
            }
            s.out = t.into_bytes();
            s.out.len() as u32
        }
        _ => 0,
    })
}

/// Antrenează o fantomă din replay-ul încărcat, imitând partea `side`; textul ei
/// ajunge în zona de ieșire.
#[no_mangle]
pub extern "C" fn duel_ghost_train(side: u32) -> u32 {
    with(|s| match &s.mode {
        Mode::Replay { rep, .. } => {
            let side = (side & 1) as usize;
            s.out = Ghost::train(&rep.names[side], &[(rep, side)])
                .to_text()
                .into_bytes();
            s.out.len() as u32
        }
        _ => 0,
    })
}

/// La fel ca `duel_ghost_train`, dar fantoma este o rețea neurală mică.
#[no_mangle]
pub extern "C" fn duel_ghost_train_neural(side: u32) -> u32 {
    with(|s| match &s.mode {
        Mode::Replay { rep, .. } => {
            let side = (side & 1) as usize;
            s.out = duel_core::neuro::Neuro::train(&rep.names[side], &[(rep, side)])
                .to_text()
                .into_bytes();
            s.out.len() as u32
        }
        _ => 0,
    })
}

/// Duelul cu umbra: verifică dacă manșa (primii `leg_len` octeți din zona de
/// intrare) s-a jucat contra benzii care urmează (`tape_len` octeți), oglindită.
/// 1 = da, 0 = nu.
#[no_mangle]
pub extern "C" fn duel_leg_check(leg_len: u32, tape_len: u32, live: u32) -> u32 {
    with(|s| {
        let (a, b) = (leg_len as usize, tape_len as usize);
        if a + b > s.inbuf.len() {
            return 0;
        }
        let (Ok(leg), Ok(tape)) = (
            Replay::from_bytes(&s.inbuf[..a]),
            Replay::from_bytes(&s.inbuf[a..a + b]),
        ) else {
            return 0;
        };
        let played = if live != 0 {
            shadow::check_leg_live(&leg, &tape)
        } else {
            shadow::check_leg(&leg, &tape)
        };
        (played.is_ok() && shadow::check_tape(&tape, tape.seed, tape.target).is_ok()) as u32
    })
}

/// Verifică o semnătură Ed25519: zona de intrare conține cheia publică (32 de
/// octeți), semnătura (64) și mesajul (`msg_len`). 1 = validă.
#[no_mangle]
pub extern "C" fn duel_ed25519_verify(msg_len: u32) -> u32 {
    with(|s| {
        let n = 96 + msg_len as usize;
        if n > s.inbuf.len() {
            return 0;
        }
        let key: [u8; 32] = s.inbuf[..32].try_into().unwrap();
        let sig: [u8; 64] = s.inbuf[32..96].try_into().unwrap();
        semn::verify(&key, &s.inbuf[96..n], &sig) as u32
    })
}

/// Cheia publică Ed25519 a seminței de 32 de octeți din zona de intrare; 32 de
/// octeți în zona de ieșire (0 dacă lipsește sămânța).
#[no_mangle]
pub extern "C" fn duel_ed25519_public() -> u32 {
    with(|s| {
        let Some(seed) = s.inbuf.get(..32).and_then(|b| <[u8; 32]>::try_from(b).ok()) else {
            return 0;
        };
        s.out = semn::public_key(&seed).to_vec();
        32
    })
}

/// Semnează: zona de intrare conține sămânța (32 de octeți) și mesajul (`msg_len`);
/// semnătura (64 de octeți) ajunge în zona de ieșire.
#[no_mangle]
pub extern "C" fn duel_ed25519_sign(msg_len: u32) -> u32 {
    with(|s| {
        let n = 32 + msg_len as usize;
        if n > s.inbuf.len() {
            return 0;
        }
        let seed: [u8; 32] = s.inbuf[..32].try_into().unwrap();
        s.out = semn::sign(&seed, &s.inbuf[32..n]).to_vec();
        64
    })
}

// ---------- amprente și sămânță prin angajament ----------

/// SHA-256 al primilor `len` octeți din zona de intrare; 32 de octeți în zona de ieșire.
#[no_mangle]
pub extern "C" fn duel_sha256(len: u32) -> u32 {
    with(|s| {
        let n = s.input_len(len);
        s.out = sha256::digest(&s.inbuf[..n]).to_vec();
        32
    })
}

/// Angajamentul pentru numărul secret de 16 octeți din zona de intrare (32 de octeți la ieșire).
#[no_mangle]
pub extern "C" fn duel_commit() -> u32 {
    with(|s| {
        if s.inbuf.len() < 16 {
            return 0;
        }
        let mut n = [0u8; 16];
        n.copy_from_slice(&s.inbuf[..16]);
        s.out = net::commit_of(&n).to_vec();
        32
    })
}

/// Sămânța din cele două numere secrete (gazdă, apoi oaspete: 32 de octeți la intrare, 8 la ieșire).
#[no_mangle]
pub extern "C" fn duel_seed() -> u32 {
    with(|s| {
        if s.inbuf.len() < 32 {
            return 0;
        }
        let (mut a, mut b) = ([0u8; 16], [0u8; 16]);
        a.copy_from_slice(&s.inbuf[..16]);
        b.copy_from_slice(&s.inbuf[16..32]);
        s.out = net::seed_from(&a, &b).to_le_bytes().to_vec();
        8
    })
}

/// Jumătatea `part` (0 = de jos, 1 = de sus) a sumei de control a stării afișate.
#[no_mangle]
pub extern "C" fn duel_checksum(part: u32) -> u32 {
    with(|s| {
        s.game()
            .map(|g| (g.checksum() >> (32 * (part & 1))) as u32)
            .unwrap_or(0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(bytes: &[u8]) {
        let p = duel_in(bytes.len() as u32);
        unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), p, bytes.len()) };
    }

    fn out(len: u32) -> Vec<u8> {
        unsafe { std::slice::from_raw_parts(duel_out(), len as usize).to_vec() }
    }

    fn view() -> Vec<i32> {
        let n = duel_view();
        unsafe { std::slice::from_raw_parts(duel_view_ptr(), n as usize).to_vec() }
    }

    // Starea este globală, deci totul se verifică într-un singur test.
    #[test]
    fn bridge_end_to_end() {
        assert_eq!(duel_view(), 0);
        assert_eq!(duel_replay_save(0, 0), 0);
        assert_eq!(duel_consts(), 7);

        // Joc local cu draft și handicap; scriptul pilotează partea A.
        put(duel_core::script::EXAMPLE.as_bytes());
        assert_eq!(
            duel_pilot_script(0, duel_core::script::EXAMPLE.len() as u32),
            0
        );
        put(b"cand : foc");
        let e = duel_pilot_script(1, 10);
        assert!(
            e > 0
                && String::from_utf8(out(e as u32))
                    .unwrap()
                    .contains("Linia 1")
        );
        let rules = Rules {
            odds: 0,
            hp: [2, 3],
            draft: true,
            muts: 0,
        }
        .code() as u32;
        duel_local_new(5, 0, 2, rules);
        assert_eq!(duel_rules(), rules);
        let mut steps = 0;
        while duel_local_step(duel_pilot(0, 0, 1), duel_pilot(1, 1, 4)) == 0 {
            steps += 1;
            assert!(steps < 500_000);
        }
        let v = view();
        assert_eq!(v[1], 1);
        assert_eq!(v[0] as u32, steps + 1);
        assert_eq!(v[28], 3);
        assert_eq!(v.len(), 42 + 3 * v[41] as usize);
        put("AlfaBeta".as_bytes());
        let n = duel_replay_save(4, 4);
        assert!(n > 0);
        let file = out(n);
        let rep = Replay::from_bytes(&file).unwrap();
        assert_eq!(rep.names, ["Alfa".to_string(), "Beta".to_string()]);
        assert_eq!(rep.rules.code() as u32, rules);
        assert_eq!(rep.verify().unwrap().score, [v[3] as u8, v[4] as u8]);
        // Lungimi mincinoase nu citesc în afara zonei.
        assert_eq!(duel_replay_save(u32::MAX, 5), 0);

        // Redare, salt, momente, fantomă.
        put(&file);
        assert_eq!(duel_replay_load(file.len() as u32), rep.inputs.len() as i32);
        let nl = duel_replay_name(1);
        assert_eq!(out(nl), b"Beta");
        while duel_replay_step() == 0 {}
        let r = view();
        assert_eq!((r[3], r[4], r[0]), (v[3], v[4], v[0]));
        duel_replay_seek(100);
        assert_eq!(view()[0], 100);
        let h = String::from_utf8(out(duel_highlights())).unwrap();
        assert_eq!(h.lines().next().unwrap().split('|').count(), 6);
        let ghost = out(duel_ghost_train(0));
        assert!(Ghost::from_text(std::str::from_utf8(&ghost).unwrap()).is_ok());
        put(&ghost);
        assert_eq!(duel_pilot_ghost(1, ghost.len() as u32), 0);
        put(b"nu e fantoma");
        assert!(duel_pilot_ghost(1, 12) > 0);

        // Duel cu umbra: banda părții B, eu joc A cu aceleași intrări → același meci.
        put(&file);
        duel_replay_load(file.len() as u32);
        assert_eq!(duel_local_tape(1), 1);
        for i in &rep.inputs {
            duel_local_step(i[0] as u32, 63);
        }
        let t = view();
        assert_eq!((t[1], t[3], t[4], t[0]), (1, v[3], v[4], v[0]));

        let mut bad = file.clone();
        bad[60] ^= 16;
        put(&bad);
        assert_eq!(duel_replay_load(bad.len() as u32), -2);
        put(b"nu e replay");
        assert_eq!(duel_replay_load(11), -1);

        // Rețea: sesiunea locală primește pachetele unei sesiuni-pereche; un spectator urmărește.
        duel_pilot_clear(0);
        duel_pilot_clear(1);
        duel_net_new(9, 0, 1, 0, 2, 0);
        let mut peer = Session::new(Duel::new(9, 1), 1, 2, 12);
        let mut fed: Vec<u8> = Vec::new();
        for _ in 0..200_000 {
            if duel_net_status() >= 1 && peer.done() {
                break;
            }
            duel_net_tick(duel_pilot(0, 0, 1));
            if !peer.done() {
                let i = bot_input(peer.head(), 1, 4);
                peer.tick(i);
            }
            let n = duel_net_send();
            peer.on_msg(&net::decode(&out(n)).unwrap());
            put(&net::encode(&peer.outgoing()));
            duel_net_recv(64 * 1024);
            let got = duel_net_confirmed((fed.len() / 2) as u32);
            fed.extend_from_slice(&out(got));
        }
        assert!(duel_net_status() == 1 || duel_net_status() == 2);
        assert!(peer.done());
        let sum = seed_of(duel_checksum(0), duel_checksum(1));
        assert_eq!(sum, peer.confirmed().checksum());
        put(b"junk");
        duel_net_recv(4);
        put("AB".as_bytes());
        let n = duel_replay_save(1, 1);
        assert_eq!(
            Replay::from_bytes(&out(n)).unwrap().inputs,
            peer.confirmed_inputs()
        );
        let got = duel_net_confirmed((fed.len() / 2) as u32);
        fed.extend_from_slice(&out(got));
        duel_watch_new(9, 0, 1, 0);
        assert_eq!(duel_watch_step(), 1);
        put(&fed);
        assert_eq!(duel_watch_push(fed.len() as u32) as usize, fed.len() / 2);
        while duel_watch_step() == 0 {}
        assert_eq!(duel_watch_step(), 2);
        assert_eq!(seed_of(duel_checksum(0), duel_checksum(1)), sum);

        // Angajament și amprente.
        put(b"abc");
        duel_sha256(3);
        assert_eq!(out(32)[..4], [0xba, 0x78, 0x16, 0xbf]);
        put(&[1u8; 16]);
        assert_eq!(duel_commit(), 32);
        assert_eq!(out(32), net::commit_of(&[1u8; 16]));
        let mut both = vec![1u8; 16];
        both.extend_from_slice(&[2u8; 16]);
        put(&both);
        assert_eq!(duel_seed(), 8);
        assert_eq!(out(8), net::seed_from(&[1u8; 16], &[2u8; 16]).to_le_bytes());
        put(b"scurt");
        assert_eq!(duel_commit(), 0);
    }
}
