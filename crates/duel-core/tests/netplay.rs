use duel_core::analysis;
use duel_core::bot::bot_input;
use duel_core::game::{handicap_for, input, muts, Duel, Rules, MAX_HP};
use duel_core::ghost::Ghost;
use duel_core::net::{self, SimLink};
use duel_core::replay::Replay;
use duel_core::rollback::{Game, Msg, Session};
use duel_core::script::{self, Script, ScriptBot};
use duel_core::shadow;

fn play_local(seed: u64, target: u8, styles: [u8; 2]) -> (Duel, Vec<[u8; 2]>) {
    let mut g = Duel::new(seed, target);
    let mut log = Vec::new();
    while !g.over {
        let inp = [bot_input(&g, 0, styles[0]), bot_input(&g, 1, styles[1])];
        log.push(inp);
        g.step(inp);
        assert!(log.len() < 2_000_000, "meciul nu se termină");
    }
    (g, log)
}

#[test]
fn simulation_is_deterministic() {
    let (a, la) = play_local(42, 2, [1, 4]);
    let (b, lb) = play_local(42, 2, [1, 4]);
    assert_eq!(a, b);
    assert_eq!(la, lb);
    assert_eq!(a.checksum(), b.checksum());
    let (c, _) = play_local(43, 2, [1, 4]);
    assert_ne!(a.checksum(), c.checksum());
}

#[test]
fn matches_end_and_are_not_one_sided() {
    let mut wins = [0u32; 3];
    for seed in 1..=40u64 {
        let (g, _) = play_local(seed, 2, [(seed % 7) as u8, (seed % 5 + 2) as u8]);
        assert!(g.over);
        match g.winner() {
            Some(w) => wins[w] += 1,
            None => wins[2] += 1,
        }
    }
    // Jocul trebuie să producă învingători de ambele părți, nu doar egaluri.
    assert!(wins[0] > 0 && wins[1] > 0, "victorii A/B/egal: {wins:?}");
    assert!(wins[0] + wins[1] >= 20, "prea multe egaluri: {wins:?}");
}

#[test]
fn players_stay_inside_arena_and_out_of_walls() {
    use duel_core::game::{ARENA_H, ARENA_W, OBSTACLES, PLAYER_R};
    let mut g = Duel::new(7, 3);
    let mut r = net::Rng(99);
    for _ in 0..20_000 {
        if g.over {
            break;
        }
        // Intrări complet aleatoare, inclusiv combinații contradictorii.
        g.step([r.below(64) as u8, r.below(64) as u8]);
        for p in &g.players {
            assert!(
                p.x - PLAYER_R >= 0
                    && p.x + PLAYER_R <= ARENA_W
                    && p.y - PLAYER_R >= 0
                    && p.y + PLAYER_R <= ARENA_H
            );
            for &(x0, y0, x1, y1) in &OBSTACLES {
                assert!(
                    !(p.x + PLAYER_R > x0
                        && p.x - PLAYER_R < x1
                        && p.y + PLAYER_R > y0
                        && p.y - PLAYER_R < y1)
                );
            }
        }
        assert!(g.bullets.len() < 64);
    }
}

struct Outcome {
    a: Session<Duel>,
    b: Session<Duel>,
}

fn run_netplay(seed: u64, delay: u32, link: (u64, u64, u64, u64), drift: bool) -> Outcome {
    let (min_delay, jitter, loss, dup) = link;
    let mut a = Session::new(Duel::new(seed, 2), 0, delay, 10);
    let mut b = Session::new(Duel::new(seed, 2), 1, delay, 10);
    let mut ab = SimLink::new(seed * 3 + 1, min_delay, jitter, loss, dup);
    let mut ba = SimLink::new(seed * 5 + 2, min_delay, jitter, loss, dup);
    for step in 0..400_000u32 {
        for pkt in ba.step() {
            a.on_msg(&net::decode(&pkt).expect("pachet valid"));
        }
        for pkt in ab.step() {
            b.on_msg(&net::decode(&pkt).expect("pachet valid"));
        }
        // Ceasurile celor două părți nu bat identic.
        if !a.done() && !(drift && step % 17 == 0) {
            let inp = bot_input(a.head(), 0, 1);
            a.tick(inp);
        }
        if !b.done() && !(drift && step % 23 == 0) {
            let inp = bot_input(b.head(), 1, 4);
            b.tick(inp);
        }
        ab.send(net::encode(&a.outgoing()));
        ba.send(net::encode(&b.outgoing()));
        if a.done() && b.done() && a.peer_caught_up() && b.peer_caught_up() {
            return Outcome { a, b };
        }
    }
    panic!("meciul în rețea nu s-a încheiat (seed {seed}, delay {delay}, link {link:?})");
}

#[test]
fn rollback_converges_under_bad_networks() {
    let links = [
        (0, 0, 0, 0),
        (1, 0, 0, 0),
        (2, 3, 10, 5),
        (4, 6, 25, 20),
        (0, 9, 40, 30),
    ];
    let mut total_rollbacks = 0;
    for seed in [1u64, 2, 3, 11] {
        for delay in [0u32, 2, 5] {
            for (li, link) in links.iter().enumerate() {
                let o = run_netplay(seed, delay, *link, li % 2 == 1);
                let tag = format!("seed {seed} delay {delay} link {link:?}");
                assert_eq!(o.a.desync, None, "{tag}");
                assert_eq!(o.b.desync, None, "{tag}");
                assert!(o.a.confirmed().over && o.b.confirmed().over, "{tag}");
                assert_eq!(
                    o.a.confirmed().checksum(),
                    o.b.confirmed().checksum(),
                    "{tag}"
                );
                assert_eq!(o.a.confirmed_inputs(), o.b.confirmed_inputs(), "{tag}");
                // Replay-ul înregistrat de fiecare parte reproduce exact meciul.
                let rep = Replay::record(seed, 2, ["A".into(), "B".into()], o.a.confirmed_inputs());
                let v = rep.verify().expect("replay valid");
                assert_eq!(v.sum, o.b.confirmed().checksum(), "{tag}");
                assert_eq!(v.score, o.a.confirmed().score, "{tag}");
                assert!(
                    o.a.stats.max_depth <= 10 && o.b.stats.max_depth <= 10,
                    "{tag}"
                );
                total_rollbacks += o.a.stats.rollbacks + o.b.stats.rollbacks;
            }
        }
    }
    assert!(
        total_rollbacks > 100,
        "testul nu a exersat rollback-ul: {total_rollbacks}"
    );
}

#[test]
fn perfect_link_with_enough_delay_never_rolls_back() {
    // Latență de un pas și întârziere a intrării de 3 cadre: intrările sosesc
    // mereu înainte să fie necesare, deci nu există predicții greșite.
    let o = run_netplay(5, 3, (0, 0, 0, 0), false);
    assert_eq!(o.a.stats.rollbacks + o.b.stats.rollbacks, 0);
    assert_eq!(o.a.stats.stalls + o.b.stats.stalls, 0);
}

#[test]
fn stalls_when_peer_is_silent() {
    let mut a = Session::new(Duel::new(1, 2), 0, 2, 8);
    let mut advanced = 0;
    for _ in 0..100 {
        if a.tick(input::RIGHT) {
            advanced += 1;
        }
    }
    // Primele 2 cadre ale adversarului sunt neutre prin convenție (întârzierea
    // intrării), deci se confirmă singure; apoi fereastra de 8 cadre se umple.
    assert_eq!(a.confirmed_frame(), 2);
    assert_eq!(advanced, 10);
    assert_eq!(a.stats.stalls, 90);
}

/// Un joc care se comportă diferit pe cele două mașini (simulează o eroare de determinism).
#[derive(Clone)]
struct Flaky {
    inner: Duel,
    broken: bool,
}

impl Game for Flaky {
    fn step(&mut self, inputs: [u8; 2]) {
        self.inner.step(inputs);
        if self.broken && self.inner.frame == 100 {
            self.inner.players[0].x += 1;
        }
    }
    fn checksum(&self) -> u64 {
        self.inner.checksum()
    }
    fn finished(&self) -> bool {
        self.inner.finished()
    }
}

#[test]
fn desync_is_detected() {
    let mut a = Session::new(
        Flaky {
            inner: Duel::new(9, 2),
            broken: false,
        },
        0,
        2,
        8,
    );
    let mut b = Session::new(
        Flaky {
            inner: Duel::new(9, 2),
            broken: true,
        },
        1,
        2,
        8,
    );
    for _ in 0..400 {
        a.tick(input::RIGHT | input::FIRE);
        b.tick(input::LEFT);
        let (ma, mb) = (a.outgoing(), b.outgoing());
        a.on_msg(&mb);
        b.on_msg(&ma);
    }
    assert_eq!(a.desync, Some(128));
    assert_eq!(b.desync, Some(128));
}

#[test]
fn codec_round_trip_and_rejects_garbage() {
    let m = Msg {
        ack: 7,
        start: 3,
        inputs: vec![1, 2, 63, 0],
        sum_frame: 64,
        sum: 0xDEAD_BEEF_0BAD_F00D,
    };
    let bytes = net::encode(&m);
    assert_eq!(net::decode(&bytes), Some(m));
    assert_eq!(net::decode(&[]), None);
    assert_eq!(net::decode(&bytes[..bytes.len() - 1]), None);
    let mut long = bytes.clone();
    long.push(0);
    assert_eq!(net::decode(&long), None);
    let mut wrong = bytes.clone();
    wrong[0] = 9;
    assert_eq!(net::decode(&wrong), None);
    let mut r = net::Rng(3);
    for _ in 0..20_000 {
        let n = r.below(90) as usize;
        let junk: Vec<u8> = (0..n).map(|_| r.below(256) as u8).collect();
        let _ = net::decode(&junk);
        let _ = net::decode_hello(&junk);
        let _ = net::decode_config(&junk);
        let _ = Replay::from_bytes(&junk);
    }
    let c = net::Config {
        seed: 99,
        target: 3,
        delay: 2,
        rules: Rules {
            odds: 0,
            hp: [2, 3],
            draft: true,
            muts: muts::ALT_ARENA,
        },
        host_nonce: Some([7; 16]),
        names: ["Alfa".into(), "Bețișor țăndări".into()],
    };
    assert_eq!(net::decode_config(&net::encode_config(&c)), Some(c));
    assert_eq!(
        net::decode_hello(&net::encode_hello("  Ana  ")),
        Some("Ana".to_string())
    );
    assert_eq!(net::clean_name("\u{7}\n"), "Jucător");
    assert!(net::clean_name(&"ș".repeat(100)).len() <= net::MAX_NAME);
}

#[test]
fn session_ignores_hostile_messages() {
    let mut a = Session::new(Duel::new(1, 2), 0, 2, 8);
    a.tick(0);
    // Intrări care nu continuă ce avem, ack absurd, prea multe intrări.
    a.on_msg(&Msg {
        ack: u32::MAX,
        start: 5_000,
        inputs: vec![1; 64],
        sum_frame: 0,
        sum: 0,
    });
    a.on_msg(&Msg {
        ack: 0,
        start: 0,
        inputs: vec![1; 500],
        sum_frame: 0,
        sum: 0,
    });
    assert_eq!(a.outgoing().ack, 2);
    // Un potop de intrări viitoare nu umple memoria: se acceptă doar o fereastră.
    for _ in 0..10_000 {
        let ack = a.outgoing().ack;
        a.on_msg(&Msg {
            ack: 0,
            start: ack,
            inputs: vec![1; 64],
            sum_frame: 0,
            sum: 0,
        });
    }
    assert!(a.outgoing().ack < 200);
}

#[test]
fn replay_round_trip_and_tamper_detection() {
    let (g, log) = play_local(21, 2, [2, 5]);
    let rep = Replay::record(21, 2, ["Alfa".into(), "Beta".into()], log);
    let bytes = rep.to_bytes();
    let back = Replay::from_bytes(&bytes).unwrap();
    assert_eq!(back, rep);
    let v = back.verify().unwrap();
    assert_eq!(v.score, g.score);
    assert_eq!(v.winner, g.winner());
    assert_eq!(v.frames, g.frame);

    // Scor pretins fals.
    let mut lie = rep.clone();
    lie.claimed_score = [lie.claimed_score[1].wrapping_add(1), lie.claimed_score[0]];
    assert!(lie.verify().is_err());
    // Orice intrare modificată este detectată, chiar dacă nu schimbă rezultatul.
    for k in (0..rep.inputs.len()).step_by(37) {
        let mut t = rep.clone();
        t.inputs[k][k % 2] ^= input::FIRE;
        assert!(t.verify().is_err(), "cadrul {k}");
    }
    let mut other_seed = rep.clone();
    other_seed.seed += 1;
    assert!(other_seed.verify().is_err());
    // Trunchiat și prelungit.
    let mut short = rep.clone();
    short.inputs.truncate(short.inputs.len() / 2);
    assert!(short.verify().is_err());
    let mut long = rep.clone();
    long.inputs.push([0, 0]);
    assert!(long.verify().is_err());
    assert!(Replay::from_bytes(&bytes[..bytes.len() - 3]).is_err());
    assert!(!rep.frames(60).is_empty());
}

#[test]
fn rules_code_round_trip() {
    assert_eq!(Rules::default().code(), 0);
    for code in 0..=u16::MAX {
        let r = Rules::from_code(code);
        assert_eq!(Rules::from_code(r.code()), r);
        assert!((1..=MAX_HP).contains(&r.hp[0]) && (1..=MAX_HP).contains(&r.hp[1]));
    }
    assert_eq!(handicap_for(40.0), (3, 3));
    assert_eq!(handicap_for(-120.0), (2, 3));
    assert_eq!(handicap_for(400.0), (1, 3));
    let d = Duel::with_rules(
        1,
        2,
        Rules {
            odds: 0,
            hp: [1, 3],
            draft: false,
            muts: 0,
        },
    );
    assert_eq!((d.players[0].hp, d.players[1].hp), (1, 3));
    assert!(Rules {
        odds: 0,
        hp: [2, 3],
        draft: true,
        muts: muts::RAPID_FIRE
    }
    .describe()
    .contains("handicap"));
}

fn play_rules(seed: u64, rules: Rules, styles: [u8; 2]) -> (Duel, Vec<[u8; 2]>) {
    let mut g = Duel::with_rules(seed, 2, rules);
    let mut log = Vec::new();
    while !g.over {
        let inp = [bot_input(&g, 0, styles[0]), bot_input(&g, 1, styles[1])];
        log.push(inp);
        g.step(inp);
        assert!(log.len() < 2_000_000);
    }
    (g, log)
}

#[test]
fn standard_replays_keep_the_old_format() {
    let (_, log) = play_local(3, 1, [1, 4]);
    let rep = Replay::record(3, 1, ["A".into(), "B".into()], log);
    assert_eq!(&rep.to_bytes()[..4], b"TDR1");
    assert!(rep.verify().is_ok());
}

#[test]
fn draft_changes_rules_and_stays_verifiable() {
    let rules = Rules {
        odds: 0,
        hp: [3, 3],
        draft: true,
        muts: 0,
    };
    let mut changed = 0;
    for seed in 1..=12u64 {
        let (g, log) = play_rules(seed, rules, [1, 4]);
        if g.muts != 0 {
            changed += 1;
        }
        let rep = Replay::record_with(seed, 2, rules, ["A".into(), "B".into()], log);
        let bytes = rep.to_bytes();
        assert_eq!(&bytes[..4], b"TDR2");
        let back = Replay::from_bytes(&bytes).unwrap();
        assert_eq!(back, rep);
        assert_eq!(back.verify().unwrap().score, g.score);
        // Aceleași intrări sub alte reguli nu mai dau replay-ul pretins.
        let mut other = rep.clone();
        other.rules = Rules {
            odds: 0,
            hp: [3, 3],
            draft: true,
            muts: muts::FAST_BULLETS,
        };
        assert!(other.verify().is_err());
    }
    assert!(changed >= 3, "draftul nu a schimbat regulile: {changed}");
}

#[test]
fn handicap_helps_the_weaker_side() {
    let mut wins = [0u32; 2];
    for seed in 1..=30u64 {
        let (g, _) = play_rules(
            seed,
            Rules {
                odds: 0,
                hp: [1, 3],
                draft: false,
                muts: 0,
            },
            [2, 2],
        );
        if let Some(w) = g.winner() {
            wins[w] += 1;
        }
    }
    assert!(wins[1] > wins[0] * 2, "handicapul nu se vede: {wins:?}");
}

#[test]
fn seed_commitment() {
    let (a, b) = ([1u8; 16], [2u8; 16]);
    assert_eq!(net::commit_of(&a), net::commit_of(&a));
    assert_ne!(net::commit_of(&a), net::commit_of(&b));
    assert_ne!(net::seed_from(&a, &b), net::seed_from(&b, &a));
    let mut b2 = b;
    b2[15] ^= 1;
    assert_ne!(net::seed_from(&a, &b), net::seed_from(&a, &b2));
    assert_eq!(
        net::decode_commit(&net::encode_commit(&net::commit_of(&a))),
        Some(net::commit_of(&a))
    );
    assert_eq!(net::decode_nonce(&net::encode_nonce(&b)), Some(b));
    assert_eq!(net::decode_nonce(&[5; 9]), None);
    assert_eq!(net::decode_commit(&[4; 40]), None);
}

#[test]
fn analysis_is_consistent() {
    for seed in [2u64, 5, 9, 21] {
        let (g, log) = play_local(seed, 2, [1, 4]);
        let rep = Replay::record(seed, 2, ["Alfa".into(), "Beta".into()], log);
        let (st, moments) = analysis::analyse(&rep);
        assert_eq!(st.rounds.len(), g.rounds_played as usize);
        for p in 0..2 {
            assert!(st.hits[p] <= st.shots[p]);
            assert!(st.accuracy(p) <= 100);
        }
        let wins = |p: u8| st.rounds.iter().filter(|r| r.1 == p).count() as u8;
        assert_eq!([wins(0), wins(1)], g.score);
        assert!(moments.windows(2).all(|w| w[0].score >= w[1].score));
        assert!(moments.iter().all(|m| m.frame <= g.frame && m.player < 2));
        assert!(analysis::summary(&rep).contains("Alfa"));
    }
}

fn play_fn(seed: u64, f: &dyn Fn(&Duel, usize) -> u8) -> (Duel, Vec<[u8; 2]>) {
    let mut g = Duel::new(seed, 2);
    let mut log = Vec::new();
    while !g.over {
        let inp = [f(&g, 0), f(&g, 1)];
        log.push(inp);
        g.step(inp);
        assert!(log.len() < 2_000_000);
    }
    (g, log)
}

#[test]
fn scripts_parse_and_play() {
    let s = Script::parse(script::EXAMPLE).unwrap();
    // Fără diacritice și cu majuscule merge la fel.
    let plain = Script::parse("CAND pericol SI eschiva == 0 : lateral eschiva\ncand pericol : lateral\ncand zid : ocol\ncand aliniat si foc == 0 : spre foc\ncand dist > 4500 : spre\ncand dist < 1500 : fuga\ncand cadru % 120 < 60 : lateral\naltfel : lateral2\n").unwrap();
    let mut wins = [0u32; 3];
    for seed in 1..=20u64 {
        let (g, _) = play_fn(seed, &|d, me| {
            if me == 0 {
                s.input(d, 0)
            } else {
                bot_input(d, 1, 3)
            }
        });
        let (g2, _) = play_fn(seed, &|d, me| {
            if me == 0 {
                plain.input(d, 0)
            } else {
                bot_input(d, 1, 3)
            }
        });
        assert_eq!(g, g2, "aceeași logică, același meci");
        wins[g.winner().unwrap_or(2)] += 1;
    }
    assert!(
        wins[0] > 0,
        "botul de exemplu nu câștigă niciodată: {wins:?}"
    );
    for (src, line) in [
        ("cand dist > : spre", "Linia 1"),
        ("altfel : spre\ncand viteza > 3 : foc", "Linia 2"),
        ("altfel : zboara", "Linia 1"),
        ("daca dist > 3 : foc", "Linia 1"),
        ("cand (dist > 3 : foc", "Linia 1"),
        ("cand dist > 3 foc", "Linia 1"),
        ("cand dist $ 3 : foc", "Linia 1"),
    ] {
        let e = Script::parse(src).unwrap_err();
        assert!(e.contains(line), "{src} → {e}");
    }
    assert!(Script::parse("# doar un comentariu\n").is_err());
    assert!(Script::parse(&"altfel : spre\n".repeat(65)).is_err());
    assert!(Script::parse(&format!("cand {} : foc", "1 + ".repeat(500) + "1")).is_err());
    assert!(Script::parse(&"x".repeat(9000)).is_err());
    // Împărțirea la zero și numerele mari nu opresc botul.
    let odd = Script::parse("cand 10 / (dx - dx) == 0 si 999999999 * 999999999 * 999999999 != 1 : foc sus jos\naltfel : stanga").unwrap();
    let d = Duel::new(1, 1);
    assert_eq!(odd.input(&d, 0), input::FIRE);
    assert!(script::reference().contains("pericol"));
    let mut r = net::Rng(11);
    let words = [
        "cand", "altfel", ":", "dist", ">", "(", ")", "si", "nu", "5", "foc", "spre", "-", "%",
        "\n", "#", "sau", "==",
    ];
    for _ in 0..5_000 {
        let n = r.below(14) as usize;
        let src: Vec<&str> = (0..n)
            .map(|_| words[r.below(words.len() as u64) as usize])
            .collect();
        if let Ok(sc) = Script::parse(&src.join(" ")) {
            let _ = sc.input(&d, 1);
        }
    }
}

#[test]
fn ghosts_learn_and_play() {
    let mut reps = Vec::new();
    for seed in 1..=6u64 {
        let (_, log) = play_local(seed, 2, [1, 4]);
        reps.push(Replay::record(seed, 2, ["Alfa".into(), "Beta".into()], log));
    }
    let data: Vec<(&Replay, usize)> = reps.iter().map(|r| (r, 0)).collect();
    let ghost = Ghost::train("Alfa", &data);
    assert!(ghost.samples > 1000);
    assert!(ghost.coverage() > 20, "acoperire {}", ghost.coverage());
    let text = ghost.to_text();
    assert_eq!(Ghost::from_text(&text).unwrap(), ghost);
    let (g, _) = play_fn(77, &|d, me| {
        if me == 0 {
            ghost.input(d, 0)
        } else {
            bot_input(d, 1, 4)
        }
    });
    assert!(g.over);
    // Fantoma seamănă cu modelul: în situațiile văzute alege ce a ales cel mai des modelul.
    let empty = Ghost::train("Nimeni", &[]);
    assert_eq!(empty.coverage(), 0);
    let d = Duel::new(5, 1);
    assert_eq!(empty.input(&d, 0), bot_input(&d, 0, 2));
    for bad in [
        "",
        "DUELFANTOMA1\nX\n5\nzz",
        "DUELFANTOMA1\nX\nnu\n",
        "altceva",
    ] {
        assert!(Ghost::from_text(bad).is_err());
    }
    let mut broken = text.clone();
    broken.truncate(text.len() - 10);
    assert!(Ghost::from_text(&broken).is_err());
}

#[test]
fn script_memory_persists_and_resets() {
    // Numără cadrele; trage doar din 10 în 10 cadre numărate de el însuși.
    let s = Script::parse(
        "când m0 % 10 == 9 : foc ; m0 = m0 + 1 ; m1 = m0\naltfel : spre ; m0 = m0 + 1",
    )
    .unwrap();
    let mut bot = ScriptBot::new(s.clone());
    let mut d = Duel::new(3, 1);
    let mut fires = 0;
    for _ in 0..100 {
        let i = bot.input(&d, 0);
        if i & input::FIRE != 0 {
            fires += 1;
        }
        d.step([i, 0]);
    }
    assert_eq!(fires, 10);
    // Fără memorie, m0 rămâne 0 și regula nu se aprinde niciodată.
    assert_eq!(s.input(&d, 0) & input::FIRE, 0);
    // Un meci nou (cadrul scade) golește memoria.
    let mut d3 = Duel::new(3, 1);
    let mut again = 0;
    for _ in 0..9 {
        let i = bot.input(&d3, 0);
        again += (i & input::FIRE != 0) as u32;
        d3.step([i, 0]);
    }
    assert_eq!(again, 0);
    for bad in [
        "altfel : spre ; m4 = 1",
        "altfel : spre ; x = 1",
        "altfel : spre ; m0 == 1",
        "altfel : spre ; m0 = ",
        "altfel : spre ; m0 = 1 ; m1 = 1 ; m2 = 1 ; m3 = 1 ; m0 = 2",
    ] {
        assert!(Script::parse(bad).is_err(), "{bad}");
    }
    assert!(script::reference().contains("m0"));
}

#[test]
fn shadow_tapes_and_legs() {
    for b in 0..64u8 {
        assert_eq!(shadow::mirror(shadow::mirror(b)), b);
    }
    assert_eq!(
        shadow::mirror(input::UP | input::LEFT | input::FIRE),
        input::DOWN | input::RIGHT | input::FIRE
    );
    // Banda: jucătorul (aici un bot) contra botului de referință.
    let record = |seed: u64, style: u8, name: &str| {
        let mut g = Duel::new(seed, 2);
        let mut log = Vec::new();
        while !g.over {
            let inp = [bot_input(&g, 0, style), bot_input(&g, 1, shadow::TAPE_BOT)];
            log.push(inp);
            g.step(inp);
        }
        Replay::record(seed, 2, [name.into(), "Bot".into()], log)
    };
    let tape_a = record(77, 1, "Alfa");
    let tape_b = record(77, 4, "Beta");
    shadow::check_tape(&tape_a, 77, 2).unwrap();
    assert!(shadow::check_tape(&tape_a, 78, 2).is_err());
    assert!(shadow::check_tape(&tape_a, 77, 3).is_err());
    // O „bandă” jucată contra altui bot nu trece.
    let fake = {
        let (_, log) = play_local(77, 2, [1, 4]);
        Replay::record(77, 2, ["Alfa".into(), "Bot".into()], log)
    };
    assert!(shadow::check_tape(&fake, 77, 2).is_err());
    // Manșa lui Alfa contra benzii lui Beta.
    let (g, log) = shadow::play_leg(&tape_b, |d| bot_input(d, 0, 2));
    assert!(g.over);
    let leg = Replay::record(77, 2, ["Alfa".into(), "Beta (bandă)".into()], log);
    shadow::check_leg(&leg, &tape_b).unwrap();
    assert!(
        shadow::check_leg(&leg, &tape_a).is_err(),
        "manșa nu e contra acestei benzi"
    );
    // O manșă în care „umbra” a fost ajutată este respinsă.
    let mut cheat = leg.inputs.clone();
    for c in cheat.iter_mut().take(60) {
        c[1] = 0;
    }
    let (_, relog) = {
        let mut g = Duel::new(77, 2);
        let mut l = Vec::new();
        for c in &cheat {
            if g.over {
                break;
            }
            l.push(*c);
            g.step(*c);
        }
        while !g.over {
            l.push([0, 0]);
            g.step([0, 0]);
        }
        (g, l)
    };
    let forged = Replay::record(77, 2, ["Alfa".into(), "Beta (bandă)".into()], relog);
    assert!(forged.verify().is_ok());
    assert!(shadow::check_leg(&forged, &tape_b).is_err());
    // Determinism: aceeași manșă, același rezultat.
    let (g2, _) = shadow::play_leg(&tape_b, |d| bot_input(d, 0, 2));
    assert_eq!(g, g2);
}

#[test]
fn neural_ghost_learns_and_round_trips() {
    use duel_core::ghost::{AnyGhost, Ghost};
    use duel_core::neuro::{agreement, features, Neuro, N_IN};
    // Trei meciuri ale aceluiași bot (stilul 1) contra unor adversari diferiți.
    let reps: Vec<Replay> = [(11u64, 2u8), (12, 3), (13, 4)]
        .iter()
        .map(|&(seed, opp)| {
            let (_, log) = play_local(seed, 2, [1, opp]);
            Replay::record(seed, 2, ["Elev".into(), "Adversar".into()], log)
        })
        .collect();
    let train: Vec<(&Replay, usize)> = reps[..2].iter().map(|r| (r, 0)).collect();
    let held: Vec<(&Replay, usize)> = vec![(&reps[2], 0)];
    let net = Neuro::train("Elev", &train);
    assert!(net.samples > 500);
    // Determinism: aceeași antrenare, aceeași rețea.
    assert_eq!(net, Neuro::train("Elev", &train));
    // Pe datele de antrenare, rețeaua nimerește mișcarea mult mai des decât „stă pe loc”.
    let (exact, mv, fire) = agreement(|d, me| net.input(d, me), &train);
    let (idle, idle_mv, _) = agreement(|_, _| 0, &train);
    assert!(mv > idle_mv + 0.15, "mișcare {mv:.2} față de {idle_mv:.2}");
    assert!(exact > idle, "exact {exact:.2} față de {idle:.2}");
    assert!(fire > 0.5);
    // Pe un meci nevăzut rămâne peste „stă pe loc”.
    let (_, mv_held, _) = agreement(|d, me| net.input(d, me), &held);
    let (_, idle_held, _) = agreement(|_, _| 0, &held);
    assert!(mv_held > idle_held, "{mv_held:.2} față de {idle_held:.2}");
    // Fișierul se scrie și se citește fără pierderi; ambele feluri trec prin același încărcător.
    let text = net.to_text();
    assert_eq!(Neuro::from_text(&text).unwrap(), net);
    assert!(matches!(
        AnyGhost::from_text(&text),
        Ok(AnyGhost::Neural(_))
    ));
    let table = Ghost::train("Elev", &train).to_text();
    assert!(matches!(
        AnyGhost::from_text(&table),
        Ok(AnyGhost::Table(_))
    ));
    for bad in [
        "DUELFANTOMA2\nx\n3\nzz\n",
        "DUELFANTOMA2\n",
        &text[..text.len() / 2],
        &text.replace("3f", "7f")[..],
    ] {
        let _ = Neuro::from_text(bad); // nu are voie să intre în panică
    }
    assert!(Neuro::from_text("DUELFANTOMA2\nx\n3\nzz\n").is_err());
    // Trăsăturile sunt finite și mărginite.
    let g = Duel::new(5, 2);
    let f = features(&g, 1);
    assert_eq!(f.len(), N_IN);
    assert!(f.iter().all(|v| v.is_finite() && v.abs() <= 2.0));
    // Fantoma poate juca un meci întreg.
    let mut d = Duel::new(9, 1);
    let mut n = 0;
    while !d.over && n < 20_000 {
        let i = [net.input(&d, 0), bot_input(&d, 1, 3)];
        d.step(i);
        n += 1;
    }
    assert!(d.over);
}

#[test]
fn live_shadow_legs() {
    let mut g = Duel::new(31, 2);
    let mut log = Vec::new();
    while !g.over {
        let inp = [bot_input(&g, 0, 1), bot_input(&g, 1, shadow::TAPE_BOT)];
        log.push(inp);
        g.step(inp);
    }
    let tape = Replay::record(31, 2, ["Beta".into(), "Bot".into()], log);
    let (end, log) = shadow::play_leg_live(&tape, |d| bot_input(d, 0, 2));
    assert!(end.over);
    let leg = Replay::record(31, 2, ["Alfa".into(), "Beta (umbră)".into()], log);
    shadow::check_leg_live(&leg, &tape).unwrap();
    // O manșă contra benzii oarbe nu trece drept manșă contra umbrei vii, și invers.
    assert!(shadow::check_leg(&leg, &tape).is_err());
    let (_, blind) = shadow::play_leg(&tape, |d| bot_input(d, 0, 2));
    let blind = Replay::record(31, 2, ["Alfa".into(), "Beta (bandă)".into()], blind);
    assert!(shadow::check_leg_live(&blind, &tape).is_err());
    // Umbra vie chiar reacționează: trage și se mișcă după capătul benzii.
    let acts = leg.inputs.iter().filter(|i| i[1] != 0).count();
    assert!(
        acts * 2 > leg.inputs.len(),
        "{acts} din {}",
        leg.inputs.len()
    );
    // Aceeași bandă, aceeași manșă.
    let (end2, _) = shadow::play_leg_live(&tape, |d| bot_input(d, 0, 2));
    assert_eq!(end, end2);
}
