//! Replay-uri: sămânța, regulile, numele și intrările fiecărui cadru. Fiindcă
//! jocul este determinist, un replay se verifică resimulându-l: rezultatul nu
//! este *citit* din fișier, ci *recalculat*.

use crate::game::{Duel, Rules};
use crate::net::{clean_name, MAX_NAME};
use crate::rollback::Game;

const MAGIC1: &[u8; 4] = b"TDR1";
/// Versiunea 2 adaugă codul regulilor (handicap, draft, mutații).
const MAGIC2: &[u8; 4] = b"TDR2";
/// Aproximativ 9 ore la 60 de cadre pe secundă.
pub const MAX_FRAMES: usize = 2_000_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Replay {
    pub seed: u64,
    pub target: u8,
    pub rules: Rules,
    pub names: [String; 2],
    pub inputs: Vec<[u8; 2]>,
    /// Ce pretinde fișierul: scorul și suma de control finală.
    pub claimed_score: [u8; 2],
    pub claimed_sum: u64,
    /// Amprenta tuturor intrărilor, ca nici intrările fără efect să nu poată fi schimbate.
    pub claimed_inputs: u64,
}

/// Rezultatul obținut prin resimulare.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Verified {
    pub score: [u8; 2],
    pub winner: Option<usize>,
    pub frames: u32,
    pub sum: u64,
}

impl Replay {
    /// Construiește replay-ul unui meci încheiat, calculând rezultatul prin simulare.
    pub fn record(seed: u64, target: u8, names: [String; 2], inputs: Vec<[u8; 2]>) -> Replay {
        Self::record_with(seed, target, Rules::default(), names, inputs)
    }

    pub fn record_with(
        seed: u64,
        target: u8,
        rules: Rules,
        names: [String; 2],
        inputs: Vec<[u8; 2]>,
    ) -> Replay {
        let mut r = Replay {
            seed,
            target,
            rules: Rules::from_code(rules.code()),
            names: names.map(|n| clean_name(&n)),
            inputs,
            claimed_score: [0, 0],
            claimed_sum: 0,
            claimed_inputs: 0,
        };
        let game = r.simulate();
        r.claimed_score = game.score;
        r.claimed_sum = game.checksum();
        r.claimed_inputs = r.inputs_hash();
        r
    }

    /// Jocul la cadrul 0.
    pub fn start(&self) -> Duel {
        Duel::with_rules(self.seed, self.target, self.rules)
    }

    /// FNV-1a pe 64 de biți peste sămânță, țintă, reguli și toate intrările.
    fn inputs_hash(&self) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        let mut put = |b: u8| {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01B3);
        };
        self.seed.to_le_bytes().into_iter().for_each(&mut put);
        put(self.target);
        let code = self.rules.code();
        if code != 0 {
            code.to_le_bytes().into_iter().for_each(&mut put);
        }
        for i in &self.inputs {
            put(i[0]);
            put(i[1]);
        }
        h
    }

    fn simulate(&self) -> Duel {
        let mut g = self.start();
        for inp in &self.inputs {
            if g.over {
                break;
            }
            g.step(*inp);
        }
        g
    }

    /// Resimulează și compară cu ce pretinde fișierul.
    pub fn verify(&self) -> Result<Verified, String> {
        let g = self.simulate();
        if !g.over {
            return Err("Replay incomplet: meciul nu se încheie cu intrările date.".into());
        }
        if g.frame as usize != self.inputs.len() {
            return Err("Replay invalid: conține intrări după încheierea meciului.".into());
        }
        if self.inputs_hash() != self.claimed_inputs {
            return Err("Replay alterat: intrările nu corespund amprentei din fișier.".into());
        }
        let sum = g.checksum();
        if g.score != self.claimed_score || sum != self.claimed_sum {
            return Err(format!(
                "Replay alterat: fișierul pretinde {}–{}, resimularea dă {}–{}.",
                self.claimed_score[0], self.claimed_score[1], g.score[0], g.score[1]
            ));
        }
        Ok(Verified {
            score: g.score,
            winner: g.winner(),
            frames: g.frame,
            sum,
        })
    }

    /// Starea jocului la fiecare `every` cadre (pentru redare).
    pub fn frames(&self, every: u32) -> Vec<Duel> {
        let every = every.max(1);
        let mut g = self.start();
        let mut out = vec![g.clone()];
        for inp in &self.inputs {
            if g.over {
                break;
            }
            g.step(*inp);
            if g.frame.is_multiple_of(every) || g.over {
                out.push(g.clone());
            }
        }
        out
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let code = self.rules.code();
        let mut b = Vec::with_capacity(48 + self.inputs.len() * 2);
        b.extend_from_slice(if code == 0 { MAGIC1 } else { MAGIC2 });
        b.extend_from_slice(&self.seed.to_le_bytes());
        b.push(self.target);
        if code != 0 {
            b.extend_from_slice(&code.to_le_bytes());
        }
        for n in &self.names {
            let n = clean_name(n);
            b.push(n.len() as u8);
            b.extend_from_slice(n.as_bytes());
        }
        b.extend_from_slice(&(self.inputs.len() as u32).to_le_bytes());
        for i in &self.inputs {
            b.extend_from_slice(i);
        }
        b.extend_from_slice(&self.claimed_score);
        b.extend_from_slice(&self.claimed_sum.to_le_bytes());
        b.extend_from_slice(&self.claimed_inputs.to_le_bytes());
        b
    }

    pub fn from_bytes(b: &[u8]) -> Result<Replay, String> {
        let bad = || "Fișier de replay invalid.".to_string();
        if b.len() < 13 {
            return Err(bad());
        }
        let v2 = &b[..4] == MAGIC2;
        if !v2 && &b[..4] != MAGIC1 {
            return Err(bad());
        }
        let mut seed = [0u8; 8];
        seed.copy_from_slice(&b[4..12]);
        let target = b[12];
        if target == 0 || target > 50 {
            return Err(bad());
        }
        let mut i = 13;
        let mut rules = Rules::default();
        if v2 {
            let c = b.get(i..i + 2).ok_or_else(bad)?;
            let code = u16::from_le_bytes([c[0], c[1]]);
            rules = Rules::from_code(code);
            // Un cod care nu se păstrează la recodare este invalid.
            if rules.code() != code || code == 0 {
                return Err(bad());
            }
            i += 2;
        }
        let mut names = [String::new(), String::new()];
        for name in names.iter_mut() {
            let n = *b.get(i).ok_or_else(bad)? as usize;
            if n > MAX_NAME {
                return Err(bad());
            }
            *name = clean_name(
                std::str::from_utf8(b.get(i + 1..i + 1 + n).ok_or_else(bad)?).map_err(|_| bad())?,
            );
            i += 1 + n;
        }
        let cnt = b.get(i..i + 4).ok_or_else(bad)?;
        let frames = u32::from_le_bytes([cnt[0], cnt[1], cnt[2], cnt[3]]) as usize;
        i += 4;
        if frames > MAX_FRAMES || b.len() != i + frames * 2 + 18 {
            return Err(bad());
        }
        let inputs: Vec<[u8; 2]> = b[i..i + frames * 2]
            .chunks(2)
            .map(|c| [c[0], c[1]])
            .collect();
        i += frames * 2;
        let mut sum = [0u8; 8];
        sum.copy_from_slice(&b[i + 2..i + 10]);
        let mut ih = [0u8; 8];
        ih.copy_from_slice(&b[i + 10..i + 18]);
        Ok(Replay {
            seed: u64::from_le_bytes(seed),
            target,
            rules,
            names,
            inputs,
            claimed_score: [b[i], b[i + 1]],
            claimed_sum: u64::from_le_bytes(sum),
            claimed_inputs: u64::from_le_bytes(ih),
        })
    }
}

/// „Preia momentul”: verifică dacă `branch` este o ramură a lui `base` — aceleași
/// reguli și intrări până la un cadru, după care o parte joacă altceva, iar
/// cealaltă își repetă intrările înregistrate (și stă pe loc după capătul lor).
/// Întoarce (cadrul de la care diferă, partea care a preluat controlul).
pub fn branch_point(base: &Replay, branch: &Replay) -> Result<(usize, usize), String> {
    if base.seed != branch.seed || base.target != branch.target || base.rules != branch.rules {
        return Err("Cele două replay-uri nu pornesc din același meci.".into());
    }
    base.verify()?;
    branch.verify()?;
    let at = |k: usize| base.inputs.get(k).copied().unwrap_or([0, 0]);
    let f = (0..branch.inputs.len())
        .find(|&k| branch.inputs[k] != at(k) || k >= base.inputs.len())
        .ok_or("Replay-urile sunt identice: nu există nicio ramură.")?;
    for side in 0..2 {
        if (f..branch.inputs.len()).all(|k| branch.inputs[k][1 - side] == at(k)[1 - side]) {
            return Ok((f, side));
        }
    }
    Err(format!(
        "De la cadrul {f} diferă intrările ambelor părți: nu este o ramură a aceluiași meci."
    ))
}
