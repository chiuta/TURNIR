//! Fantoma neurală: o rețea mică (un strat ascuns) care învață, din replay-urile
//! unui jucător, ce taste apasă în fiecare situație. Spre deosebire de tabelul din
//! `ghost`, vede poziții continue și proiectilul cel mai apropiat, deci poate
//! generaliza la situații pe care nu le-a întâlnit întocmai.
//!
//! Calculele sunt în virgulă mobilă. Asta nu atinge determinismul replay-urilor:
//! un replay păstrează intrările, nu pilotul care le-a produs.
#![allow(clippy::needless_range_loop)]

use crate::bot::{line_blocked, threat};
use crate::game::{input, Duel, ARENA_H, ARENA_W, MAX_HP};
use crate::replay::Replay;
use crate::rollback::Game;

pub const N_IN: usize = 20;
pub const N_HID: usize = 24;
pub const N_OUT: usize = 6;
const MAGIC: &str = "DUELFANTOMA2";
/// Siguranța medie sub care fantoma lasă botul standard să joace (ales prin măsurători, vezi README).
pub const CAUTION: f32 = 0.3;

/// Trăsăturile stării, văzute de jucătorul `me`, aduse în jurul intervalului [−1, 1].
pub fn features(d: &Duel, me: usize) -> [f32; N_IN] {
    let (p, o) = (d.players[me], d.players[1 - me]);
    let (w, h) = (ARENA_W as f32, ARENA_H as f32);
    let (dx, dy) = ((o.x - p.x) as f32 / w, (o.y - p.y) as f32 / h);
    let mut f = [0f32; N_IN];
    f[0] = dx;
    f[1] = dy;
    f[2] = dx.abs().max(dy.abs());
    f[3] = p.x as f32 / w * 2.0 - 1.0;
    f[4] = p.y as f32 / h * 2.0 - 1.0;
    f[5] = p.hp as f32 / MAX_HP as f32;
    f[6] = o.hp as f32 / MAX_HP as f32;
    f[7] = (p.fire_cd == 0) as u8 as f32;
    f[8] = (p.dash_cd == 0) as u8 as f32;
    f[9] = (o.fire_cd == 0) as u8 as f32;
    f[10] = (o.dash_t > 0) as u8 as f32;
    f[11] = line_blocked(p.x, p.y, o.x, o.y, d.muts) as u8 as f32;
    f[12] = threat(d, me).is_some() as u8 as f32;
    // Cel mai apropiat proiectil al adversarului.
    let near = d
        .bullets
        .iter()
        .filter(|b| b.owner as usize != me)
        .min_by_key(|b| (b.x - p.x).abs().max((b.y - p.y).abs()));
    if let Some(b) = near {
        f[13] = 1.0;
        f[14] = (b.x - p.x) as f32 / w;
        f[15] = (b.y - p.y) as f32 / h;
        f[16] = b.dx.signum() as f32;
        f[17] = b.dy.signum() as f32;
    }
    f[18] = p.fx as f32;
    f[19] = p.fy as f32;
    f
}

#[derive(Clone, Debug, PartialEq)]
pub struct Neuro {
    pub name: String,
    pub samples: u32,
    w1: Vec<f32>, // N_HID × (N_IN + 1)
    w2: Vec<f32>, // N_OUT × (N_HID + 1)
    /// Pragul fiecărei taste, ales ca rețeaua să o apese la fel de des ca jucătorul.
    thr: [f32; N_OUT],
}

struct Lcg(u64);

impl Lcg {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
    fn unit(&mut self) -> f32 {
        (self.next() % 1_000_000) as f32 / 1_000_000.0
    }
}

fn sigmoid(x: f32) -> f32 {
    1.0 / (1.0 + (-x).exp())
}

/// Perechile (trăsături, intrare) ale jucătorului imitat, din cadrele jucate efectiv.
pub fn samples_of(data: &[(&Replay, usize)]) -> Vec<([f32; N_IN], u8)> {
    let mut out = Vec::new();
    for (rep, who) in data {
        let who = (*who).min(1);
        let mut g = rep.start();
        for inp in &rep.inputs {
            if g.over {
                break;
            }
            if g.intermission == 0 {
                out.push((features(&g, who), inp[who] & 63));
            }
            g.step(*inp);
        }
    }
    out
}

impl Neuro {
    fn forward(&self, x: &[f32; N_IN]) -> ([f32; N_HID], [f32; N_OUT]) {
        let mut h = [0f32; N_HID];
        for (j, hj) in h.iter_mut().enumerate() {
            let row = &self.w1[j * (N_IN + 1)..(j + 1) * (N_IN + 1)];
            let mut s = row[N_IN];
            for i in 0..N_IN {
                s += row[i] * x[i];
            }
            *hj = s.tanh();
        }
        let mut y = [0f32; N_OUT];
        for (k, yk) in y.iter_mut().enumerate() {
            let row = &self.w2[k * (N_HID + 1)..(k + 1) * (N_HID + 1)];
            let mut s = row[N_HID];
            for j in 0..N_HID {
                s += row[j] * h[j];
            }
            *yk = sigmoid(s);
        }
        (h, y)
    }

    /// Antrenare prin coborâre pe gradient, cu ordine și inițializare fixe:
    /// aceleași replay-uri dau mereu aceeași fantomă pe aceeași platformă.
    pub fn train(name: &str, data: &[(&Replay, usize)]) -> Neuro {
        let set = samples_of(data);
        let mut rng = Lcg(0x5EED_F00D);
        let mut net = Neuro {
            name: crate::net::clean_name(name),
            samples: set.len() as u32,
            w1: (0..N_HID * (N_IN + 1))
                .map(|_| (rng.unit() - 0.5) * 0.6)
                .collect(),
            w2: (0..N_OUT * (N_HID + 1))
                .map(|_| (rng.unit() - 0.5) * 0.6)
                .collect(),
            thr: [0.5; N_OUT],
        };
        if set.is_empty() {
            return net;
        }
        let epochs = (600_000 / set.len()).clamp(3, 40);
        for epoch in 0..epochs {
            let lr = 0.08 / (1.0 + epoch as f32 * 0.15);
            for _ in 0..set.len() {
                let (x, t) = &set[(rng.next() % set.len() as u64) as usize];
                let (h, y) = net.forward(x);
                // Entropie încrucișată cu sigmoid: gradientul la ieșire este y − țintă.
                let mut gh = [0f32; N_HID];
                for k in 0..N_OUT {
                    let g = y[k] - ((t >> k) & 1) as f32;
                    let row = &mut net.w2[k * (N_HID + 1)..(k + 1) * (N_HID + 1)];
                    for j in 0..N_HID {
                        gh[j] += g * row[j];
                        row[j] -= lr * g * h[j];
                    }
                    row[N_HID] -= lr * g;
                }
                for j in 0..N_HID {
                    let g = gh[j] * (1.0 - h[j] * h[j]);
                    let row = &mut net.w1[j * (N_IN + 1)..(j + 1) * (N_IN + 1)];
                    for i in 0..N_IN {
                        row[i] -= lr * g * x[i];
                    }
                    row[N_IN] -= lr * g;
                }
            }
        }
        // Praguri: tasta k se apasă pe atâtea cadre câte a apăsat-o jucătorul.
        let outs: Vec<[f32; N_OUT]> = set.iter().map(|(x, _)| net.forward(x).1).collect();
        for k in 0..N_OUT {
            let pressed = set.iter().filter(|(_, t)| (t >> k) & 1 == 1).count();
            let mut v: Vec<f32> = outs.iter().map(|o| o[k]).collect();
            v.sort_by(|a, b| b.total_cmp(a));
            net.thr[k] = if pressed == 0 {
                2.0
            } else if pressed >= v.len() {
                -1.0
            } else {
                (v[pressed - 1] + v[pressed]) / 2.0
            };
        }
        net
    }

    /// Intrarea fantomei pentru jucătorul `me`. Când rețeaua e nesigură (ieșirile
    /// stau aproape de praguri) sau vine un proiectil și ea nu se ferește, joacă
    /// botul standard: imitația rămâne unde rețeaua știe, iar restul nu e improvizat.
    pub fn input(&self, d: &Duel, me: usize) -> u8 {
        self.input_with(d, me, CAUTION)
    }

    /// Rețeaua decide singură în această stare?
    fn trusts(&self, d: &Duel, me: usize, y: &[f32; N_OUT], caution: f32) -> bool {
        if caution <= 0.0 {
            return true;
        }
        let sure = (0..N_OUT).map(|k| (y[k] - self.thr[k]).abs()).sum::<f32>() / N_OUT as f32;
        let dodging = (0..4).any(|k| y[k] > self.thr[k]) || y[5] > self.thr[5];
        sure >= caution && (threat(d, me).is_none() || dodging)
    }

    /// În ce parte din cadrele date decide rețeaua, nu botul standard.
    pub fn own_share(&self, data: &[(&Replay, usize)], caution: f32) -> f64 {
        let (mut n, mut own) = (0u64, 0u64);
        for (rep, who) in data {
            let who = (*who).min(1);
            let mut g = rep.start();
            for inp in &rep.inputs {
                if g.over {
                    break;
                }
                if g.intermission == 0 {
                    n += 1;
                    own +=
                        self.trusts(&g, who, &self.forward(&features(&g, who)).1, caution) as u64;
                }
                g.step(*inp);
            }
        }
        own as f64 / n.max(1) as f64
    }

    /// Ca `input`, cu pragul de siguranță dat (0 = doar rețeaua).
    pub fn input_with(&self, d: &Duel, me: usize, caution: f32) -> u8 {
        if d.over || d.intermission > 0 {
            return 0;
        }
        let (_, y) = self.forward(&features(d, me));
        if !self.trusts(d, me, &y, caution) {
            return crate::bot::bot_input(d, me, 2);
        }
        let on = |k: usize| y[k] > self.thr[k];
        let mut b = 0u8;
        // Direcții opuse: rămâne cea de care rețeaua e mai sigură.
        for (k1, k2, b1, b2) in [
            (0, 1, input::UP, input::DOWN),
            (2, 3, input::LEFT, input::RIGHT),
        ] {
            match (on(k1), on(k2)) {
                (true, true) => {
                    b |= if y[k1] - self.thr[k1] >= y[k2] - self.thr[k2] {
                        b1
                    } else {
                        b2
                    }
                }
                (true, false) => b |= b1,
                (false, true) => b |= b2,
                _ => {}
            }
        }
        if on(4) {
            b |= input::FIRE;
        }
        if on(5) {
            b |= input::DASH;
        }
        b
    }

    pub fn to_text(&self) -> String {
        let hex = |v: &[f32]| {
            v.iter()
                .map(|x| format!("{:08x}", x.to_bits()))
                .collect::<String>()
        };
        format!(
            "{MAGIC}\n{}\n{}\n{}\n{}\n{}\n",
            self.name,
            self.samples,
            hex(&self.w1),
            hex(&self.w2),
            hex(&self.thr)
        )
    }

    pub fn from_text(text: &str) -> Result<Neuro, String> {
        let bad = || "Fișier de fantomă neurală invalid.".to_string();
        let mut lines = text.lines();
        if lines.next() != Some(MAGIC) {
            return Err(bad());
        }
        let name = crate::net::clean_name(lines.next().ok_or_else(bad)?);
        let samples: u32 = lines
            .next()
            .and_then(|l| l.trim().parse().ok())
            .ok_or_else(bad)?;
        let mut floats = |n: usize| -> Result<Vec<f32>, String> {
            let l = lines.next().ok_or_else(bad)?.trim();
            if l.len() != n * 8 || !l.is_ascii() {
                return Err(bad());
            }
            (0..n)
                .map(|i| {
                    let v = f32::from_bits(
                        u32::from_str_radix(&l[i * 8..i * 8 + 8], 16).map_err(|_| bad())?,
                    );
                    if v.is_finite() {
                        Ok(v)
                    } else {
                        Err(bad())
                    }
                })
                .collect()
        };
        let w1 = floats(N_HID * (N_IN + 1))?;
        let w2 = floats(N_OUT * (N_HID + 1))?;
        let thr: [f32; N_OUT] = floats(N_OUT)?.try_into().map_err(|_| bad())?;
        Ok(Neuro {
            name,
            samples,
            w1,
            w2,
            thr,
        })
    }
}

/// Cât de des un pilot alege exact intrarea jucătorului, pe cadrele date:
/// (potrivire exactă, potrivire a mișcării, potrivire a focului), ca fracții.
pub fn agreement(pilot: impl Fn(&Duel, usize) -> u8, data: &[(&Replay, usize)]) -> (f64, f64, f64) {
    let (mut n, mut exact, mut mv, mut fire) = (0u64, 0u64, 0u64, 0u64);
    for (rep, who) in data {
        let who = (*who).min(1);
        let mut g = rep.start();
        for inp in &rep.inputs {
            if g.over {
                break;
            }
            if g.intermission == 0 {
                let (got, want) = (pilot(&g, who) & 63, inp[who] & 63);
                n += 1;
                exact += (got == want) as u64;
                mv += (got & 15 == want & 15) as u64;
                fire += (got & input::FIRE == want & input::FIRE) as u64;
            }
            g.step(*inp);
        }
    }
    let n = n.max(1) as f64;
    (exact as f64 / n, mv as f64 / n, fire as f64 / n)
}
