//! DUEL — linie de comandă: demonstrație cu rețea simulată, meciuri reale prin
//! UDP (cu rollback), liga de boți, fantome și analiza replay-urilor.
//!
//! Binarul nu are fereastră grafică: aici joacă boți, scripturi și fantome, iar
//! redarea este ASCII. Jocul cu tastatura este în browser (`duel.html`).

use duel_core::analysis;
use duel_core::bot::bot_input;
use duel_core::game::{muts, render_ascii, Duel, Rules, MAX_HP};
use duel_core::ghost::{AnyGhost, Ghost};
use duel_core::net::{self, Config, SimLink};
use duel_core::neuro::{agreement, Neuro};
use duel_core::replay::Replay;
use duel_core::rollback::Session;
use duel_core::script::{self, Script, ScriptBot};
use duel_core::shadow;
use duel_core::{auction, midi, replay, sha256, style};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::net::{SocketAddr, ToSocketAddrs, UdpSocket};
use std::process::ExitCode;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const HELP: &str =
    "DUEL — joc de arenă 1v1 determinist, cu netcode rollback (clean-room, Apache-2.0)

Utilizare:
  duel demo [--seed N] [--target 2] [--delay 2] [--latency 3] [--jitter 2] [--loss 5]
            [--a PILOT] [--b PILOT] [--names A,B] [--replay fișier.tdr] [REGULI]
      Meci printr-o rețea simulată (latența și jitterul sunt în cadre).
  duel host [--port 7979] [--bind 0.0.0.0] [--name N] [--target 2] [--delay 2] [--fps 60]
            [--pilot PILOT] [--replay fișier.tdr] [--seed N] [REGULI]
      Găzduiește un meci prin UDP. Fără --seed, sămânța se stabilește prin
      angajament dublu: niciuna dintre părți nu o poate alege.
  duel join <adresă:port> [--name N] [--fps 60] [--pilot PILOT] [--replay fișier.tdr]
  duel verify <fișier.tdr>              resimulează și afișează rezultatul recalculat
  duel show <fișier.tdr> [--every 60]   redare ASCII, un cadru la fiecare N
  duel highlights <fișier.tdr>          statistici și momente-cheie găsite automat
  duel league <pilot>... [--target 2] [--seeds 2] [--out dosar]
      Liga de boți: fiecare cu fiecare, pe ambele părți, cu clasament.
  duel ghost train [--neural] --player NUME -o fișier.ghost <replay.tdr>...
      --neural: rețea mică în loc de tabel; cu 3+ replay-uri afișează și o comparație pe meciuri nevăzute
      Învață o „fantomă” care imită stilul jucătorului din replay-urile date.
  duel league … [--hashes amprente.txt] [--expect AMPRENTĂ]   ligă reproductibilă: boți depuși dinainte, amprentă finală
  duel bot-hash <fișier>...             amprenta unui bot, de publicat înaintea ligii
  duel … bot.wasm@50000                 același bot .wasm, cu buget de instrucțiuni pe decizie
  duel anthem <replay.tdr> -o imn.mid   imnul meciului, ca fișier MIDI
  duel branch <bază.tdr> <ramură.tdr>   verifică o ramură jucată de la un moment al unui replay
  duel style --player NUME --candidate meci.tdr <referință.tdr>...   amprenta de stil (semnal pentru arbitru)
  duel ghost-match --ghost F --seed N --name NUME [--bot STIL | --pilot F] --replay meci.tdr
  duel bid-commit <vieți cedate 0–2> <cuvânt secret>   amprenta unei oferte la licitația de handicap
  duel script-help                      limbajul pentru boți și un exemplu
  duel tape --seed N --name NUME [--pilot FIȘIER | --bot STIL] [--target 2] --replay bandă.tdr
      Duelul cu umbra: înregistrează o bandă contra botului de referință.
  duel leg <banda-adversarului.tdr> --name NUME [--pilot FIȘIER | --bot STIL] [--live] --replay manșă.tdr
      Joacă o manșă contra benzii adversarului. În linia de comandă joacă boți
      (script, fantomă sau bot standard); oamenii joacă din pagina DUEL.

PILOT: un număr (stilul botului standard, implicit 1 pentru A și 4 pentru B),
       un fișier .bot (script), .ghost (fantomă) sau .wasm (bot WebAssembly).
REGULI: [--draft] [--hp A,B] [--bids A,B] [--muts N]   (N = sumă de: 1 proiectile rapide,
        2 eschivă rapidă, 4 arenă schimbată, 8 foc rapid)

UDP-ul nu este criptat și nu autentifică adversarul: folosește-l într-o rețea de încredere.";

fn flag(args: &mut Vec<String>, name: &str) -> Option<String> {
    let i = args.iter().position(|a| a == name)?;
    if i + 1 >= args.len() {
        return None;
    }
    let v = args.remove(i + 1);
    args.remove(i);
    Some(v)
}

fn switch(args: &mut Vec<String>, name: &str) -> bool {
    match args.iter().position(|a| a == name) {
        Some(i) => {
            args.remove(i);
            true
        }
        None => false,
    }
}

fn num<T: std::str::FromStr>(args: &mut Vec<String>, name: &str, default: T) -> Result<T, String> {
    match flag(args, name) {
        Some(v) => v
            .parse()
            .map_err(|_| format!("Valoare invalidă pentru {name}.")),
        None => Ok(default),
    }
}

fn time_seed() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(1)
}

/// 16 octeți greu de ghicit, din cheile aleatoare ale `RandomState` (inițializate
/// de sistemul de operare) amestecate cu ceasul.
fn nonce() -> [u8; 16] {
    let mut out = [0u8; 16];
    for (i, chunk) in out.chunks_mut(8).enumerate() {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(time_seed());
        h.write_usize(i);
        chunk.copy_from_slice(&h.finish().to_le_bytes());
    }
    out
}

fn pair<T: std::str::FromStr + Clone>(s: &str, what: &str) -> Result<[T; 2], String> {
    let v: Vec<&str> = s.split(',').collect();
    if v.len() != 2 {
        return Err(format!("{what} cere două valori separate prin virgulă."));
    }
    let p = |x: &str| {
        x.trim()
            .parse::<T>()
            .map_err(|_| format!("Valoare invalidă în {what}."))
    };
    Ok([p(v[0])?, p(v[1])?])
}

fn rules_from(args: &mut Vec<String>) -> Result<Rules, String> {
    let mut r = Rules {
        draft: switch(args, "--draft"),
        ..Rules::default()
    };
    if let Some(h) = flag(args, "--hp") {
        r.hp = pair::<u8>(&h, "--hp")?;
        if r.hp.iter().any(|h| !(1..=MAX_HP).contains(h)) {
            return Err(format!("--hp acceptă valori între 1 și {MAX_HP}."));
        }
    }
    let m: u8 = num(args, "--muts", 0)?;
    if m > muts::ALL {
        return Err("--muts acceptă valori între 0 și 15.".into());
    }
    r.muts = m;
    // Regulile ieșite dintr-o licitație de handicap: ofertele celor două părți.
    if let Some(b) = flag(args, "--bids") {
        let b = pair::<u8>(&b, "--bids")?;
        let keep = (r.draft, r.muts);
        r = auction::rules(b);
        (r.draft, r.muts) = keep;
    }
    Ok(r)
}

/// Cine joacă pentru o parte.
enum Pilot {
    Bot(u8),
    Script(std::cell::RefCell<Box<ScriptBot>>),
    Ghost(Box<AnyGhost>),
    Wasm(std::cell::RefCell<Box<duel_core::wasm::WasmBot>>),
}

impl Pilot {
    fn load(spec: &str) -> Result<(String, Pilot), String> {
        // „bot.wasm@50000”: același bot, cu un buget de instrucțiuni pe decizie.
        let (spec, fuel) = match spec.rsplit_once('@') {
            Some((file, n)) if file.ends_with(".wasm") => (
                file,
                Some(
                    n.parse::<u64>()
                        .ok()
                        .filter(|v| (1..=2_000_000).contains(v))
                        .ok_or("Bugetul de după „@” este un număr între 1 și 2000000.")?,
                ),
            ),
            _ => (spec, None),
        };
        if let Ok(style) = spec.parse::<u8>() {
            return Ok((format!("Bot {style}"), Pilot::Bot(style)));
        }
        let meta = std::fs::metadata(spec).map_err(|e| format!("Nu pot citi „{spec}”: {e}"))?;
        if meta.len() > 256 * 1024 {
            return Err(format!("„{spec}” este prea mare."));
        }
        let stem = std::path::Path::new(spec)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("bot");
        if spec.ends_with(".wasm") {
            let bytes = std::fs::read(spec).map_err(|e| format!("Nu pot citi „{spec}”: {e}"))?;
            let mut bot =
                duel_core::wasm::WasmBot::load(&bytes).map_err(|e| format!("{spec}: {e}"))?;
            if let Some(f) = fuel {
                bot.fuel = f;
                return Ok((
                    net::clean_name(&format!("{stem}@{f}")),
                    Pilot::Wasm(std::cell::RefCell::new(Box::new(bot))),
                ));
            }
            return Ok((
                net::clean_name(stem),
                Pilot::Wasm(std::cell::RefCell::new(Box::new(bot))),
            ));
        }
        let text =
            std::fs::read_to_string(spec).map_err(|e| format!("Nu pot citi „{spec}”: {e}"))?;
        if spec.ends_with(".ghost") {
            let g = AnyGhost::from_text(&text)?;
            Ok((format!("Fantoma {}", g.name()), Pilot::Ghost(Box::new(g))))
        } else {
            let s = Script::parse(&text).map_err(|e| format!("{spec}: {e}"))?;
            Ok((
                net::clean_name(stem),
                Pilot::Script(std::cell::RefCell::new(Box::new(ScriptBot::new(s)))),
            ))
        }
    }

    fn input(&self, d: &Duel, me: usize) -> u8 {
        match self {
            Pilot::Bot(style) => bot_input(d, me, *style),
            Pilot::Script(s) => s.borrow_mut().input(d, me),
            Pilot::Wasm(w) => w.borrow_mut().input(d, me),
            Pilot::Ghost(g) => match (
                &**g,
                std::env::var("DUEL_CAUTION")
                    .ok()
                    .and_then(|v| v.parse::<f32>().ok()),
            ) {
                // Doar pentru măsurători: pragul de siguranță al fantomei neurale.
                (AnyGhost::Neural(n), Some(c)) => n.input_with(d, me, c),
                _ => g.input(d, me),
            },
        }
    }
}

fn pilot_flag(args: &mut Vec<String>, name: &str, default: u8) -> Result<(String, Pilot), String> {
    match flag(args, name) {
        Some(s) => Pilot::load(&s),
        None => Ok((format!("Bot {default}"), Pilot::Bot(default))),
    }
}

fn save_replay(path: &Option<String>, rep: &Replay) -> Result<(), String> {
    if let Some(p) = path {
        std::fs::write(p, rep.to_bytes()).map_err(|e| format!("Nu pot scrie „{p}”: {e}"))?;
        println!("Replay salvat: {p}");
    }
    Ok(())
}

fn result_line(names: &[String; 2], g: &Duel) -> String {
    let who = match g.winner() {
        Some(w) => format!("câștigă {}", names[w]),
        None => "egal".to_string(),
    };
    format!(
        "{} {}–{} {} · {who} · {} cadre",
        names[0], g.score[0], g.score[1], names[1], g.frame
    )
}

fn demo(mut args: Vec<String>) -> Result<(), String> {
    let seed: u64 = num(&mut args, "--seed", time_seed())?;
    let target: u8 = num(&mut args, "--target", 2)?;
    let delay: u32 = num(&mut args, "--delay", 2)?;
    let latency: u64 = num(&mut args, "--latency", 3)?;
    let jitter: u64 = num(&mut args, "--jitter", 2)?;
    let loss: u64 = num(&mut args, "--loss", 5)?;
    if target == 0 || target > 50 || delay > 30 || loss > 90 || latency > 600 || jitter > 600 {
        return Err("Parametri în afara limitelor (target 1–50, delay 0–30, loss 0–90, latency/jitter 0–600).".into());
    }
    let rules = rules_from(&mut args)?;
    let (na, pa) = pilot_flag(&mut args, "--a", 1)?;
    let (nb, pb) = pilot_flag(&mut args, "--b", 4)?;
    let names: [String; 2] = match flag(&mut args, "--names") {
        Some(s) => pair::<String>(&s, "--names")?.map(|n| net::clean_name(&n)),
        None => [na, nb],
    };
    let replay = flag(&mut args, "--replay");
    let mut a = Session::new(Duel::with_rules(seed, target, rules), 0, delay, 12);
    let mut b = Session::new(Duel::with_rules(seed, target, rules), 1, delay, 12);
    let mut ab = SimLink::new(seed ^ 0xA5A5, latency, jitter, loss, 2);
    let mut ba = SimLink::new(seed ^ 0x5A5A, latency, jitter, loss, 2);
    let mut steps = 0u64;
    loop {
        steps += 1;
        if steps > 5_000_000 {
            return Err("Meciul nu s-a încheiat (rețea simulată prea proastă).".into());
        }
        for pkt in ba.step() {
            if let Some(m) = net::decode(&pkt) {
                a.on_msg(&m);
            }
        }
        for pkt in ab.step() {
            if let Some(m) = net::decode(&pkt) {
                b.on_msg(&m);
            }
        }
        if !a.done() {
            let i = pa.input(a.head(), 0);
            a.tick(i);
        }
        if !b.done() {
            let i = pb.input(b.head(), 1);
            b.tick(i);
        }
        ab.send(net::encode(&a.outgoing()));
        ba.send(net::encode(&b.outgoing()));
        if a.done() && b.done() {
            break;
        }
    }
    println!(
        "Sămânță {seed} · până la {target} runde · {} · întârziere {delay} cadre · latență {latency}+{jitter} cadre · pierderi {loss}%",
        rules.describe()
    );
    println!("Rezultat: {}", result_line(&names, a.confirmed()));
    for (n, s) in [(&names[0], &a), (&names[1], &b)] {
        println!(
            "  {n}: {} rollback-uri, adâncime maximă {} cadre, {} cadre resimulate, {} cadre de așteptare",
            s.stats.rollbacks, s.stats.max_depth, s.stats.resim_frames, s.stats.stalls
        );
    }
    if a.desync.is_some() || b.desync.is_some() || a.confirmed_inputs() != b.confirmed_inputs() {
        return Err("DESINCRONIZARE între cele două părți.".into());
    }
    println!("Cele două părți au ajuns la aceeași stare (sume de control identice).");
    save_replay(
        &replay,
        &Replay::record_with(seed, target, rules, names, a.confirmed_inputs()),
    )
}

struct Play {
    local: usize,
    pilot: Pilot,
    fps: u32,
    replay: Option<String>,
    /// Pachetul de configurare, retrimis dacă adversarul încă îl așteaptă.
    resend: Option<Vec<u8>>,
}

fn netplay(sock: UdpSocket, peer: SocketAddr, cfg: Config, play: Play) -> Result<(), String> {
    sock.set_nonblocking(true).map_err(|e| e.to_string())?;
    let local = play.local;
    let mut s = Session::new(
        Duel::with_rules(cfg.seed, cfg.target, cfg.rules),
        local,
        cfg.delay as u32,
        12,
    );
    let frame = Duration::from_micros(1_000_000 / play.fps.clamp(1, 2000) as u64);
    let mut buf = [0u8; 256];
    let mut last_rx = Instant::now();
    let mut done_at: Option<Instant> = None;
    println!(
        "Meci: {} – {} · până la {} runde · {} · sămânță {}",
        cfg.names[0],
        cfg.names[1],
        cfg.target,
        cfg.rules.describe(),
        cfg.seed
    );
    loop {
        let t0 = Instant::now();
        loop {
            match sock.recv_from(&mut buf) {
                Ok((n, from)) if from == peer => {
                    last_rx = Instant::now();
                    if let Some(m) = net::decode(&buf[..n]) {
                        s.on_msg(&m);
                    } else if buf[0] == net::PKT_HELLO || buf[0] == net::PKT_NONCE {
                        // Adversarul nu a primit încă configurația.
                        if let Some(c) = &play.resend {
                            let _ = sock.send_to(c, peer);
                        }
                    }
                }
                Ok(_) => {}
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(e)
                    if e.kind() == std::io::ErrorKind::ConnectionRefused
                        || e.kind() == std::io::ErrorKind::ConnectionReset =>
                {
                    break
                }
                Err(e) => return Err(format!("Eroare de rețea: {e}")),
            }
        }
        if let Some(f) = s.desync {
            return Err(format!(
                "DESINCRONIZARE detectată la cadrul {f}; meciul este invalid."
            ));
        }
        if !s.done() {
            let i = play.pilot.input(s.head(), local);
            s.tick(i);
        } else if done_at.is_none() {
            done_at = Some(Instant::now());
        }
        let _ = sock.send_to(&net::encode(&s.outgoing()), peer);
        if let Some(t) = done_at {
            // Mai trimitem puțin, ca adversarul să primească ultimele intrări.
            if s.peer_caught_up() || t.elapsed() > Duration::from_secs(3) {
                break;
            }
        }
        if last_rx.elapsed() > Duration::from_secs(10) {
            return Err("Adversarul nu mai răspunde de 10 secunde.".into());
        }
        if let Some(rest) = frame.checked_sub(t0.elapsed()) {
            std::thread::sleep(rest);
        }
    }
    println!("Rezultat: {}", result_line(&cfg.names, s.confirmed()));
    println!(
        "{} rollback-uri, adâncime maximă {} cadre, {} cadre de așteptare",
        s.stats.rollbacks, s.stats.max_depth, s.stats.stalls
    );
    let rep = Replay::record_with(
        cfg.seed,
        cfg.target,
        cfg.rules,
        cfg.names.clone(),
        s.confirmed_inputs(),
    );
    save_replay(&play.replay, &rep)
}

fn host(mut args: Vec<String>) -> Result<(), String> {
    let port: u16 = num(&mut args, "--port", 7979)?;
    let bind = flag(&mut args, "--bind").unwrap_or_else(|| "0.0.0.0".into());
    let name = net::clean_name(&flag(&mut args, "--name").unwrap_or_else(|| "Gazdă".into()));
    let forced_seed: Option<u64> = match flag(&mut args, "--seed") {
        Some(s) => Some(s.parse().map_err(|_| "Valoare invalidă pentru --seed.")?),
        None => None,
    };
    let target: u8 = num(&mut args, "--target", 2)?;
    let delay: u8 = num(&mut args, "--delay", 2)?;
    let fps: u32 = num(&mut args, "--fps", 60)?;
    let rules = rules_from(&mut args)?;
    let (_, pilot) = pilot_flag(&mut args, "--pilot", 1)?;
    let replay = flag(&mut args, "--replay");
    if target == 0 || target > 50 || delay > 30 {
        return Err("Parametri în afara limitelor (target 1–50, delay 0–30).".into());
    }
    let sock = UdpSocket::bind((bind.as_str(), port))
        .map_err(|e| format!("Nu pot asculta pe {bind}:{port}: {e}"))?;
    println!("Aștept adversarul pe {bind}:{port} (UDP)…");
    sock.set_read_timeout(Some(Duration::from_secs(120)))
        .map_err(|e| e.to_string())?;
    let mut buf = [0u8; 256];
    let (peer, peer_name) = loop {
        let (n, from) = sock
            .recv_from(&mut buf)
            .map_err(|_| "Niciun adversar în 120 de secunde.".to_string())?;
        if let Some(pn) = net::decode_hello(&buf[..n]) {
            break (from, pn);
        }
    };
    let (seed, host_nonce) = match forced_seed {
        Some(s) => {
            println!("Sămânță impusă de gazdă: {s} (fără angajament).");
            (s, None)
        }
        None => {
            // Angajament dublu: trimitem întâi amprenta numărului nostru, primim
            // numărul adversarului și abia apoi îl dezvăluim pe al nostru.
            let mine = nonce();
            let commit = net::encode_commit(&net::commit_of(&mine));
            sock.set_read_timeout(Some(Duration::from_millis(200)))
                .map_err(|e| e.to_string())?;
            let start = Instant::now();
            let theirs = loop {
                if start.elapsed() > Duration::from_secs(30) {
                    return Err("Adversarul nu a răspuns la angajament.".into());
                }
                let _ = sock.send_to(&commit, peer);
                match sock.recv_from(&mut buf) {
                    Ok((n, from)) if from == peer => {
                        if let Some(x) = net::decode_nonce(&buf[..n]) {
                            break x;
                        }
                    }
                    _ => {}
                }
            };
            (net::seed_from(&mine, &theirs), Some(mine))
        }
    };
    let cfg = Config {
        seed,
        target,
        delay,
        rules,
        host_nonce,
        names: [name, peer_name],
    };
    let pkt = net::encode_config(&cfg);
    sock.send_to(&pkt, peer).map_err(|e| e.to_string())?;
    netplay(
        sock,
        peer,
        cfg,
        Play {
            local: 0,
            pilot,
            fps,
            replay,
            resend: Some(pkt),
        },
    )
}

fn join(mut args: Vec<String>) -> Result<(), String> {
    let name = net::clean_name(&flag(&mut args, "--name").unwrap_or_else(|| "Oaspete".into()));
    let fps: u32 = num(&mut args, "--fps", 60)?;
    let (_, pilot) = pilot_flag(&mut args, "--pilot", 4)?;
    let replay = flag(&mut args, "--replay");
    let addr = args
        .first()
        .ok_or("Lipsește adresa gazdei (adresă:port).")?;
    let peer = addr
        .to_socket_addrs()
        .map_err(|e| format!("Adresă invalidă „{addr}”: {e}"))?
        .next()
        .ok_or("Adresă nerezolvată.")?;
    let local = if peer.is_ipv4() {
        "0.0.0.0:0"
    } else {
        "[::]:0"
    };
    let sock = UdpSocket::bind(local).map_err(|e| e.to_string())?;
    sock.set_read_timeout(Some(Duration::from_millis(200)))
        .map_err(|e| e.to_string())?;
    let hello = net::encode_hello(&name);
    let mine = nonce();
    let reply = net::encode_nonce(&mine);
    let mut commit: Option<[u8; 32]> = None;
    let mut buf = [0u8; 256];
    let start = Instant::now();
    let cfg = loop {
        if start.elapsed() > Duration::from_secs(30) {
            return Err("Gazda nu răspunde.".into());
        }
        // Până vedem angajamentul gazdei ne prezentăm; după aceea îi dăm numărul nostru.
        let _ = sock.send_to(if commit.is_some() { &reply } else { &hello }, peer);
        match sock.recv_from(&mut buf) {
            Ok((n, from)) if from == peer => {
                if let Some(c) = net::decode_commit(&buf[..n]) {
                    // Doar primul angajament contează: gazda nu îl poate schimba după ce ne vede numărul.
                    commit.get_or_insert(c);
                } else if let Some(c) = net::decode_config(&buf[..n]) {
                    break c;
                }
            }
            _ => {}
        }
    };
    match (&cfg.host_nonce, &commit) {
        (Some(hn), Some(c)) => {
            if net::commit_of(hn) != *c || net::seed_from(hn, &mine) != cfg.seed {
                return Err(
                    "Gazda nu și-a respectat angajamentul pentru sămânță; refuz meciul.".into(),
                );
            }
            println!("Sămânță stabilită prin angajament dublu și verificată.");
        }
        (None, _) => println!("Atenție: sămânța a fost impusă de gazdă, fără angajament."),
        (Some(_), None) => {
            return Err(
                "Gazda a dezvăluit un număr fără angajament prealabil; refuz meciul.".into(),
            )
        }
    }
    netplay(
        sock,
        peer,
        cfg,
        Play {
            local: 1,
            pilot,
            fps,
            replay,
            resend: None,
        },
    )
}

fn load_replay(path: &str) -> Result<Replay, String> {
    let meta = std::fs::metadata(path).map_err(|e| format!("Nu pot citi „{path}”: {e}"))?;
    if meta.len() > 8 * 1024 * 1024 {
        return Err("Fișier de replay prea mare.".into());
    }
    Replay::from_bytes(&std::fs::read(path).map_err(|e| format!("Nu pot citi „{path}”: {e}"))?)
}

/// Un meci local între doi piloți.
fn play_local(seed: u64, target: u8, rules: Rules, a: &Pilot, b: &Pilot) -> (Duel, Vec<[u8; 2]>) {
    use duel_core::rollback::Game;
    let mut g = Duel::with_rules(seed, target, rules);
    let mut log = Vec::new();
    while !g.over {
        let inp = [a.input(&g, 0), b.input(&g, 1)];
        log.push(inp);
        g.step(inp);
    }
    (g, log)
}

/// Amprenta unui participant la ligă: fișierul lui (și bugetul, dacă are), sau stilul botului standard.
fn bot_hash(spec: &str) -> Result<String, String> {
    if spec.parse::<u8>().is_ok() {
        return Ok(sha256::hex(format!("bot:{spec}").as_bytes()));
    }
    let (file, fuel) = match spec.rsplit_once('@') {
        Some((f, n)) if f.ends_with(".wasm") => (f, n),
        _ => (spec, ""),
    };
    let mut bytes = std::fs::read(file).map_err(|e| format!("Nu pot citi „{file}”: {e}"))?;
    bytes.extend(format!("@{fuel}").as_bytes());
    Ok(sha256::hex(&bytes))
}

fn league(mut args: Vec<String>) -> Result<(), String> {
    let target: u8 = num(&mut args, "--target", 2)?;
    let seeds: u64 = num(&mut args, "--seeds", 2)?;
    let out = flag(&mut args, "--out");
    let hashes = flag(&mut args, "--hashes");
    let expect = flag(&mut args, "--expect");
    let rules = rules_from(&mut args)?;
    if target == 0 || target > 10 || seeds == 0 || seeds > 50 {
        return Err("Parametri în afara limitelor (target 1–10, seeds 1–50).".into());
    }
    if args.len() < 2 || args.len() > 64 {
        return Err("Liga cere între 2 și 64 de participanți.".into());
    }
    let pilots: Vec<(String, Pilot)> = args
        .iter()
        .map(|a| Pilot::load(a))
        .collect::<Result<_, _>>()?;
    if let Some(dir) = &out {
        std::fs::create_dir_all(dir).map_err(|e| format!("Nu pot crea „{dir}”: {e}"))?;
    }
    // Liga reproductibilă: amprenta fiecărui participant și, la final, a tuturor meciurilor.
    let prints: Vec<String> = args.iter().map(|a| bot_hash(a)).collect::<Result<_, _>>()?;
    if let Some(file) = &hashes {
        let allowed =
            std::fs::read_to_string(file).map_err(|e| format!("Nu pot citi „{file}”: {e}"))?;
        for (a, h) in args.iter().zip(&prints) {
            if !allowed.split_whitespace().any(|w| w == h) {
                return Err(format!(
                    "„{a}” nu este botul depus dinainte: amprenta {h} lipsește din „{file}”."
                ));
            }
        }
    }
    let mut chain = sha256::digest(
        format!(
            "LIGA\n{target}\n{seeds}\n{}\n{}",
            rules.code(),
            prints.join("\n")
        )
        .as_bytes(),
    );
    // (puncte, victorii, egaluri, înfrângeri, runde câștigate, runde pierdute)
    let mut table = vec![(0u32, 0u32, 0u32, 0u32, 0u32, 0u32); pilots.len()];
    let mut played = 0;
    for i in 0..pilots.len() {
        for j in 0..pilots.len() {
            if i == j {
                continue;
            }
            for seed in 1..=seeds {
                // Sămânța depinde doar de pereche și de tur: oricine poate reproduce liga.
                let s = seed * 1_000_003 + (i as u64) * 1_009 + j as u64;
                let (g, log) = play_local(s, target, rules, &pilots[i].1, &pilots[j].1);
                played += 1;
                let mut link = chain.to_vec();
                link.extend(format!("{i} {j} {s} {} {} ", g.score[0], g.score[1]).as_bytes());
                for inp in &log {
                    link.extend(inp);
                }
                chain = sha256::digest(&link);
                for (me, other, idx) in [(0usize, 1usize, i), (1, 0, j)] {
                    let t = &mut table[idx];
                    t.4 += g.score[me] as u32;
                    t.5 += g.score[other] as u32;
                    match g.winner() {
                        Some(w) if w == me => {
                            t.0 += 3;
                            t.1 += 1;
                        }
                        Some(_) => t.3 += 1,
                        None => {
                            t.0 += 1;
                            t.2 += 1;
                        }
                    }
                }
                if let Some(dir) = &out {
                    let names = [pilots[i].0.clone(), pilots[j].0.clone()];
                    let rep = Replay::record_with(s, target, rules, names, log);
                    let file = format!("{dir}/{:02}-{:02}-{seed}.tdr", i + 1, j + 1);
                    std::fs::write(&file, rep.to_bytes())
                        .map_err(|e| format!("Nu pot scrie „{file}”: {e}"))?;
                }
            }
        }
    }
    let mut order: Vec<usize> = (0..pilots.len()).collect();
    order.sort_by(|a, b| {
        let (x, y) = (table[*a], table[*b]);
        y.0.cmp(&x.0)
            .then((y.4 as i64 - y.5 as i64).cmp(&(x.4 as i64 - x.5 as i64)))
            .then(a.cmp(b))
    });
    println!(
        "Liga de boți: {} participanți, {played} meciuri, {}",
        pilots.len(),
        rules.describe()
    );
    println!(
        "{:>3}  {:<24} {:>3} {:>3} {:>3} {:>7} {:>4}",
        "Loc", "Participant", "V", "E", "Î", "Runde", "Pct"
    );
    for (place, idx) in order.iter().enumerate() {
        let t = table[*idx];
        println!(
            "{:>3}  {:<24} {:>3} {:>3} {:>3} {:>7} {:>4}",
            place + 1,
            pilots[*idx].0,
            t.1,
            t.2,
            t.3,
            format!("{}–{}", t.4, t.5),
            t.0
        );
    }
    if let Some(dir) = out {
        println!("Replay-urile sunt în „{dir}”; oricare se verifică cu `duel verify`.");
    }
    let print = sha256::hex(&chain);
    println!("Amprenta ligii: {print}");
    println!("Oricine are aceleași fișiere și rulează aceeași comandă obține aceeași amprentă.");
    if let Some(want) = expect {
        if want.trim().to_lowercase() != print {
            return Err("Amprenta ligii NU este cea așteptată (--expect).".into());
        }
        println!("Amprenta este cea așteptată.");
    }
    Ok(())
}

fn ghost(mut args: Vec<String>) -> Result<(), String> {
    if args.first().map(|s| s.as_str()) != Some("train") {
        return Err(
            "Folosire: duel ghost train --player NUME -o fișier.ghost <replay.tdr>...".into(),
        );
    }
    args.remove(0);
    let neural = if let Some(i) = args.iter().position(|a| a == "--neural") {
        args.remove(i);
        true
    } else {
        false
    };
    let player = flag(&mut args, "--player").ok_or("Lipsește --player NUME.")?;
    let out = flag(&mut args, "-o").ok_or("Lipsește -o fișier.ghost.")?;
    if args.is_empty() || args.len() > 500 {
        return Err("Dă între 1 și 500 de replay-uri.".into());
    }
    let want = player.trim().to_lowercase();
    let mut reps = Vec::new();
    for path in &args {
        let rep = load_replay(path)?;
        rep.verify().map_err(|e| format!("{path}: {e}"))?;
        match rep.names.iter().position(|n| n.to_lowercase() == want) {
            Some(who) => reps.push((rep, who)),
            None => println!("{path}: „{player}” nu joacă în acest replay; îl sar."),
        }
    }
    if reps.is_empty() {
        return Err(format!("Niciun replay nu îl conține pe „{player}”."));
    }
    let data: Vec<(&Replay, usize)> = reps.iter().map(|(r, w)| (r, *w)).collect();
    if neural {
        // Cu cel puțin trei replay-uri, ultima cincime rămâne deoparte pentru o comparație cinstită.
        if data.len() >= 3 {
            let cut = data.len() - (data.len() / 5).max(1);
            let (tr, held) = data.split_at(cut);
            let (t, n) = (Ghost::train(&player, tr), Neuro::train(&player, tr));
            let pct = |v: (f64, f64, f64)| {
                format!(
                    "exact {:.1}%, mișcare {:.1}%, foc {:.1}%",
                    v.0 * 100.0,
                    v.1 * 100.0,
                    v.2 * 100.0
                )
            };
            println!(
                "Pe {} replay-uri nevăzute la antrenare (din {}):",
                held.len(),
                data.len()
            );
            println!(
                "  tabel:    {}",
                pct(agreement(|d, me| t.input(d, me), held))
            );
            for c in [0.0f32, 0.2, 0.3, 0.4] {
                println!(
                    "  neurală, prag {c:.1}: {} · rețeaua decide în {:.0}% din cadre",
                    pct(agreement(|d, me| n.input_with(d, me, c), held)),
                    n.own_share(held, c) * 100.0
                );
            }
            println!("  pe loc:   {}", pct(agreement(|_, _| 0, held)));
        }
        let g = Neuro::train(&player, &data);
        std::fs::write(&out, g.to_text()).map_err(|e| format!("Nu pot scrie „{out}”: {e}"))?;
        println!(
            "Fantoma neurală a lui {} învățată din {} replay-uri, {} cadre. Salvată în {out}",
            g.name,
            data.len(),
            g.samples
        );
        return Ok(());
    }
    let g = Ghost::train(&player, &data);
    std::fs::write(&out, g.to_text()).map_err(|e| format!("Nu pot scrie „{out}”: {e}"))?;
    println!(
        "Fantoma lui {} învățată din {} replay-uri, {} cadre; {} din {} situații văzute. Salvată în {out}",
        g.name,
        data.len(),
        g.samples,
        g.coverage(),
        duel_core::ghost::STATES
    );
    Ok(())
}

fn run(mut args: Vec<String>) -> Result<(), String> {
    let cmd = if args.is_empty() {
        "help".to_string()
    } else {
        args.remove(0)
    };
    match cmd.as_str() {
        "help" | "--help" | "-h" => println!("{HELP}"),
        "demo" => demo(args)?,
        "host" => host(args)?,
        "join" => join(args)?,
        "league" => league(args)?,
        "bot-hash" => {
            if args.is_empty() {
                return Err("Lipsește fișierul botului.".into());
            }
            for a in &args {
                println!("{}  {a}", bot_hash(a)?);
            }
        }
        "bid-commit" => {
            let bid: u8 = args
                .first()
                .and_then(|v| v.parse().ok())
                .filter(|b| *b <= auction::MAX_BID)
                .ok_or("Oferta este 0, 1 sau 2 vieți cedate.")?;
            let nonce = args
                .get(1)
                .ok_or("Lipsește cuvântul secret (al doilea argument).")?;
            println!("{}", auction::commit(bid, nonce));
        }
        "anthem" => {
            let out = flag(&mut args, "-o").ok_or("Lipsește -o fișier.mid.")?;
            let rep = load_replay(args.first().ok_or("Lipsește replay-ul.")?)?;
            rep.verify()?;
            let (bytes, notes) = midi::anthem(&rep);
            std::fs::write(&out, bytes).map_err(|e| format!("Nu pot scrie „{out}”: {e}"))?;
            println!(
                "Imnul meciului {} – {}: {notes} note, {:.0} secunde. Salvat în {out}",
                rep.names[0],
                rep.names[1],
                rep.inputs.len() as f64 / 60.0
            );
        }
        "branch" => {
            let base = load_replay(args.first().ok_or("Lipsește replay-ul de bază.")?)?;
            let branch = load_replay(args.get(1).ok_or("Lipsește replay-ul ramură.")?)?;
            let (frame, side) = replay::branch_point(&base, &branch)?;
            let (vb, vr) = (base.verify()?, branch.verify()?);
            println!("Ramură validă: de la cadrul {frame} (secunda {:.1}), {} a jucat altfel; cealaltă parte își repetă intrările.", frame as f64 / 60.0, branch.names[side]);
            println!(
                "Meciul de bază: {}–{}. Ramura: {}–{}.",
                vb.score[0], vb.score[1], vr.score[0], vr.score[1]
            );
        }
        "style" => {
            let player = flag(&mut args, "--player").ok_or("Lipsește --player NUME.")?;
            let cand_file =
                flag(&mut args, "--candidate").ok_or("Lipsește --candidate meci.tdr.")?;
            let side_of = |r: &Replay, f: &str| {
                r.names
                    .iter()
                    .position(|n| n.to_lowercase() == player.to_lowercase())
                    .ok_or_else(|| format!("„{player}” nu joacă în {f}."))
            };
            let cand = load_replay(&cand_file)?;
            let cand_side = side_of(&cand, &cand_file)?;
            let mut refs = Vec::new();
            for f in &args {
                let r = load_replay(f)?;
                r.verify()?;
                let s = side_of(&r, f)?;
                refs.push((r, s));
            }
            let rr: Vec<(&Replay, usize)> = refs.iter().map(|(r, s)| (r, *s)).collect();
            let c = style::compare(&player, &rr, (&cand, cand_side))?;
            let own: Vec<String> = c.own.iter().map(|v| format!("{:.0}%", v * 100.0)).collect();
            println!(
                "Amprenta de stil a lui {player}, din {} meciuri de referință.",
                rr.len()
            );
            println!(
                "Potrivirea mișcării pe meciurile de referință: {}",
                own.join(", ")
            );
            println!(
                "Potrivirea mișcării pe meciul cercetat:        {:.0}%",
                c.candidate * 100.0
            );
            println!("Taste: {:.1} schimbări pe secundă. Reacții: {} măsurate, în medie {:.0} ms, abatere {:.0} ms.", c.profile.changes_per_sec, c.profile.reactions, c.profile.react_mean * 1000.0 / 60.0, c.profile.react_sd * 1000.0 / 60.0);
            if c.flags.is_empty() {
                println!("Niciun semnal. (Asta nu dovedește nimic; lipsa unui semnal nu este o confirmare.)");
            } else {
                for f in &c.flags {
                    println!("! Semnal pentru arbitru: {f}.");
                }
                println!("Un semnal nu este o dovadă: decide arbitrul, după ce se uită la meci.");
            }
        }
        "ghost-match" => {
            let seed: u64 = flag(&mut args, "--seed")
                .and_then(|v| v.parse().ok())
                .ok_or("Lipsește --seed.")?;
            let target: u8 = num(&mut args, "--target", 2)?;
            let name = net::clean_name(&flag(&mut args, "--name").ok_or("Lipsește --name.")?);
            let gfile = flag(&mut args, "--ghost").ok_or("Lipsește --ghost fișier.ghost.")?;
            let style: u8 = num(&mut args, "--bot", 1)?;
            let (_, pilot) = pilot_flag(&mut args, "--pilot", style)?;
            let out = flag(&mut args, "--replay").ok_or("Lipsește --replay fișier.tdr.")?;
            let text = std::fs::read_to_string(&gfile)
                .map_err(|e| format!("Nu pot citi „{gfile}”: {e}"))?;
            let ghost = Ghost::from_text(&text)?;
            let (g, log) =
                shadow::play_vs_ghost(seed, target.clamp(1, 50), &ghost, |d| pilot.input(d, 0));
            let rep = Replay::record(
                seed,
                target.clamp(1, 50),
                [
                    name.clone(),
                    net::clean_name(&format!("{} (fantomă)", ghost.name)),
                ],
                log,
            );
            shadow::check_vs_ghost(&rep, &ghost, seed, target.clamp(1, 50))?;
            println!(
                "{name} contra fantomei lui {}: {}–{}, {} cadre.",
                ghost.name, g.score[0], g.score[1], g.frame
            );
            save_replay(&Some(out), &rep)?;
        }
        "ghost" => ghost(args)?,
        "script-help" => {
            println!("Un bot este o listă de reguli; la fiecare cadru se aplică prima regulă adevărată.\n");
            println!("{}", script::reference());
            println!(
                "Exemplu (salvează-l ca „primul.bot”):\n\n{}",
                script::EXAMPLE
            );
        }
        "tape" => {
            let seed: u64 = match flag(&mut args, "--seed") {
                Some(v) => v.parse().map_err(|_| "Valoare invalidă pentru --seed.")?,
                None => return Err("Lipsește --seed (sămânța impusă de turneu).".into()),
            };
            let target: u8 = num(&mut args, "--target", 2)?;
            let name = net::clean_name(&flag(&mut args, "--name").ok_or("Lipsește --name.")?);
            let style: u8 = num(&mut args, "--bot", 1)?;
            let (_, pilot) = pilot_flag(&mut args, "--pilot", style)?;
            let out = flag(&mut args, "--replay").ok_or("Lipsește --replay fișier.tdr.")?;
            let (g, log) = play_local(
                seed,
                target.clamp(1, 50),
                Rules::default(),
                &pilot,
                &Pilot::Bot(shadow::TAPE_BOT),
            );
            let rep = Replay::record(seed, target.clamp(1, 50), [name.clone(), "Bot".into()], log);
            shadow::check_tape(&rep, seed, target.clamp(1, 50))?;
            println!(
                "Banda lui {name}: {}–{} contra botului de referință, {} cadre.",
                g.score[0], g.score[1], g.frame
            );
            save_replay(&Some(out), &rep)?;
        }
        "leg" => {
            let live = if let Some(i) = args.iter().position(|a| a == "--live") {
                args.remove(i);
                true
            } else {
                false
            };
            let name = net::clean_name(&flag(&mut args, "--name").ok_or("Lipsește --name.")?);
            let style: u8 = num(&mut args, "--bot", 1)?;
            let (_, pilot) = pilot_flag(&mut args, "--pilot", style)?;
            let out = flag(&mut args, "--replay").ok_or("Lipsește --replay fișier.tdr.")?;
            let tape = load_replay(args.first().ok_or("Lipsește banda adversarului (.tdr).")?)?;
            tape.verify()?;
            let (g, log) = if live {
                shadow::play_leg_live(&tape, |d| pilot.input(d, 0))
            } else {
                shadow::play_leg(&tape, |d| pilot.input(d, 0))
            };
            let names = [
                name.clone(),
                net::clean_name(&format!(
                    "{} ({})",
                    tape.names[0],
                    if live { "umbră" } else { "bandă" }
                )),
            ];
            let rep = Replay::record(tape.seed, tape.target, names, log);
            if live {
                shadow::check_leg_live(&rep, &tape)?;
            } else {
                shadow::check_leg(&rep, &tape)?;
            }
            println!(
                "Manșa lui {name} contra benzii lui {}: {}–{}, {} cadre.",
                tape.names[0], g.score[0], g.score[1], g.frame
            );
            save_replay(&Some(out), &rep)?;
        }
        "verify" => {
            let rep = load_replay(args.first().ok_or("Lipsește fișierul de replay.")?)?;
            let v = rep.verify()?;
            let who = match v.winner {
                Some(w) => format!("câștigă {}", rep.names[w]),
                None => "egal".into(),
            };
            println!(
                "Replay valid: {} {}–{} {} · {who}",
                rep.names[0], v.score[0], v.score[1], rep.names[1]
            );
            println!(
                "{} cadre · {} · sămânță {} · sumă de control {:016x}",
                v.frames,
                rep.rules.describe(),
                rep.seed,
                v.sum
            );
        }
        "highlights" => {
            let rep = load_replay(args.first().ok_or("Lipsește fișierul de replay.")?)?;
            rep.verify()?;
            print!("{}", analysis::summary(&rep));
        }
        "show" => {
            let every: u32 = num(&mut args, "--every", 60)?;
            let rep = load_replay(args.first().ok_or("Lipsește fișierul de replay.")?)?;
            rep.verify()?;
            println!("A = {} · B = {}", rep.names[0], rep.names[1]);
            for g in rep.frames(every) {
                print!("{}", render_ascii(&g, 64, 18));
            }
        }
        other => {
            return Err(format!(
                "Comandă necunoscută: „{other}”. Rulează `duel help`."
            ))
        }
    }
    Ok(())
}

/// Când ieșirea e o conductă închisă devreme (`| head`), programul se oprește în liniște.
#[cfg(unix)]
fn quiet_pipe() {
    extern "C" {
        fn signal(sig: i32, handler: usize) -> usize;
    }
    // 13 = SIGPIPE, 0 = comportamentul implicit al sistemului.
    unsafe {
        signal(13, 0);
    }
}

#[cfg(not(unix))]
fn quiet_pipe() {}

fn main() -> ExitCode {
    quiet_pipe();
    match run(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Eroare: {e}");
            ExitCode::FAILURE
        }
    }
}
