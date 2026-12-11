//! Turneul-fișier și trofeul verificabil.
//!
//! Arhiva este pagina DUEL (jocul inclus) cu tot turneul înăuntru: starea,
//! jurnalul și replay-urile. Oricine o deschide poate revedea fiecare meci și îl
//! poate reverifica prin resimulare, fără server și fără internet.

use crate::{gate, server};
use serde_json::{json, Value};
use turnir_core::standings::{standings, Standings};
use turnir_core::{journal, Entrant, Pid, Status, Tournament};

fn champion(t: &Tournament) -> Option<Pid> {
    if !t.is_complete() {
        return None;
    }
    match standings(t) {
        Standings::Table(rows) => rows.first().map(|r| r.id),
        Standings::Placement(rows) | Standings::Groups { playoff: rows, .. } => {
            rows.iter().find(|(p, _)| *p == Some(1)).map(|(_, id)| *id)
        }
    }
}

/// Trofeul: campionul, amprenta jurnalului și drumul lui prin turneu.
pub fn trophy(t: &Tournament) -> Result<Value, String> {
    let champ = champion(t).ok_or("Turneul nu este încheiat sau nu are un campion.")?;
    let me = Some(Entrant::P(champ));
    let mut path = Vec::new();
    for m in t.matches.iter().filter(|m| m.status == Status::Confirmed) {
        let (ea, eb) = (t.entrant(&m.a), t.entrant(&m.b));
        if ea != me && eb != me {
            continue;
        }
        let (Some((sa, sb)), Some(Entrant::P(opp))) = (m.score, if ea == me { eb } else { ea })
        else {
            continue;
        };
        let score = if ea == me { [sa, sb] } else { [sb, sa] };
        let sum = gate::stored(t, m.id)
            .and_then(|b| duel_core::replay::Replay::from_bytes(&b).ok())
            .and_then(|r| r.verify().ok())
            .map(|v| format!("{:016x}", v.sum));
        path.push(json!({"match": m.id, "label": t.match_label(m), "opponent": t.name_of(opp), "score": score, "replay_sum": sum}));
    }
    Ok(json!({
        "kind": "trofeu-turnir",
        "tournament": t.name,
        "game": t.game,
        "format": t.format.label(),
        "champion": t.name_of(champ),
        "log_len": t.log.len(),
        "log_head": t.log_head(),
        "path": path,
    }))
}

/// Datele arhivei: starea publică, jurnalul întreg, replay-urile și trofeul.
pub fn data(t: &Tournament) -> Value {
    let log: Vec<Value> = t
        .log
        .iter()
        .map(|e| json!({"seq": e.seq, "time": e.time, "when": journal::format_time(e.time), "actor": e.actor, "action": e.action, "prev": e.prev, "hash": e.hash}))
        .collect();
    let mut replays = serde_json::Map::new();
    for m in &t.matches {
        if let Some(r) = &m.replay {
            replays.insert(m.id.to_string(), json!(r));
        }
    }
    // Duelul cu umbra: manșele sunt replay-uri obișnuite, sub cheile „<meci>a” și „<meci>b”.
    for m in &t.matches {
        for (i, tag) in ["a", "b"].iter().enumerate() {
            if let Some(r) = &m.shadow.leg[i] {
                replays.insert(format!("{}{tag}", m.id), json!(r));
            }
            if let Some(r) = &m.shadow.tape[i] {
                replays.insert(format!("{}t{tag}", m.id), json!(r));
            }
        }
    }
    json!({"state": server::view(t), "log": log, "replays": replays, "trophy": trophy(t).ok()})
}

/// Construiește arhiva dintr-o pagină DUEL care conține marcajul `/*ARCHIVE*/null`.
pub fn build(t: &Tournament, page: &str) -> Result<String, String> {
    const MARK: &str = "/*ARCHIVE*/null";
    if page.matches(MARK).count() != 1 {
        return Err(
            "Pagina DUEL nu conține marcajul de arhivă; reconstruiește-o cu scripts/build-web.sh."
                .into(),
        );
    }
    // „<” scăpat, ca niciun nume din turneu să nu poată închide eticheta <script>.
    let json = data(t).to_string().replace('<', "\\u003c");
    Ok(page.replacen(MARK, &json, 1))
}
