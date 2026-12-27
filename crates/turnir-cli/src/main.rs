//! TURNIR — linie de comandă. Starea turneului stă într-un fișier JSON.

mod archive;
mod audit;
mod diff;
mod doctor;
mod gate;
mod season;
mod server;
mod study;
mod throne;
mod update;

use std::fs;
use std::process::ExitCode;
use turnir_core::standings::{standings, Standings};
use turnir_core::{extras, games, html, rating, Format, Score, Status, Tournament};

const HELP: &str = "TURNIR — organizator de turnee e-sports (clean-room, Apache-2.0)

Utilizare:
  turnir games
  turnir new <fișier> --name <nume> --game <cheie> --format single|double|rr|swiss|groups
             [--bo N | --free-score] [--third] [--double-rr] [--rounds N] [--no-reset]
             [--jury N]         replay-urile devin scor după N atestări ale altor participanți
             [--shadow N]       duelul cu umbra (doar --game duel): benzi și manșe de N runde, fără întâlnire în direct
             [--shadow-live]    cu --shadow: în manșă joacă o fantomă învățată din bandă, nu banda oarbă
             [--swiss-info]     elvețian „informațional”, experimental: în simulări nu a ordonat mai bine decât cel standard
             [--groups N --advance K --playoff single|double]   (pentru --format groups)
  turnir add <fișier> <nume>... [--seed N] [--rating R] [--ratings jucători.json]
  turnir start <fișier>
  turnir show <fișier>
  turnir report <fișier> <meci> <participant> <A-B>   raport al unei părți
  turnir resolve <fișier> <meci> <A-B>                decizia arbitrului
  turnir next-round <fișier>                          runda următoare (elvețian) sau eliminatoriile (după grupe)
  turnir roster <fișier> <echipă> [jucător...]        afișează sau înlocuiește lotul unei echipe
  turnir schedule <fișier> <meci> [„AAAA-LL-ZZ HH:MM”] [--station S] [--clear]
  turnir schedule-auto <fișier> --start „AAAA-LL-ZZ HH:MM” [--slot 45] [--stations 1] [--pause 0]
  turnir schedule-check <fișier>                      nepotriviri în program (ordine, stații, participanți)
  turnir schedule-auto … --fair                       în fiecare etapă, cei mai odihniți joacă primii
  turnir draw-commit <fișier> <nume> --nonce <cuvânt> | <amprentă>   tragere la sorți cu toți participanții
  turnir draw-close <fișier> ; draw-reveal <fișier> <nume> <cuvânt> ; draw-apply <fișier> [--drop-missing]
  turnir bid <fișier> <meci> <nume> <amprentă>        licitație de handicap: depune oferta (vezi `duel bid-commit`)
  turnir bid <fișier> <meci> <nume> <ofertă> <cuvânt> …apoi o dezvăluie;  bid <fișier> <meci> --reset o anulează
  turnir represent <fișier> <meci> <absent> [--from replay.tdr]… [--ghost-out f.ghost]
                                                      absentul este jucat de fantoma lui (grupe, elvețian)
  turnir predict <fișier> <meci> <nume> <a|b> <50-100> <cuvânt>   predicție angajată; aceeași comandă o dezvăluie după meci
  turnir predictions <fișier>                         clasamentul spectatorilor după scorul Brier
  turnir odds <fișier> [--trials N]                   șansele de titlu și meciul care contează cel mai mult
  turnir throne init <tron.json> --champion <nume> --from replay.tdr… [--name N] [--target N]
  turnir throne challenge <tron.json> [--ghost-out f.ghost] ; throne claim <tron.json> <replay.tdr> ; throne show <tron.json>
  turnir replay <fișier> <meci> <replay.tdr>          depune un replay DUEL; scorul se recalculează din el
  turnir shadow <fișier> <meci>                       duelul cu umbra: sămânța, ținta și ce s-a depus
  turnir tape <fișier> <meci> <participant> <bandă.tdr>        depune banda unui participant
  turnir leg-start <fișier> <meci> <participant> <ieșire.tdr>  dă banda adversarului și pornește ceasul
  turnir leg <fișier> <meci> <participant> <manșă.tdr>         depune manșa jucată contra benzii
  turnir simulate-swiss [--players 16] [--rounds 5] [--trials 300] [--seed 1]
                                                      studiu: elvețian standard față de cel informațional
  turnir handicap <fișier> <meci>                     handicapul recomandat din diferența de rating
  turnir archive <fișier> <turneu.html>               turneul-fișier: tablou, joc, replay-uri și jurnal într-un HTML
  turnir trophy <fișier> <trofeu.json>                trofeul verificabil al campionului
  turnir reopen <fișier> <meci>                       redeschide un scor confirmat
  turnir doctor [--port 7878]                         verifică înainte de turneu: port, rețea, ceas, cheie
  turnir check-update                                 caută o versiune nouă pe GitHub, doar la cerere; nu descarcă nimic
                                                      (singura comandă turnir care iese pe internet; are nevoie de programul curl)
  turnir diff <fișierA> <fișierB>                     ce diferă între două stări ale turneului
  turnir season [--registry reg.json] <fișier>...     clasamentul unui sezon: turnee verificate, rating Glicko-2 care trece mai departe
  turnir audit <fișier>                               indicii de abandon sau meci aranjat, din replay-urile păstrate
  turnir withdraw <fișier> <nume>                     retrage/descalifică un participant: meciurile lui rămase se pierd la masa verde
  turnir standings <fișier>
  turnir rating <fișier> [--save jucători.json]       ratinguri; --save le păstrează între turnee
  turnir export <fișier> <pagină.html>
  turnir codes <fișier>                               codurile personale ale participanților
  turnir log <fișier>                                 jurnalul de arbitraj
  turnir verify <fișier> [--pubkey HEX]               verifică lanțul jurnalului și semnătura organizatorului
  turnir keygen <cheie.key>                           creează o cheie de semnare Ed25519
  --key <cheie.key> (sau variabila TURNIR_KEY), la orice comandă: semnează jurnalul la fiecare salvare
  turnir serve <fișier> [--port 7878] [--bind 127.0.0.1] [--token T] [--stun stun:gazdă:port]
                                                      interfață web, pagini de jucător, overlay-uri

Scorul se scrie în ordinea afișată a meciului (A-B). Un scor devine oficial
când ambele părți raportează același rezultat sau când decide arbitrul.";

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

pub(crate) fn load(path: &str) -> Result<Tournament, String> {
    let s = fs::read_to_string(path).map_err(|e| format!("Nu pot citi „{path}”: {e}"))?;
    let t: Tournament =
        serde_json::from_str(&s).map_err(|e| format!("Fișier de turneu invalid: {e}"))?;
    t.check_structure()
        .map_err(|e| format!("Fișier de turneu invalid: {e}"))?;
    Ok(t)
}

/// Cheia de semnare a organizatorului, dată prin `--key` sau `TURNIR_KEY`.
static KEY: std::sync::OnceLock<Option<[u8; 32]>> = std::sync::OnceLock::new();

/// Numere aleatoare de la sistemul de operare.
#[cfg(unix)]
fn os_random(buf: &mut [u8]) -> Result<(), String> {
    use std::io::Read;
    fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(buf))
        .map_err(|e| format!("Nu pot citi numere aleatoare din sistem (/dev/urandom): {e}"))
}

#[cfg(windows)]
fn os_random(buf: &mut [u8]) -> Result<(), String> {
    #[link(name = "bcrypt")]
    extern "system" {
        fn BCryptGenRandom(alg: *mut core::ffi::c_void, buf: *mut u8, len: u32, flags: u32) -> i32;
    }
    // 2 = BCRYPT_USE_SYSTEM_PREFERRED_RNG: generatorul implicit al sistemului, fără mâner de algoritm.
    let status =
        unsafe { BCryptGenRandom(core::ptr::null_mut(), buf.as_mut_ptr(), buf.len() as u32, 2) };
    if status == 0 {
        Ok(())
    } else {
        Err(format!(
            "Sistemul nu a dat numere aleatoare (BCryptGenRandom: {status:#x})."
        ))
    }
}

#[cfg(not(any(unix, windows)))]
fn os_random(_: &mut [u8]) -> Result<(), String> {
    Err("Pe acest sistem nu știu de unde să iau numere aleatoare.".into())
}

fn read_key(path: &str) -> Result<[u8; 32], String> {
    let s = fs::read_to_string(path).map_err(|e| format!("Nu pot citi cheia „{path}”: {e}"))?;
    semn::unhex(&s)
        .ok_or_else(|| format!("„{path}” nu conține o cheie validă (64 de cifre hexazecimale)."))
}

/// Salvează turneul; dacă există o cheie de semnare, semnează întâi starea jurnalului.
pub(crate) fn save(path: &str, t: &mut Tournament) -> Result<(), String> {
    if !server::serving() && server::is_served(path) {
        return Err(format!(
            "„{path}” este folosit de „turnir serve”: oprește serverul sau folosește pagina arbitrului."
        ));
    }
    if let Some(Some(key)) = KEY.get() {
        t.seal(key)?;
    }
    let s = serde_json::to_string_pretty(t).map_err(|e| e.to_string())?;
    // Scriere atomică: fișier temporar, apoi redenumire.
    let tmp = format!("{path}.tmp");
    fs::write(&tmp, s).map_err(|e| format!("Nu pot scrie „{tmp}”: {e}"))?;
    fs::rename(&tmp, path).map_err(|e| format!("Nu pot scrie „{path}”: {e}"))
}

/// Registru de ratinguri păstrat între turnee: nume → (rating, RD, volatilitate).
type Registry = std::collections::BTreeMap<String, (f64, f64, f64)>;

fn load_registry(path: &str) -> Result<Registry, String> {
    match fs::read_to_string(path) {
        Ok(s) => {
            serde_json::from_str(&s).map_err(|e| format!("Registru de ratinguri invalid: {e}"))
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Registry::new()),
        Err(e) => Err(format!("Nu pot citi „{path}”: {e}")),
    }
}

fn parse_score(s: &str) -> Result<Score, String> {
    let bad = || format!("Scor invalid „{s}”; forma corectă este A-B, de exemplu 2-1.");
    let (a, b) = s.split_once('-').ok_or_else(bad)?;
    Ok((
        a.trim().parse().map_err(|_| bad())?,
        b.trim().parse().map_err(|_| bad())?,
    ))
}

fn parse_mid(s: &str) -> Result<u32, String> {
    s.trim_start_matches(['M', 'm'])
        .parse()
        .map_err(|_| format!("Număr de meci invalid: „{s}”."))
}

fn arg<'a>(args: &'a [String], i: usize, what: &str) -> Result<&'a str, String> {
    args.get(i)
        .map(|s| s.as_str())
        .ok_or_else(|| format!("Lipsește argumentul: {what}. Rulează `turnir help`."))
}

fn print_fairness(t: &Tournament) {
    let (rows, spread) = t.schedule_fairness();
    if rows.is_empty() {
        return;
    }
    let worst = rows.iter().min_by_key(|r| r.2).unwrap();
    println!(
        "Odihnă între meciuri: cea mai scurtă pauză o are {} ({} min); diferența dintre cel mai odihnit și cel mai grăbit participant este de {spread} min.",
        t.name_of(worst.0),
        worst.2
    );
}

fn print_matches(t: &Tournament) {
    let mut last = String::new();
    for m in &t.matches {
        let label = t.match_label(m);
        if last != label {
            println!("\n{label}");
            last = label;
        }
        let score = match m.score {
            Some((a, b)) => format!("{a}–{b}"),
            None => "vs".to_string(),
        };
        let mut extra = String::new();
        if m.status == Status::Disputed || m.status == Status::Reported {
            let f = |r: Option<Score>| {
                r.map(|(a, b)| format!("{a}-{b}"))
                    .unwrap_or_else(|| "—".into())
            };
            extra = format!(
                "  (raport A: {}, raport B: {})",
                f(m.report_a),
                f(m.report_b)
            );
        }
        match (&m.when, &m.station) {
            (Some(w), Some(st)) => extra.push_str(&format!("  @ {w}, {st}")),
            (Some(w), None) => extra.push_str(&format!("  @ {w}")),
            (None, Some(st)) => extra.push_str(&format!("  @ {st}")),
            _ => {}
        }
        println!(
            "  M{:<3} {:<22} {:>5} {:<22} [{}]{}",
            m.id,
            t.slot_label(&m.a),
            score,
            t.slot_label(&m.b),
            m.status.label(),
            extra
        );
    }
}

fn print_table(t: &Tournament, rows: &[turnir_core::standings::Row]) {
    println!(
        "{:>3}  {:<22} {:>2} {:>2} {:>2} {:>2} {:>7} {:>4} {:>5}",
        "Loc", "Participant", "J", "V", "E", "Î", "Scor", "Pct", "Buch."
    );
    for r in rows {
        println!(
            "{:>3}  {:<22} {:>2} {:>2} {:>2} {:>2} {:>7} {:>4} {:>5}",
            r.place,
            t.name_of(r.id),
            r.played,
            r.w,
            r.d,
            r.l,
            format!("{}–{}", r.gf, r.ga),
            r.points,
            r.buchholz
        );
    }
}

fn print_placement(t: &Tournament, rows: &[(Option<u32>, u32)]) {
    for (place, id) in rows {
        let p = place
            .map(|p| p.to_string())
            .unwrap_or_else(|| "în joc".into());
        println!("{:>6}  {}", p, t.name_of(*id));
    }
}

fn print_standings(t: &Tournament) {
    match standings(t) {
        Standings::Table(rows) => print_table(t, &rows),
        Standings::Placement(rows) => print_placement(t, &rows),
        Standings::Groups { tables, playoff } => {
            if !playoff.is_empty() {
                println!("Eliminatorii");
                print_placement(t, &playoff);
                println!();
            }
            for (g, rows) in tables {
                println!("Grupa {}", turnir_core::group_letter(g));
                print_table(t, &rows);
                println!();
            }
        }
    }
}

fn run(mut args: Vec<String>) -> Result<(), String> {
    let cmd = if args.is_empty() {
        "help".to_string()
    } else {
        args.remove(0)
    };
    let key = match flag(&mut args, "--key")
        .or_else(|| std::env::var("TURNIR_KEY").ok().filter(|v| !v.is_empty()))
    {
        Some(path) if cmd != "keygen" => Some(read_key(&path)?),
        _ => None,
    };
    let _ = KEY.set(key);
    match cmd.as_str() {
        "help" | "--help" | "-h" => println!("{HELP}"),
        "check-update" => update::run()?,
        "keygen" => {
            let path = arg(&args, 0, "fișierul cheii")?;
            if fs::metadata(path).is_ok() {
                return Err(format!("„{path}” există deja; nu suprascriu o cheie."));
            }
            let mut seed = [0u8; 32];
            os_random(&mut seed)?;
            fs::write(path, format!("{}\n", semn::hex(&seed)))
                .map_err(|e| format!("Nu pot scrie „{path}”: {e}"))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));
            }
            println!("Cheie privată scrisă în „{path}”. Nu o publica și nu o pune în depozit.");
            println!(
                "Cheia publică (de anunțat participanților): {}",
                semn::hex(&semn::public_key(&seed))
            );
        }
        "games" => {
            println!(
                "{:<14} {:<20} {:>7}  Format implicit",
                "Cheie", "Joc", "Echipă"
            );
            for g in games::GAMES {
                let bo = match g.best_of {
                    Some(n) => format!("cel mai bun din {n}"),
                    None => "scor liber, cu egaluri".into(),
                };
                println!(
                    "{:<14} {:<20} {:>7}  {}",
                    g.key,
                    g.name,
                    format!("{0}v{0}", g.team_size),
                    bo
                );
            }
        }
        "new" => {
            let name = flag(&mut args, "--name").ok_or("Lipsește --name.")?;
            let game_key = flag(&mut args, "--game").unwrap_or_else(|| "generic".into());
            let g = games::find(&game_key)
                .ok_or_else(|| format!("Joc necunoscut: „{game_key}”. Vezi `turnir games`."))?;
            let format = match flag(&mut args, "--format").as_deref() {
                Some("single") => Format::SingleElim,
                Some("double") => Format::DoubleElim,
                Some("rr") => Format::RoundRobin,
                Some("swiss") => Format::Swiss,
                Some("groups") => Format::Groups,
                _ => {
                    return Err(
                        "Lipsește sau e greșit --format (single, double, rr, swiss, groups)."
                            .into(),
                    )
                }
            };
            let mut t = Tournament::new(&name, g.name, g.team_size, format);
            t.best_of = g.best_of;
            t.draws = g.draws;
            if let Some(b) = flag(&mut args, "--bo") {
                let n: u32 = b.parse().map_err(|_| "Valoare invalidă pentru --bo.")?;
                if n % 2 != 1 {
                    return Err("--bo trebuie să fie impar (1, 3, 5, 7…).".into());
                }
                t.best_of = Some(n);
            }
            if switch(&mut args, "--free-score") {
                t.best_of = None;
            }
            // În eliminatorii fără egal, un profil cu scor liber rămâne scor liber (fără egal).
            t.third_place = switch(&mut args, "--third");
            t.double_rr = switch(&mut args, "--double-rr");
            t.gf_reset = !switch(&mut args, "--no-reset");
            if let Some(v) = flag(&mut args, "--groups") {
                t.groups = v.parse().map_err(|_| "Valoare invalidă pentru --groups.")?;
            }
            if let Some(v) = flag(&mut args, "--advance") {
                t.advance = v
                    .parse()
                    .map_err(|_| "Valoare invalidă pentru --advance.")?;
            }
            match flag(&mut args, "--playoff").as_deref() {
                Some("single") | None => {}
                Some("double") => t.playoff = Format::DoubleElim,
                Some(_) => return Err("--playoff poate fi single sau double.".into()),
            }
            if format == Format::Groups {
                if t.groups == 0 {
                    return Err("Formatul groups cere --groups N (numărul de grupe).".into());
                }
                if t.advance == 0 {
                    t.advance = 2;
                }
            }
            t.jury = match flag(&mut args, "--jury") {
                Some(v) => v.parse().map_err(|_| "Valoare invalidă pentru --jury.")?,
                None => 0,
            };
            if t.jury > 9 {
                return Err("--jury acceptă cel mult 9 jurați.".into());
            }
            t.swiss_info = switch(&mut args, "--swiss-info");
            if let Some(v) = flag(&mut args, "--shadow") {
                let n: u32 = v
                    .parse()
                    .map_err(|_| "Valoare invalidă pentru --shadow (runde, 1–9).")?;
                if !(1..=9).contains(&n) {
                    return Err("--shadow acceptă între 1 și 9 runde pe manșă.".into());
                }
                if game_key != "duel" {
                    return Err("Duelul cu umbra se joacă doar cu --game duel.".into());
                }
                if t.jury > 0 {
                    return Err(
                        "--shadow nu se combină cu --jury: manșele se verifică singure.".into(),
                    );
                }
                t.shadow = n;
                t.shadow_live = switch(&mut args, "--shadow-live");
                // Scorul unui meci este suma rundelor din cele două manșe.
                t.best_of = None;
                t.draws = false;
            }
            if let Some(r) = flag(&mut args, "--rounds") {
                t.swiss_rounds = r.parse().map_err(|_| "Valoare invalidă pentru --rounds.")?;
            }
            let path = arg(&args, 0, "fișierul turneului")?;
            if fs::metadata(path).is_ok() {
                return Err(format!("„{path}” există deja; nu îl suprascriu."));
            }
            save(path, &mut t)?;
            println!(
                "Turneu creat: {} ({}, {}).",
                t.name,
                t.game,
                t.format.label()
            );
        }
        "add" => {
            let seed = flag(&mut args, "--seed")
                .map(|s| {
                    s.parse::<u32>()
                        .map_err(|_| "Valoare invalidă pentru --seed.")
                })
                .transpose()?;
            let rating = flag(&mut args, "--rating")
                .map(|s| {
                    s.parse::<f64>()
                        .map_err(|_| "Valoare invalidă pentru --rating.")
                })
                .transpose()?;
            let registry = flag(&mut args, "--ratings");
            let path = arg(&args, 0, "fișierul turneului")?.to_string();
            arg(&args, 1, "numele participantului")?;
            if args.len() > 2 && (seed.is_some() || rating.is_some()) {
                return Err("--seed și --rating se folosesc cu un singur participant.".into());
            }
            let mut t = load(&path)?;
            let reg = match &registry {
                Some(p) => load_registry(p)?,
                None => Registry::new(),
            };
            for n in &args[1..] {
                let id = t.add(n, seed, rating)?;
                if let (Some(&(r, rd, vol)), None) = (reg.get(&n.trim().to_lowercase()), rating) {
                    if let Some(p) = t.participants.iter_mut().find(|p| p.id == id) {
                        (p.rating, p.rd, p.vol) = (r, rd, vol);
                    }
                }
                t.log_event(
                    server::now(),
                    "arbitru",
                    &format!("înscriere „{}”", n.trim()),
                );
            }
            server::ensure_codes(&mut t);
            save(&path, &mut t)?;
            println!("Participanți înscriși: {}.", t.participants.len());
        }
        "start" => {
            let path = arg(&args, 0, "fișierul turneului")?;
            let mut t = load(path)?;
            t.start()?;
            t.log_event(
                server::now(),
                "arbitru",
                &format!("start: {} meciuri", t.matches.len()),
            );
            save(path, &mut t)?;
            println!("Turneul a început: {} meciuri generate.", t.matches.len());
            print_matches(&t);
        }
        "show" => {
            let t = load(arg(&args, 0, "fișierul turneului")?)?;
            println!("{} — {} — {}", t.name, t.game, t.format.label());
            if !t.started {
                println!(
                    "Neînceput. Participanți: {}",
                    t.participants
                        .iter()
                        .map(|p| p.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            } else {
                print_matches(&t);
                if t.is_complete() {
                    println!("\nTurneu încheiat.");
                }
            }
        }
        "report" => {
            let path = arg(&args, 0, "fișierul turneului")?;
            let mid = parse_mid(arg(&args, 1, "numărul meciului")?)?;
            let who = arg(&args, 2, "participantul care raportează")?;
            let score = parse_score(arg(&args, 3, "scorul A-B")?)?;
            let mut t = load(path)?;
            let pid = t
                .find(who)
                .ok_or_else(|| format!("Participant necunoscut: „{who}”."))?;
            let st = t.report(mid, pid, score)?;
            let who = t.name_of(pid).to_string();
            t.log_event(
                server::now(),
                &who,
                &format!("raport M{mid} {}-{} → {}", score.0, score.1, st.label()),
            );
            save(path, &mut t)?;
            match st {
                Status::Confirmed => println!("M{mid}: scor confirmat de ambele părți."),
                Status::Disputed => println!(
                    "M{mid}: rapoartele diferă — DISPUTĂ. Arbitrul decide cu `turnir resolve`."
                ),
                _ => println!("M{mid}: raport înregistrat; se așteaptă confirmarea adversarului."),
            }
        }
        "resolve" => {
            let path = arg(&args, 0, "fișierul turneului")?;
            let mid = parse_mid(arg(&args, 1, "numărul meciului")?)?;
            let score = parse_score(arg(&args, 2, "scorul A-B")?)?;
            let mut t = load(path)?;
            t.resolve(mid, score)?;
            t.log_event(
                server::now(),
                "arbitru",
                &format!("decizie M{mid} {}-{}", score.0, score.1),
            );
            save(path, &mut t)?;
            println!("M{mid}: scor stabilit de arbitru.");
        }
        "next-round" => {
            let path = arg(&args, 0, "fișierul turneului")?;
            let mut t = load(path)?;
            let r = t.next_round()?;
            let what = if r == turnir_core::engine::TIEBREAK {
                "meciuri de baraj generate (egalitate perfectă la limita calificării)".to_string()
            } else if r == 0 {
                "eliminatorii generate".to_string()
            } else {
                format!("runda {r} generată")
            };
            t.log_event(server::now(), "arbitru", &what);
            save(path, &mut t)?;
            println!("{}{}.", what[..1].to_uppercase(), &what[1..]);
            print_matches(&t);
        }
        "schedule" => {
            let clear = switch(&mut args, "--clear");
            let station = flag(&mut args, "--station");
            let path = arg(&args, 0, "fișierul turneului")?;
            let mid = parse_mid(arg(&args, 1, "numărul meciului")?)?;
            let mut t = load(path)?;
            if clear {
                t.set_schedule(mid, None, None)?;
            } else {
                let when = args.get(2).map(|s| s.as_str());
                if when.is_none() && station.is_none() {
                    return Err("Dă ora („AAAA-LL-ZZ HH:MM”), --station sau --clear.".into());
                }
                let keep_when = t.get(mid).and_then(|m| m.when.clone());
                let keep_station = t.get(mid).and_then(|m| m.station.clone());
                t.set_schedule(
                    mid,
                    when.or(keep_when.as_deref()),
                    station.as_deref().or(keep_station.as_deref()),
                )?;
            }
            save(path, &mut t)?;
            let m = t.get(mid).ok_or("Meci inexistent.")?;
            println!(
                "M{mid}: {} · {}",
                m.when.as_deref().unwrap_or("fără oră"),
                m.station.as_deref().unwrap_or("fără stație")
            );
        }
        "schedule-auto" => {
            let start = flag(&mut args, "--start").ok_or("Lipsește --start „AAAA-LL-ZZ HH:MM”.")?;
            let slot: u32 = match flag(&mut args, "--slot") {
                Some(v) => v.parse().map_err(|_| "Valoare invalidă pentru --slot.")?,
                None => 45,
            };
            let stations: u32 = match flag(&mut args, "--stations") {
                Some(v) => v
                    .parse()
                    .map_err(|_| "Valoare invalidă pentru --stations.")?,
                None => 1,
            };
            let pause: u32 = match flag(&mut args, "--pause") {
                Some(v) => v.parse().map_err(|_| "Valoare invalidă pentru --pause.")?,
                None => 0,
            };
            let fair = switch(&mut args, "--fair");
            let path = arg(&args, 0, "fișierul turneului")?;
            let mut t = load(path)?;
            let n = t.auto_schedule_with(&start, slot, stations, pause, fair)?;
            t.log_event(
                server::now(),
                "arbitru",
                &format!(
                    "program automat: {n} meciuri de la {start}, {slot} min, {stations} stații, pauză {pause} min"
                ),
            );
            save(path, &mut t)?;
            for line in t.schedule_conflicts() {
                println!("! {line}");
            }
            println!(
                "{n} meciuri programate{}.",
                if fair {
                    ", cei mai odihniți primii"
                } else {
                    ""
                }
            );
            print_fairness(&t);
            print_matches(&t);
        }
        "roster" => {
            let path = arg(&args, 0, "fișierul turneului")?;
            let who = arg(&args, 1, "numele echipei")?;
            let mut t = load(path)?;
            let pid = t
                .find(who)
                .ok_or_else(|| format!("Participant necunoscut: „{who}”."))?;
            if args.len() > 2 {
                t.set_roster(pid, &args[2..])?;
                save(path, &mut t)?;
            }
            let p = t.participant(pid).ok_or("Participant necunoscut.")?;
            println!(
                "{}: {}",
                p.name,
                if p.roster.is_empty() {
                    "fără lot".to_string()
                } else {
                    p.roster.join(", ")
                }
            );
        }
        "replay" => {
            let path = arg(&args, 0, "fișierul turneului")?;
            let mid = parse_mid(arg(&args, 1, "numărul meciului")?)?;
            let rpath = arg(&args, 2, "fișierul de replay")?;
            if fs::metadata(rpath)
                .map_err(|e| format!("Nu pot citi „{rpath}”: {e}"))?
                .len()
                > 8 * 1024 * 1024
            {
                return Err("Fișier de replay prea mare.".into());
            }
            let bytes = fs::read(rpath).map_err(|e| format!("Nu pot citi „{rpath}”: {e}"))?;
            let mut t = load(path)?;
            let acc = gate::submit(&mut t, mid, &bytes)?;
            t.log_event(server::now(), "replay verificat", &acc.log);
            save(path, &mut t)?;
            if acc.official {
                println!(
                    "M{mid}: scor {}–{} stabilit din replay-ul resimulat.",
                    acc.score.0, acc.score.1
                );
            } else {
                println!("M{mid}: replay primit ({}–{}); scorul devine oficial după {} atestări ale juraților.", acc.score.0, acc.score.1, t.jury);
            }
        }
        "draw-commit" => {
            let nonce = flag(&mut args, "--nonce");
            let path = arg(&args, 0, "fișierul turneului")?;
            let who = arg(&args, 1, "participantul")?;
            let mut t = load(path)?;
            let pid = t
                .find(who)
                .ok_or_else(|| format!("Participant necunoscut: „{who}”."))?;
            let commitment = match nonce {
                Some(n) => extras::draw_commitment(t.name_of(pid), &n),
                None => arg(&args, 2, "amprenta (sau --nonce cuvânt)")?.to_string(),
            };
            t.draw_commit(pid, &commitment)?;
            let who = t.name_of(pid).to_string();
            t.log_event(
                server::now(),
                &who,
                &format!("tragere: amprentă depusă {commitment}"),
            );
            save(path, &mut t)?;
            println!("Amprenta lui {who} pentru tragere: {commitment}");
        }
        "draw-close" => {
            let path = arg(&args, 0, "fișierul turneului")?;
            let mut t = load(path)?;
            let n = t.draw_close()?;
            t.log_event(
                server::now(),
                "arbitru",
                &format!("tragere: depuneri închise, {n} amprente"),
            );
            save(path, &mut t)?;
            println!("Depuneri închise: {n} amprente. Urmează dezvăluirea cuvintelor.");
        }
        "draw-reveal" => {
            let path = arg(&args, 0, "fișierul turneului")?;
            let who = arg(&args, 1, "participantul")?;
            let nonce = arg(&args, 2, "cuvântul secret")?;
            let mut t = load(path)?;
            let pid = t
                .find(who)
                .ok_or_else(|| format!("Participant necunoscut: „{who}”."))?;
            t.draw_reveal(pid, nonce)?;
            let who = t.name_of(pid).to_string();
            t.log_event(server::now(), &who, "tragere: cuvânt dezvăluit");
            save(path, &mut t)?;
            let left = t.draw_missing().len();
            println!("Cuvântul lui {who} corespunde amprentei. Mai au de dezvăluit: {left}.");
        }
        "draw-apply" => {
            let drop = switch(&mut args, "--drop-missing");
            let path = arg(&args, 0, "fișierul turneului")?;
            let mut t = load(path)?;
            let seed = t.draw_apply(drop)?;
            t.log_event(
                server::now(),
                "arbitru",
                &format!("tragere aplicată: sămânța {seed}"),
            );
            save(path, &mut t)?;
            println!("Tragerea a ieșit din cuvintele participanților. Sămânța: {seed}");
            let mut order: Vec<_> = t
                .participants
                .iter()
                .map(|p| (p.seed, p.name.clone()))
                .collect();
            order.sort();
            for (s, n) in order {
                println!("  {s:>2}. {n}");
            }
        }
        "bid" => {
            let reset = switch(&mut args, "--reset");
            let path = arg(&args, 0, "fișierul turneului")?;
            let mid = parse_mid(arg(&args, 1, "numărul meciului")?)?;
            if reset {
                let mut t = load(path)?;
                t.bid_reset(mid)?;
                t.log_event(
                    server::now(),
                    "arbitru",
                    &format!("licitație M{mid}: anulată"),
                );
                save(path, &mut t)?;
                println!("M{mid}: licitația a fost anulată; se poate relua.");
                return Ok(());
            }
            let who = arg(&args, 2, "participantul")?;
            let mut t = load(path)?;
            let pid = t
                .find(who)
                .ok_or_else(|| format!("Participant necunoscut: „{who}”."))?;
            let who = t.name_of(pid).to_string();
            match (
                arg(&args, 3, "amprenta, sau oferta urmată de cuvântul secret")?,
                args.get(4),
            ) {
                (bid, Some(nonce)) => {
                    let bid: u8 = bid
                        .parse()
                        .map_err(|_| "Oferta este un număr de vieți cedate (0, 1 sau 2).")?;
                    let done = t.bid_reveal(mid, pid, bid, nonce)?;
                    t.log_event(
                        server::now(),
                        &who,
                        &format!("licitație M{mid}: ofertă dezvăluită ({bid})"),
                    );
                    save(path, &mut t)?;
                    match done {
                        Some(b) => println!(
                            "M{mid}: ofertele sunt {}–{}. Reguli: {}.",
                            b[0],
                            b[1],
                            duel_core::auction::rules(b).describe()
                        ),
                        None => println!(
                            "M{mid}: oferta lui {who} corespunde amprentei; se așteaptă celălalt."
                        ),
                    }
                }
                (commitment, None) => {
                    t.bid_commit(mid, pid, commitment)?;
                    t.log_event(
                        server::now(),
                        &who,
                        &format!("licitație M{mid}: amprentă depusă {commitment}"),
                    );
                    save(path, &mut t)?;
                    println!("M{mid}: amprenta ofertei lui {who} a fost depusă.");
                }
            }
        }
        "represent" => {
            let mut extra = Vec::new();
            while let Some(f) = flag(&mut args, "--from") {
                extra.push(fs::read(&f).map_err(|e| format!("Nu pot citi „{f}”: {e}"))?);
            }
            let out = flag(&mut args, "--ghost-out");
            let path = arg(&args, 0, "fișierul turneului")?;
            let mid = parse_mid(arg(&args, 1, "numărul meciului")?)?;
            let who = arg(&args, 2, "participantul absent")?;
            let mut t = load(path)?;
            let pid = t
                .find(who)
                .ok_or_else(|| format!("Participant necunoscut: „{who}”."))?;
            let line = gate::represent(&mut t, mid, pid, &extra)?;
            t.log_event(server::now(), "arbitru", &line);
            save(path, &mut t)?;
            println!("{line}.");
            let info = gate::ghost_info(&t, mid).ok_or("Fantoma nu a putut fi citită.")?;
            println!(
                "Cel prezent ({}) joacă pe sămânța {} până la {} runde; replay-ul se depune cu `turnir replay`.",
                info["present"].as_str().unwrap_or(""),
                info["seed"].as_str().unwrap_or(""),
                info["target"]
            );
            if let Some(o) = out {
                fs::write(&o, info["ghost"].as_str().unwrap_or(""))
                    .map_err(|e| format!("Nu pot scrie „{o}”: {e}"))?;
                println!("Fantoma a fost scrisă în {o} (pentru `duel ghost-match`).");
            }
        }
        "predict" => {
            let path = arg(&args, 0, "fișierul turneului")?;
            let mid = parse_mid(arg(&args, 1, "numărul meciului")?)?;
            let who = arg(&args, 2, "numele spectatorului")?;
            let mut t = load(path)?;
            match (args.get(3), args.get(4), args.get(5)) {
                (Some(pick), Some(prob), Some(nonce)) => {
                    let pick: u8 = match pick.to_lowercase().as_str() {
                        "a" => 0,
                        "b" => 1,
                        _ => return Err("Alegerea este a sau b.".into()),
                    };
                    let prob: u8 = prob.parse().map_err(|_| "Încrederea este un procent între 50 și 100.")?;
                    if t.get(mid).is_some_and(|m| m.status == Status::Confirmed) {
                        t.predict_reveal(mid, who, pick, prob, nonce)?;
                        println!("Predicția lui {who} pentru M{mid} a fost dezvăluită și corespunde amprentei.");
                    } else {
                        let c = extras::prediction_commitment(mid, pick, prob, nonce);
                        t.predict_commit(mid, who, &c)?;
                        println!("Predicția lui {who} pentru M{mid} a fost depusă ca amprentă: {c}\nDupă meci, repetă aceeași comandă ca s-o dezvălui.");
                    }
                }
                (Some(c), None, None) => {
                    t.predict_commit(mid, who, c)?;
                    println!("Amprenta predicției lui {who} pentru M{mid} a fost depusă.");
                }
                _ => return Err("Folosește: predict <fișier> <meci> <nume> <a|b> <încredere 50-100> <cuvânt secret>, sau doar amprenta.".into()),
            }
            save(path, &mut t)?;
        }
        "predictions" => {
            let t = load(arg(&args, 0, "fișierul turneului")?)?;
            let board = t.predict_board();
            if board.is_empty() {
                println!(
                    "Nicio predicție pentru meciuri încheiate ({} depuse în total).",
                    t.predictions.len()
                );
            }
            for (i, (who, n, brier)) in board.iter().enumerate() {
                println!(
                    "{:>2}. {who:<24} {n:>3} predicții   scor Brier {brier:.3}",
                    i + 1
                );
            }
            if !board.is_empty() {
                println!("Scor Brier: 0 = sigur și corect; 0,25 = cât a da cu banul; 1 = sigur și greșit sau nedezvăluit.");
            }
        }
        "odds" => {
            let trials: u32 = match flag(&mut args, "--trials") {
                Some(v) => v.parse().map_err(|_| "Valoare invalidă pentru --trials.")?,
                None => 2000,
            };
            let t = load(arg(&args, 0, "fișierul turneului")?)?;
            if !t.started {
                return Err("Turneul nu a început.".into());
            }
            println!("Șansele de titlu din {trials} continuări simulate după ratingurile curente:");
            for (pid, p) in t.title_odds(trials, 1) {
                println!("  {:<28} {:>5.1}%", t.name_of(pid), p * 100.0);
            }
            if let Some((mid, lev)) = t
                .hot_match((trials / 4).max(50), 1)
                .filter(|x| x.1 >= 0.005)
            {
                let m = t.get(mid).unwrap();
                println!(
                    "Meciul care contează cel mai mult acum: M{mid} ({} – {}), mută {:.0}% din șansele de titlu.",
                    t.slot_label(&m.a),
                    t.slot_label(&m.b),
                    lev * 100.0
                );
            }
        }
        "throne" => {
            let sub = arg(&args, 0, "init, show, challenge sau claim")?.to_string();
            let path = arg(&args, 1, "fișierul tronului")?.to_string();
            let read = |p: &str| -> Result<throne::Throne, String> {
                let text = fs::read_to_string(p).map_err(|e| format!("Nu pot citi „{p}”: {e}"))?;
                serde_json::from_str(&text)
                    .map_err(|e| format!("„{p}” nu este un fișier de tron: {e}"))
            };
            let write = |p: &str, t: &throne::Throne| -> Result<(), String> {
                let text = serde_json::to_string_pretty(t).map_err(|e| e.to_string())?;
                fs::write(p, text).map_err(|e| format!("Nu pot scrie „{p}”: {e}"))
            };
            let mut extra = Vec::new();
            while let Some(f) = flag(&mut args, "--from") {
                extra.push(fs::read(&f).map_err(|e| format!("Nu pot citi „{f}”: {e}"))?);
            }
            match sub.as_str() {
                "init" => {
                    let name = flag(&mut args, "--name").unwrap_or_else(|| "Tronul".into());
                    let champion =
                        flag(&mut args, "--champion").ok_or("Lipsește --champion nume.")?;
                    let target: u8 = match flag(&mut args, "--target") {
                        Some(v) => v.parse().map_err(|_| "Valoare invalidă pentru --target.")?,
                        None => 2,
                    };
                    let t = throne::Throne::new(&name, target, &champion, &extra)?;
                    write(&path, &t)?;
                    println!("{name}: primul campion este {champion}. Fantoma lui apără tronul.");
                }
                "show" => {
                    let t = read(&path)?;
                    println!(
                        "{}: campion {} — {} provocări respinse.",
                        t.name, t.champion, t.defended
                    );
                    for r in t.past.iter().rev() {
                        println!("  înainte: {} ({} respinse)", r.champion, r.defended);
                    }
                }
                "challenge" => {
                    let out = flag(&mut args, "--ghost-out");
                    let t = read(&path)?;
                    println!(
                        "Provocarea {} contra fantomei lui {}: sămânța {}, până la {} runde.",
                        t.challenge,
                        t.champion,
                        t.seed(),
                        t.target
                    );
                    if let Some(o) = out {
                        fs::write(&o, &t.ghost).map_err(|e| format!("Nu pot scrie „{o}”: {e}"))?;
                        println!("Fantoma a fost scrisă în {o}. Joacă: duel ghost-match --ghost {o} --seed {} --target {} --name <tu> --replay meci.tdr", t.seed(), t.target);
                    }
                }
                "claim" => {
                    let rpath = arg(&args, 2, "fișierul de replay")?;
                    let bytes =
                        fs::read(rpath).map_err(|e| format!("Nu pot citi „{rpath}”: {e}"))?;
                    let mut t = read(&path)?;
                    let old = t.champion.clone();
                    let (won, score) = t.claim(&bytes, &extra)?;
                    write(&path, &t)?;
                    if won {
                        println!(
                            "{}–{}: tronul trece de la {old} la {}. De acum îl apără fantoma lui.",
                            score[0], score[1], t.champion
                        );
                    } else {
                        println!(
                            "{}–{}: fantoma lui {old} a respins provocarea ({} la rând).",
                            score[0], score[1], t.defended
                        );
                    }
                }
                _ => return Err("Folosește: throne init|show|challenge|claim <fișier> …".into()),
            }
        }
        "schedule-check" => {
            let t = load(arg(&args, 0, "fișierul turneului")?)?;
            let c = t.schedule_conflicts();
            if c.is_empty() {
                println!("Programul nu are nepotriviri.");
            } else {
                for line in &c {
                    println!("! {line}");
                }
                println!("{} nepotriviri.", c.len());
            }
            print_fairness(&t);
        }
        "shadow" => {
            let t = load(arg(&args, 0, "fișierul turneului")?)?;
            let mid = parse_mid(arg(&args, 1, "numărul meciului")?)?;
            let v = gate::shadow_info(&t, mid)
                .ok_or("Turneul nu este un duel cu umbra sau meciul nu există.")?;
            if v["live"] == true {
                println!("Umbră vie: manșele se joacă cu `duel leg --live`.");
            }
            let yn = |x: &serde_json::Value, i: usize| if x[i] == true { "da" } else { "nu" };
            println!(
                "M{mid}: {} – {}",
                v["a"].as_str().unwrap_or("?"),
                v["b"].as_str().unwrap_or("?")
            );
            println!(
                "Sămânța benzilor: {}   Runde pe manșă: {}",
                v["seed"].as_str().unwrap_or(""),
                v["target"]
            );
            println!(
                "Bandă depusă:   A {}, B {}",
                yn(&v["tape"], 0),
                yn(&v["tape"], 1)
            );
            println!(
                "Manșă începută: A {}, B {}",
                yn(&v["started"], 0),
                yn(&v["started"], 1)
            );
            println!(
                "Manșă depusă:   A {}, B {}",
                yn(&v["leg"], 0),
                yn(&v["leg"], 1)
            );
            println!(
                "Înregistrare:  duel tape --seed {} --target {} --name NUME --replay bandă.tdr",
                v["seed"].as_str().unwrap_or(""),
                v["target"]
            );
        }
        "tape" | "leg" | "leg-start" => {
            let path = arg(&args, 0, "fișierul turneului")?;
            let mid = parse_mid(arg(&args, 1, "numărul meciului")?)?;
            let who = arg(&args, 2, "participantul")?;
            let file = arg(&args, 3, "fișierul .tdr")?;
            let mut t = load(path)?;
            let pid = t
                .find(who)
                .ok_or_else(|| format!("Participant necunoscut: „{who}”."))?;
            let name = t.name_of(pid).to_string();
            let read = || -> Result<Vec<u8>, String> {
                if fs::metadata(file)
                    .map_err(|e| format!("Nu pot citi „{file}”: {e}"))?
                    .len()
                    > 8 * 1024 * 1024
                {
                    return Err("Fișier prea mare.".into());
                }
                fs::read(file).map_err(|e| format!("Nu pot citi „{file}”: {e}"))
            };
            let log = match cmd.as_str() {
                "tape" => gate::submit_tape(&mut t, mid, pid, &read()?)?,
                "leg" => gate::submit_leg(&mut t, mid, pid, &read()?, server::now())?,
                _ => {
                    let (tape, log) = gate::leg_start(&mut t, mid, pid, server::now())?;
                    let bytes = turnir_core::b64::decode(&tape).ok_or("Bandă păstrată greșit.")?;
                    fs::write(file, bytes).map_err(|e| format!("Nu pot scrie „{file}”: {e}"))?;
                    println!("Banda adversarului este în „{file}”. Ceasul manșei a pornit.");
                    log
                }
            };
            if !log.is_empty() {
                t.log_event(server::now(), &name, &log);
                println!("{}{}.", log[..1].to_uppercase(), &log[1..]);
            }
            save(path, &mut t)?;
        }
        "simulate-swiss" => {
            let num = |args: &mut Vec<String>, k: &str, d: u32| -> Result<u32, String> {
                match flag(args, k) {
                    Some(v) => v
                        .parse()
                        .map_err(|_| format!("Valoare invalidă pentru {k}.")),
                    None => Ok(d),
                }
            };
            let players = num(&mut args, "--players", 16)?;
            let rounds = num(&mut args, "--rounds", 5)?;
            let trials = num(&mut args, "--trials", 300)?;
            let seed = num(&mut args, "--seed", 1)?;
            if !(4..=256).contains(&players)
                || !(1..=20).contains(&rounds)
                || !(1..=20_000).contains(&trials)
            {
                return Err("Limite: 4–256 jucători, 1–20 runde, 1–20000 de turnee.".into());
            }
            let r = study::run(players, rounds, trials, seed as u64);
            println!("{players} jucători, {rounds} runde, {trials} turnee simulate pe variantă (sămânța {seed}).");
            println!("Tărie reală: medie 1500, abatere 200; fiecare meci se decide după probabilitatea Elo.");
            println!("{:<32}{:>12}{:>16}", "", "standard", "informațional");
            println!(
                "{:<32}{:>12.3}{:>16.3}",
                "Corelație Spearman cu tăria", r[0].rho, r[1].rho
            );
            println!(
                "{:<32}{:>12.3}{:>16.3}",
                "  eroare standard", r[0].rho_se, r[1].rho_se
            );
            println!(
                "{:<32}{:>11.1}%{:>15.1}%",
                "Cel mai bun pe locul 1",
                r[0].top1 * 100.0,
                r[1].top1 * 100.0
            );
            println!(
                "{:<32}{:>11.1}%{:>15.1}%",
                "Cel mai bun în primii 3",
                r[0].top3 * 100.0,
                r[1].top3 * 100.0
            );
            let d = r[1].rho - r[0].rho;
            let se = (r[0].rho_se.powi(2) + r[1].rho_se.powi(2)).sqrt();
            println!(
                "Diferența de corelație: {d:+.3} (eroare standard {se:.3}) — {}.",
                if d.abs() < 2.0 * se {
                    "nu se distinge de zgomot"
                } else if d > 0.0 {
                    "în favoarea variantei informaționale"
                } else {
                    "în favoarea variantei standard"
                }
            );
        }
        "handicap" => {
            let t = load(arg(&args, 0, "fișierul turneului")?)?;
            let mid = parse_mid(arg(&args, 1, "numărul meciului")?)?;
            let m = t
                .get(mid)
                .ok_or_else(|| format!("Meciul M{mid} nu există."))?;
            let (Some(turnir_core::Entrant::P(x)), Some(turnir_core::Entrant::P(y))) =
                (t.entrant(&m.a), t.entrant(&m.b))
            else {
                return Err(format!("Meciul M{mid} nu are încă ambii adversari."));
            };
            let r = |id| t.participant(id).map(|p| p.rating).unwrap_or(1500.0);
            let diff = r(x) - r(y);
            let (fav, other) = duel_core::game::handicap_for(diff);
            let hp = if diff >= 0.0 {
                (fav, other)
            } else {
                (other, fav)
            };
            println!(
                "{} ({:.0}) – {} ({:.0}): diferență de rating {:.0}",
                t.name_of(x),
                r(x),
                t.name_of(y),
                r(y),
                diff.abs()
            );
            if hp == (3, 3) {
                println!("Fără handicap (sub 100 de puncte diferență).");
            } else {
                println!("Handicap recomandat: viață {}–{}. În DUEL: --hp {},{} sau, în browser, lista „Handicap”.", hp.0, hp.1, hp.0, hp.1);
            }
            println!("Tabel: sub 100 de puncte nimic; de la 100, favoritul pornește cu 2 puncte de viață; de la 250, cu 1.");
        }
        "archive" => {
            let t = load(arg(&args, 0, "fișierul turneului")?)?;
            let out = arg(&args, 1, "fișierul HTML de ieșire")?;
            let page = archive::build(&t, server::DUEL_HTML)?;
            fs::write(out, &page).map_err(|e| format!("Nu pot scrie „{out}”: {e}"))?;
            let n: usize = t
                .matches
                .iter()
                .map(|m| m.replay.is_some() as usize + m.shadow.leg.iter().flatten().count())
                .sum();
            println!(
                "Turneu-fișier scris: {out} ({} KB, {n} replay-uri, {} intrări de jurnal).",
                page.len() / 1024,
                t.log.len()
            );
        }
        "trophy" => {
            let t = load(arg(&args, 0, "fișierul turneului")?)?;
            let out = arg(&args, 1, "fișierul de ieșire (.json)")?;
            let tr = archive::trophy(&t)?;
            let s = serde_json::to_string_pretty(&tr).map_err(|e| e.to_string())?;
            fs::write(out, s).map_err(|e| format!("Nu pot scrie „{out}”: {e}"))?;
            println!(
                "Trofeu scris: {out} — campion {}.",
                tr["champion"].as_str().unwrap_or("?")
            );
        }
        "standings" => print_standings(&load(arg(&args, 0, "fișierul turneului")?)?),
        "reopen" => {
            let path = arg(&args, 0, "fișierul turneului")?;
            let mid = parse_mid(arg(&args, 1, "numărul meciului")?)?;
            let mut t = load(path)?;
            t.reopen(mid)?;
            t.log_event(server::now(), "arbitru", &format!("redeschidere M{mid}"));
            save(path, &mut t)?;
            println!("M{mid}: redeschis.");
        }
        "doctor" => {
            let port: u16 = flag(&mut args, "--port")
                .map(|p| p.parse().unwrap_or(7878))
                .unwrap_or(7878);
            let key = std::env::var("TURNIR_KEY")
                .map(|v| !v.is_empty())
                .unwrap_or(false)
                || std::env::args().any(|a| a == "--key");
            let all = doctor::print(&doctor::run(port, key));
            if !all {
                println!("Sunt lucruri de rezolvat înainte de turneu.");
            }
        }
        "diff" => {
            let a = load(arg(&args, 0, "primul fișier")?)?;
            let b = load(arg(&args, 1, "al doilea fișier")?)?;
            for l in diff::diff(&a, &b) {
                println!("{l}");
            }
        }
        "season" => {
            let reg_path = flag(&mut args, "--registry");
            if args.is_empty() {
                return Err("Dă cel puțin un fișier de turneu.".into());
            }
            let start = match &reg_path {
                Some(p) => load_registry(p)?,
                None => Registry::new(),
            };
            let s = season::run(&args, start)?;
            season::print(&s);
            if let Some(p) = reg_path {
                let txt = serde_json::to_string_pretty(&s.registry).map_err(|e| e.to_string())?;
                fs::write(&p, txt).map_err(|e| format!("Nu pot scrie „{p}”: {e}"))?;
                println!("Ratingurile au fost salvate în {p}.");
            }
        }
        "audit" => {
            let t = load(arg(&args, 0, "fișierul turneului")?)?;
            let r = audit::audit_tournament(&t);
            audit::print(&t, &r);
        }
        "withdraw" => {
            let path = arg(&args, 0, "fișierul turneului")?;
            let name = arg(&args, 1, "numele participantului")?;
            let mut t = load(path)?;
            let pid = t
                .find(name)
                .ok_or_else(|| format!("Participant necunoscut: „{name}”."))?;
            let before = t.matches.iter().filter(|m| m.status.is_closed()).count();
            t.withdraw(pid)?;
            let after = t.matches.iter().filter(|m| m.status.is_closed()).count();
            t.log_event(
                server::now(),
                "arbitru",
                &format!("retragere „{}”", t.name_of(pid)),
            );
            save(path, &mut t)?;
            println!(
                "„{}” este retras; {} meciuri s-au pierdut la masa verde.",
                t.name_of(pid),
                after - before
            );
        }
        "rating" => {
            let save_to = flag(&mut args, "--save");
            let t = load(arg(&args, 0, "fișierul turneului")?)?;
            let elo = rating::elo(&t, 32.0);
            let gl = rating::glicko2(&t, 0.5);
            println!(
                "{:<22} {:>9} {:>9} {:>10} {:>6}",
                "Participant", "Elo vechi", "Elo nou", "Glicko-2", "±RD"
            );
            let mut rows: Vec<_> = elo.iter().zip(gl.iter()).collect();
            rows.sort_by(|a, b| b.0 .2.total_cmp(&a.0 .2));
            for ((id, before, after), (_, g, rd, _)) in rows {
                println!(
                    "{:<22} {:>9.0} {:>9.0} {:>10.0} {:>6.0}",
                    t.name_of(*id),
                    before,
                    after,
                    g,
                    rd
                );
            }
            if let Some(p) = save_to {
                let mut reg = load_registry(&p)?;
                for (id, r, rd, vol) in &gl {
                    reg.insert(t.name_of(*id).to_lowercase(), (*r, *rd, *vol));
                }
                let s = serde_json::to_string_pretty(&reg).map_err(|e| e.to_string())?;
                fs::write(&p, s).map_err(|e| format!("Nu pot scrie „{p}”: {e}"))?;
                println!(
                    "Ratinguri Glicko-2 salvate în {p} ({} jucători).",
                    reg.len()
                );
            }
        }
        "codes" => {
            let path = arg(&args, 0, "fișierul turneului")?;
            let mut t = load(path)?;
            if server::ensure_codes(&mut t) {
                save(path, &mut t)?;
            }
            for p in &t.participants {
                println!("{:<22} {}", p.name, p.code);
            }
        }
        "log" => {
            let t = load(arg(&args, 0, "fișierul turneului")?)?;
            for e in &t.log {
                println!(
                    "{:>4}  {}  {:<16} {}  [{}]",
                    e.seq,
                    turnir_core::journal::format_time(e.time),
                    e.actor,
                    e.action,
                    &e.hash[..12]
                );
            }
        }
        "verify" => {
            let pin = flag(&mut args, "--pubkey");
            let t = load(arg(&args, 0, "fișierul turneului")?)?;
            let n = t.verify_log()?;
            println!(
                "Jurnal intact: {n} intrări.\nAmprentă finală: {}",
                t.log_head()
            );
            match t.verify_seal()? {
                None => println!("Jurnalul nu este semnat."),
                Some(seq) => {
                    let public = t.pubkey.clone().unwrap_or_default();
                    println!("Semnătură validă a cheii {public}.");
                    if (seq as usize) < n {
                        println!("Atenție: semnătura acoperă primele {seq} intrări din {n}; restul nu sunt semnate.");
                    } else {
                        println!("Semnătura acoperă tot jurnalul.");
                    }
                }
            }
            match t.verify_ops()? {
                None => println!("Fișierul nu are lista de operații (făcut cu o versiune mai veche): tabloul nu poate fi refăcut."),
                Some(k) => println!("Tabloul decurge din cele {k} operații înregistrate (refăcut de la zero și comparat)."),
            }
            if let Some(k) = t.draw_verify()? {
                println!(
                    "Tragerea la sorți decurge din cele {k} cuvinte dezvăluite de participanți."
                );
            }
            if let Some(want) = pin {
                if t.pubkey.as_deref() != Some(want.trim().to_lowercase().as_str()) {
                    return Err("Cheia publică din fișier NU este cea așteptată (--pubkey).".into());
                }
                println!("Cheia publică este cea așteptată.");
            }
        }
        "serve" => {
            let port: u16 = match flag(&mut args, "--port") {
                Some(p) => p.parse().map_err(|_| "Valoare invalidă pentru --port.")?,
                None => 7878,
            };
            let bind = flag(&mut args, "--bind").unwrap_or_else(|| "127.0.0.1".into());
            let token = flag(&mut args, "--token");
            let mut ice = Vec::new();
            while let Some(u) = flag(&mut args, "--stun") {
                if !(u.starts_with("stun:") || u.starts_with("stuns:")) || u.len() > 200 {
                    return Err("--stun cere o adresă de forma stun:gazdă:port.".into());
                }
                ice.push(u);
            }
            if let Some(tk) = &token {
                if tk.len() < 12 {
                    return Err("--token trebuie să aibă cel puțin 12 caractere.".into());
                }
            }
            server::serve(
                arg(&args, 0, "fișierul turneului")?,
                &bind,
                port,
                token,
                ice,
            )?;
        }
        "export" => {
            let t = load(arg(&args, 0, "fișierul turneului")?)?;
            let out = arg(&args, 1, "fișierul HTML de ieșire")?;
            fs::write(out, html::export(&t)).map_err(|e| format!("Nu pot scrie „{out}”: {e}"))?;
            println!("Pagină exportată: {out}");
        }
        other => {
            return Err(format!(
                "Comandă necunoscută: „{other}”. Rulează `turnir help`."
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
