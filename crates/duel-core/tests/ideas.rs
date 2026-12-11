//! Probe pentru ideile din 0.10: licitație, ramuri de replay, imn, stil, meci contra fantomei, buget.

use duel_core::auction;
use duel_core::bot::bot_input;
use duel_core::game::{Duel, Rules, MAX_HP};
use duel_core::ghost::Ghost;
use duel_core::replay::{branch_point, Replay};
use duel_core::rollback::Game;
use duel_core::{midi, shadow, style};

fn play(seed: u64, target: u8, styles: [u8; 2]) -> Replay {
    let mut g = Duel::new(seed, target);
    let mut log = Vec::new();
    while !g.over {
        let inp = [bot_input(&g, 0, styles[0]), bot_input(&g, 1, styles[1])];
        log.push(inp);
        g.step(inp);
    }
    Replay::record(seed, target, ["Unu".into(), "Doi".into()], log)
}

#[test]
fn handicap_auction_and_draw_odds() {
    assert_eq!(auction::rules([1, 1]), Rules::default());
    let r = auction::rules([2, 0]);
    assert_eq!((r.hp, r.odds), ([MAX_HP - 2, MAX_HP], 1));
    let r = auction::rules([0, 1]);
    assert_eq!((r.hp, r.odds), ([MAX_HP, MAX_HP - 1], 2));
    assert_eq!(
        auction::rules([9, 0]).hp[0],
        1,
        "oferta se limitează la o viață rămasă"
    );
    for bids in [[0, 0], [2, 0], [0, 2], [1, 2]] {
        let r = auction::rules(bids);
        assert_eq!(Rules::from_code(r.code()), r);
    }
    assert_eq!(auction::commit(2, "abc"), auction::commit(2, "abc"));
    assert_ne!(auction::commit(2, "abc"), auction::commit(1, "abc"));
    assert_ne!(auction::commit(2, "abc"), auction::commit(2, "abd"));
    // Doi jucători care stau pe loc: fără avantaj, rundele sunt egale; cu avantaj, sunt ale lui B.
    let idle = |rules: Rules| {
        let mut g = Duel::with_rules(5, 2, rules);
        while !g.over {
            g.step([0, 0]);
        }
        (g.score, g.winner())
    };
    assert_eq!(idle(Rules::default()), ([0, 0], None));
    assert_eq!(
        idle(Rules {
            odds: 2,
            ..Rules::default()
        }),
        ([0, 2], Some(1))
    );
    // Cu vieți inegale, cel cu mai multe vieți câștigă runda la timp: avantajul contează doar la egal.
    assert_eq!(idle(auction::rules([0, 1])).1, Some(0));
}

#[test]
fn replay_branches() {
    let base = play(21, 2, [1, 3]);
    assert!(branch_point(&base, &base).is_err());
    // De la cadrul 120, A joacă altfel; B își repetă intrările din meciul de bază.
    let cut = 120;
    let mut g = base.start();
    let mut log = Vec::new();
    for inp in &base.inputs[..cut] {
        log.push(*inp);
        g.step(*inp);
    }
    while !g.over && log.len() < 40_000 {
        let b = base.inputs.get(log.len()).map(|i| i[1]).unwrap_or(0);
        let inp = [bot_input(&g, 0, 4), b];
        log.push(inp);
        g.step(inp);
    }
    assert!(g.over);
    let branch = Replay::record(21, 2, ["Unu".into(), "Doi".into()], log);
    let (frame, side) = branch_point(&base, &branch).unwrap();
    assert!(frame >= cut && side == 0, "cadrul {frame}, partea {side}");
    // Un meci cu altă sămânță, sau în care ambele părți joacă altfel, nu este o ramură.
    assert!(branch_point(&base, &play(22, 2, [1, 3])).is_err());
    assert!(branch_point(&base, &play(21, 2, [2, 4])).is_err());
}

#[test]
fn match_anthem_is_a_valid_deterministic_midi_file() {
    let rep = play(8, 2, [1, 3]);
    let (bytes, notes) = midi::anthem(&rep);
    assert_eq!(midi::anthem(&rep).0, bytes);
    assert!(notes > 10, "{notes} note");
    assert_eq!(&bytes[..4], b"MThd");
    assert_eq!(&bytes[14..18], b"MTrk");
    let len = u32::from_be_bytes(bytes[18..22].try_into().unwrap()) as usize;
    assert_eq!(bytes.len(), 22 + len);
    assert_eq!(&bytes[bytes.len() - 3..], [0xFF, 0x2F, 0x00]);
    // Alt meci, altă piesă.
    assert_ne!(midi::anthem(&play(9, 2, [1, 3])).0, bytes);
}

#[test]
fn style_fingerprint() {
    let refs: Vec<Replay> = (1..=4)
        .map(|s| play(s, 2, [1, 2 + (s % 3) as u8]))
        .collect();
    let rr: Vec<(&Replay, usize)> = refs.iter().map(|r| (r, 0)).collect();
    let same = play(50, 2, [1, 3]);
    let other = play(50, 2, [4, 3]);
    let a = style::compare("Unu", &rr, (&same, 0)).unwrap();
    let b = style::compare("Unu", &rr, (&other, 0)).unwrap();
    // Două stiluri apropiate ale botului standard nu se disting sigur între ele (limită cunoscută),
    // deci proba cere doar ca același jucător să nu fie semnalat și ca numerele să fie plauzibile.
    assert!((0.0..=1.0).contains(&a.candidate) && (0.0..=1.0).contains(&b.candidate));
    assert_eq!(a.own.len(), 4);
    assert!(a.profile.frames > 100 && a.profile.changes_per_sec > 0.0);
    assert!(
        !a.flags.iter().any(|f| f.contains("diferă de felul")),
        "{:?}",
        a.flags
    );
    assert!(style::compare("Unu", &rr[..1], (&same, 0)).is_err());
    assert_eq!(style::profile(&same, 0), style::profile(&same, 0));
}

#[test]
fn official_match_against_a_ghost() {
    let tapes: Vec<Replay> = (1..=3).map(|s| play(s, 2, [1, 3])).collect();
    let data: Vec<(&Replay, usize)> = tapes.iter().map(|r| (r, 0)).collect();
    let ghost = Ghost::train("Unu", &data);
    let (g, log) = shadow::play_vs_ghost(77, 2, &ghost, |d| bot_input(d, 0, 2));
    assert!(g.over);
    let rep = Replay::record(77, 2, ["Trei".into(), "Unu (fantomă)".into()], log);
    shadow::check_vs_ghost(&rep, &ghost, 77, 2).unwrap();
    assert!(shadow::check_vs_ghost(&rep, &ghost, 78, 2).is_err());
    // Altă fantomă (învățată din alte meciuri) nu ar fi jucat la fel.
    let other = Ghost::train("Unu", &[(&tapes[0], 1)]);
    assert!(shadow::check_vs_ghost(&rep, &other, 77, 2).is_err());
    // Un meci obișnuit între boți nu trece drept meci contra fantomei.
    assert!(shadow::check_vs_ghost(&play(77, 2, [2, 3]), &ghost, 77, 2).is_err());
}

#[test]
fn bot_difficulty_by_fuel() {
    use duel_core::wasm::WasmBot;
    let bytes = include_bytes!("fixtures/bot-exemplu.wasm");
    let run = |fuel: u64| {
        let mut bot = WasmBot::load(bytes).unwrap();
        bot.fuel = fuel;
        let mut d = Duel::new(3, 1);
        let mut acted = 0;
        for _ in 0..600 {
            let i = bot.input(&d, 0);
            acted += (i != 0) as u32;
            d.step([i, bot_input(&d, 1, 3)]);
            if d.over {
                break;
            }
        }
        (acted, bot.skipped, bot.dead.is_some())
    };
    let (full, skipped, dead) = run(2_000_000);
    assert!(full > 100 && skipped == 0 && !dead);
    // Cu un buget prea mic pentru o decizie, botul pierde cadrele, dar nu este oprit.
    let (tiny, skipped, dead) = run(20);
    assert_eq!((tiny, dead), (0, false));
    assert!(skipped > 100);
}
