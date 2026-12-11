//! Probe pentru funcțiile din 0.10.

use turnir_core::engine::TIEBREAK;
use turnir_core::extras::{bid_commitment, draw_commitment, prediction_commitment};
use turnir_core::*;

fn make(format: Format, n: u32) -> Tournament {
    let mut t = Tournament::new("Test", "Joc generic", 1, format);
    t.best_of = Some(3);
    for i in 1..=n {
        t.add(&format!("J{i}"), None, None).unwrap();
    }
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

/// Joacă tot turneul; scorul depinde de numerele participanților, ca să fie variat.
fn play_out(t: &mut Tournament) {
    for _ in 0..200 {
        let o = open(t);
        if o.is_empty() {
            match t.next_round() {
                Ok(r) if r == TIEBREAK || !t.is_complete() => continue,
                _ => break,
            }
        }
        for (mid, x, y) in o {
            let s = if (x * 7 + y * 3 + mid) % 3 == 0 {
                (1, 2)
            } else {
                (2, (x + y) % 2)
            };
            // Jumătate prin raportare din două părți, jumătate prin decizia arbitrului.
            if mid % 2 == 0 {
                t.report(mid, x, s).unwrap();
                t.report(mid, y, s).unwrap();
            } else {
                t.resolve(mid, s).unwrap();
            }
        }
    }
}

#[test]
fn tournament_is_the_replay_of_its_operations() {
    for format in [
        Format::SingleElim,
        Format::DoubleElim,
        Format::RoundRobin,
        Format::Swiss,
        Format::Groups,
    ] {
        let mut t = make(format, 7);
        if format == Format::Groups {
            t.groups = 2;
            t.advance = 2;
        }
        t.start().unwrap();
        play_out(&mut t);
        // O redeschidere și o nouă decizie fac și ele parte din istorie.
        if let Some(m) = t
            .matches
            .iter()
            .rev()
            .find(|m| m.status == Status::Confirmed)
            .map(|m| m.id)
        {
            if t.reopen(m).is_ok() {
                t.resolve(m, (2, 0)).unwrap();
            }
        }
        let n = t
            .verify_ops()
            .unwrap_or_else(|e| panic!("{format:?}: {e}"))
            .unwrap();
        assert_eq!(n, t.ops.len());
        assert!(n > 10);
        // Un scor schimbat direct în fișier este prins.
        let mut forged = t.clone();
        let k = forged
            .matches
            .iter()
            .position(|m| m.status == Status::Confirmed)
            .unwrap();
        let s = forged.matches[k].score.unwrap();
        forged.matches[k].score = Some((s.1, s.0));
        assert!(forged.verify_ops().is_err(), "{format:?}");
        // La fel un cap de serie mutat sau o operație ștearsă.
        let mut forged = t.clone();
        forged.participants[0].seed = 99;
        assert!(forged.verify_ops().is_err());
        let mut forged = t.clone();
        forged.ops.pop();
        assert!(forged.verify_ops().is_err());
        assert_ne!(forged.ops_head(), t.ops_head());
    }
    // Un fișier fără operații (versiune veche) nu poate fi verificat, dar nu e o eroare.
    let mut old = make(Format::SingleElim, 4);
    old.start().unwrap();
    old.ops.clear();
    assert_eq!(old.verify_ops(), Ok(None));
}

#[test]
fn signature_covers_operations() {
    let mut t = make(Format::SingleElim, 4);
    t.start().unwrap();
    t.log_event(1, "arbitru", "start");
    t.seal(&[3u8; 32]).unwrap();
    assert_eq!(t.verify_seal(), Ok(Some(1)));
    // O operație adăugată pe ascuns, fără o nouă semnătură, strică semnătura.
    t.ops.push(Op::Resolve {
        mid: 1,
        score: (2, 0),
    });
    assert!(t.verify_seal().is_err());
}

#[test]
fn draw_by_all_participants() {
    let mut t = make(Format::SingleElim, 6);
    let nonces = ["mar", "pară", "prună", "gutuie", "vișină"];
    for (i, n) in nonces.iter().enumerate() {
        let pid = i as Pid + 1;
        t.draw_commit(pid, &draw_commitment(&format!("J{pid}"), n))
            .unwrap();
    }
    assert!(
        t.draw_reveal(1, "mar").is_err(),
        "dezvăluire înainte de închidere"
    );
    assert!(t.draw_commit(1, "nu-e-amprentă").is_err());
    assert_eq!(t.draw_close(), Ok(5));
    assert!(
        t.draw_commit(6, &draw_commitment("J6", "x")).is_err(),
        "depunere după închidere"
    );
    assert!(t.start().is_err(), "startul așteaptă tragerea");
    assert!(t.draw_reveal(2, "mar").is_err(), "cuvânt greșit");
    for (i, n) in nonces.iter().enumerate().take(4) {
        t.draw_reveal(i as Pid + 1, n).unwrap();
    }
    assert_eq!(t.draw_missing(), vec![5]);
    assert!(t.draw_apply(false).unwrap_err().contains("J5"));
    t.draw_reveal(5, "vișină").unwrap();
    let seed = t.draw_apply(false).unwrap();
    assert_eq!(seed.len(), 64);
    let order: Vec<u32> = t.participants.iter().map(|p| p.seed).collect();
    let mut sorted = order.clone();
    sorted.sort();
    assert_eq!(sorted, vec![1, 2, 3, 4, 5, 6]);
    t.start().unwrap();
    assert_eq!(t.draw_verify(), Ok(Some(5)));
    assert!(t.verify_ops().unwrap().is_some());
    // Alt cuvânt de la un singur participant schimbă sămânța.
    let mut other = make(Format::SingleElim, 6);
    for (i, n) in ["mar", "pară", "prună", "gutuie", "caisă"]
        .iter()
        .enumerate()
    {
        let pid = i as Pid + 1;
        other
            .draw_commit(pid, &draw_commitment(&format!("J{pid}"), n))
            .unwrap();
    }
    other.draw_close().unwrap();
    for (i, n) in ["mar", "pară", "prună", "gutuie", "caisă"]
        .iter()
        .enumerate()
    {
        other.draw_reveal(i as Pid + 1, n).unwrap();
    }
    assert_ne!(other.draw_apply(false).unwrap(), seed);
    // Capi de serie schimbați de mână după tragere sunt prinși.
    let mut forged = t.clone();
    let (a, b) = (forged.participants[0].seed, forged.participants[1].seed);
    forged.participants[0].seed = b;
    forged.participants[1].seed = a;
    assert!(forged.draw_verify().is_err());
    // Cineva care nu dezvăluie poate fi lăsat pe dinafară, la vedere.
    let mut d = make(Format::SingleElim, 3);
    d.draw_commit(1, &draw_commitment("J1", "a")).unwrap();
    d.draw_commit(2, &draw_commitment("J2", "b")).unwrap();
    d.draw_close().unwrap();
    d.draw_reveal(1, "a").unwrap();
    assert!(d.draw_apply(false).is_err());
    d.draw_apply(true).unwrap();
    d.start().unwrap();
    assert_eq!(d.draw_verify(), Ok(Some(1)));
}

#[test]
fn absent_player_is_represented_by_a_ghost() {
    let mut t = make(Format::RoundRobin, 3);
    t.draws = false;
    t.start().unwrap();
    let (mid, x, y) = open(&t)[0];
    t.set_ghost(mid, 1).unwrap();
    // Cel prezent (x) pierde contra fantomei: primește un egal, absentul (y) tot o înfrângere.
    t.resolve(mid, (0, 2)).unwrap();
    let rows = standings::table(&t);
    let row = |p: Pid| rows.iter().find(|r| r.id == p).unwrap();
    assert_eq!((row(x).d, row(x).points), (1, t.points_draw));
    assert_eq!((row(y).l, row(y).w, row(y).points), (1, 0, 0));
    // Al doilea meci: cel prezent câștigă contra fantomei și ia toate punctele.
    let (mid2, a, b) = open(&t)[0];
    t.set_ghost(mid2, 0).unwrap();
    t.resolve(mid2, (0, 2)).unwrap();
    let rows = standings::table(&t);
    let row = |p: Pid| rows.iter().find(|r| r.id == p).unwrap();
    assert_eq!(row(b).w, 1);
    assert_eq!(row(a).points, if a == x { t.points_draw } else { 0 });
    assert!(t.verify_ops().unwrap().is_some());
    // Ratingul nu se mișcă din meciuri contra fantomei.
    assert!(rating::elo(&t, 24.0)
        .iter()
        .all(|(_, before, after)| before == after));
    // În eliminatorii nu se poate.
    let mut e = make(Format::SingleElim, 4);
    e.start().unwrap();
    assert!(e.set_ghost(1, 0).is_err());
}

#[test]
fn handicap_bids() {
    let mut t = make(Format::SingleElim, 2);
    t.start().unwrap();
    assert!(t.bid_reveal(1, 1, 2, "x").is_err(), "nimic depus");
    t.bid_commit(1, 1, &bid_commitment(2, "secret-a")).unwrap();
    assert!(
        t.bid_reveal(1, 1, 2, "secret-a").is_err(),
        "celălalt nu a depus"
    );
    t.bid_commit(1, 2, &bid_commitment(0, "secret-b")).unwrap();
    assert!(
        t.bid_commit(1, 1, &bid_commitment(0, "altul")).is_err(),
        "oferta nu se mai schimbă"
    );
    assert!(
        t.bid_reveal(1, 1, 1, "secret-a").is_err(),
        "altă ofertă decât cea depusă"
    );
    assert_eq!(t.bid_reveal(1, 1, 2, "secret-a"), Ok(None));
    assert_eq!(t.bid_reveal(1, 2, 0, "secret-b"), Ok(Some([2, 0])));
    assert!(t.bid_commit(1, 3, &bid_commitment(0, "x")).is_err());
}

#[test]
fn committed_predictions() {
    let mut t = make(Format::SingleElim, 4);
    t.start().unwrap();
    let c = |pick, prob, n: &str| prediction_commitment(1, pick, prob, n);
    t.predict_commit(1, "Sigur", &c(0, 90, "s")).unwrap();
    t.predict_commit(1, "Prudent", &c(0, 60, "p")).unwrap();
    t.predict_commit(1, "Greșit", &c(1, 90, "g")).unwrap();
    t.predict_commit(1, "Tăcut", &c(0, 100, "t")).unwrap();
    assert!(
        t.predict_reveal(1, "Sigur", 0, 90, "s").is_err(),
        "înainte de meci"
    );
    assert!(t.predict_board().is_empty());
    t.resolve(1, (2, 0)).unwrap();
    assert!(
        t.predict_commit(1, "Târziu", &c(0, 100, "x")).is_err(),
        "după meci"
    );
    assert!(
        t.predict_reveal(1, "Sigur", 0, 100, "s").is_err(),
        "altă încredere decât cea depusă"
    );
    t.predict_reveal(1, "Sigur", 0, 90, "s").unwrap();
    t.predict_reveal(1, "Prudent", 0, 60, "p").unwrap();
    t.predict_reveal(1, "Greșit", 1, 90, "g").unwrap();
    let board = t.predict_board();
    let names: Vec<&str> = board.iter().map(|r| r.0.as_str()).collect();
    assert_eq!(names, ["Sigur", "Prudent", "Greșit", "Tăcut"]);
    assert!(
        (board[0].2 - 0.01).abs() < 1e-9
            && (board[1].2 - 0.16).abs() < 1e-9
            && (board[2].2 - 0.81).abs() < 1e-9
    );
    assert_eq!(
        board[3].2, 1.0,
        "cine nu dezvăluie primește scorul cel mai rău"
    );
}

#[test]
fn title_odds_and_the_match_that_matters() {
    let mut t = Tournament::new("Șanse", "Joc generic", 1, Format::SingleElim);
    t.best_of = Some(3);
    for (name, rating) in [
        ("Tare", 2000.0),
        ("Mediu", 1500.0),
        ("Slab", 1200.0),
        ("Alt mediu", 1500.0),
    ] {
        t.add(name, None, Some(rating)).unwrap();
    }
    t.start().unwrap();
    let odds = t.title_odds(600, 1);
    assert_eq!(
        odds,
        t.title_odds(600, 1),
        "aceeași sămânță, aceleași șanse"
    );
    assert!((odds.iter().map(|x| x.1).sum::<f64>() - 1.0).abs() < 1e-9);
    assert_eq!(t.name_of(odds[0].0), "Tare");
    assert!(odds[0].1 > 0.7, "{odds:?}");
    // Meciul celui tare contează mai mult decât cel dintre doi participanți fără șanse mari.
    let m_tare = t
        .matches
        .iter()
        .find(|m| [t.entrant(&m.a), t.entrant(&m.b)].contains(&Some(Entrant::P(1))))
        .unwrap()
        .id;
    let other = t
        .matches
        .iter()
        .find(|m| m.id != m_tare && !m.status.is_closed() && m.round == 1)
        .unwrap()
        .id;
    let (la, lb) = (
        t.leverage(m_tare, 400, 2).unwrap(),
        t.leverage(other, 400, 2).unwrap(),
    );
    assert!(la > lb, "{la:.2} față de {lb:.2}");
    assert_eq!(t.hot_match(400, 2).unwrap().0, m_tare);
    // După final, campionul are 100%.
    play_out(&mut t);
    let done = t.title_odds(50, 3);
    assert_eq!(done[0].1, 1.0);
    // Merge și pe celelalte formate.
    for f in [
        Format::Swiss,
        Format::Groups,
        Format::DoubleElim,
        Format::RoundRobin,
    ] {
        let mut g = make(f, 6);
        g.start().unwrap();
        let o = g.title_odds(60, 4);
        assert!(
            (o.iter().map(|x| x.1).sum::<f64>() - 1.0).abs() < 1e-9,
            "{f:?}"
        );
    }
}

#[test]
fn fair_schedule_and_its_index() {
    // Grupă de 5 pe o singură stație: în ordinea obișnuită, unii joacă două meciuri la rând.
    let mut a = make(Format::RoundRobin, 5);
    a.start().unwrap();
    let mut b = a.clone();
    a.auto_schedule("2026-12-20 10:00", 30, 1, 0).unwrap();
    b.auto_schedule_with("2026-12-20 10:00", 30, 1, 0, true)
        .unwrap();
    let (rows_a, spread_a) = a.schedule_fairness();
    let (rows_b, spread_b) = b.schedule_fairness();
    assert_eq!(rows_a.len(), 5);
    let worst = |rows: &[(Pid, usize, i64)]| rows.iter().map(|r| r.2).min().unwrap();
    assert!(worst(&rows_b) >= worst(&rows_a), "{rows_a:?} / {rows_b:?}");
    assert!(spread_b <= spread_a, "{spread_a} / {spread_b}");
    assert!(b.schedule_conflicts().is_empty());
    // Fără program nu există indice.
    assert_eq!(make(Format::RoundRobin, 4).schedule_fairness(), (vec![], 0));
}
