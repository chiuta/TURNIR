//! „Campionul rămâne”: un tron ținut de fantoma campionului. Oricine o poate
//! provoca oricând; cine o învinge îi ia locul, iar fantoma lui, antrenată din
//! chiar meciul câștigat (și din ce replay-uri mai aduce), apără tronul mai departe.

use duel_core::ghost::Ghost;
use duel_core::replay::Replay;
use duel_core::shadow;
use serde::{Deserialize, Serialize};
use turnir_core::sha256;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Reign {
    pub champion: String,
    /// Câte provocări a respins fantoma lui.
    pub defended: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Throne {
    pub name: String,
    pub target: u8,
    pub champion: String,
    pub ghost: String,
    pub defended: u32,
    /// Numărul provocării următoare; intră în sămânță, deci nicio provocare nu se repetă.
    pub challenge: u32,
    pub past: Vec<Reign>,
    /// Lanțul de amprente al provocărilor judecate.
    pub head: String,
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn train(name: &str, replays: &[Vec<u8>]) -> Result<(Ghost, usize), String> {
    let mut reps = Vec::new();
    for bytes in replays {
        let rep = Replay::from_bytes(bytes)?;
        rep.verify()?;
        let side = (0..2)
            .find(|s| rep.names[*s].to_lowercase() == name.to_lowercase())
            .ok_or_else(|| format!("Un replay nu îl are pe „{name}” printre jucători."))?;
        reps.push((rep, side));
    }
    if reps.is_empty() {
        return Err("Este nevoie de cel puțin un replay al campionului.".into());
    }
    let data: Vec<(&Replay, usize)> = reps.iter().map(|(r, s)| (r, *s)).collect();
    Ok((Ghost::train(name, &data), reps.len()))
}

impl Throne {
    pub fn new(
        name: &str,
        target: u8,
        champion: &str,
        replays: &[Vec<u8>],
    ) -> Result<Throne, String> {
        let (ghost, _) = train(champion, replays)?;
        Ok(Throne {
            name: name.to_string(),
            target: target.clamp(1, 50),
            champion: champion.to_string(),
            ghost: ghost.to_text(),
            defended: 0,
            challenge: 1,
            past: Vec::new(),
            head: hex(&sha256::digest(format!("TRON\n{name}").as_bytes())),
        })
    }

    /// Sămânța provocării curente: depinde de tot ce s-a întâmplat până acum.
    pub fn seed(&self) -> u64 {
        let h = sha256::digest(format!("PROVOCARE\n{}\n{}", self.head, self.challenge).as_bytes());
        u64::from_be_bytes(h[..8].try_into().unwrap())
    }

    /// Judecă o provocare. Întoarce `true` dacă tronul și-a schimbat stăpânul.
    pub fn claim(&mut self, replay: &[u8], extra: &[Vec<u8>]) -> Result<(bool, [u8; 2]), String> {
        let rep = Replay::from_bytes(replay)?;
        let ghost = Ghost::from_text(&self.ghost)?;
        shadow::check_vs_ghost(&rep, &ghost, self.seed(), self.target)?;
        let v = rep.verify()?;
        let challenger = rep.names[0].clone();
        if challenger.to_lowercase() == self.champion.to_lowercase() {
            return Err("Campionul nu își provoacă propria fantomă.".into());
        }
        let won = v.score[0] > v.score[1];
        self.head = hex(&sha256::digest(
            format!(
                "{}\n{}\n{challenger}\n{:016x}",
                self.head, self.challenge, v.sum
            )
            .as_bytes(),
        ));
        self.challenge += 1;
        if won {
            let mut all = vec![replay.to_vec()];
            all.extend(extra.iter().cloned());
            let (g, _) = train(&challenger, &all)?;
            self.past.push(Reign {
                champion: self.champion.clone(),
                defended: self.defended,
            });
            self.champion = challenger;
            self.ghost = g.to_text();
            self.defended = 0;
        } else {
            self.defended += 1;
        }
        Ok((won, v.score))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use duel_core::bot::bot_input;
    use duel_core::game::Duel;
    use duel_core::rollback::Game;

    fn game(seed: u64, a: (&str, u8), b: (&str, u8)) -> Vec<u8> {
        let mut g = Duel::new(seed, 2);
        let mut log = Vec::new();
        while !g.over {
            let inp = [bot_input(&g, 0, a.1), bot_input(&g, 1, b.1)];
            log.push(inp);
            g.step(inp);
        }
        Replay::record(seed, 2, [a.0.into(), b.0.into()], log).to_bytes()
    }

    fn challenge(t: &Throne, name: &str, style: u8) -> Vec<u8> {
        let ghost = Ghost::from_text(&t.ghost).unwrap();
        let (_, log) =
            shadow::play_vs_ghost(t.seed(), t.target, &ghost, |d| bot_input(d, 0, style));
        Replay::record(
            t.seed(),
            t.target,
            [name.into(), format!("{} (fantomă)", t.champion)],
            log,
        )
        .to_bytes()
    }

    #[test]
    fn throne_changes_hands_only_by_a_verified_win() {
        let first: Vec<Vec<u8>> = (1..=4)
            .map(|s| game(s, ("Ana", 3), ("Sparring", 1)))
            .collect();
        let mut t = Throne::new("Tronul clubului", 2, "Ana", &first).unwrap();
        let mut changes = 0;
        for (i, (name, style)) in [
            ("Bogdan", 0u8),
            ("Carmen", 1),
            ("Dan", 2),
            ("Elena", 3),
            ("Florin", 4),
        ]
        .iter()
        .enumerate()
        {
            let before = (t.champion.clone(), t.seed());
            let rep = challenge(&t, name, *style);
            // Un replay jucat pe altă sămânță (o provocare veche) nu este primit.
            let mut stale = t.clone();
            stale.challenge += 1;
            assert!(stale.claim(&rep, &[]).is_err());
            let (won, score) = t.claim(&rep, &[]).unwrap();
            assert_eq!(won, score[0] > score[1]);
            assert_eq!(t.challenge as usize, i + 2);
            assert_ne!(t.seed(), before.1);
            if won {
                changes += 1;
                assert_eq!(t.champion, *name);
                assert_eq!(t.past.last().unwrap().champion, before.0);
            } else {
                assert_eq!(t.champion, before.0);
            }
            // Același replay nu poate fi depus a doua oară.
            assert!(t.claim(&rep, &[]).is_err());
        }
        assert_eq!(t.past.len(), changes);
        // Un meci în care „fantoma” nu joacă precum fantoma este respins.
        let fake = game(t.seed(), ("Gigel", 4), ("Fals", 0));
        assert!(t.claim(&fake, &[]).is_err());
    }
}
