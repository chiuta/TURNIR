//! Interpretorul WebAssembly, comparat cu același cod compilat nativ.

use duel_core::bot::bot_input;
use duel_core::game::Duel;
use duel_core::rollback::Game;
use duel_core::wasm::{view, Instance, WasmBot, THINK_FUEL, VIEW_MAX};

#[allow(dead_code)]
mod logic {
    include!("../../../examples/bot-wasm/src/logic.rs");
}
#[allow(dead_code)]
mod mix {
    include!("../../../examples/bot-wasm/src/mix.rs");
}

const BOT: &[u8] = include_bytes!("fixtures/bot-exemplu.wasm");
const HANG: &[u8] = include_bytes!("fixtures/bot-blocat.wasm");
const PROBE: &[u8] = include_bytes!("fixtures/bot-proba.wasm");

#[test]
fn instruction_mix_matches_native() {
    let mut inst = Instance::load(PROBE).unwrap();
    for (seed, rounds) in [
        (0u32, 0u32),
        (1, 1),
        (7, 50),
        (123_456_789, 500),
        (u32::MAX, 2_000),
        (42, 20_000),
    ] {
        let mut fuel = 50_000_000;
        let got = inst
            .call("think", &[seed as u64, rounds as u64], &mut fuel)
            .unwrap()
            .unwrap() as u32;
        assert_eq!(got, mix::mix(seed, rounds), "seed {seed}, {rounds} runde");
        assert!(fuel < 50_000_000);
    }
}

#[test]
fn wasm_bot_decides_like_native_code() {
    for (seed, me) in [(3u64, 0usize), (4, 1), (99, 0)] {
        let mut bot = WasmBot::load(BOT).unwrap();
        let mut d = Duel::new(seed, 2);
        let mut frames = 0;
        while !d.over && frames < 30_000 {
            let mut v = view(&d, 64);
            v.truncate(VIEW_MAX);
            let want = logic::decide(&v, v.len(), me) as u8 & 63;
            let got = bot.input(&d, me);
            assert_eq!(got, want, "sămânța {seed}, cadrul {frames}");
            assert!(bot.dead.is_none(), "{:?}", bot.dead);
            let other = bot_input(&d, 1 - me, 3);
            d.step(if me == 0 { [got, other] } else { [other, got] });
            frames += 1;
        }
        assert!(d.over, "meciul trebuie să se încheie");
    }
}

#[test]
fn runaway_bot_is_stopped_by_fuel() {
    let mut bot = WasmBot::load(HANG).unwrap();
    let d = Duel::new(1, 1);
    assert_eq!(bot.input(&d, 0), 0);
    assert!(
        bot.dead.as_deref().unwrap().contains("buget"),
        "{:?}",
        bot.dead
    );
    // După oprire stă pe loc, fără să mai fie rulat.
    assert_eq!(bot.input(&d, 0), 0);
    let mut inst = Instance::load(HANG).unwrap();
    let mut fuel = 1_000;
    assert!(inst.call("think", &[0, 0], &mut fuel).is_err());
    assert_eq!(fuel, 0);
    const { assert!(THINK_FUEL >= 1_000_000) };
}

#[test]
fn bad_modules_are_rejected() {
    assert!(WasmBot::load(b"nu e wasm").is_err());
    assert!(
        WasmBot::load(&[0, 0x61, 0x73, 0x6D, 1, 0, 0, 0]).is_err(),
        "fără exporturi"
    );
    // Secțiune de importuri cu un element: refuzat înainte de orice altceva.
    let err = Instance::load(&[0, 0x61, 0x73, 0x6D, 1, 0, 0, 0, 2, 1, 1])
        .err()
        .unwrap();
    assert!(err.contains("import"), "{err}");
    // Fișiere trunchiate sau stricate nu au voie să producă panică.
    for cut in [9, 20, 60, 200, BOT.len() - 1] {
        let _ = WasmBot::load(&BOT[..cut.min(BOT.len())]);
    }
    for i in (8..BOT.len()).step_by(7) {
        let mut b = BOT.to_vec();
        b[i] ^= 0x55;
        if let Ok(mut bot) = WasmBot::load(&b) {
            let d = Duel::new(1, 1);
            let _ = bot.input(&d, 0);
        }
    }
}
