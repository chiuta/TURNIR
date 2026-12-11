//! Imnul meciului: un replay scris ca fișier MIDI. Aceleași intrări dau mereu
//! aceeași piesă: focurile sunt note (înălțimea vine din poziția trăgătorului),
//! loviturile sunt tobe, eschivele sunt note înalte scurte, iar sfârșitul unei
//! runde este un acord.

use crate::game::{event, ARENA_H};
use crate::replay::Replay;
use crate::rollback::Game;

/// 480 de unități pe pătrime, 120 de bătăi pe minut: un cadru (1/60 s) = 16 unități.
const TICKS_PER_FRAME: u32 = 16;
/// Gamă pentatonică, de jos în sus.
const SCALE: [u8; 10] = [57, 60, 62, 64, 67, 69, 72, 74, 76, 79];

fn varlen(mut v: u32, out: &mut Vec<u8>) {
    let mut stack = vec![(v & 0x7F) as u8];
    v >>= 7;
    while v > 0 {
        stack.push((v & 0x7F) as u8 | 0x80);
        v >>= 7;
    }
    out.extend(stack.iter().rev());
}

/// Întoarce octeții unui fișier MIDI standard (format 0) și numărul de note.
pub fn anthem(rep: &Replay) -> (Vec<u8>, usize) {
    // (moment, pornit?, canal, notă, tărie)
    let mut ev: Vec<(u32, bool, u8, u8, u8)> = Vec::new();
    let mut note = |t: u32, len: u32, ch: u8, n: u8, vel: u8| {
        ev.push((t, true, ch, n, vel));
        ev.push((t + len, false, ch, n, 0));
    };
    let mut g = rep.start();
    let mut frame = 0u32;
    for inp in &rep.inputs {
        if g.over {
            break;
        }
        g.step(*inp);
        frame += 1;
        let (t, e) = (frame * TICKS_PER_FRAME, g.events);
        for (who, shot, hit, dodge) in [
            (0usize, event::SHOT_A, event::HIT_A, event::DODGE_A),
            (1, event::SHOT_B, event::HIT_B, event::DODGE_B),
        ] {
            let y = g.players[who].y.clamp(0, ARENA_H - 1) as usize;
            let pitch = SCALE[(ARENA_H as usize - 1 - y) * SCALE.len() / ARENA_H as usize];
            if e & shot != 0 {
                note(t, 120, who as u8, pitch - 12 * who as u8, 72);
            }
            if e & hit != 0 {
                note(t, 60, 9, if who == 0 { 36 } else { 38 }, 112);
            }
            if e & dodge != 0 {
                note(t, 40, who as u8, pitch + 12, 60);
            }
        }
        if e & event::ROUND_END != 0 {
            for n in [48u8, 55, 60, 64] {
                note(t, 480, 2, n, 90);
            }
        }
    }
    let notes = ev.len() / 2;
    // La același moment, opririle vin înaintea pornirilor.
    ev.sort_by_key(|x| (x.0, x.1));
    let mut track = vec![0x00, 0xFF, 0x51, 0x03, 0x07, 0xA1, 0x20];
    // Instrumente: A = pian, B = marimba, acorduri = coarde.
    for (ch, prog) in [(0u8, 0u8), (1, 12), (2, 48)] {
        track.extend([0x00, 0xC0 | ch, prog]);
    }
    let mut last = 0u32;
    for (t, on, ch, n, vel) in ev {
        varlen(t - last, &mut track);
        last = t;
        track.extend([if on { 0x90 } else { 0x80 } | ch, n, vel]);
    }
    track.extend([0x00, 0xFF, 0x2F, 0x00]);
    let mut out = b"MThd".to_vec();
    out.extend([0, 0, 0, 6, 0, 0, 0, 1, 0x01, 0xE0]);
    out.extend(b"MTrk");
    out.extend((track.len() as u32).to_be_bytes());
    out.extend(track);
    (out, notes)
}
