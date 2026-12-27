//! Server HTTP local, scris direct peste `std::net` (fără dependențe):
//! interfață de arbitru, pagină de jucător, overlay-uri pentru transmisie
//! și actualizări în direct prin Server-Sent Events.

use serde_json::{json, Value};
use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use turnir_core::standings::{standings, Standings};
use turnir_core::{journal, Entrant, Mid, Pid, Status, Tournament};

const ADMIN_HTML: &str = include_str!("../web/admin.html");
const PLAYER_HTML: &str = include_str!("../web/player.html");
const OVERLAY_HTML: &str = include_str!("../web/overlay.html");
/// Generat de `scripts/build-web.sh` (conține motorul DUEL ca WebAssembly).
pub const DUEL_HTML: &str = include_str!("../web/duel.html");
const PAD_HTML: &str = include_str!("../web/pad.html");
const SCAN_HTML: &str = include_str!("../web/scan.html");
const I18N_JS: &str = include_str!("../web/i18n.js");
const LIB_JS: &str = include_str!("../web/lib.js");
const PREDICT_HTML: &str = include_str!("../web/predict.html");
const POCKET_HTML: &str = include_str!("../web/buzunar.html");
/// Cel mult atâtea cadre ținute în memorie pentru un meci urmărit în direct.
const MAX_LIVE: usize = 400_000;
const MAX_ROOMS: usize = 64;
const ROOM_TTL: u64 = 600;
const MAX_SDP: usize = 20_000;
/// Releu: mesaje pe cerere, mărimea unui mesaj și câte pot aștepta pentru o parte.
const RELAY_BATCH: usize = 64;
const RELAY_MSG: usize = 2_000;
const RELAY_QUEUE: usize = 2_000;
const MAX_BODY: usize = 1024 * 1024;
const MAX_CLIENTS: usize = 200;

/// Adresa acestui calculator în rețeaua locală (nu trimite nimic: doar alege interfața de ieșire).
pub fn lan_ip() -> Option<String> {
    let sock = std::net::UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("192.0.2.1:9").ok()?;
    let ip = sock.local_addr().ok()?.ip();
    (!ip.is_loopback() && !ip.is_unspecified()).then(|| ip.to_string())
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Șir aleator din alfabetul dat. Sursa: cheile aleatoare ale `RandomState`
/// (inițializate de sistemul de operare) — suficient pentru coduri de acces
/// într-o rețea locală, nu pentru criptografie.
pub fn random_string(len: usize, alphabet: &[u8]) -> String {
    let mut out = String::new();
    while out.len() < len {
        let mut h = RandomState::new().build_hasher();
        h.write_u64(now());
        h.write_usize(out.len());
        let mut x = h.finish();
        for _ in 0..8 {
            if out.len() < len {
                out.push(alphabet[(x % alphabet.len() as u64) as usize] as char);
                x /= alphabet.len() as u64;
            }
        }
    }
    out
}

/// Dă fiecărui participant un cod personal, dacă nu are deja. Întoarce `true` dacă a schimbat ceva.
pub fn ensure_codes(t: &mut Tournament) -> bool {
    let mut changed = false;
    for i in 0..t.participants.len() {
        if t.participants[i].code.is_empty() {
            loop {
                let c = random_string(6, b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789");
                if !t.participants.iter().any(|p| p.code == c) {
                    t.participants[i].code = c;
                    break;
                }
            }
            changed = true;
        }
    }
    changed
}

fn featured(t: &Tournament) -> Option<Mid> {
    if let Some(f) = t.featured {
        if t.get(f).is_some() {
            return Some(f);
        }
    }
    t.matches
        .iter()
        .find(|m| {
            !m.status.is_closed()
                && matches!(
                    (t.entrant(&m.a), t.entrant(&m.b)),
                    (Some(Entrant::P(_)), Some(Entrant::P(_)))
                )
        })
        .map(|m| m.id)
}

/// Starea publică a turneului (fără codurile participanților).
pub fn view(t: &Tournament) -> Value {
    let pid = |e: Option<Entrant>| match e {
        Some(Entrant::P(p)) => json!(p),
        _ => Value::Null,
    };
    let matches: Vec<Value> = t
        .matches
        .iter()
        .map(|m| {
            let (ea, eb) = (t.entrant(&m.a), t.entrant(&m.b));
            let both = matches!((ea, eb), (Some(Entrant::P(_)), Some(Entrant::P(_))));
            let win = if !m.status.is_decided() || m.winner.is_none() {
                Value::Null
            } else if m.winner == ea {
                json!("a")
            } else {
                json!("b")
            };
            json!({
                "id": m.id,
                "section": format!("{:?}", m.section),
                "round": m.round,
                "label": t.match_label(m),
                "group": m.group,
                "when": m.when,
                "station": m.station,
                "a": t.slot_label(&m.a),
                "b": t.slot_label(&m.b),
                "a_id": pid(ea),
                "b_id": pid(eb),
                "score": m.score,
                "status": format!("{:?}", m.status),
                "status_label": m.status.label(),
                "win": win,
                "draw": m.draw,
                "open": both && !m.status.is_closed(),
                "report_a": m.report_a,
                "report_b": m.report_b,
                "has_replay": m.replay.is_some(),
                "attest": m.attest.len(),
                "jury_wait": m.replay.is_some() && !m.status.is_closed(),
                "tiebreak": m.tiebreak,
                "ghost": m.ghost,
                "bid": [m.bids.commit[0].is_some(), m.bids.commit[1].is_some()],
                "bids": m.bids.reveal,
                "auction": match m.bids.reveal {
                    [Some(x), Some(y)] => {
                        let r = duel_core::auction::rules([x, y]);
                        json!({"ab": r.code(), "ba": duel_core::auction::rules([y, x]).code(), "text": r.describe()})
                    }
                    _ => Value::Null,
                },
                "predictions": t.predictions.iter().filter(|p| p.mid == m.id).count(),
                "tape": [m.shadow.tape[0].is_some(), m.shadow.tape[1].is_some()],
                "leg": [m.shadow.leg[0].is_some(), m.shadow.leg[1].is_some()],
            })
        })
        .collect();
    let table_json = |rows: &[turnir_core::standings::Row]| -> Vec<Value> {
        rows.iter()
            .map(|r| {
                json!({
                    "place": r.place, "name": t.name_of(r.id), "played": r.played, "w": r.w, "d": r.d, "l": r.l,
                    "gf": r.gf, "ga": r.ga, "points": r.points, "buchholz": r.buchholz,
                })
            })
            .collect()
    };
    let placement_json = |rows: &[(Option<u32>, Pid)]| -> Vec<Value> {
        rows.iter()
            .map(|(pl, id)| json!({"place": pl, "name": t.name_of(*id), "seed": t.participant(*id).map(|p| p.seed)}))
            .collect()
    };
    let st = match standings(t) {
        Standings::Table(rows) => json!({"kind": "table", "rows": table_json(&rows)}),
        Standings::Placement(rows) => json!({"kind": "placement", "rows": placement_json(&rows)}),
        Standings::Groups { tables, playoff } => json!({
            "kind": "groups",
            "tables": tables.iter().map(|(g, rows)| json!({"name": format!("Grupa {}", turnir_core::group_letter(*g)), "rows": table_json(rows)})).collect::<Vec<_>>(),
            "playoff": placement_json(&playoff),
        }),
    };
    let f = featured(t);
    let live = match (t.live, f) {
        (Some((m, a, b)), Some(fm)) if m == fm => json!([a, b]),
        _ => Value::Null,
    };
    json!({
        "name": t.name,
        "game": t.game,
        "format": format!("{:?}", t.format),
        "format_label": t.format.label(),
        "team_size": t.team_size,
        "best_of": t.best_of,
        "draws": t.draws,
        "started": t.started,
        "complete": t.is_complete(),
        "participants": t.participants.iter().map(|p| json!({"id": p.id, "name": p.name, "seed": p.seed, "group": p.group, "roster": p.roster, "withdrawn": t.withdrawn.contains(&p.id)})).collect::<Vec<_>>(),
        "matches": matches,
        "standings": st,
        "featured": f,
        "live": live,
        "round": t.current_round(),
        "rounds": t.swiss_rounds,
        "can_next": t.can_advance(),
        "next_label": if t.format == turnir_core::Format::Groups { "Generează eliminatoriile (sau barajele, la egalitate perfectă)".to_string() } else { format!("Generează runda {} din {}", t.current_round() + 1, t.swiss_rounds) },
        "log_head": t.log_head(),
        "log_len": t.log.len(),
        "jury": t.jury,
        "shadow": t.shadow,
        "shadow_live": t.shadow_live,
        "pubkey": t.pubkey,
        "sealed": t.seal.as_ref().map(|s| s.0),
        "seal": t.seal.as_ref().map(|s| s.1.clone()),
        "conflicts": t.schedule_conflicts(),
        "draw": {
            "committed": t.draw.commits.keys().collect::<Vec<_>>(),
            "revealed": t.draw.reveals.keys().collect::<Vec<_>>(),
            "closed": t.draw.closed,
            "seed": t.draw.seed,
        },
        "ops": t.ops.len(),
        "ops_head": t.ops_head(),
    })
}

/// Devine adevărat în procesul care rulează serverul (el are voie să scrie).
static SERVING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub(crate) fn serving() -> bool {
    SERVING.load(std::sync::atomic::Ordering::Relaxed)
}

/// Ține alt proces un server pornit pe acest fișier? Blocajul cade singur odată cu procesul.
pub(crate) fn is_served(path: &str) -> bool {
    std::fs::File::open(format!("{path}.lock"))
        .is_ok_and(|f| matches!(f.try_lock(), Err(std::fs::TryLockError::WouldBlock)))
}

/// Refuză acțiunea dacă fișierul a fost schimbat pe disc între timp și îl recitește.
fn reload_if_changed(sh: &mut Shared) -> Result<(), String> {
    let now_on_disk = std::fs::read_to_string(&sh.path).ok();
    if now_on_disk == sh.disk {
        return Ok(());
    }
    sh.t = crate::load(&sh.path)?;
    sh.disk = now_on_disk;
    notify(sh, "data: update");
    Err(
        "Fișierul turneului s-a schimbat pe disc; l-am reîncărcat. Verifică și repetă acțiunea."
            .into(),
    )
}

fn persist(sh: &mut Shared) -> Result<(), String> {
    let p = sh.path.clone();
    crate::save(&p, &mut sh.t)?;
    sh.disk = std::fs::read_to_string(&p).ok();
    Ok(())
}

struct Shared {
    path: String,
    disk: Option<String>,
    t: Tournament,
    token: String,
    clients: Vec<TcpStream>,
    /// Camere de întâlnire pentru meciurile DUEL: cod → (ofertă, răspuns, momentul creării).
    rooms: std::collections::HashMap<String, (String, Option<String>, u64)>,
    /// Releu pentru meciurile care nu se pot lega direct: mesajele în așteptare pentru gazdă (0) și oaspete (1).
    relay: std::collections::HashMap<String, [Vec<String>; 2]>,
    /// Meciuri urmărite în direct: configurația și intrările confirmate primite până acum.
    live: std::collections::HashMap<Mid, (Value, Vec<u8>)>,
    /// Servere STUN oferite paginii DUEL pentru meciuri prin internet.
    ice: Vec<String>,
    /// Meciul jucat acum pe ecranul mare și camerele manetelor celor două părți.
    pads: Option<(Mid, [String; 2])>,
}

struct Req {
    method: String,
    path: String,
    query: Vec<(String, String)>,
    token: Option<String>,
    body: Vec<u8>,
    /// `Origin` trimis de browser și gazdele sub care se știe serverul (`Host`, `X-Forwarded-Host`).
    origin: Option<String>,
    hosts: Vec<String>,
}

impl Req {
    /// Cerere pornită de o pagină a altui site (sau dintr-un fișier local) deschisă în browserul
    /// cuiva din rețea. Paginile proprii trimit `Origin` egal cu gazda; `curl` nu trimite deloc.
    fn cross_site(&self) -> bool {
        match self.origin.as_deref() {
            None => false,
            Some(o) => {
                let host = o
                    .strip_prefix("http://")
                    .or_else(|| o.strip_prefix("https://"))
                    .unwrap_or("");
                host.is_empty() || !self.hosts.iter().any(|h| h.eq_ignore_ascii_case(host))
            }
        }
    }
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => {
                match u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or(""), 16) {
                    Ok(v) => {
                        out.push(v);
                        i += 2;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Citește dintr-o conexiune cu un termen total: un client care trimite câte un octet la câteva
/// secunde nu poate ține conexiunea (și firul) deschisă mai mult de atât.
struct Deadline {
    s: TcpStream,
    end: std::time::Instant,
}

impl Read for Deadline {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let left = self
            .end
            .saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            return Err(std::io::ErrorKind::TimedOut.into());
        }
        self.s.set_read_timeout(Some(left))?;
        self.s.read(buf)
    }
}

const REQ_DEADLINE: Duration = Duration::from_secs(15);
/// Conexiuni simultane: în total și de la aceeași adresă.
const MAX_CONNS: usize = 256;
const MAX_CONNS_PER_IP: usize = 24;
/// Răspunsuri 4xx la POST-uri /api de la aceeași adresă, într-un minut, după care adresa așteaptă.
const MAX_FAILS: usize = 30;

type Guard = Mutex<std::collections::HashMap<std::net::IpAddr, (usize, Vec<std::time::Instant>)>>;

fn guard() -> &'static Guard {
    static G: std::sync::OnceLock<Guard> = std::sync::OnceLock::new();
    G.get_or_init(|| Mutex::new(std::collections::HashMap::new()))
}

struct ConnSlot(std::net::IpAddr);

impl ConnSlot {
    fn take(ip: std::net::IpAddr) -> Option<ConnSlot> {
        let mut g = guard().lock().unwrap_or_else(|p| p.into_inner());
        let total: usize = g.values().map(|v| v.0).sum();
        let e = g.entry(ip).or_default();
        if total >= MAX_CONNS || e.0 >= MAX_CONNS_PER_IP {
            return None;
        }
        e.0 += 1;
        Some(ConnSlot(ip))
    }
}

impl Drop for ConnSlot {
    fn drop(&mut self) {
        let mut g = guard().lock().unwrap_or_else(|p| p.into_inner());
        if let Some(e) = g.get_mut(&self.0) {
            e.0 = e.0.saturating_sub(1);
            let cutoff = std::time::Instant::now() - Duration::from_secs(60);
            e.1.retain(|t| *t > cutoff);
            if e.0 == 0 && e.1.is_empty() {
                g.remove(&self.0);
            }
        }
    }
}

fn blocked(ip: std::net::IpAddr) -> bool {
    let g = guard().lock().unwrap_or_else(|p| p.into_inner());
    let cutoff = std::time::Instant::now() - Duration::from_secs(60);
    g.get(&ip)
        .map(|e| e.1.iter().filter(|t| **t > cutoff).count() >= MAX_FAILS)
        .unwrap_or(false)
}

fn note_fail(ip: std::net::IpAddr) {
    let mut g = guard().lock().unwrap_or_else(|p| p.into_inner());
    g.entry(ip).or_default().1.push(std::time::Instant::now());
}

fn read_req(stream: &TcpStream) -> Option<Req> {
    let reader = Deadline {
        s: stream.try_clone().ok()?,
        end: std::time::Instant::now() + REQ_DEADLINE,
    };
    let mut r = BufReader::new(reader.take(MAX_BODY as u64 + 16 * 1024));
    let mut line = String::new();
    r.read_line(&mut line).ok()?;
    let mut it = line.split_whitespace();
    let method = it.next()?.to_string();
    let target = it.next()?.to_string();
    let (path, qs) = target.split_once('?').unwrap_or((target.as_str(), ""));
    let query: Vec<(String, String)> = qs
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (pct_decode(k), pct_decode(v))
        })
        .collect();
    let mut len = 0usize;
    let mut origin = None;
    let mut hosts = Vec::new();
    let mut token = query
        .iter()
        .find(|(k, _)| k == "token")
        .map(|(_, v)| v.clone());
    for _ in 0..100 {
        let mut h = String::new();
        if r.read_line(&mut h).ok()? == 0 || h == "\r\n" || h == "\n" {
            break;
        }
        if let Some((k, v)) = h.split_once(':') {
            let k = k.trim().to_ascii_lowercase();
            if k == "content-length" {
                len = v.trim().parse().ok()?;
            } else if k == "x-turnir-token" {
                token = Some(v.trim().to_string());
            } else if k == "origin" {
                origin = Some(v.trim().to_string());
            } else if k == "host" || k == "x-forwarded-host" {
                hosts.push(v.trim().to_string());
            }
        }
    }
    if len > MAX_BODY {
        return None;
    }
    let mut body = vec![0u8; len];
    r.read_exact(&mut body).ok()?;
    Some(Req {
        method,
        path: path.to_string(),
        query,
        token,
        body,
        origin,
        hosts,
    })
}

fn respond(mut stream: &TcpStream, status: &str, ctype: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n\
X-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nX-Frame-Options: SAMEORIGIN\r\n\
Content-Security-Policy: frame-ancestors 'self'\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.set_write_timeout(Some(Duration::from_secs(3)));
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

fn respond_json(stream: &TcpStream, status: &str, v: &Value) {
    respond(
        stream,
        status,
        "application/json; charset=utf-8",
        v.to_string().as_bytes(),
    );
}

fn notify(sh: &mut Shared, msg: &str) {
    let line = format!("{msg}\n\n");
    sh.clients
        .retain_mut(|c| c.write_all(line.as_bytes()).and_then(|_| c.flush()).is_ok());
}

/// Comparație în timp constant, ca durata să nu trădeze câte caractere se potrivesc.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len()
        && a.bytes()
            .zip(b.bytes())
            .fold(0u8, |acc, (x, y)| acc | (x ^ y))
            == 0
}

/// Participantul care se legitimează cu codul lui personal.
fn by_code(t: &Tournament, v: &Value) -> Result<Pid, (u16, String)> {
    let code = v
        .get("code")
        .and_then(|c| c.as_str())
        .unwrap_or("")
        .trim()
        .to_uppercase();
    t.participants
        .iter()
        .find(|p| !p.code.is_empty() && same(&p.code, &code))
        .map(|p| p.id)
        .ok_or((403u16, "Cod de participant necunoscut.".to_string()))
}

/// Șansele de titlu și meciul care contează; recalculate doar când se schimbă tabloul.
fn odds(t: &Tournament) -> Value {
    static CACHE: std::sync::Mutex<Option<(String, Value)>> = std::sync::Mutex::new(None);
    let key = format!("{}|{}", t.name, t.ops_head());
    let mut c = CACHE.lock().unwrap_or_else(|p| p.into_inner());
    if let Some((k, v)) = c.as_ref() {
        if *k == key {
            return v.clone();
        }
    }
    let v = if !t.started {
        json!({"odds": [], "hot": null})
    } else {
        let odds: Vec<Value> = t
            .title_odds(400, 1)
            .into_iter()
            .map(|(p, x)| json!({"name": t.name_of(p), "p": x}))
            .collect();
        let hot = t.hot_match(120, 1).filter(|h| h.1 >= 0.005).and_then(|(mid, lev)| {
            let m = t.get(mid)?;
            Some(json!({"match": mid, "a": t.slot_label(&m.a), "b": t.slot_label(&m.b), "leverage": lev}))
        });
        json!({"odds": odds, "hot": hot})
    };
    *c = Some((key, v.clone()));
    v
}

fn score_of(v: &Value) -> Result<(u32, u32), String> {
    let arr = v
        .get("score")
        .and_then(|s| s.as_array())
        .ok_or("Lipsește scorul.")?;
    let n = |i: usize| {
        arr.get(i)
            .and_then(|x| x.as_u64())
            .filter(|x| *x <= 9999)
            .map(|x| x as u32)
            .ok_or("Scor invalid.")
    };
    Ok((n(0)?, n(1)?))
}

fn mid_of(v: &Value) -> Result<Mid, String> {
    v.get("match")
        .and_then(|m| m.as_u64())
        .map(|m| m as Mid)
        .ok_or_else(|| "Lipsește numărul meciului.".to_string())
}

/// Execută o acțiune care modifică turneul. Întoarce (actor, descriere) pentru jurnal.
fn action(
    sh: &mut Shared,
    path: &str,
    admin: bool,
    v: &Value,
) -> Result<(String, String), (u16, String)> {
    let bad = |e: String| (400u16, e);
    let need_admin = || {
        if admin {
            Ok(())
        } else {
            Err((403u16, "Este necesar codul de arbitru.".to_string()))
        }
    };
    let t = &mut sh.t;
    match path {
        "/api/report" => {
            let mid = mid_of(v).map_err(bad)?;
            let score = score_of(v).map_err(bad)?;
            let by: Pid = match v.get("code").and_then(|c| c.as_str()) {
                Some(code) => {
                    let code = code.trim().to_uppercase();
                    t.participants
                        .iter()
                        .find(|p| !p.code.is_empty() && same(&p.code, &code))
                        .map(|p| p.id)
                        .ok_or((403u16, "Cod de participant necunoscut.".to_string()))?
                }
                None => {
                    need_admin()?;
                    let name = v
                        .get("by")
                        .and_then(|b| b.as_str())
                        .ok_or_else(|| bad("Lipsește participantul.".into()))?;
                    t.find(name)
                        .ok_or_else(|| bad(format!("Participant necunoscut: „{name}”.")))?
                }
            };
            if t.shadow > 0 && !admin {
                return Err(bad(
                    "În duelul cu umbra, scorul vine din manșe; excepțiile le decide arbitrul."
                        .into(),
                ));
            }
            let st = t.report(mid, by, score).map_err(bad)?;
            if st == Status::Confirmed && t.live.map(|l| l.0) == Some(mid) {
                t.live = None;
            }
            Ok((
                t.name_of(by).to_string(),
                format!("raport M{mid} {}-{} → {}", score.0, score.1, st.label()),
            ))
        }
        "/api/resolve" => {
            need_admin()?;
            let mid = mid_of(v).map_err(bad)?;
            let score = score_of(v).map_err(bad)?;
            t.resolve(mid, score).map_err(bad)?;
            if t.live.map(|l| l.0) == Some(mid) {
                t.live = None;
            }
            Ok((
                "arbitru".into(),
                format!("decizie M{mid} {}-{}", score.0, score.1),
            ))
        }
        "/api/replay" => {
            let bytes = v
                .get("replay")
                .and_then(|r| r.as_str())
                .and_then(turnir_core::b64::decode)
                .ok_or_else(|| bad("Lipsește replay-ul.".into()))?;
            // Fără număr de meci (0), meciul se găsește după numele din replay.
            let mid = match v.get("match").and_then(|m| m.as_u64()).unwrap_or(0) as Mid {
                0 => crate::gate::find_match(t, &bytes).map_err(bad)?,
                m => m,
            };
            // Îl poate depune arbitrul sau unul dintre cei doi jucători ai meciului (cu codul lui):
            // un terț nu poate hotărî, nici bloca, un meci care nu e al lui.
            let who = v
                .get("code")
                .and_then(|c| c.as_str())
                .map(|c| c.trim().to_uppercase())
                .and_then(|code| {
                    t.participants
                        .iter()
                        .find(|p| !p.code.is_empty() && same(&p.code, &code))
                        .map(|p| p.id)
                });
            let plays = who.is_some_and(|w| {
                t.get(mid).is_some_and(|m| {
                    [&m.a, &m.b]
                        .iter()
                        .any(|s| matches!(t.entrant(s), Some(Entrant::P(x)) if x == w))
                })
            });
            let actor = match (who, plays, admin) {
                (Some(w), true, _) => t.name_of(w).to_string(),
                (_, _, true) => "arbitru".to_string(),
                (Some(_), false, false) => {
                    return Err((
                        403,
                        "Replay-ul îl poate depune doar un jucător al meciului sau arbitrul."
                            .into(),
                    ))
                }
                _ => {
                    return Err((
                        403,
                        "Este necesar un cod de participant sau de arbitru.".into(),
                    ))
                }
            };
            // Arbitrul (sau juriul, dacă turneul are) hotărăște din replay; un jucător singur doar
            // își declară scorul prin el, iar oficial devine când îl confirmă și adversarul.
            let acc = match who.filter(|_| plays && !admin && t.jury == 0) {
                Some(w) => crate::gate::submit_by_player(t, mid, w, &bytes),
                None => crate::gate::submit(t, mid, &bytes),
            }
            .map_err(bad)?;
            if acc.official && t.live.map(|l| l.0) == Some(mid) {
                t.live = None;
            }
            Ok((actor, acc.log))
        }
        "/api/tape" | "/api/leg" => {
            let mid = mid_of(v).map_err(bad)?;
            let bytes = v
                .get("replay")
                .and_then(|r| r.as_str())
                .and_then(turnir_core::b64::decode)
                .ok_or_else(|| bad("Lipsește înregistrarea.".into()))?;
            let code = v
                .get("code")
                .and_then(|c| c.as_str())
                .unwrap_or("")
                .trim()
                .to_uppercase();
            let pid = t
                .participants
                .iter()
                .find(|p| !p.code.is_empty() && same(&p.code, &code))
                .map(|p| p.id)
                .ok_or((403u16, "Cod de participant necunoscut.".to_string()))?;
            let log = if path == "/api/tape" {
                crate::gate::submit_tape(t, mid, pid, &bytes)
            } else {
                crate::gate::submit_leg(t, mid, pid, &bytes, now())
            }
            .map_err(bad)?;
            Ok((t.name_of(pid).to_string(), log))
        }
        "/api/attest" => {
            let mid = mid_of(v).map_err(bad)?;
            let code = v
                .get("code")
                .and_then(|c| c.as_str())
                .unwrap_or("")
                .trim()
                .to_uppercase();
            let juror = t
                .participants
                .iter()
                .find(|p| !p.code.is_empty() && same(&p.code, &code))
                .map(|p| p.id)
                .ok_or((403u16, "Cod de participant necunoscut.".to_string()))?;
            let sum = v.get("sum").and_then(|s| s.as_str()).unwrap_or("");
            let (log, _) = crate::gate::attest(t, mid, juror, sum).map_err(bad)?;
            Ok((t.name_of(juror).to_string(), log))
        }
        "/api/reopen" => {
            need_admin()?;
            let mid = mid_of(v).map_err(bad)?;
            t.reopen(mid).map_err(bad)?;
            Ok(("arbitru".into(), format!("redeschidere M{mid}")))
        }
        "/api/withdraw" => {
            need_admin()?;
            let name = v
                .get("name")
                .and_then(|x| x.as_str())
                .ok_or_else(|| bad("Lipsește numele.".into()))?;
            let pid = t
                .find(name)
                .ok_or_else(|| bad(format!("Participant necunoscut: „{name}”.")))?;
            t.withdraw(pid).map_err(bad)?;
            Ok(("arbitru".into(), format!("retragere „{}”", t.name_of(pid))))
        }
        "/api/next-round" => {
            need_admin()?;
            let r = t.next_round().map_err(bad)?;
            let what = if r == turnir_core::engine::TIEBREAK {
                "meciuri de baraj generate (egalitate perfectă la limita calificării)".to_string()
            } else if r == 0 {
                "eliminatorii generate".to_string()
            } else {
                format!("runda {r} generată")
            };
            Ok(("arbitru".into(), what))
        }
        "/api/schedule" => {
            need_admin()?;
            let mid = mid_of(v).map_err(bad)?;
            let when = v.get("when").and_then(|x| x.as_str());
            let station = v.get("station").and_then(|x| x.as_str());
            t.set_schedule(mid, when, station).map_err(bad)?;
            Ok((String::new(), String::new()))
        }
        "/api/schedule-auto" => {
            need_admin()?;
            let start = v
                .get("start")
                .and_then(|x| x.as_str())
                .ok_or_else(|| bad("Lipsește ora de început.".into()))?;
            let num = |k: &str, d: u64| {
                v.get(k).and_then(|x| x.as_u64()).unwrap_or(d).min(100_000) as u32
            };
            let (slot, stations, pause) = (num("slot", 45), num("stations", 1), num("pause", 0));
            let n = t.auto_schedule(start, slot, stations, pause).map_err(bad)?;
            Ok((
                "arbitru".into(),
                format!(
                    "program automat: {n} meciuri de la {start}, {slot} min, {stations} stații, pauză {pause} min"
                ),
            ))
        }
        "/api/roster" => {
            need_admin()?;
            let name = v
                .get("name")
                .and_then(|n| n.as_str())
                .ok_or_else(|| bad("Lipsește echipa.".into()))?;
            let pid = t
                .find(name)
                .ok_or_else(|| bad(format!("Participant necunoscut: „{name}”.")))?;
            let roster: Vec<String> = v
                .get("roster")
                .and_then(|r| r.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                })
                .unwrap_or_default();
            t.set_roster(pid, &roster).map_err(bad)?;
            Ok((
                "arbitru".into(),
                format!("lot „{}”: {} jucători", t.name_of(pid), roster.len()),
            ))
        }
        "/api/add" => {
            need_admin()?;
            let name = v
                .get("name")
                .and_then(|n| n.as_str())
                .ok_or_else(|| bad("Lipsește numele.".into()))?;
            if name.chars().count() > 60 {
                return Err(bad(
                    "Numele este prea lung (maximum 60 de caractere).".into()
                ));
            }
            let seed = v.get("seed").and_then(|s| s.as_u64()).map(|s| s as u32);
            t.add(name, seed, None).map_err(bad)?;
            ensure_codes(t);
            Ok(("arbitru".into(), format!("înscriere „{}”", name.trim())))
        }
        "/api/draw/commit" | "/api/draw/reveal" => {
            let pid = by_code(t, v)?;
            let who = t.name_of(pid).to_string();
            if path.ends_with("commit") {
                let c = v.get("commit").and_then(|c| c.as_str()).unwrap_or("");
                t.draw_commit(pid, c).map_err(bad)?;
                Ok((who, format!("tragere: amprentă depusă {c}")))
            } else {
                let n = v.get("nonce").and_then(|c| c.as_str()).unwrap_or("");
                t.draw_reveal(pid, n).map_err(bad)?;
                Ok((who, "tragere: cuvânt dezvăluit".into()))
            }
        }
        "/api/draw/close" => {
            need_admin()?;
            let n = t.draw_close().map_err(bad)?;
            Ok((
                "arbitru".into(),
                format!("tragere: depuneri închise, {n} amprente"),
            ))
        }
        "/api/draw/apply" => {
            need_admin()?;
            let drop = v.get("drop").and_then(|d| d.as_bool()).unwrap_or(false);
            let seed = t.draw_apply(drop).map_err(bad)?;
            Ok((
                "arbitru".into(),
                format!("tragere aplicată: sămânța {seed}"),
            ))
        }
        "/api/bid" => {
            let mid = mid_of(v).map_err(bad)?;
            if v.get("reset").and_then(|r| r.as_bool()) == Some(true) {
                need_admin()?;
                t.bid_reset(mid).map_err(bad)?;
                return Ok(("arbitru".into(), format!("licitație M{mid}: anulată")));
            }
            let pid = by_code(t, v)?;
            let who = t.name_of(pid).to_string();
            match (
                v.get("bid").and_then(|b| b.as_u64()),
                v.get("nonce").and_then(|n| n.as_str()),
            ) {
                (Some(bid), Some(nonce)) => {
                    t.bid_reveal(mid, pid, bid.min(255) as u8, nonce)
                        .map_err(bad)?;
                    Ok((who, format!("licitație M{mid}: ofertă dezvăluită ({bid})")))
                }
                _ => {
                    let c = v.get("commit").and_then(|c| c.as_str()).unwrap_or("");
                    t.bid_commit(mid, pid, c).map_err(bad)?;
                    Ok((who, format!("licitație M{mid}: amprentă depusă {c}")))
                }
            }
        }
        "/api/represent" => {
            need_admin()?;
            let mid = mid_of(v).map_err(bad)?;
            let side = v.get("side").and_then(|s| s.as_u64()).unwrap_or(9);
            let m = t
                .get(mid)
                .ok_or_else(|| bad(format!("Meciul M{mid} nu există.")))?;
            let absent = match (side, t.entrant(&m.a), t.entrant(&m.b)) {
                (0, Some(Entrant::P(x)), _) => x,
                (1, _, Some(Entrant::P(y))) => y,
                _ => {
                    return Err(bad(
                        "Lipsește partea absentă (0 = A, 1 = B) sau meciul nu are adversari."
                            .into(),
                    ))
                }
            };
            let line = crate::gate::represent(t, mid, absent, &[]).map_err(bad)?;
            Ok(("arbitru".into(), line))
        }
        "/api/predict" => {
            let mid = mid_of(v).map_err(bad)?;
            let who = v.get("who").and_then(|w| w.as_str()).unwrap_or("");
            match (
                v.get("pick").and_then(|x| x.as_u64()),
                v.get("prob").and_then(|x| x.as_u64()),
                v.get("nonce").and_then(|x| x.as_str()),
            ) {
                (Some(pick), Some(prob), Some(nonce)) => t
                    .predict_reveal(mid, who, pick.min(9) as u8, prob.min(255) as u8, nonce)
                    .map_err(bad)?,
                _ => {
                    let c = v.get("commit").and_then(|c| c.as_str()).unwrap_or("");
                    t.predict_commit(mid, who, c).map_err(bad)?
                }
            }
            // Predicțiile nu sunt acte de arbitraj: se păstrează în fișier, dar nu intră în jurnal.
            Ok((String::new(), String::new()))
        }
        "/api/featured/hot" => {
            need_admin()?;
            let (mid, _) = t
                .hot_match(120, 1)
                .ok_or_else(|| bad("Niciun meci deschis cu ambii adversari cunoscuți.".into()))?;
            t.featured = Some(mid);
            t.live = None;
            Ok((String::new(), String::new()))
        }
        "/api/start" => {
            need_admin()?;
            t.start().map_err(bad)?;
            Ok((
                "arbitru".into(),
                format!("start: {} meciuri", t.matches.len()),
            ))
        }
        "/api/featured" => {
            need_admin()?;
            match v.get("match").and_then(|m| m.as_u64()) {
                Some(m) => {
                    t.get(m as Mid)
                        .ok_or_else(|| bad(format!("Meciul M{m} nu există.")))?;
                    t.featured = Some(m as Mid);
                }
                None => t.featured = None,
            }
            t.live = None;
            Ok((String::new(), String::new()))
        }
        "/api/live" => {
            need_admin()?;
            let mid = mid_of(v).map_err(bad)?;
            let (a, b) = score_of(v).map_err(bad)?;
            t.get(mid)
                .ok_or_else(|| bad(format!("Meciul M{mid} nu există.")))?;
            t.live = Some((mid, a, b));
            Ok((String::new(), String::new()))
        }
        _ => Err((404, "Rută necunoscută.".into())),
    }
}

fn handle(stream: TcpStream, shared: &Arc<Mutex<Shared>>) {
    let Some(req) = read_req(&stream) else {
        respond(
            &stream,
            "400 Bad Request",
            "text/plain; charset=utf-8",
            "Cerere invalidă.".as_bytes(),
        );
        return;
    };
    let html = "text/html; charset=utf-8";
    let peer = stream.peer_addr().ok().map(|a| a.ip());
    // Rutele care spun dacă un cod (de participant sau de arbitru) este bun: toate trec prin
    // aceeași numărătoare de încercări greșite, altfel una singură rămasă liberă ajunge pentru ghicit.
    let probes = (req.method == "POST" && req.path.starts_with("/api/"))
        || matches!(
            req.path.as_str(),
            "/api/me" | "/api/pads" | "/api/auth" | "/api/codes"
        );
    if req.method == "POST" && req.cross_site() {
        respond_json(
            &stream,
            "403 Forbidden",
            &json!({"error": "Cerere venită din altă pagină decât a turneului."}),
        );
        return;
    }
    let mut sh = match shared.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    let admin = req
        .token
        .as_deref()
        .map(|t| same(t, &sh.token))
        .unwrap_or(false);
    // Cine vine cu codul bun de arbitru nu rămâne pe dinafară din cauza unei file vechi de pe același calculator.
    if probes && !admin && peer.map(blocked).unwrap_or(false) {
        drop(sh);
        respond_json(
            &stream,
            "429 Too Many Requests",
            &json!({"error": "Prea multe încercări greșite. Așteaptă un minut."}),
        );
        return;
    }
    let fail = || {
        if let Some(ip) = peer {
            note_fail(ip);
        }
    };
    if probes && req.token.as_deref().is_some_and(|t| !t.is_empty()) && !admin {
        // Un cod de arbitru greșit se numără oriunde ar fi încercat.
        fail();
    }
    match (req.method.as_str(), req.path.as_str()) {
        ("GET", "/") => respond(&stream, "200 OK", html, ADMIN_HTML.as_bytes()),
        ("GET", "/joc") => respond(&stream, "200 OK", html, PLAYER_HTML.as_bytes()),
        ("GET", "/api/duel/ping") => {
            respond_json(&stream, "200 OK", &json!({"duel": true, "ice": sh.ice}))
        }
        ("GET", "/arhiva") => match crate::archive::build(&sh.t, DUEL_HTML) {
            Ok(page) => respond(&stream, "200 OK", html, page.as_bytes()),
            Err(e) => respond(
                &stream,
                "500 Internal Server Error",
                "text/plain; charset=utf-8",
                e.as_bytes(),
            ),
        },
        ("GET", "/api/trophy") => match crate::archive::trophy(&sh.t) {
            Ok(t) => respond_json(&stream, "200 OK", &t),
            Err(e) => respond_json(&stream, "404 Not Found", &json!({"error": e})),
        },
        ("GET", "/api/pads") => {
            let code = req
                .query
                .iter()
                .find(|(k, _)| k == "code")
                .map(|(_, v)| v.trim().to_uppercase())
                .unwrap_or_default();
            let me =
                sh.t.participants
                    .iter()
                    .find(|p| !p.code.is_empty() && same(&p.code, &code))
                    .map(|p| p.id);
            let mut out = json!({"match": null});
            if let (Some(me), Some((mid, rooms))) = (me, &sh.pads) {
                if let Some(m) = sh.t.get(*mid).filter(|m| !m.status.is_closed()) {
                    let side = [&m.a, &m.b]
                        .iter()
                        .position(|s| sh.t.entrant(s) == Some(Entrant::P(me)));
                    if let Some(side) = side {
                        out = json!({"match": mid, "side": side, "room": rooms[side], "a": sh.t.slot_label(&m.a), "b": sh.t.slot_label(&m.b)});
                    }
                }
            }
            if me.is_none() {
                if !code.is_empty() {
                    fail();
                }
                respond_json(
                    &stream,
                    "403 Forbidden",
                    &json!({"error": "Cod de participant necunoscut."}),
                );
            } else {
                respond_json(&stream, "200 OK", &out);
            }
        }
        ("POST", "/api/pads") => {
            let v: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let room = |i: usize| {
                v.get("rooms")
                    .and_then(|r| r.get(i))
                    .and_then(|r| r.as_str())
                    .unwrap_or("")
                    .to_uppercase()
            };
            let ok = |r: &str| {
                (4..=6).contains(&r.len())
                    && r.bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
            };
            let mid = v.get("match").and_then(|m| m.as_u64()).unwrap_or(0) as Mid;
            if !admin {
                respond_json(
                    &stream,
                    "403 Forbidden",
                    &json!({"error": "Este necesar codul de arbitru."}),
                );
            } else if sh.t.get(mid).is_none() || !ok(&room(0)) || !ok(&room(1)) {
                respond_json(
                    &stream,
                    "400 Bad Request",
                    &json!({"error": "Cerere invalidă."}),
                );
            } else {
                sh.pads = Some((mid, [room(0), room(1)]));
                notify(&mut sh, "data: update");
                respond_json(&stream, "200 OK", &json!({"ok": true}));
            }
        }
        ("GET", "/pad") => respond(&stream, "200 OK", html, PAD_HTML.as_bytes()),
        ("GET", "/r") => respond(&stream, "200 OK", html, SCAN_HTML.as_bytes()),
        ("GET", "/i18n.js") => respond(
            &stream,
            "200 OK",
            "text/javascript; charset=utf-8",
            I18N_JS.as_bytes(),
        ),
        ("GET", "/api/log/at") => {
            let seq = req
                .query
                .iter()
                .find(|(k, _)| k == "seq")
                .and_then(|(_, v)| v.parse::<usize>().ok())
                .unwrap_or(0);
            match seq.checked_sub(1).and_then(|i| sh.t.log.get(i)) {
                Some(e) => respond_json(&stream, "200 OK", &json!({"seq": e.seq, "hash": e.hash})),
                None => respond_json(
                    &stream,
                    "404 Not Found",
                    &json!({"error": "Intrare inexistentă în jurnal."}),
                ),
            }
        }
        ("GET", "/api/replay") => {
            let mid = req
                .query
                .iter()
                .find(|(k, _)| k == "match")
                .and_then(|(_, v)| v.parse::<Mid>().ok())
                .unwrap_or(0);
            match sh.t.get(mid).and_then(|m| m.replay.clone()) {
                Some(r) => respond_json(&stream, "200 OK", &json!({"replay": r})),
                None => respond_json(
                    &stream,
                    "404 Not Found",
                    &json!({"error": "Meciul nu are un replay depus."}),
                ),
            }
        }
        ("GET", "/lib.js") => respond(
            &stream,
            "200 OK",
            "text/javascript; charset=utf-8",
            LIB_JS.as_bytes(),
        ),
        ("GET", "/api/odds") => respond_json(&stream, "200 OK", &odds(&sh.t)),
        ("GET", "/buzunar") => respond(&stream, "200 OK", html, POCKET_HTML.as_bytes()),
        ("GET", "/pronostic") => respond(&stream, "200 OK", html, PREDICT_HTML.as_bytes()),
        ("GET", "/api/predictions") => {
            let board: Vec<Value> =
                sh.t.predict_board()
                    .into_iter()
                    .map(|(who, n, brier)| json!({"who": who, "n": n, "brier": brier}))
                    .collect();
            respond_json(
                &stream,
                "200 OK",
                &json!({"board": board, "total": sh.t.predictions.len()}),
            )
        }
        ("GET", "/api/draw") => {
            let d = &sh.t.draw;
            let names = |ids: Vec<Pid>| -> Vec<String> {
                ids.iter().map(|p| sh.t.name_of(*p).to_string()).collect()
            };
            respond_json(
                &stream,
                "200 OK",
                &json!({
                    "committed": names(d.commits.keys().copied().collect()),
                    "revealed": names(d.reveals.keys().copied().collect()),
                    "closed": d.closed,
                    "seed": d.seed,
                    "started": sh.t.started,
                }),
            )
        }
        ("GET", "/api/ghost") => {
            let mid = req
                .query
                .iter()
                .find(|(k, _)| k == "match")
                .and_then(|(_, v)| v.parse::<Mid>().ok())
                .unwrap_or(0);
            match crate::gate::ghost_info(&sh.t, mid) {
                Some(v) => respond_json(&stream, "200 OK", &v),
                None => respond_json(
                    &stream,
                    "404 Not Found",
                    &json!({"error": "Meciul nu se joacă contra unei fantome."}),
                ),
            }
        }
        ("GET", "/api/shadow") => {
            let mid = req
                .query
                .iter()
                .find(|(k, _)| k == "match")
                .and_then(|(_, v)| v.parse::<Mid>().ok())
                .unwrap_or(0);
            match crate::gate::shadow_info(&sh.t, mid) {
                Some(v) => respond_json(&stream, "200 OK", &v),
                None => respond_json(
                    &stream,
                    "404 Not Found",
                    &json!({"error": "Turneul nu este un duel cu umbra sau meciul nu există."}),
                ),
            }
        }
        ("POST", "/api/leg/start") => {
            let v: Value = serde_json::from_slice(&req.body).unwrap_or(json!({}));
            let mid = v.get("match").and_then(|m| m.as_u64()).unwrap_or(0) as Mid;
            let code = v
                .get("code")
                .and_then(|c| c.as_str())
                .unwrap_or("")
                .trim()
                .to_uppercase();
            let who =
                sh.t.participants
                    .iter()
                    .find(|p| !p.code.is_empty() && same(&p.code, &code))
                    .map(|p| (p.id, p.name.clone()));
            let Some((pid, name)) = who else {
                if !code.is_empty() {
                    fail();
                }
                respond_json(
                    &stream,
                    "403 Forbidden",
                    &json!({"error": "Cod de participant necunoscut."}),
                );
                return;
            };
            if let Err(e) = reload_if_changed(&mut sh) {
                respond_json(&stream, "409 Conflict", &json!({"error": e}));
                return;
            }
            let backup = sh.t.clone();
            match crate::gate::leg_start(&mut sh.t, mid, pid, now()) {
                Ok((tape, log)) => {
                    if !log.is_empty() {
                        sh.t.log_event(now(), &name, &log);
                        if let Err(e) = persist(&mut sh) {
                            sh.t = backup;
                            respond_json(
                                &stream,
                                "500 Internal Server Error",
                                &json!({"error": e}),
                            );
                            return;
                        }
                        notify(&mut sh, "data: update");
                    }
                    respond_json(&stream, "200 OK", &json!({"tape": tape, "name": name}));
                }
                Err(e) => respond_json(&stream, "400 Bad Request", &json!({"error": e})),
            }
        }
        ("GET", "/api/highlights") => {
            let want = req
                .query
                .iter()
                .find(|(k, _)| k == "match")
                .and_then(|(_, v)| v.parse::<Mid>().ok())
                .unwrap_or(0);
            // Fără număr: cel mai recent meci încheiat care are un replay (sau o manșă) păstrat.
            let kept =
                |m: &turnir_core::Match| m.replay.clone().or_else(|| m.shadow.leg[0].clone());
            let found = if want > 0 {
                sh.t.get(want)
            } else {
                sh.t.matches
                    .iter()
                    .rev()
                    .find(|m| kept(m).is_some() && m.status.is_closed())
            };
            let rep = found
                .and_then(|m| kept(m).map(|r| (m.id, r)))
                .and_then(|(id, r)| turnir_core::b64::decode(&r).map(|b| (id, b)))
                .and_then(|(id, b)| {
                    duel_core::replay::Replay::from_bytes(&b)
                        .ok()
                        .map(|r| (id, r))
                });
            match rep {
                Some((id, rep)) => {
                    let (st, moments) = duel_core::analysis::analyse(&rep);
                    let label =
                        sh.t.get(id)
                            .map(|m| sh.t.match_label(m))
                            .unwrap_or_default();
                    let ms: Vec<Value> = moments
                        .iter()
                        .take(5)
                        .map(|m| {
                            let sec = m.frame / 60;
                            json!({"frame": m.frame, "time": format!("{}:{:02}", sec / 60, sec % 60), "what": m.kind.label(), "player": rep.names[(m.player & 1) as usize]})
                        })
                        .collect();
                    respond_json(
                        &stream,
                        "200 OK",
                        &json!({
                            "match": id, "label": label, "names": rep.names, "moments": ms,
                            "sides": sh.t.get(id).map(|m| [sh.t.slot_label(&m.a), sh.t.slot_label(&m.b)]),
                            "score": sh.t.get(id).and_then(|m| m.score),
                            "accuracy": [st.accuracy(0), st.accuracy(1)],
                            "dodges": st.dodges,
                        }),
                    );
                }
                None => respond_json(
                    &stream,
                    "404 Not Found",
                    &json!({"error": "Niciun meci cu replay."}),
                ),
            }
        }
        ("GET", "/api/live") => {
            let q = |k: &str| {
                req.query
                    .iter()
                    .find(|(x, _)| x == k)
                    .and_then(|(_, v)| v.parse::<usize>().ok())
                    .unwrap_or(0)
            };
            let mid = q("match") as Mid;
            let done =
                sh.t.get(mid)
                    .map(|m| m.status.is_closed() || m.replay.is_some())
                    .unwrap_or(false);
            match sh.live.get(&mid) {
                Some((cfg, inputs)) => {
                    let from = (q("from") * 2).min(inputs.len());
                    let end = (from + 2 * 8192).min(inputs.len());
                    respond_json(
                        &stream,
                        "200 OK",
                        &json!({"cfg": cfg, "inputs": turnir_core::b64::encode(&inputs[from..end]), "total": inputs.len() / 2, "done": done}),
                    );
                }
                None => respond_json(
                    &stream,
                    "200 OK",
                    &json!({"cfg": null, "inputs": "", "total": 0, "done": done}),
                ),
            }
        }
        ("POST", "/api/live/push") => {
            let v: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let mid = v.get("match").and_then(|m| m.as_u64()).unwrap_or(0) as Mid;
            // Doar un jucător al meciului (cu codul lui) sau arbitrul poate alimenta transmisia.
            let code = v
                .get("code")
                .and_then(|c| c.as_str())
                .unwrap_or("")
                .trim()
                .to_uppercase();
            let who =
                sh.t.participants
                    .iter()
                    .find(|p| !p.code.is_empty() && same(&p.code, &code))
                    .map(|p| p.id);
            let plays = sh.t.get(mid).map(|m| {
                let e =
                    |s| matches!((sh.t.entrant(s), who), (Some(Entrant::P(x)), Some(w)) if x == w);
                e(&m.a) || e(&m.b)
            });
            if plays.is_none() || !(admin || plays == Some(true)) {
                // Se numără doar un cod greșit, nu lipsa lui (pagina jocului transmite și fără cod).
                if !code.is_empty() && who.is_none() {
                    fail();
                }
                respond_json(
                    &stream,
                    "403 Forbidden",
                    &json!({"error": "Doar jucătorii meciului îl pot transmite."}),
                );
                return;
            }
            let from = v.get("from").and_then(|f| f.as_u64()).unwrap_or(0) as usize;
            let add = v
                .get("inputs")
                .and_then(|i| i.as_str())
                .and_then(turnir_core::b64::decode)
                .unwrap_or_default();
            if from == 0
                && v.get("cfg").map(|c| c.is_object()).unwrap_or(false)
                && sh.live.len() < 256
            {
                // Un meci nou (sau reluat) înlocuiește transmisia veche.
                sh.live.insert(mid, (v["cfg"].clone(), Vec::new()));
            }
            let total = match sh.live.get_mut(&mid) {
                Some((_, inputs)) => {
                    // Se acceptă doar continuarea exactă; restul e duplicat.
                    if from * 2 == inputs.len() && inputs.len() + add.len() <= MAX_LIVE * 2 {
                        inputs.extend_from_slice(&add[..add.len() & !1]);
                    }
                    inputs.len() / 2
                }
                None => 0,
            };
            respond_json(&stream, "200 OK", &json!({"ok": true, "total": total}));
        }
        ("GET", "/duel") => respond(&stream, "200 OK", html, DUEL_HTML.as_bytes()),
        ("GET", "/api/duel/offer") | ("GET", "/api/duel/answer") => {
            let room = req
                .query
                .iter()
                .find(|(k, _)| k == "room")
                .map(|(_, v)| v.to_uppercase())
                .unwrap_or_default();
            let t = now();
            sh.rooms.retain(|_, r| t.saturating_sub(r.2) < ROOM_TTL);
            let found = if req.path.ends_with("offer") {
                sh.rooms.get(&room).map(|r| r.0.clone())
            } else {
                // După predarea răspunsului, camera mai trăiește un minut: dacă legătura
                // directă nu reușește, cele două părți trec pe releu, care o ține în viață.
                match sh.rooms.get_mut(&room).map(|r| (r.1.clone(), r)) {
                    Some((Some(a), r)) => {
                        r.2 = r.2.min(t.saturating_sub(ROOM_TTL - 60));
                        Some(a)
                    }
                    // Camera există, dar adversarul nu a intrat încă.
                    Some((None, _)) => {
                        respond_json(&stream, "200 OK", &json!({"sdp": null}));
                        return;
                    }
                    None => None,
                }
            };
            match found {
                Some(sdp) => respond_json(&stream, "200 OK", &json!({"sdp": sdp})),
                None => respond_json(
                    &stream,
                    "404 Not Found",
                    &json!({"error": "Cod de meci necunoscut sau expirat.", "duel": true}),
                ),
            }
        }
        ("POST", "/api/duel/relay") => {
            // Releu: fiecare parte își lasă mesajele pentru cealaltă și le ia pe ale ei.
            // Serverul nu le interpretează; meciul rămâne verificabil din replay.
            let v: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let room = v
                .get("room")
                .and_then(|r| r.as_str())
                .unwrap_or("")
                .to_uppercase();
            let side = v.get("side").and_then(|x| x.as_u64()).unwrap_or(9) as usize;
            let t = now();
            sh.rooms.retain(|_, r| t.saturating_sub(r.2) < ROOM_TTL);
            let known: Vec<String> = sh
                .relay
                .keys()
                .filter(|k| !sh.rooms.contains_key(*k))
                .cloned()
                .collect();
            for k in known {
                sh.relay.remove(&k);
            }
            let Some(entry) = sh.rooms.get_mut(&room).filter(|_| side < 2) else {
                respond_json(
                    &stream,
                    "404 Not Found",
                    &json!({"error": "Meciul nu mai există pe server."}),
                );
                return;
            };
            // Camera rămâne în viață cât timp meciul trece prin releu.
            entry.2 = t;
            let boxes = sh.relay.entry(room).or_default();
            if let Some(msgs) = v.get("msgs").and_then(|m| m.as_array()) {
                for m in msgs.iter().take(RELAY_BATCH) {
                    if let Some(text) = m.as_str() {
                        if text.len() <= RELAY_MSG && boxes[1 - side].len() < RELAY_QUEUE {
                            boxes[1 - side].push(text.to_string());
                        }
                    }
                }
            }
            let mine: Vec<String> = std::mem::take(&mut boxes[side]);
            respond_json(&stream, "200 OK", &json!({"msgs": mine}));
        }
        ("POST", "/api/duel/offer") | ("POST", "/api/duel/answer") => {
            let v: Value = serde_json::from_slice(&req.body).unwrap_or(Value::Null);
            let room = v
                .get("room")
                .and_then(|r| r.as_str())
                .unwrap_or("")
                .to_uppercase();
            let sdp = v.get("sdp").and_then(|r| r.as_str()).unwrap_or("");
            let ok_room = (4..=6).contains(&room.len())
                && room
                    .bytes()
                    .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit());
            if !ok_room || sdp.is_empty() || sdp.len() > MAX_SDP {
                respond_json(
                    &stream,
                    "400 Bad Request",
                    &json!({"error": "Cerere invalidă."}),
                );
                return;
            }
            let t = now();
            sh.rooms.retain(|_, r| t.saturating_sub(r.2) < ROOM_TTL);
            let result = if req.path.ends_with("offer") {
                if sh.rooms.contains_key(&room) {
                    Err("Codul este deja folosit; încearcă din nou.")
                } else if sh.rooms.len() >= MAX_ROOMS {
                    Err("Prea multe meciuri în așteptare; încearcă mai târziu.")
                } else {
                    sh.rooms.insert(room, (sdp.to_string(), None, t));
                    Ok(())
                }
            } else {
                match sh.rooms.get_mut(&room) {
                    Some(r) if r.1.is_none() => {
                        r.1 = Some(sdp.to_string());
                        Ok(())
                    }
                    Some(_) => Err("Altcineva a intrat deja în acest meci."),
                    None => Err("Cod de meci necunoscut sau expirat."),
                }
            };
            match result {
                Ok(()) => respond_json(&stream, "200 OK", &json!({"ok": true})),
                Err(e) => respond_json(&stream, "400 Bad Request", &json!({"error": e})),
            }
        }
        ("GET", "/overlay") => respond(&stream, "200 OK", html, OVERLAY_HTML.as_bytes()),
        ("GET", "/pagina") => respond(
            &stream,
            "200 OK",
            html,
            turnir_core::html::export(&sh.t).as_bytes(),
        ),
        ("GET", "/api/state") => respond_json(&stream, "200 OK", &view(&sh.t)),
        ("GET", "/api/log") => {
            let entries: Vec<Value> = sh
                .t
                .log
                .iter()
                .rev()
                .take(200)
                .map(|e| json!({"seq": e.seq, "time": journal::format_time(e.time), "actor": e.actor, "action": e.action, "hash": e.hash}))
                .collect();
            respond_json(
                &stream,
                "200 OK",
                &json!({"ok": sh.t.verify_log().is_ok(), "head": sh.t.log_head(), "entries": entries}),
            );
        }
        ("GET", "/api/auth") => respond_json(&stream, "200 OK", &json!({"admin": admin})),
        ("GET", "/api/codes") => {
            if !admin {
                respond_json(
                    &stream,
                    "403 Forbidden",
                    &json!({"error": "Este necesar codul de arbitru."}),
                );
                return;
            }
            let rows: Vec<Value> =
                sh.t.participants
                    .iter()
                    .map(|p| json!({"name": p.name, "code": p.code}))
                    .collect();
            respond_json(&stream, "200 OK", &json!(rows));
        }
        ("GET", "/api/me") => {
            let code = req
                .query
                .iter()
                .find(|(k, _)| k == "code")
                .map(|(_, v)| v.trim().to_uppercase())
                .unwrap_or_default();
            match sh
                .t
                .participants
                .iter()
                .find(|p| !p.code.is_empty() && same(&p.code, &code))
            {
                Some(p) => respond_json(&stream, "200 OK", &json!({"id": p.id, "name": p.name})),
                None => {
                    if !code.is_empty() {
                        fail();
                    }
                    respond_json(
                        &stream,
                        "403 Forbidden",
                        &json!({"error": "Cod de participant necunoscut."}),
                    )
                }
            }
        }
        ("GET", "/api/events") => {
            if sh.clients.len() >= MAX_CLIENTS {
                respond(
                    &stream,
                    "503 Service Unavailable",
                    "text/plain; charset=utf-8",
                    b"Prea multe conexiuni.",
                );
                return;
            }
            let mut s = stream;
            let _ = s.set_write_timeout(Some(Duration::from_millis(300)));
            let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nX-Accel-Buffering: no\r\nConnection: keep-alive\r\n\r\nretry: 2000\n\ndata: hello\n\n";
            if s.write_all(head.as_bytes()).and_then(|_| s.flush()).is_ok() {
                sh.clients.push(s);
            }
        }
        ("POST", p) if p.starts_with("/api/") => {
            let v: Value = if req.body.is_empty() {
                json!({})
            } else {
                match serde_json::from_slice(&req.body) {
                    Ok(v) => v,
                    Err(_) => {
                        respond_json(
                            &stream,
                            "400 Bad Request",
                            &json!({"error": "JSON invalid."}),
                        );
                        return;
                    }
                }
            };
            if let Err(e) = reload_if_changed(&mut sh) {
                respond_json(&stream, "409 Conflict", &json!({"error": e}));
                return;
            }
            let backup = sh.t.clone();
            match action(&mut sh, p, admin, &v) {
                Ok((actor, what)) => {
                    if !what.is_empty() {
                        sh.t.log_event(now(), &actor, &what);
                    }
                    if let Err(e) = persist(&mut sh) {
                        sh.t = backup;
                        respond_json(&stream, "500 Internal Server Error", &json!({"error": e}));
                        return;
                    }
                    notify(&mut sh, "data: update");
                    respond_json(&stream, "200 OK", &json!({"ok": true}));
                }
                Err((code, e)) => {
                    sh.t = backup;
                    fail();
                    let status = match code {
                        403 => "403 Forbidden",
                        404 => "404 Not Found",
                        _ => "400 Bad Request",
                    };
                    respond_json(&stream, status, &json!({"error": e}));
                }
            }
        }
        _ => respond(
            &stream,
            "404 Not Found",
            "text/plain; charset=utf-8",
            "Pagină inexistentă.".as_bytes(),
        ),
    }
}

pub fn serve(
    path: &str,
    bind: &str,
    port: u16,
    token: Option<String>,
    ice: Vec<String>,
) -> Result<(), String> {
    let lock = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(format!("{path}.lock"))
        .map_err(|e| format!("Nu pot crea „{path}.lock”: {e}"))?;
    if lock.try_lock().is_err() {
        return Err(format!("Alt „turnir serve” rulează deja pe „{path}”."));
    }
    SERVING.store(true, std::sync::atomic::Ordering::Relaxed);
    let _lock = lock; // ținut până la oprirea serverului
    let mut t = crate::load(path)?;
    if ensure_codes(&mut t) {
        crate::save(path, &mut t)?;
    }
    let token = token.unwrap_or_else(|| random_string(20, b"abcdefghijkmnpqrstuvwxyz23456789"));
    let listener = TcpListener::bind((bind, port))
        .map_err(|e| format!("Nu pot asculta pe {bind}:{port}: {e}"))?;
    let lan = lan_ip();
    let shown = if bind == "0.0.0.0" {
        lan.as_deref().unwrap_or("<adresa-acestui-calculator>")
    } else {
        bind
    };
    println!("TURNIR rulează pentru „{}”.", t.name);
    println!("  Arbitru:   http://{shown}:{port}/?token={token}");
    println!("  Jucători:  http://{shown}:{port}/joc   (fiecare cu codul personal)");
    println!("  DUEL:      http://{shown}:{port}/duel   (joc în browser, inclusiv în rețea)");
    println!("  Ecran mare: http://{shown}:{port}/duel?screen=1&token={token}   (telefoanele devin manete)");
    println!("  Arhivă:    http://{shown}:{port}/arhiva   (turneul-fișier, de salvat la final)");
    println!("  Public:    http://{shown}:{port}/pagina");
    println!(
        "  Overlay:   http://{shown}:{port}/overlay?view=scoreboard | standings | bracket | ticker"
    );
    if bind != "127.0.0.1" && bind != "localhost" {
        println!("Atenție: serverul este vizibil în rețea și nu folosește HTTPS; păstrează linkul de arbitru doar pentru tine.");
    }
    println!("Oprire: Ctrl+C.");
    let shared = Arc::new(Mutex::new(Shared {
        path: path.to_string(),
        disk: std::fs::read_to_string(path).ok(),
        t,
        token,
        clients: Vec::new(),
        rooms: std::collections::HashMap::new(),
        relay: std::collections::HashMap::new(),
        live: std::collections::HashMap::new(),
        ice,
        pads: None,
    }));
    let hb = Arc::clone(&shared);
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_secs(15));
        let mut sh = match hb.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        notify(&mut sh, ": ping");
    });
    for stream in listener.incoming().flatten() {
        let Some(ip) = stream.peer_addr().ok().map(|a| a.ip()) else {
            continue;
        };
        let Some(slot) = ConnSlot::take(ip) else {
            let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));
            respond(
                &stream,
                "503 Service Unavailable",
                "text/plain; charset=utf-8",
                "Prea multe conexiuni.".as_bytes(),
            );
            continue;
        };
        let sh = Arc::clone(&shared);
        std::thread::spawn(move || {
            let _slot = slot;
            handle(stream, &sh);
        });
    }
    Ok(())
}
