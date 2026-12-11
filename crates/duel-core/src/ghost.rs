//! „Fantoma”: un model mic, învățat din replay-urile unui jucător, care îi imită
//! stilul. Modelul este un tabel: situația de joc, redusă la câteva trăsături,
//! → intrările pe care jucătorul le-a ales cel mai des în acea situație.
//! Este clonare de comportament în forma ei cea mai simplă, fără rețea neurală.

use crate::bot::{bot_input, line_blocked, threat};
use crate::game::Duel;
use crate::replay::Replay;
use crate::rollback::Game;

/// Numărul de situații distincte: 3 × 3 × 3 × 2 × 2 × 2 × 2.
pub const STATES: usize = 432;
const MAGIC: &str = "DUELFANTOMA1";

/// Reduce starea jocului, văzută de jucătorul `me`, la un indice de situație.
pub fn state_of(d: &Duel, me: usize) -> usize {
    let (p, o) = (d.players[me], d.players[1 - me]);
    let (dx, dy) = (o.x - p.x, o.y - p.y);
    let b3 = |v: i32| {
        if v < -600 {
            0
        } else if v > 600 {
            2
        } else {
            1
        }
    };
    let dist = dx.abs().max(dy.abs());
    let near = if dist < 2_500 {
        0
    } else if dist < 6_000 {
        1
    } else {
        2
    };
    let mut s = b3(dx);
    s = s * 3 + b3(dy);
    s = s * 3 + near;
    s = s * 2 + threat(d, me).is_some() as usize;
    s = s * 2 + (p.fire_cd == 0) as usize;
    s = s * 2 + (p.dash_cd == 0) as usize;
    s * 2 + line_blocked(p.x, p.y, o.x, o.y, d.muts) as usize
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ghost {
    pub name: String,
    /// Câte cadre au fost văzute la antrenare.
    pub samples: u32,
    /// Pentru fiecare situație: cea mai frecventă intrare, a doua, și dacă a doua contează.
    table: Vec<(u8, u8, bool)>,
    seen: Vec<bool>,
}

impl Ghost {
    /// Învață din replay-uri; fiecare vine cu indicele jucătorului imitat (0 sau 1).
    pub fn train(name: &str, data: &[(&Replay, usize)]) -> Ghost {
        let mut counts = vec![[0u32; 64]; STATES];
        let mut samples = 0u32;
        for (rep, who) in data {
            let who = (*who).min(1);
            let mut g = rep.start();
            for inp in &rep.inputs {
                if g.over {
                    break;
                }
                if g.intermission == 0 {
                    counts[state_of(&g, who)][(inp[who] & 63) as usize] += 1;
                    samples = samples.saturating_add(1);
                }
                g.step(*inp);
            }
        }
        let mut table = Vec::with_capacity(STATES);
        let mut seen = Vec::with_capacity(STATES);
        for c in &counts {
            let mut order: Vec<usize> = (0..64).collect();
            // La egalitate câștigă intrarea cu indice mai mic: alegerea e deterministă.
            order.sort_by(|a, b| c[*b].cmp(&c[*a]).then(a.cmp(b)));
            let (a, b) = (order[0], order[1]);
            seen.push(c[a] > 0);
            table.push((a as u8, b as u8, c[b] * 3 >= c[a] && c[b] > 0));
        }
        Ghost {
            name: crate::net::clean_name(name),
            samples,
            table,
            seen,
        }
    }

    /// Câte situații din tabel au fost văzute la antrenare.
    pub fn coverage(&self) -> usize {
        self.seen.iter().filter(|s| **s).count()
    }

    /// Intrarea fantomei. În situații nevăzute la antrenare joacă botul standard.
    pub fn input(&self, d: &Duel, me: usize) -> u8 {
        if d.over || d.intermission > 0 {
            return bot_input(d, me, 2);
        }
        let s = state_of(d, me);
        if !self.seen[s] {
            return bot_input(d, me, 2);
        }
        let (a, b, use_b) = self.table[s];
        // A doua alegere apare un sfert din timp, ca fantoma să nu fie rigidă.
        if use_b && (d.frame / 12) % 4 == 3 {
            b
        } else {
            a
        }
    }

    pub fn to_text(&self) -> String {
        let mut s = format!("{MAGIC}\n{}\n{}\n", self.name, self.samples);
        for (i, (a, b, u)) in self.table.iter().enumerate() {
            s.push_str(&format!(
                "{:02x}{:02x}{}{}",
                a, b, *u as u8, self.seen[i] as u8
            ));
        }
        s.push('\n');
        s
    }

    pub fn from_text(text: &str) -> Result<Ghost, String> {
        let bad = || "Fișier de fantomă invalid.".to_string();
        let mut lines = text.lines();
        if lines.next() != Some(MAGIC) {
            return Err(bad());
        }
        let name = crate::net::clean_name(lines.next().ok_or_else(bad)?);
        let samples: u32 = lines
            .next()
            .ok_or_else(bad)?
            .trim()
            .parse()
            .map_err(|_| bad())?;
        let body = lines.next().ok_or_else(bad)?.trim().as_bytes();
        if body.len() != STATES * 6 || !body.is_ascii() {
            return Err(bad());
        }
        let mut table = Vec::with_capacity(STATES);
        let mut seen = Vec::with_capacity(STATES);
        for c in body.chunks(6) {
            let hex = |x: &[u8]| {
                u8::from_str_radix(std::str::from_utf8(x).unwrap_or(""), 16).map_err(|_| bad())
            };
            let (a, b) = (hex(&c[0..2])?, hex(&c[2..4])?);
            if a > 63 || b > 63 || !matches!(c[4], b'0' | b'1') || !matches!(c[5], b'0' | b'1') {
                return Err(bad());
            }
            table.push((a, b, c[4] == b'1'));
            seen.push(c[5] == b'1');
        }
        Ok(Ghost {
            name,
            samples,
            table,
            seen,
        })
    }
}

/// O fantomă de oricare fel: tabelul de frecvențe sau rețeaua neurală.
#[derive(Clone, Debug, PartialEq)]
pub enum AnyGhost {
    Table(Ghost),
    Neural(crate::neuro::Neuro),
}

impl AnyGhost {
    /// Recunoaște felul după prima linie a fișierului.
    pub fn from_text(text: &str) -> Result<AnyGhost, String> {
        if text.starts_with("DUELFANTOMA2") {
            crate::neuro::Neuro::from_text(text).map(AnyGhost::Neural)
        } else {
            Ghost::from_text(text).map(AnyGhost::Table)
        }
    }
    pub fn name(&self) -> &str {
        match self {
            AnyGhost::Table(g) => &g.name,
            AnyGhost::Neural(g) => &g.name,
        }
    }
    pub fn input(&self, d: &Duel, me: usize) -> u8 {
        match self {
            AnyGhost::Table(g) => g.input(d, me),
            AnyGhost::Neural(g) => g.input(d, me),
        }
    }
}
