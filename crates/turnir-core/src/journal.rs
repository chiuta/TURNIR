//! Jurnal de arbitraj înlănțuit: fiecare intrare conține hash-ul celei dinainte,
//! deci orice modificare ulterioară a unei intrări rupe lanțul. Ultimul hash,
//! publicat de organizator, ancorează întregul jurnal.

use crate::model::*;
use crate::sha256;

const GENESIS: &str = "0000000000000000000000000000000000000000000000000000000000000000";

fn entry_hash(prev: &str, seq: u32, time: u64, actor: &str, action: &str) -> String {
    sha256::hex(format!("{prev}\n{seq}\n{time}\n{actor}\n{action}").as_bytes())
}

/// Dată și oră UTC din secunde Unix (algoritmul public „civil from days”).
pub fn format_time(t: u64) -> String {
    let days = (t / 86_400) as i64;
    let rem = t % 86_400;
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

impl Tournament {
    pub fn log_event(&mut self, time: u64, actor: &str, action: &str) {
        let prev = self
            .log
            .last()
            .map(|e| e.hash.clone())
            .unwrap_or_else(|| GENESIS.to_string());
        let seq = self.log.len() as u32 + 1;
        let hash = entry_hash(&prev, seq, time, actor, action);
        self.log.push(LogEntry {
            seq,
            time,
            actor: actor.to_string(),
            action: action.to_string(),
            prev,
            hash,
        });
    }

    /// Verifică lanțul; întoarce numărul de intrări sau prima intrare ruptă.
    pub fn verify_log(&self) -> Result<usize, String> {
        let mut prev = GENESIS.to_string();
        for (i, e) in self.log.iter().enumerate() {
            if e.seq != i as u32 + 1
                || e.prev != prev
                || e.hash != entry_hash(&prev, e.seq, e.time, &e.actor, &e.action)
            {
                return Err(format!("Jurnal alterat la intrarea {}.", i + 1));
            }
            prev = e.hash.clone();
        }
        Ok(self.log.len())
    }

    /// Textul semnat: numele turneului, numărul intrării și amprenta ei.
    fn seal_message(&self, seq: u32) -> Option<Vec<u8>> {
        let e = self.log.get((seq as usize).checked_sub(1)?)?;
        let mut msg = format!("TURNIR-JURNAL\n{}\n{}\n{}", self.name, e.seq, e.hash);
        // Când tabloul are operații înregistrate, semnătura le acoperă și pe ele.
        if !self.ops.is_empty() {
            msg.push_str(&format!("\n{}", self.ops_head()));
        }
        Some(msg.into_bytes())
    }

    /// Semnează starea curentă a jurnalului cu cheia organizatorului. Un turneu
    /// odată semnat nu mai acceptă altă cheie.
    pub fn seal(&mut self, seed: &[u8; 32]) -> Result<(), String> {
        let public = semn::hex(&semn::public_key(seed));
        match &self.pubkey {
            Some(p) if *p != public => {
                return Err("Turneul este semnat cu altă cheie decât cea dată.".into());
            }
            _ => {}
        }
        let seq = self.log.len() as u32;
        self.pubkey = Some(public);
        self.seal = self
            .seal_message(seq)
            .map(|msg| (seq, semn::hex(&semn::sign(seed, &msg))));
        Ok(())
    }

    /// Verifică semnătura. `Ok(None)` = turneu nesemnat; `Ok(Some(n))` = primele
    /// `n` intrări sunt acoperite de o semnătură validă a cheii `pubkey`.
    pub fn verify_seal(&self) -> Result<Option<u32>, String> {
        let Some(public) = &self.pubkey else {
            return Ok(None);
        };
        let key: [u8; 32] = semn::unhex(public).ok_or("Cheie publică invalidă în fișier.")?;
        let (seq, sig) = self
            .seal
            .as_ref()
            .ok_or("Turneul are o cheie publică, dar nicio semnătură.")?;
        let sig: [u8; 64] = semn::unhex(sig).ok_or("Semnătură invalidă în fișier.")?;
        let msg = self
            .seal_message(*seq)
            .ok_or("Semnătura se referă la o intrare care nu există în jurnal.")?;
        if !semn::verify(&key, &msg, &sig) {
            return Err("Semnătura organizatorului NU corespunde jurnalului.".into());
        }
        Ok(Some(*seq))
    }

    pub fn log_head(&self) -> &str {
        self.log.last().map(|e| e.hash.as_str()).unwrap_or(GENESIS)
    }
}
