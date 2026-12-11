//! Indicii de meci aranjat sau abandonat, citite din replay-urile păstrate în turneu.
//! Nu sunt verdicte: arată ce se vede în intrările jucătorilor (stat pe loc, nicio tragere,
//! aceeași apăsare ținută, intrări identice la ambii), iar arbitrul decide.

use duel_core::analysis::analyse;
use duel_core::replay::Replay;
use turnir_core::{b64, Mid, Tournament};

#[derive(Debug, Clone, PartialEq)]
pub struct Finding {
    pub mid: Mid,
    /// Jucătorul vizat (0 = A, 1 = B); `None` pentru meci în ansamblu.
    pub side: Option<usize>,
    pub code: &'static str,
    pub detail: String,
}

const CONTROLS: u8 = 63;

pub fn audit_replay(rep: &Replay, mid: Mid) -> Vec<Finding> {
    let n = rep.inputs.len();
    let mut out = Vec::new();
    if n == 0 {
        return out;
    }
    let (st, _) = analyse(rep);
    let mut idle = [0usize; 2];
    let mut changes = [0usize; 2];
    let mut same = 0usize;
    for (i, f) in rep.inputs.iter().enumerate() {
        for p in 0..2 {
            if f[p] & CONTROLS == 0 {
                idle[p] += 1;
            }
            if i > 0 && f[p] != rep.inputs[i - 1][p] {
                changes[p] += 1;
            }
        }
        if f[0] & CONTROLS != 0 && f[0] & CONTROLS == f[1] & CONTROLS {
            same += 1;
        }
    }
    if n < 180 {
        out.push(Finding {
            mid,
            side: None,
            code: "scurt",
            detail: format!("meciul are doar {n} cadre (sub 3 secunde)"),
        });
    }
    for p in 0..2 {
        let pct = idle[p] * 100 / n;
        if n >= 600 && pct >= 85 {
            out.push(Finding {
                mid,
                side: Some(p),
                code: "pasiv",
                detail: format!("nu apasă nimic în {pct}% din cadre"),
            });
        } else if n >= 900 && changes[p] < n / 200 {
            out.push(Finding {
                mid,
                side: Some(p),
                code: "monoton",
                detail: format!(
                    "își schimbă apăsarea de doar {} ori în {n} cadre",
                    changes[p]
                ),
            });
        }
        if n >= 900 && st.shots[p] == 0 && st.shots[1 - p] > 0 {
            out.push(Finding {
                mid,
                side: Some(p),
                code: "fără trageri",
                detail: format!(
                    "nicio tragere, în timp ce adversarul a tras de {} ori",
                    st.shots[1 - p]
                ),
            });
        }
    }
    if n >= 300 && same * 100 / n >= 70 {
        out.push(Finding {
            mid,
            side: None,
            code: "oglindă",
            detail: format!(
                "intrările celor doi sunt identice în {}% din cadre",
                same * 100 / n
            ),
        });
    }
    out
}

pub struct Report {
    pub checked: usize,
    pub without_replay: usize,
    pub findings: Vec<Finding>,
}

pub fn audit_tournament(t: &Tournament) -> Report {
    let (mut checked, mut without) = (0, 0);
    let mut findings = Vec::new();
    for m in &t.matches {
        if !m.status.is_closed() || m.winner.is_none() {
            continue;
        }
        let rep = m
            .replay
            .as_deref()
            .and_then(b64::decode)
            .and_then(|b| Replay::from_bytes(&b).ok());
        match rep {
            Some(r) => {
                checked += 1;
                findings.extend(audit_replay(&r, m.id));
            }
            None => without += 1,
        }
    }
    Report {
        checked,
        without_replay: without,
        findings,
    }
}

pub fn print(t: &Tournament, r: &Report) {
    println!(
        "{} meciuri cu replay verificate; {} fără replay (scor raportat de oameni, nu se pot examina).",
        r.checked, r.without_replay
    );
    if r.findings.is_empty() {
        println!("Nicio abatere: niciun meci nu arată a abandon sau a meci aranjat.");
        return;
    }
    for f in &r.findings {
        let who = match (f.side, t.get(f.mid)) {
            (Some(p), Some(m)) => {
                let e = if p == 0 { &m.a } else { &m.b };
                t.entrant(e)
                    .map(|e| match e {
                        turnir_core::Entrant::P(id) => t.name_of(id).to_string(),
                        _ => "—".into(),
                    })
                    .unwrap_or_default()
            }
            _ => "meciul".into(),
        };
        println!("  M{:<3} {:<14} {}: {}", f.mid, f.code, who, f.detail);
    }
    println!("Acestea sunt indicii, nu verdicte: arbitrul poate cere jucarea din nou a meciului.");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rep(inputs: Vec<[u8; 2]>) -> Replay {
        Replay::record(7, 5, ["A".into(), "B".into()], inputs)
    }

    #[test]
    fn idle_player_is_flagged() {
        let inputs: Vec<[u8; 2]> = (0..1200)
            .map(|i| [if i % 7 < 3 { 8 | 16 } else { 4 | 16 }, 0])
            .collect();
        let f = audit_replay(&rep(inputs), 1);
        assert!(
            f.iter().any(|x| x.code == "pasiv" && x.side == Some(1)),
            "{f:?}"
        );
        assert!(!f.iter().any(|x| x.side == Some(0) && x.code == "pasiv"));
    }

    #[test]
    fn active_play_is_clean() {
        let inputs: Vec<[u8; 2]> = (0..1200u32)
            .map(|i| {
                let a = [1u8, 2, 4, 8][(i / 13 % 4) as usize] | if i % 5 == 0 { 16 } else { 0 };
                let b = [8u8, 4, 2, 1][(i / 11 % 4) as usize] | if i % 7 == 0 { 16 } else { 0 };
                [a, b]
            })
            .collect();
        let f = audit_replay(&rep(inputs), 1);
        assert!(f.is_empty(), "{f:?}");
    }

    #[test]
    fn mirrored_inputs_and_held_keys_are_flagged() {
        let mirror: Vec<[u8; 2]> = (0..1200u32)
            .map(|i| {
                let a = [1u8, 2, 4, 8][(i / 9 % 4) as usize] | 16;
                [a, a]
            })
            .collect();
        assert!(audit_replay(&rep(mirror), 1)
            .iter()
            .any(|x| x.code == "oglindă"));
        let held: Vec<[u8; 2]> = (0..1200u32)
            .map(|i| [[1u8, 2, 4, 8][(i / 9 % 4) as usize], 8 | 16])
            .collect();
        assert!(audit_replay(&rep(held), 1)
            .iter()
            .any(|x| x.code == "monoton" && x.side == Some(1)));
    }

    #[test]
    fn very_short_match_is_flagged() {
        let f = audit_replay(&rep(vec![[16, 0]; 100]), 3);
        assert!(f.iter().any(|x| x.code == "scurt"));
    }
}
