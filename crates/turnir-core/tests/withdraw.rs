//! Retragerea și descalificarea după start.

use turnir_core::*;

fn make(format: Format, n: u32) -> Tournament {
    let mut t = Tournament::new("Test", "Joc generic", 1, format);
    t.best_of = Some(3);
    for i in 1..=n {
        t.add(&format!("J{i}"), None, None).unwrap();
    }
    t.start().unwrap();
    t
}

fn open(t: &Tournament) -> Vec<(Mid, Pid, Pid)> {
    t.matches
        .iter()
        .filter(|m| !m.status.is_closed())
        .filter_map(|m| match (t.entrant(&m.a), t.entrant(&m.b)) {
            (Some(Entrant::P(x)), Some(Entrant::P(y))) => Some((m.id, x, y)),
            _ => None,
        })
        .collect()
}

#[test]
fn before_start_is_refused() {
    let mut t = Tournament::new("T", "J", 1, Format::SingleElim);
    let a = t.add("A", None, None).unwrap();
    assert!(t.withdraw(a).is_err());
}

#[test]
fn elimination_forfeits_current_and_future_matches() {
    let mut t = make(Format::SingleElim, 4);
    let (mid, x, y) = open(&t)[0];
    t.withdraw(x).unwrap();
    let m = t.get(mid).unwrap();
    assert_eq!(m.status, Status::Confirmed);
    assert_eq!(m.score.map(|s| s.0.max(s.1)), Some(2));
    assert_eq!(m.winner, Some(Entrant::P(y)));
    // al doilea retras: nu poate fi retras de două ori
    assert!(t.withdraw(x).is_err());
    // finala: câștigătorul celuilalt semifinal întâlnește pe y; dacă y se retrage, pierde la masa verde
    let (m2, p, q) = open(&t)[0];
    t.report(m2, p, (2, 0)).unwrap();
    t.report(m2, q, (2, 0)).unwrap();
    let fin = open(&t);
    assert_eq!(fin.len(), 1);
    t.withdraw(y).unwrap();
    assert!(t.is_complete());
    assert_eq!(
        t.get(fin[0].0).unwrap().winner,
        Some(Entrant::P(fin[0].1 + fin[0].2 - y))
    );
}

#[test]
fn round_robin_forfeits_all_remaining_games() {
    let mut t = make(Format::RoundRobin, 4);
    let first = open(&t)[0].1;
    t.withdraw(first).unwrap();
    for m in &t.matches {
        if t.entrant(&m.a) == Some(Entrant::P(first)) || t.entrant(&m.b) == Some(Entrant::P(first))
        {
            assert_eq!(m.status, Status::Confirmed, "M{}", m.id);
            assert_eq!(m.loser, Some(Entrant::P(first)));
        }
    }
    let rows = standings::table(&t);
    assert_eq!(rows.last().unwrap().id, first);
}

#[test]
fn withdrawal_replays_and_verifies() {
    let mut t = make(Format::SingleElim, 8);
    let (mid, x, y) = open(&t)[0];
    t.report(mid, x, (2, 1)).unwrap();
    t.report(mid, y, (2, 1)).unwrap();
    let w = open(&t)[0].1;
    t.withdraw(w).unwrap();
    assert_eq!(t.verify_ops().unwrap(), Some(t.ops.len()));
    let r = t.replay_ops().unwrap();
    assert_eq!(r.withdrawn, t.withdrawn);
    assert_eq!(r.matches.len(), t.matches.len());
}

#[test]
fn nobody_withdraws_after_completion() {
    let mut t = make(Format::SingleElim, 2);
    let (mid, x, y) = open(&t)[0];
    t.withdraw(x).unwrap();
    assert!(t.is_complete());
    assert!(t.withdraw(y).is_err());
    let _ = mid;
}

#[test]
fn crafted_structure_is_refused() {
    let mut t = make(Format::SingleElim, 4);
    assert!(t.check_structure().is_ok());
    t.matches[0].round = u32::MAX;
    assert!(t.check_structure().is_err());
    let mut t = make(Format::SingleElim, 4);
    t.matches[0].id = 999;
    assert!(t.check_structure().is_err());
    let mut t = make(Format::SingleElim, 4);
    t.matches[0].group = u32::MAX;
    assert!(t.check_structure().is_err());
}
