use std::collections::HashSet;
use turnir_core::engine::{seed_order, TIEBREAK};
use turnir_core::rating::glicko2_update;
use turnir_core::standings::{placement, table};
use turnir_core::*;

fn make(format: Format, n: u32) -> Tournament {
    let mut t = Tournament::new("Test", "Joc generic", 1, format);
    t.best_of = Some(3);
    for i in 1..=n {
        t.add(&format!("J{i}"), None, None).unwrap();
    }
    t
}

/// Joacă toate meciurile disponibile; câștigă mereu cel cu ID mai mic (sau mai mare).
fn play_all(t: &mut Tournament, low_wins: bool) {
    loop {
        let next = t.matches.iter().find_map(|m| {
            if m.status.is_closed() {
                return None;
            }
            match (t.entrant(&m.a), t.entrant(&m.b)) {
                (Some(Entrant::P(x)), Some(Entrant::P(y))) => Some((m.id, x, y)),
                _ => None,
            }
        });
        let Some((mid, x, y)) = next else { break };
        let a_wins = (x < y) == low_wins;
        t.resolve(mid, if a_wins { (2, 0) } else { (1, 2) })
            .unwrap();
    }
}

#[test]
fn seeding_is_standard() {
    assert_eq!(seed_order(2), vec![1, 2]);
    assert_eq!(seed_order(4), vec![1, 4, 2, 3]);
    assert_eq!(seed_order(8), vec![1, 8, 4, 5, 2, 7, 3, 6]);
}

#[test]
fn single_elim_all_sizes() {
    for n in 2..=33 {
        let mut t = make(Format::SingleElim, n);
        t.third_place = true;
        t.start().unwrap();
        play_all(&mut t, true);
        assert!(t.is_complete(), "n={n}");
        let p = placement(&t);
        assert_eq!(p[0], (Some(1), 1), "n={n}");
        assert_eq!(p[1], (Some(2), 2), "n={n}");
        assert!(p.iter().all(|(pl, _)| pl.is_some()), "n={n}");
        if n >= 4 {
            assert_eq!(p[2].0, Some(3));
            assert_eq!(p[3].0, Some(4));
        }
    }
}

#[test]
fn double_elim_all_sizes() {
    for n in 2..=33 {
        for low in [true, false] {
            let mut t = make(Format::DoubleElim, n);
            t.start().unwrap();
            play_all(&mut t, low);
            assert!(t.is_complete(), "n={n}");
            let p = placement(&t);
            assert!(p.iter().all(|(pl, _)| pl.is_some()), "n={n}");
            assert_eq!(
                p.iter().filter(|(pl, _)| *pl == Some(1)).count(),
                1,
                "n={n}"
            );
            assert_eq!(
                p.iter().filter(|(pl, _)| *pl == Some(2)).count(),
                1,
                "n={n}"
            );
            assert_eq!(p[0].1, if low { 1 } else { n }, "n={n}");
            // Fiecare participant, în afară de campion, pierde exact două meciuri jucate
            // (campionul: cel mult unul).
            for part in &t.participants {
                let losses = t
                    .matches
                    .iter()
                    .filter(|m| {
                        m.status == Status::Confirmed && m.loser == Some(Entrant::P(part.id))
                    })
                    .count();
                if part.id == p[0].1 {
                    assert!(losses <= 1, "n={n}");
                } else {
                    assert_eq!(losses, 2, "n={n} id={}", part.id);
                }
            }
        }
    }
}

#[test]
fn grand_final_reset_is_played_when_needed() {
    let mut t = make(Format::DoubleElim, 4);
    t.start().unwrap();
    // Joacă totul până la finala mare cu favoritul câștigând.
    loop {
        let next = t.matches.iter().find_map(|m| {
            if m.status.is_closed() || m.section == Section::GrandFinal {
                return None;
            }
            match (t.entrant(&m.a), t.entrant(&m.b)) {
                (Some(Entrant::P(x)), Some(Entrant::P(y))) => Some((m.id, x < y)),
                _ => None,
            }
        });
        let Some((mid, a)) = next else { break };
        t.resolve(mid, if a { (2, 0) } else { (0, 2) }).unwrap();
    }
    let gf: Vec<u32> = t
        .matches
        .iter()
        .filter(|m| m.section == Section::GrandFinal)
        .map(|m| m.id)
        .collect();
    // Campionul tabloului secundar (partea B) câștigă prima finală → meci decisiv.
    t.resolve(gf[0], (0, 2)).unwrap();
    assert_eq!(t.get(gf[1]).unwrap().status, Status::Pending);
    assert!(!t.is_complete());
    assert!(placement(&t).iter().any(|(pl, _)| pl.is_none()));
    t.resolve(gf[1], (2, 1)).unwrap();
    assert!(t.is_complete());
}

#[test]
fn round_robin_everyone_meets_once() {
    for n in 2..=11u32 {
        let mut t = make(Format::RoundRobin, n);
        t.start().unwrap();
        assert_eq!(t.matches.len() as u32, n * (n - 1) / 2);
        let mut seen = HashSet::new();
        for m in &t.matches {
            let (Slot::P(x), Slot::P(y)) = (m.a, m.b) else {
                panic!()
            };
            assert!(seen.insert((x.min(y), x.max(y))));
        }
        // Nimeni nu joacă de două ori în aceeași rundă.
        for r in 1..=t.current_round() {
            let mut in_round = HashSet::new();
            for m in t.matches.iter().filter(|m| m.round == r) {
                let (Slot::P(x), Slot::P(y)) = (m.a, m.b) else {
                    panic!()
                };
                assert!(in_round.insert(x) && in_round.insert(y));
            }
        }
        play_all(&mut t, true);
        assert!(t.is_complete());
        assert_eq!(table(&t)[0].id, 1);
    }
}

#[test]
fn double_round_robin_doubles_matches() {
    let mut t = make(Format::RoundRobin, 5);
    t.double_rr = true;
    t.start().unwrap();
    assert_eq!(t.matches.len(), 20);
}

#[test]
fn swiss_has_no_rematches_and_one_bye_each() {
    for n in [4u32, 7, 8, 9, 16, 21] {
        let mut t = make(Format::Swiss, n);
        t.start().unwrap();
        loop {
            play_all(&mut t, true);
            if t.next_round().is_err() {
                break;
            }
        }
        assert!(t.is_complete(), "n={n}");
        let mut seen = HashSet::new();
        let mut byes = HashSet::new();
        for m in &t.matches {
            match (m.a, m.b) {
                (Slot::P(x), Slot::P(y)) => {
                    assert!(seen.insert((x.min(y), x.max(y))), "reîntâlnire n={n}")
                }
                (Slot::P(x), Slot::Bye) => assert!(byes.insert(x), "două libere n={n}"),
                _ => panic!(),
            }
        }
        assert_eq!(table(&t)[0].id, 1, "n={n}");
    }
}

#[test]
fn two_sided_confirmation_and_dispute() {
    let mut t = make(Format::SingleElim, 2);
    t.start().unwrap();
    assert_eq!(t.report(1, 1, (2, 1)).unwrap(), Status::Reported);
    assert_eq!(t.report(1, 2, (1, 2)).unwrap(), Status::Disputed);
    assert!(t.get(1).unwrap().winner.is_none());
    // Partea B își corectează raportul → confirmare.
    assert_eq!(t.report(1, 2, (2, 1)).unwrap(), Status::Confirmed);
    assert_eq!(t.get(1).unwrap().winner, Some(Entrant::P(1)));
    assert!(t.report(1, 1, (2, 0)).is_err());
}

#[test]
fn score_validation() {
    let mut t = make(Format::SingleElim, 2);
    t.start().unwrap();
    assert!(t.resolve(1, (3, 0)).is_err());
    assert!(t.resolve(1, (1, 1)).is_err());
    assert!(t.resolve(1, (2, 2)).is_err());
    assert!(t.report(1, 1, (1, 0)).is_err());
    t.best_of = None;
    assert!(t.resolve(1, (1, 1)).is_err(), "fără egal în eliminatorii");
    let mut g = make(Format::RoundRobin, 2);
    g.best_of = None;
    g.draws = true;
    g.start().unwrap();
    g.resolve(1, (1, 1)).unwrap();
    assert!(g.get(1).unwrap().draw);
    assert_eq!(table(&g)[0].points, 1);
}

#[test]
fn outsider_cannot_report() {
    let mut t = make(Format::SingleElim, 4);
    t.start().unwrap();
    let m = t.get(1).unwrap();
    let (Slot::P(x), Slot::P(y)) = (m.a, m.b) else {
        panic!()
    };
    let outsider = (1..=4).find(|p| *p != x && *p != y).unwrap();
    assert!(t.report(1, outsider, (2, 0)).is_err());
}

#[test]
fn glicko2_matches_published_example() {
    // Exemplul din lucrarea lui Glickman: 1500/200/0.06, τ = 0.5.
    let games = [
        (1400.0, 30.0, 1.0),
        (1550.0, 100.0, 0.0),
        (1700.0, 300.0, 0.0),
    ];
    let (r, rd, vol) = glicko2_update(1500.0, 200.0, 0.06, &games, 0.5);
    assert!((r - 1464.06).abs() < 0.01, "r={r}");
    assert!((rd - 151.52).abs() < 0.01, "rd={rd}");
    assert!((vol - 0.05999).abs() < 0.00001, "vol={vol}");
}

#[test]
fn json_round_trip_is_not_needed_for_html() {
    let mut t = make(Format::DoubleElim, 6);
    t.participants[0].name = "<script>alert(1)</script>".into();
    t.start().unwrap();
    play_all(&mut t, true);
    let h = html::export(&t);
    assert!(!h.contains("<script>"));
    assert!(h.contains("Finala mare"));
}

#[test]
fn sha256_matches_standard_vectors() {
    assert_eq!(
        sha256::hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256::hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256::hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
}

#[test]
fn journal_detects_tampering() {
    let mut t = make(Format::SingleElim, 2);
    t.log_event(1_796_832_000, "arbitru", "start");
    t.log_event(1_796_832_060, "J1", "raport M1 2-0");
    t.log_event(1_796_832_120, "J2", "raport M1 2-0");
    assert_eq!(t.verify_log(), Ok(3));
    t.log[1].action = "raport M1 0-2".into();
    assert!(t.verify_log().is_err());
    assert_eq!(journal::format_time(0), "1970-01-01 00:00:00 UTC");
    assert_eq!(journal::format_time(951_782_400), "2000-02-29 00:00:00 UTC");
}

#[test]
fn reopen_rules() {
    let mut t = make(Format::DoubleElim, 4);
    t.start().unwrap();
    t.resolve(1, (2, 0)).unwrap();
    // Nimic din aval nu e jucat → se poate redeschide și inversa.
    t.reopen(1).unwrap();
    assert_eq!(t.get(1).unwrap().status, Status::Pending);
    t.resolve(1, (0, 2)).unwrap();
    t.resolve(2, (2, 0)).unwrap();
    t.resolve(3, (2, 1)).unwrap();
    // Finala tabloului principal e jucată → M1 e blocat.
    assert!(t.reopen(1).is_err());
    assert!(t.reopen(99).is_err());
    play_all(&mut t, true);
    assert!(t.is_complete());
    // Ultimul meci jucat se poate redeschide, iar meciul decisiv revine în joc.
    let last = t
        .matches
        .iter()
        .rev()
        .find(|m| m.status == Status::Confirmed)
        .unwrap()
        .id;
    t.reopen(last).unwrap();
    assert!(!t.is_complete());
    play_all(&mut t, false);
    assert!(t.is_complete());

    let mut s = make(Format::Swiss, 4);
    s.start().unwrap();
    play_all(&mut s, true);
    s.next_round().unwrap();
    assert!(s.reopen(1).is_err());

    // Locurile libere se recalculează corect după redeschidere.
    let mut b = make(Format::DoubleElim, 3);
    b.start().unwrap();
    let first = b
        .matches
        .iter()
        .find(|m| {
            m.status == Status::Pending
                && matches!(
                    (b.entrant(&m.a), b.entrant(&m.b)),
                    (Some(Entrant::P(_)), Some(Entrant::P(_)))
                )
        })
        .unwrap()
        .id;
    b.resolve(first, (2, 0)).unwrap();
    b.reopen(first).unwrap();
    play_all(&mut b, true);
    assert!(b.is_complete());
    assert_eq!(placement(&b)[0], (Some(1), 1));
}

fn make_groups(n: u32, g: u32, adv: u32, playoff: Format) -> Tournament {
    let mut t = make(Format::Groups, n);
    t.groups = g;
    t.advance = adv;
    t.playoff = playoff;
    t
}

#[test]
fn groups_then_playoff() {
    let mut t = make_groups(8, 2, 2, Format::SingleElim);
    t.start().unwrap();
    assert_eq!(t.matches.len(), 12);
    let in_group = |t: &Tournament, g: u32| -> Vec<u32> {
        t.participants
            .iter()
            .filter(|p| p.group == g)
            .map(|p| p.id)
            .collect()
    };
    assert_eq!(in_group(&t, 1), vec![1, 4, 5, 8]);
    assert_eq!(in_group(&t, 2), vec![2, 3, 6, 7]);
    assert!(t.next_round().is_err(), "grupele nu sunt încheiate");
    play_all(&mut t, true);
    assert!(!t.is_complete());
    assert!(t.can_advance());
    assert_eq!(t.next_round(), Ok(0));
    assert!(!t.can_advance());
    assert!(t.next_round().is_err());
    assert!(t.reopen(1).is_err(), "grupele sunt înghețate după generare");
    // Semifinale încrucișate: A1–B2 și B1–A2.
    let semis: Vec<(Slot, Slot)> = t
        .matches
        .iter()
        .filter(|m| m.section == Section::Winners && m.round == 1)
        .map(|m| (m.a, m.b))
        .collect();
    assert_eq!(
        semis,
        vec![(Slot::P(1), Slot::P(3)), (Slot::P(2), Slot::P(4))]
    );
    play_all(&mut t, true);
    assert!(t.is_complete());
    let p = placement(&t);
    assert_eq!(p.len(), 4);
    assert_eq!(p[0], (Some(1), 1));
    match standings::standings(&t) {
        standings::Standings::Groups { tables, playoff } => {
            assert_eq!(tables.len(), 2);
            assert_eq!(tables[0].1.len(), 4);
            assert_eq!(tables[0].1[0].id, 1);
            assert_eq!(playoff.len(), 4);
        }
        _ => panic!(),
    }
    assert!(html::export(&t).contains("Grupa B"));
}

#[test]
fn groups_all_shapes_complete() {
    for n in 2..=20u32 {
        for g in 1..=4u32 {
            for adv in 1..=3u32 {
                for playoff in [Format::SingleElim, Format::DoubleElim] {
                    let mut t = make_groups(n, g, adv, playoff);
                    let valid = n >= 2 * g && adv <= n / g && g * adv >= 2;
                    assert_eq!(t.start().is_ok(), valid, "n={n} g={g} adv={adv}");
                    if !valid {
                        continue;
                    }
                    play_all(&mut t, true);
                    t.next_round().unwrap();
                    // Prima rundă jucată din eliminatorii nu opune aceeași grupă (când sunt cel puțin 2 grupe și 2 calificați).
                    if g >= 2 && adv == 2 {
                        let grp = |id: u32| t.participant(id).unwrap().group;
                        for m in t
                            .matches
                            .iter()
                            .filter(|m| m.section == Section::Winners && m.round == 1)
                        {
                            if let (Slot::P(x), Slot::P(y)) = (m.a, m.b) {
                                assert_ne!(grp(x), grp(y), "n={n} g={g}");
                            }
                        }
                    }
                    play_all(&mut t, false);
                    assert!(t.is_complete(), "n={n} g={g} adv={adv}");
                    let p = placement(&t);
                    assert_eq!(p.len() as u32, g * adv);
                    assert_eq!(p.iter().filter(|(pl, _)| *pl == Some(1)).count(), 1);
                }
            }
        }
    }
}

#[test]
fn group_draws_allowed_playoff_draws_not() {
    let mut t = make_groups(4, 2, 1, Format::SingleElim);
    t.best_of = None;
    t.draws = true;
    t.start().unwrap();
    t.resolve(1, (1, 1)).unwrap();
    t.resolve(2, (2, 0)).unwrap();
    // Egal perfect într-o grupă de doi: întâi barajul, apoi eliminatoriile.
    assert_eq!(t.next_round(), Ok(TIEBREAK));
    let b = t.matches.last().unwrap().id;
    t.resolve(b, (2, 1)).unwrap();
    assert_eq!(t.next_round(), Ok(0));
    let f = t
        .matches
        .iter()
        .find(|m| m.section == Section::Winners)
        .unwrap()
        .id;
    assert!(t.resolve(f, (1, 1)).is_err());
    t.resolve(f, (3, 1)).unwrap();
    assert!(t.is_complete());
}

#[test]
fn schedule_parsing() {
    use schedule::{format_when, parse_when};
    assert_eq!(
        format_when(parse_when("2026-12-12 18:05").unwrap()),
        "2026-12-12 18:05"
    );
    assert_eq!(
        format_when(parse_when("2028-02-29T09:00").unwrap()),
        "2028-02-29 09:00"
    );
    assert_eq!(
        format_when(parse_when("2026-12-31 23:30").unwrap() + 45),
        "2027-01-01 00:15"
    );
    for bad in [
        "",
        "2026-02-30 10:00",
        "2026-13-01 10:00",
        "2026-12-12",
        "2026-12-12 24:00",
        "mâine la 5",
        "2027-02-29 10:00",
    ] {
        assert!(parse_when(bad).is_err(), "{bad}");
    }
}

#[test]
fn auto_schedule_respects_dependencies_and_stations() {
    for (format, n) in [
        (Format::DoubleElim, 8u32),
        (Format::SingleElim, 13),
        (Format::RoundRobin, 7),
        (Format::Swiss, 9),
        (Format::DoubleElim, 5),
    ] {
        for stations in [1u32, 2, 3] {
            let mut t = make(format, n);
            assert!(
                t.auto_schedule("2026-12-12 10:00", 30, stations, 0)
                    .is_err(),
                "neînceput"
            );
            t.start().unwrap();
            let count = t
                .auto_schedule("2026-12-12 10:00", 30, stations, 0)
                .unwrap();
            let open: Vec<&Match> = t.matches.iter().filter(|m| !m.status.is_closed()).collect();
            assert_eq!(count, open.len());
            let when = |m: &Match| schedule::parse_when(m.when.as_deref().unwrap()).unwrap();
            let mut per_slot: std::collections::HashMap<i64, Vec<&Match>> =
                std::collections::HashMap::new();
            for m in &open {
                per_slot.entry(when(m)).or_default().push(m);
                for s in [m.a, m.b] {
                    if let Slot::WinnerOf(i) | Slot::LoserOf(i) = s {
                        let src = t.get(i).unwrap();
                        if !src.status.is_closed() {
                            assert!(when(m) > when(src), "M{} înaintea sursei M{}", m.id, i);
                        }
                    }
                }
            }
            for (_, ms) in per_slot {
                assert!(ms.len() <= stations as usize);
                let mut st = std::collections::HashSet::new();
                let mut players = std::collections::HashSet::new();
                for m in ms {
                    assert!(st.insert(m.station.clone()), "stație dublată");
                    for s in [m.a, m.b] {
                        if let Slot::P(p) = s {
                            assert!(players.insert(p), "jucător în două meciuri simultane");
                        }
                    }
                }
            }
        }
    }
    let mut t = make(Format::SingleElim, 4);
    t.start().unwrap();
    assert!(t.auto_schedule("2026-12-12 10:00", 0, 2, 0).is_err());
    assert!(t.auto_schedule("2026-12-12 10:00", 30, 0, 0).is_err());
    t.set_schedule(1, Some("2026-12-12T19:30"), Some("  PC 3 "))
        .unwrap();
    assert_eq!(t.get(1).unwrap().when.as_deref(), Some("2026-12-12 19:30"));
    assert_eq!(t.get(1).unwrap().station.as_deref(), Some("PC 3"));
    assert!(t.set_schedule(1, Some("ieri"), None).is_err());
    t.set_schedule(1, None, None).unwrap();
    assert!(t.get(1).unwrap().when.is_none());
    t.set_roster(1, &["Ana".into(), " ".into(), "Bogdan ".into()])
        .unwrap();
    assert_eq!(t.participant(1).unwrap().roster, vec!["Ana", "Bogdan"]);
}

#[test]
fn old_files_still_load_fields_default() {
    // Un meci salvat de versiunea 0.1 nu are câmpurile noi; valorile implicite trebuie să existe în model.
    let t = make(Format::SingleElim, 2);
    assert_eq!(t.groups, 0);
    assert!(t.participants[0].roster.is_empty());
}

#[test]
fn head_to_head_breaks_point_ties() {
    // J1 și J2 termină la egalitate de puncte și de scor; J2 a câștigat meciul direct.
    let mut t = make(Format::RoundRobin, 4);
    t.start().unwrap();
    let ids: Vec<(u32, u32, u32)> = t
        .matches
        .iter()
        .map(|m| match (m.a, m.b) {
            (Slot::P(x), Slot::P(y)) => (m.id, x, y),
            _ => panic!(),
        })
        .collect();
    for (mid, x, y) in ids {
        // 2 îl bate pe 1; 3 îl bate pe 2; 4 îl bate pe 3; restul: câștigă ID-ul mai mic.
        let x_wins = match (x.min(y), x.max(y)) {
            (1, 2) => x == 2,
            (2, 3) => x == 3,
            (3, 4) => x == 4,
            _ => x < y,
        };
        t.resolve(mid, if x_wins { (2, 1) } else { (1, 2) })
            .unwrap();
    }
    let tb = table(&t);
    assert_eq!(tb[0].points, tb[1].points);
    assert_eq!((tb[0].gf, tb[0].ga), (tb[1].gf, tb[1].ga));
    assert_eq!(tb[0].id, 2, "meciul direct decide");
    assert_eq!(tb[1].id, 1);
}

#[test]
fn base64_round_trip() {
    for n in 0..70usize {
        let data: Vec<u8> = (0..n).map(|i| (i * 37 + n) as u8).collect();
        let enc = b64::encode(&data);
        assert_eq!(b64::decode(&enc).unwrap(), data);
        assert_eq!(
            b64::decode(&enc.replace('+', "-").replace('/', "_").replace('=', "")).unwrap(),
            data
        );
    }
    assert_eq!(b64::encode(b"Man"), "TWFu");
    assert_eq!(b64::encode(b"Ma"), "TWE=");
    assert!(b64::decode("a b").is_none());
}

#[test]
fn informative_swiss_is_valid_and_differs() {
    let mut differs = false;
    for n in [6u32, 8, 9, 14, 20] {
        let run = |info: bool| {
            let mut t = make(Format::Swiss, n);
            t.swiss_info = info;
            // Ratinguri de pornire diferite, ca ponderile să nu fie toate egale.
            for (i, p) in t.participants.iter_mut().enumerate() {
                p.rating = 1500.0 + 40.0 * i as f64;
                p.rd = if i % 3 == 0 { 300.0 } else { 80.0 };
            }
            t.start().unwrap();
            loop {
                play_all(&mut t, true);
                if t.next_round().is_err() {
                    break;
                }
            }
            assert!(t.is_complete(), "n={n}");
            let mut seen = HashSet::new();
            for m in &t.matches {
                if let (Slot::P(x), Slot::P(y)) = (m.a, m.b) {
                    assert!(
                        seen.insert((x.min(y), x.max(y))),
                        "reîntâlnire n={n} info={info}"
                    );
                }
            }
            t.matches.iter().map(|m| (m.a, m.b)).collect::<Vec<_>>()
        };
        if run(true) != run(false) {
            differs = true;
        }
        assert_eq!(
            run(true),
            run(true),
            "împerecherea trebuie să fie deterministă"
        );
    }
    assert!(differs);
}

#[test]
fn schedule_pause_and_conflicts() {
    let mut t = make(Format::SingleElim, 4);
    t.start().unwrap();
    // Două semifinale pe o stație, apoi pauză de 20 de minute înaintea finalei.
    t.auto_schedule("2026-12-12 10:00", 30, 1, 20).unwrap();
    let w: Vec<&str> = t
        .matches
        .iter()
        .map(|m| m.when.as_deref().unwrap())
        .collect();
    assert_eq!(
        w,
        ["2026-12-12 10:00", "2026-12-12 10:30", "2026-12-12 11:20"]
    );
    assert!(t.schedule_conflicts().is_empty());
    assert!(t.auto_schedule("2026-12-12 10:00", 30, 1, 5000).is_err());
    // Finala mutată înaintea unei semifinale.
    t.set_schedule(3, Some("2026-12-12 10:15"), Some("Stația 1"))
        .unwrap();
    let c = t.schedule_conflicts();
    assert_eq!(c.len(), 1, "{c:?}");
    assert!(c[0].contains("M3") && c[0].contains("M2"));
    // Aceeași stație la aceeași oră.
    t.set_schedule(3, Some("2026-12-12 12:00"), Some("Stația 1"))
        .unwrap();
    t.set_schedule(2, Some("2026-12-12 10:00"), Some("Stația 1"))
        .unwrap();
    let c = t.schedule_conflicts();
    assert_eq!(c.len(), 1, "{c:?}");
    assert!(c[0].contains("Stația 1"));
    // Același participant în două meciuri simultane (grupă).
    let mut r = make(Format::RoundRobin, 3);
    r.start().unwrap();
    let (m1, m2) = (r.matches[0].id, r.matches[1].id);
    r.set_schedule(m1, Some("2026-12-12 10:00"), Some("A"))
        .unwrap();
    r.set_schedule(m2, Some("2026-12-12 10:00"), Some("B"))
        .unwrap();
    let c = r.schedule_conflicts();
    assert_eq!(c.len(), 1, "{c:?}");
    assert!(c[0].contains("două meciuri"));
    // Meciurile încheiate nu mai produc avertismente.
    play_all(&mut r, true);
    assert!(r.schedule_conflicts().is_empty());
}

#[test]
fn group_tiebreak_match_decides_qualification() {
    // O grupă de 4, se califică 2. J1 bate pe toți; J2, J3, J4… construim o egalitate în doi:
    // J2–J3 egal, amândoi bat pe J4 cu același scor și pierd la J1 cu același scor.
    let mut t = Tournament::new("Baraj", "Joc generic", 1, Format::Groups);
    t.best_of = None;
    t.draws = true;
    t.groups = 1;
    t.advance = 2;
    for i in 1..=4 {
        t.add(&format!("J{i}"), None, None).unwrap();
    }
    t.start().unwrap();
    let ids: Vec<(Mid, Pid, Pid)> = t
        .matches
        .iter()
        .map(|m| match (m.a, m.b) {
            (Slot::P(x), Slot::P(y)) => (m.id, x, y),
            _ => unreachable!(),
        })
        .collect();
    for (mid, x, y) in ids {
        let (lo, hi) = (x.min(y), x.max(y));
        let s = match (lo, hi) {
            (1, _) => (2, 0),
            (2, 3) => (1, 1),
            (_, 4) => (3, 1),
            _ => unreachable!(),
        };
        t.resolve(mid, if x == lo { s } else { (s.1, s.0) })
            .unwrap();
    }
    assert!(t.can_advance());
    assert_eq!(t.next_round(), Ok(TIEBREAK));
    let b = t.matches.last().unwrap().clone();
    assert!(b.tiebreak && b.group == 1);
    assert_eq!(t.match_label(&b), "Grupa A — Baraj");
    assert_eq!((b.a, b.b), (Slot::P(2), Slot::P(3)));
    assert!(!t.can_advance(), "barajul trebuie jucat întâi");
    assert!(t.next_round().is_err());
    assert!(
        t.resolve(b.id, (1, 1)).is_err(),
        "barajul nu se poate termina egal"
    );
    // Câștigă J3, deși J2 e cap de serie mai bun.
    t.resolve(b.id, (0, 1)).unwrap();
    let rows = turnir_core::standings::table_group(&t, 1);
    assert_eq!(
        rows.iter().map(|r| r.id).collect::<Vec<_>>(),
        vec![1, 3, 2, 4]
    );
    // Barajul nu schimbă punctele sau golaverajul.
    assert_eq!((rows[1].points, rows[2].points), (4, 4));
    assert_eq!((rows[1].gf, rows[1].played), (4, 3));
    assert_eq!(t.next_round(), Ok(0));
    let finalists: HashSet<Pid> = t
        .matches
        .iter()
        .filter(|m| m.section == Section::Winners)
        .flat_map(|m| [m.a, m.b])
        .filter_map(|s| if let Slot::P(p) = s { Some(p) } else { None })
        .collect();
    assert_eq!(finalists, HashSet::from([1, 3]));
}

#[test]
fn three_way_tie_gets_a_mini_tournament() {
    // Grupă de 4, se califică 2: J1, J2, J3 se bat în cerc cu același scor și toți îl bat pe J4 la fel.
    let mut t = Tournament::new("Baraj3", "Joc generic", 1, Format::Groups);
    t.best_of = None;
    t.groups = 1;
    t.advance = 2;
    for i in 1..=4 {
        t.add(&format!("J{i}"), None, None).unwrap();
    }
    t.start().unwrap();
    let ids: Vec<(Mid, Pid, Pid)> = t
        .matches
        .iter()
        .map(|m| match (m.a, m.b) {
            (Slot::P(x), Slot::P(y)) => (m.id, x, y),
            _ => unreachable!(),
        })
        .collect();
    for (mid, x, y) in ids {
        // 1 bate 2, 2 bate 3, 3 bate 1 (toate 1–0); toți îl bat pe 4 cu 2–0.
        let x_wins = matches!((x, y), (1, 2) | (2, 3) | (3, 1) | (_, 4));
        let s = if x == 4 || y == 4 { 2 } else { 1 };
        t.resolve(mid, if x_wins { (s, 0) } else { (0, s) })
            .unwrap();
    }
    assert_eq!(t.next_round(), Ok(TIEBREAK));
    let tb: Vec<Match> = t.matches.iter().filter(|m| m.tiebreak).cloned().collect();
    assert_eq!(tb.len(), 3, "fiecare cu fiecare în trei");
    let mut pairs: Vec<(Pid, Pid)> = tb
        .iter()
        .map(|m| match (m.a, m.b) {
            (Slot::P(x), Slot::P(y)) => (x.min(y), x.max(y)),
            _ => unreachable!(),
        })
        .collect();
    pairs.sort();
    assert_eq!(pairs, vec![(1, 2), (1, 3), (2, 3)]);
    // Nimeni nu joacă de două ori în aceeași rundă de baraj.
    for r in tb.iter().map(|m| m.round).collect::<HashSet<_>>() {
        let mut seen = HashSet::new();
        for m in tb.iter().filter(|m| m.round == r) {
            for s in [m.a, m.b] {
                let Slot::P(p) = s else { unreachable!() };
                assert!(seen.insert(p));
            }
        }
    }
    // J3 câștigă ambele baraje, deși este al treilea cap de serie.
    for m in &tb {
        let (Slot::P(x), Slot::P(y)) = (m.a, m.b) else {
            unreachable!()
        };
        let x_wins = x == 3 || (y != 3 && x < y);
        t.resolve(m.id, if x_wins { (1, 0) } else { (0, 1) })
            .unwrap();
    }
    let rows = turnir_core::standings::table_group(&t, 1);
    assert_eq!(
        rows.iter().map(|r| r.id).collect::<Vec<_>>(),
        vec![3, 1, 2, 4]
    );
    assert_eq!(rows[0].tb, 2);
    // Un singur rând de baraje pe grupă: apoi se trece la eliminatorii.
    assert_eq!(t.next_round(), Ok(0));
}

#[test]
fn journal_signature() {
    let mut t = make(Format::SingleElim, 4);
    t.start().unwrap();
    assert_eq!(t.verify_seal(), Ok(None));
    t.log_event(10, "arbitru", "start");
    let key = [7u8; 32];
    t.seal(&key).unwrap();
    assert_eq!(t.verify_seal(), Ok(Some(1)));
    // Intrări noi, nesemnate încă: semnătura veche rămâne validă pentru prima.
    t.log_event(11, "arbitru", "decizie M1 2-0");
    assert_eq!(t.verify_seal(), Ok(Some(1)));
    t.seal(&key).unwrap();
    assert_eq!(t.verify_seal(), Ok(Some(2)));
    // Altă cheie este refuzată.
    assert!(t.seal(&[8u8; 32]).is_err());
    // Jurnal rescris cu lanțul refăcut: lanțul pare intact, semnătura nu.
    let mut forged = t.clone();
    forged.log.clear();
    forged.log_event(10, "arbitru", "start");
    forged.log_event(11, "arbitru", "decizie M1 0-2");
    assert!(forged.verify_log().is_ok());
    assert!(forged.verify_seal().is_err());
    // Numele turneului face parte din mesajul semnat.
    let mut renamed = t.clone();
    renamed.name = "Altul".into();
    assert!(renamed.verify_seal().is_err());
    // Semnătură ștearsă, cheie rămasă.
    let mut stripped = t.clone();
    stripped.seal = None;
    assert!(stripped.verify_seal().is_err());
}
