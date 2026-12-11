//! Codificarea mesajelor și o rețea simulată (pierderi, întârzieri, duplicate,
//! reordonări) pentru teste reproductibile.

use crate::game::Rules;
use crate::rollback::{Msg, MAX_INPUTS_PER_MSG};
use crate::sha256;

pub const PKT_HELLO: u8 = 1;
pub const PKT_CONFIG: u8 = 2;
pub const PKT_GAME: u8 = 3;
pub const PKT_COMMIT: u8 = 4;
pub const PKT_NONCE: u8 = 5;
/// Lungimea maximă a unui nume transmis prin rețea, în octeți.
pub const MAX_NAME: usize = 40;

pub fn encode(m: &Msg) -> Vec<u8> {
    let mut b = Vec::with_capacity(22 + m.inputs.len());
    b.push(PKT_GAME);
    b.extend_from_slice(&m.ack.to_le_bytes());
    b.extend_from_slice(&m.start.to_le_bytes());
    b.extend_from_slice(&m.sum_frame.to_le_bytes());
    b.extend_from_slice(&m.sum.to_le_bytes());
    b.push(m.inputs.len().min(MAX_INPUTS_PER_MSG) as u8);
    b.extend_from_slice(&m.inputs[..m.inputs.len().min(MAX_INPUTS_PER_MSG)]);
    b
}

/// Decodifică un pachet de joc; orice pachet malformat este respins.
pub fn decode(b: &[u8]) -> Option<Msg> {
    if b.len() < 22 || b[0] != PKT_GAME {
        return None;
    }
    let u32_at = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let n = b[21] as usize;
    if n > MAX_INPUTS_PER_MSG || b.len() != 22 + n {
        return None;
    }
    let mut sum = [0u8; 8];
    sum.copy_from_slice(&b[13..21]);
    Some(Msg {
        ack: u32_at(1),
        start: u32_at(5),
        sum_frame: u32_at(9),
        sum: u64::from_le_bytes(sum),
        inputs: b[22..].to_vec(),
    })
}

/// Configurația meciului, trimisă de gazdă.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub seed: u64,
    pub target: u8,
    pub delay: u8,
    pub rules: Rules,
    /// Numărul secret al gazdei, dezvăluit acum; `None` când sămânța a fost impusă.
    pub host_nonce: Option<[u8; 16]>,
    pub names: [String; 2],
}

/// Angajamentul pentru un număr secret: amprenta SHA-256 a lui.
pub fn commit_of(nonce: &[u8; 16]) -> [u8; 32] {
    let mut v = b"DUEL-ANGAJAMENT".to_vec();
    v.extend_from_slice(nonce);
    sha256::digest(&v)
}

/// Sămânța meciului din cele două numere secrete: niciuna dintre părți nu o poate alege.
pub fn seed_from(host: &[u8; 16], guest: &[u8; 16]) -> u64 {
    let mut v = b"DUEL-SAMANTA".to_vec();
    v.extend_from_slice(host);
    v.extend_from_slice(guest);
    let d = sha256::digest(&v);
    u64::from_le_bytes([d[0], d[1], d[2], d[3], d[4], d[5], d[6], d[7]])
}

pub fn encode_commit(c: &[u8; 32]) -> Vec<u8> {
    let mut b = vec![PKT_COMMIT];
    b.extend_from_slice(c);
    b
}

pub fn decode_commit(b: &[u8]) -> Option<[u8; 32]> {
    if b.len() != 33 || b[0] != PKT_COMMIT {
        return None;
    }
    let mut c = [0u8; 32];
    c.copy_from_slice(&b[1..]);
    Some(c)
}

pub fn encode_nonce(n: &[u8; 16]) -> Vec<u8> {
    let mut b = vec![PKT_NONCE];
    b.extend_from_slice(n);
    b
}

pub fn decode_nonce(b: &[u8]) -> Option<[u8; 16]> {
    if b.len() != 17 || b[0] != PKT_NONCE {
        return None;
    }
    let mut n = [0u8; 16];
    n.copy_from_slice(&b[1..]);
    Some(n)
}

pub fn clean_name(s: &str) -> String {
    let mut out = String::new();
    for c in s.trim().chars().filter(|c| !c.is_control()) {
        if out.len() + c.len_utf8() > MAX_NAME {
            break;
        }
        out.push(c);
    }
    if out.is_empty() {
        out.push_str("Jucător");
    }
    out
}

pub fn encode_hello(name: &str) -> Vec<u8> {
    let n = clean_name(name);
    let mut b = vec![PKT_HELLO, n.len() as u8];
    b.extend_from_slice(n.as_bytes());
    b
}

pub fn decode_hello(b: &[u8]) -> Option<String> {
    if b.len() < 2 || b[0] != PKT_HELLO || b[1] as usize > MAX_NAME || b.len() != 2 + b[1] as usize
    {
        return None;
    }
    std::str::from_utf8(&b[2..]).ok().map(clean_name)
}

pub fn encode_config(c: &Config) -> Vec<u8> {
    let mut b = vec![PKT_CONFIG];
    b.extend_from_slice(&c.seed.to_le_bytes());
    b.push(c.target);
    b.push(c.delay);
    b.extend_from_slice(&c.rules.code().to_le_bytes());
    match &c.host_nonce {
        Some(n) => {
            b.push(1);
            b.extend_from_slice(n);
        }
        None => b.push(0),
    }
    for n in &c.names {
        let n = clean_name(n);
        b.push(n.len() as u8);
        b.extend_from_slice(n.as_bytes());
    }
    b
}

pub fn decode_config(b: &[u8]) -> Option<Config> {
    if b.len() < 16 || b[0] != PKT_CONFIG {
        return None;
    }
    let mut seed = [0u8; 8];
    seed.copy_from_slice(&b[1..9]);
    let (target, delay) = (b[9], b[10]);
    let code = u16::from_le_bytes([b[11], b[12]]);
    let rules = Rules::from_code(code);
    if rules.code() != code {
        return None;
    }
    let mut i = 14;
    let host_nonce = match b[13] {
        0 => None,
        1 => {
            let mut n = [0u8; 16];
            n.copy_from_slice(b.get(i..i + 16)?);
            i += 16;
            Some(n)
        }
        _ => return None,
    };
    let mut names = [String::new(), String::new()];
    for name in names.iter_mut() {
        let n = *b.get(i)? as usize;
        if n > MAX_NAME {
            return None;
        }
        *name = clean_name(std::str::from_utf8(b.get(i + 1..i + 1 + n)?).ok()?);
        i += 1 + n;
    }
    if i != b.len() || target == 0 || target > 50 || delay > 30 {
        return None;
    }
    Some(Config {
        seed: u64::from_le_bytes(seed),
        target,
        delay,
        rules,
        host_nonce,
        names,
    })
}

/// Generator pseudo-aleator mic și determinist (xorshift64), pentru rețeaua simulată.
#[derive(Clone)]
pub struct Rng(pub u64);

impl Rng {
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0 | 1;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            0
        } else {
            self.next_u64() % n
        }
    }
}

/// Un sens al unei legături nesigure: fiecare pachet poate fi pierdut,
/// întârziat un număr variabil de pași sau duplicat.
pub struct SimLink {
    queue: Vec<(u64, Vec<u8>)>,
    rng: Rng,
    pub min_delay: u64,
    pub jitter: u64,
    /// Procente de pachete pierdute (0–100).
    pub loss: u64,
    /// Procente de pachete duplicate (0–100).
    pub dup: u64,
    now: u64,
}

impl SimLink {
    pub fn new(seed: u64, min_delay: u64, jitter: u64, loss: u64, dup: u64) -> Self {
        SimLink {
            queue: Vec::new(),
            rng: Rng(seed),
            min_delay,
            jitter,
            loss,
            dup,
            now: 0,
        }
    }

    pub fn send(&mut self, pkt: Vec<u8>) {
        if self.rng.below(100) < self.loss {
            return;
        }
        let copies = if self.rng.below(100) < self.dup { 2 } else { 1 };
        for _ in 0..copies {
            let at = self.now + self.min_delay + self.rng.below(self.jitter + 1);
            self.queue.push((at, pkt.clone()));
        }
    }

    /// Avansează un pas și întoarce pachetele ajunse (în ordinea sosirii, care
    /// poate diferi de ordinea trimiterii).
    pub fn step(&mut self) -> Vec<Vec<u8>> {
        self.now += 1;
        let now = self.now;
        let mut out = Vec::new();
        let mut i = 0;
        while i < self.queue.len() {
            if self.queue[i].0 <= now {
                out.push(self.queue.swap_remove(i).1);
            } else {
                i += 1;
            }
        }
        out
    }
}
