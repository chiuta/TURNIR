//! Duelul cu umbra: doi jucători se înfruntă fără să fie vreodată conectați
//! simultan. Fiecare își înregistrează o *bandă* (un meci contra botului, pe o
//! sămânță impusă), apoi joacă o *manșă* contra benzii adversarului, care își
//! repetă orbește intrările, oglindite, din partea cealaltă a arenei.

use crate::bot::bot_input;
use crate::game::{input, Duel, Rules};
use crate::ghost::Ghost;
use crate::replay::Replay;
use crate::rollback::Game;

/// Stilul botului contra căruia se înregistrează benzile.
pub const TAPE_BOT: u8 = 3;

/// Oglindește o intrare față de centrul arenei (stânga ↔ dreapta, sus ↔ jos).
pub fn mirror(b: u8) -> u8 {
    let mut o = b & (input::FIRE | input::DASH);
    if b & input::UP != 0 {
        o |= input::DOWN;
    }
    if b & input::DOWN != 0 {
        o |= input::UP;
    }
    if b & input::LEFT != 0 {
        o |= input::RIGHT;
    }
    if b & input::RIGHT != 0 {
        o |= input::LEFT;
    }
    o
}

/// Intrarea umbrei la cadrul `frame`; după capătul benzii, umbra stă pe loc.
pub fn tape_input(tape: &Replay, frame: usize) -> u8 {
    tape.inputs
        .get(frame)
        .map(|i| mirror(i[0]) & 0x3F)
        .unwrap_or(0)
}

/// Verifică forma unei benzi: sămânța și ținta cerute, reguli standard,
/// jucătorul pe partea A și botul de referință pe partea B.
pub fn check_tape(tape: &Replay, seed: u64, target: u8) -> Result<(), String> {
    tape.verify()?;
    if tape.seed != seed || tape.target != target || tape.rules != Rules::default() {
        return Err("Banda nu este înregistrată pe sămânța, ținta și regulile cerute.".into());
    }
    let mut g = tape.start();
    for (f, inp) in tape.inputs.iter().enumerate() {
        if inp[1] != bot_input(&g, 1, TAPE_BOT) {
            return Err(format!(
                "Banda nu este jucată contra botului de referință (cadrul {f})."
            ));
        }
        g.step(*inp);
    }
    Ok(())
}

/// Verifică o manșă: aceeași sămânță și țintă ca banda, reguli standard, iar
/// partea B a jucat exact intrările oglindite ale benzii.
pub fn check_leg(leg: &Replay, tape: &Replay) -> Result<(), String> {
    leg.verify()?;
    if leg.seed != tape.seed || leg.target != tape.target || leg.rules != Rules::default() {
        return Err("Manșa nu s-a jucat pe sămânța și regulile benzii.".into());
    }
    for (f, inp) in leg.inputs.iter().enumerate() {
        if inp[1] != tape_input(tape, f) {
            return Err(format!(
                "În manșă, umbra nu repetă banda adversarului (cadrul {f})."
            ));
        }
    }
    Ok(())
}

/// Joacă o manșă contra benzii, cu intrările date de `pilot` pentru partea A.
pub fn play_leg(tape: &Replay, mut pilot: impl FnMut(&Duel) -> u8) -> (Duel, Vec<[u8; 2]>) {
    let mut g = tape.start();
    let mut log = Vec::new();
    while !g.over && log.len() < crate::replay::MAX_FRAMES {
        let inp = [pilot(&g) & 0x3F, tape_input(tape, log.len())];
        log.push(inp);
        g.step(inp);
    }
    (g, log)
}

// ---------- umbra vie ----------
//
// Banda oarbă nu reacționează la adversar și pierde aproape mereu. Umbra vie
// este fantoma-tabel învățată din bandă: în situațiile pe care banda le-a
// întâlnit face ce a făcut jucătorul, în rest joacă botul standard. Este
// deterministă (doar întregi), deci serverul o poate reface din bandă.

/// Fantoma care joacă în locul benzii.
pub fn live_shadow(tape: &Replay) -> Ghost {
    Ghost::train(&tape.names[0], &[(tape, 0)])
}

/// Verifică o manșă jucată contra umbrei vii a benzii.
pub fn check_leg_live(leg: &Replay, tape: &Replay) -> Result<(), String> {
    leg.verify()?;
    if leg.seed != tape.seed || leg.target != tape.target || leg.rules != Rules::default() {
        return Err("Manșa nu s-a jucat pe sămânța și regulile benzii.".into());
    }
    let ghost = live_shadow(tape);
    let mut g = leg.start();
    for (f, inp) in leg.inputs.iter().enumerate() {
        if inp[1] != ghost.input(&g, 1) & 0x3F {
            return Err(format!(
                "În manșă, umbra nu joacă așa cum ar juca fantoma benzii (cadrul {f})."
            ));
        }
        g.step(*inp);
    }
    Ok(())
}

/// Joacă o manșă contra umbrei vii.
pub fn play_leg_live(tape: &Replay, mut pilot: impl FnMut(&Duel) -> u8) -> (Duel, Vec<[u8; 2]>) {
    let ghost = live_shadow(tape);
    let mut g = tape.start();
    let mut log = Vec::new();
    while !g.over && log.len() < crate::replay::MAX_FRAMES {
        let inp = [pilot(&g) & 0x3F, ghost.input(&g, 1) & 0x3F];
        log.push(inp);
        g.step(inp);
    }
    (g, log)
}

// ---------- meci oficial contra unei fantome ----------

/// Verifică un meci jucat contra unei fantome date, care ține partea B: sămânța
/// și ținta cerute, reguli standard, iar partea B a jucat exact ca fantoma.
pub fn check_vs_ghost(rep: &Replay, ghost: &Ghost, seed: u64, target: u8) -> Result<(), String> {
    rep.verify()?;
    if rep.seed != seed || rep.target != target || rep.rules != Rules::default() {
        return Err("Meciul nu s-a jucat pe sămânța, ținta și regulile cerute.".into());
    }
    let mut g = rep.start();
    for (f, inp) in rep.inputs.iter().enumerate() {
        if inp[1] != ghost.input(&g, 1) & 0x3F {
            return Err(format!(
                "Partea B nu joacă așa cum ar juca fantoma (cadrul {f})."
            ));
        }
        g.step(*inp);
    }
    Ok(())
}

/// Joacă un meci contra unei fantome care ține partea B.
pub fn play_vs_ghost(
    seed: u64,
    target: u8,
    ghost: &Ghost,
    mut pilot: impl FnMut(&Duel) -> u8,
) -> (Duel, Vec<[u8; 2]>) {
    let mut g = Duel::new(seed, target);
    let mut log = Vec::new();
    while !g.over && log.len() < crate::replay::MAX_FRAMES {
        let inp = [pilot(&g) & 0x3F, ghost.input(&g, 1) & 0x3F];
        log.push(inp);
        g.step(inp);
    }
    (g, log)
}
