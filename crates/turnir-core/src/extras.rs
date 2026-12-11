//! Funcțiile adăugate în 0.10: turneul refăcut din operații, tragerea la sorți
//! cu toți participanții, meciuri contra fantomei celui absent, licitația de
//! handicap, predicții angajate și șansele de titlu.

use crate::engine::TIEBREAK;
use crate::model::*;
use crate::sha256;
use crate::standings::{self, Standings};
use std::collections::HashMap;

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn hash(text: &str) -> String {
    hex(&sha256::digest(text.as_bytes()))
}

fn is_hash(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

/// Amprenta unui cuvânt secret la tragerea la sorți.
pub fn draw_commitment(name: &str, nonce: &str) -> String {
    hash(&format!("TRAGERE\n{name}\n{nonce}"))
}

/// Amprenta unei oferte la licitația de handicap (aceeași formulă ca în DUEL).
pub fn bid_commitment(bid: u8, nonce: &str) -> String {
    hash(&format!("LICITATIE\n{bid}\n{nonce}"))
}

/// Amprenta unei predicții.
pub fn prediction_commitment(mid: Mid, pick: u8, prob: u8, nonce: &str) -> String {
    hash(&format!("PRONOSTIC\n{mid}\n{pick}\n{prob}\n{nonce}"))
}

struct Mix(u64);

impl Mix {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
}

impl Tournament {
    // ---------- operațiile care schimbă tabloul ----------

    pub fn add(
        &mut self,
        name: &str,
        seed: Option<u32>,
        rating: Option<f64>,
    ) -> Result<Pid, String> {
        let id = self.add_inner(name, seed, rating)?;
        self.ops.push(Op::Add {
            name: name.trim().to_string(),
            seed,
            rating,
        });
        Ok(id)
    }

    pub fn start(&mut self) -> Result<(), String> {
        if self.draw.closed && self.draw.seed.is_none() {
            return Err("Tragerea la sorți este închisă, dar nu a fost aplicată: mai sunt cuvinte de dezvăluit.".into());
        }
        self.start_inner()?;
        self.ops.push(Op::Start);
        Ok(())
    }

    /// Generează etapa următoare: o rundă elvețiană (întoarce numărul ei),
    /// eliminatoriile de după grupe (0) sau meciurile de baraj (`TIEBREAK`).
    pub fn next_round(&mut self) -> Result<u32, String> {
        let r = self.next_round_inner()?;
        self.ops.push(Op::Next);
        Ok(r)
    }

    pub fn report(&mut self, mid: Mid, by: Pid, score: Score) -> Result<Status, String> {
        let st = self.report_inner(mid, by, score)?;
        self.ops.push(Op::Report { mid, by, score });
        Ok(st)
    }

    pub fn resolve(&mut self, mid: Mid, score: Score) -> Result<(), String> {
        self.resolve_inner(mid, score)?;
        self.ops.push(Op::Resolve { mid, score });
        Ok(())
    }

    /// Controlează că un fișier primit din afară are o structură coerentă, înainte ca motorul
    /// să-l folosească: indici, trimiteri între meciuri, participanți, limite de mărime.
    /// Un fișier fabricat altfel ar putea bloca sau prăbuși programul.
    pub fn check_structure(&self) -> Result<(), String> {
        const MAX_P: usize = 100_000;
        const MAX_M: usize = 400_000;
        const MAX_SCORE: u32 = 100_000;
        if self.participants.len() > MAX_P || self.matches.len() > MAX_M {
            return Err("Fișierul are prea mulți participanți sau meciuri.".into());
        }
        let known = |pid: Pid| self.participants.iter().any(|p| p.id == pid);
        let mut ids = std::collections::HashSet::new();
        for p in &self.participants {
            if !ids.insert(p.id) {
                return Err(format!("Participant dublat cu numărul {}.", p.id));
            }
        }
        let n = self.matches.len();
        for (i, m) in self.matches.iter().enumerate() {
            if m.id as usize != i + 1 {
                return Err(format!(
                    "Meciul de pe locul {} are numărul {}.",
                    i + 1,
                    m.id
                ));
            }
            if m.round as usize > n + 1 || m.stage as usize > n + 1 || m.group as usize > n + 1 {
                return Err(format!(
                    "M{}: runda, etapa sau grupa depășește numărul de meciuri.",
                    m.id
                ));
            }
            for s in [&m.a, &m.b] {
                let ok = match s {
                    Slot::P(pid) => known(*pid),
                    Slot::Bye => true,
                    Slot::WinnerOf(x) | Slot::LoserOf(x) => {
                        *x >= 1 && (*x as usize) <= n && *x != m.id
                    }
                };
                if !ok {
                    return Err(format!(
                        "M{}: un loc trimite la un participant sau meci inexistent.",
                        m.id
                    ));
                }
            }
            for e in [&m.winner, &m.loser].into_iter().flatten() {
                if let Entrant::P(pid) = e {
                    if !known(*pid) {
                        return Err(format!(
                            "M{}: câștigătorul sau învinsul nu este participant.",
                            m.id
                        ));
                    }
                }
            }
            if let Some((x, y)) = m.score {
                if x > MAX_SCORE || y > MAX_SCORE {
                    return Err(format!("M{}: scor peste limită.", m.id));
                }
            }
        }
        Ok(())
    }

    /// Retrage sau descalifică un participant: meciurile lui nejucate se pierd la masa verde.
    pub fn withdraw(&mut self, pid: Pid) -> Result<(), String> {
        self.withdraw_inner(pid)?;
        self.ops.push(Op::Withdraw { pid });
        Ok(())
    }

    pub fn reopen(&mut self, mid: Mid) -> Result<(), String> {
        self.reopen_inner(mid)?;
        if let Some(m) = self.matches.get_mut(mid as usize - 1) {
            m.ghost = None;
            m.ghost_model = None;
        }
        self.ops.push(Op::Reopen { mid });
        Ok(())
    }

    fn op_line(op: &Op) -> String {
        match op {
            Op::Add { name, seed, rating } => format!(
                "add|{name}|{}|{}",
                seed.map(|s| s.to_string()).unwrap_or_default(),
                rating.map(|r| format!("{:.3}", r)).unwrap_or_default()
            ),
            Op::Draw { drop_missing } => format!("draw|{}", *drop_missing as u8),
            Op::Start => "start".into(),
            Op::Report { mid, by, score } => format!("report|{mid}|{by}|{}|{}", score.0, score.1),
            Op::Resolve { mid, score } => format!("resolve|{mid}|{}|{}", score.0, score.1),
            Op::Reopen { mid } => format!("reopen|{mid}"),
            Op::Next => "next".into(),
            Op::Ghost { mid, side } => format!("ghost|{mid}|{side}"),
            Op::Withdraw { pid } => format!("withdraw|{pid}"),
        }
    }

    /// Amprenta listei de operații (intră în mesajul semnat de organizator).
    pub fn ops_head(&self) -> String {
        let lines: Vec<String> = self.ops.iter().map(Self::op_line).collect();
        hash(&format!("OPERATII\n{}", lines.join("\n")))
    }

    /// Reface turneul de la zero, aplicând operațiile în ordine.
    pub fn replay_ops(&self) -> Result<Tournament, String> {
        let mut t = self.clone();
        t.participants.clear();
        t.matches.clear();
        t.started = false;
        t.next_pid = 1;
        t.log.clear();
        t.ops.clear();
        t.predictions.clear();
        t.withdrawn.clear();
        t.featured = None;
        t.live = None;
        t.draw.seed = None;
        for (i, op) in self.ops.iter().enumerate() {
            let done = match op {
                Op::Add { name, seed, rating } => t.add(name, *seed, *rating).map(|_| ()),
                Op::Draw { drop_missing } => t.draw_apply(*drop_missing).map(|_| ()),
                Op::Start => t.start(),
                Op::Report { mid, by, score } => t.report(*mid, *by, *score).map(|_| ()),
                Op::Resolve { mid, score } => t.resolve(*mid, *score),
                Op::Reopen { mid } => t.reopen(*mid),
                Op::Next => t.next_round().map(|_| ()),
                Op::Ghost { mid, side } => t.set_ghost(*mid, *side),
                Op::Withdraw { pid } => t.withdraw(*pid),
            };
            done.map_err(|e| {
                format!(
                    "operația {} ({}) nu se poate reaplica: {e}",
                    i + 1,
                    Self::op_line(op)
                )
            })?;
        }
        Ok(t)
    }

    /// Verifică faptul că tabloul din fișier este exact urmarea operațiilor
    /// înregistrate. `Ok(None)` = fișier fără operații (făcut cu o versiune mai veche).
    pub fn verify_ops(&self) -> Result<Option<usize>, String> {
        if self.ops.is_empty() {
            return if self.participants.is_empty() {
                Ok(Some(0))
            } else {
                Ok(None)
            };
        }
        let r = self.replay_ops()?;
        let people = |t: &Tournament| -> Vec<(Pid, String, u32, u32)> {
            t.participants
                .iter()
                .map(|p| (p.id, p.name.clone(), p.seed, p.group))
                .collect()
        };
        if people(self) != people(&r) {
            return Err("Participanții sau capii de serie din fișier nu decurg din operațiile înregistrate.".into());
        }
        if self.matches.len() != r.matches.len() {
            return Err(format!(
                "Fișierul are {} meciuri, dar operațiile produc {}.",
                self.matches.len(),
                r.matches.len()
            ));
        }
        for (a, b) in self.matches.iter().zip(&r.matches) {
            let key = |m: &Match| {
                (
                    m.id, m.section, m.round, m.a, m.b, m.score, m.status, m.winner, m.group,
                    m.tiebreak, m.ghost,
                )
            };
            if key(a) != key(b) {
                let show = |m: &Match| match m.score {
                    Some((x, y)) => format!("{x}–{y}, {}", m.status.label()),
                    None => m.status.label().to_string(),
                };
                return Err(format!(
                    "M{} din fișier nu decurge din operații: în fișier „{}”, din operații „{}”.",
                    a.id,
                    show(a),
                    show(b)
                ));
            }
        }
        Ok(Some(self.ops.len()))
    }

    // ---------- tragerea la sorți cu toți participanții ----------

    pub fn draw_commit(&mut self, pid: Pid, commitment: &str) -> Result<(), String> {
        if self.started || self.draw.closed {
            return Err("Depunerea amprentelor pentru tragere s-a încheiat.".into());
        }
        if self.participant(pid).is_none() || !is_hash(commitment) {
            return Err("Participant necunoscut sau amprentă invalidă.".into());
        }
        self.draw.commits.insert(pid, commitment.to_string());
        Ok(())
    }

    /// Închide depunerile: de acum se pot face doar dezvăluiri.
    pub fn draw_close(&mut self) -> Result<usize, String> {
        if self.started {
            return Err("Turneul a început deja.".into());
        }
        if self.draw.commits.is_empty() {
            return Err("Nimeni nu a depus încă o amprentă pentru tragere.".into());
        }
        self.draw.closed = true;
        Ok(self.draw.commits.len())
    }

    pub fn draw_reveal(&mut self, pid: Pid, nonce: &str) -> Result<(), String> {
        if !self.draw.closed || self.draw.seed.is_some() {
            return Err(
                "Dezvăluirea se face după închiderea depunerilor și înaintea tragerii.".into(),
            );
        }
        let want = self
            .draw
            .commits
            .get(&pid)
            .ok_or("Acest participant nu a depus nicio amprentă.")?;
        if nonce.len() > 64 || draw_commitment(self.name_of(pid), nonce) != *want {
            return Err("Cuvântul dezvăluit nu corespunde amprentei depuse.".into());
        }
        self.draw.reveals.insert(pid, nonce.to_string());
        Ok(())
    }

    /// Cine a depus o amprentă, dar nu și-a dezvăluit încă cuvântul.
    pub fn draw_missing(&self) -> Vec<Pid> {
        self.draw
            .commits
            .keys()
            .filter(|p| !self.draw.reveals.contains_key(p))
            .copied()
            .collect()
    }

    fn draw_order(&self) -> (String, Vec<Pid>) {
        let mut text = format!("TRAGERE\n{}\n", self.name);
        for (pid, nonce) in &self.draw.reveals {
            text.push_str(&format!("{pid}:{nonce}\n"));
        }
        let digest = sha256::digest(text.as_bytes());
        let mut rng = Mix(u64::from_be_bytes(digest[..8].try_into().unwrap()));
        let mut ids: Vec<Pid> = self.participants.iter().map(|p| p.id).collect();
        ids.sort();
        // Fisher–Yates, cu respingere ca fiecare ordine să fie la fel de probabilă.
        for i in (1..ids.len()).rev() {
            let n = i as u64 + 1;
            let limit = u64::MAX - u64::MAX % n;
            let j = loop {
                let v = rng.next();
                if v < limit {
                    break (v % n) as usize;
                }
            };
            ids.swap(i, j);
        }
        (hex(&digest), ids)
    }

    /// Aplică tragerea: capii de serie devin ordinea ieșită din cuvintele dezvăluite.
    /// Cu `drop_missing`, amprentele nedezvăluite sunt ignorate.
    pub fn draw_apply(&mut self, drop_missing: bool) -> Result<String, String> {
        if self.started || !self.draw.closed {
            return Err(
                "Tragerea se aplică după închiderea depunerilor și înaintea startului.".into(),
            );
        }
        let missing = self.draw_missing();
        if !missing.is_empty() && !drop_missing {
            let names: Vec<&str> = missing.iter().map(|p| self.name_of(*p)).collect();
            return Err(format!(
                "Nu și-au dezvăluit încă cuvântul: {}.",
                names.join(", ")
            ));
        }
        if self.draw.reveals.is_empty() {
            return Err("Niciun cuvânt dezvăluit: tragerea nu are din ce ieși.".into());
        }
        let (seed, ids) = self.draw_order();
        for (i, id) in ids.iter().enumerate() {
            if let Some(p) = self.participants.iter_mut().find(|p| p.id == *id) {
                p.seed = i as u32 + 1;
            }
        }
        self.draw.seed = Some(seed.clone());
        self.ops.push(Op::Draw { drop_missing });
        Ok(seed)
    }

    /// Verifică tragerea din fișier: amprentele, sămânța și ordinea capilor de serie.
    pub fn draw_verify(&self) -> Result<Option<usize>, String> {
        let Some(seed) = &self.draw.seed else {
            return Ok(None);
        };
        for (pid, nonce) in &self.draw.reveals {
            if self.draw.commits.get(pid) != Some(&draw_commitment(self.name_of(*pid), nonce)) {
                return Err(format!(
                    "Cuvântul lui „{}” nu corespunde amprentei depuse.",
                    self.name_of(*pid)
                ));
            }
        }
        let (want, ids) = self.draw_order();
        if want != *seed {
            return Err("Sămânța tragerii nu decurge din cuvintele dezvăluite.".into());
        }
        // După start, capii de serie sunt renumerotați în aceeași ordine.
        let mut by_seed: Vec<(u32, Pid)> =
            self.participants.iter().map(|p| (p.seed, p.id)).collect();
        by_seed.sort();
        if by_seed.iter().map(|x| x.1).collect::<Vec<_>>() != ids {
            return Err("Ordinea capilor de serie nu este cea ieșită din tragere.".into());
        }
        Ok(Some(self.draw.reveals.len()))
    }

    // ---------- absent, dar reprezentat ----------

    /// Declară că partea `side` (0 = A, 1 = B) a meciului este jucată de fantoma
    /// participantului absent. Doar în grupe și în elvețian, unde contează punctele.
    pub fn set_ghost(&mut self, mid: Mid, side: u8) -> Result<(), String> {
        let m = self.get(mid).ok_or("Meci necunoscut.")?;
        if !matches!(m.section, Section::Group | Section::Swiss) || m.tiebreak {
            return Err(
                "Un absent poate fi reprezentat de fantomă doar în grupe sau în sistemul elvețian."
                    .into(),
            );
        }
        if m.status.is_closed() || side > 1 {
            return Err("Meciul este încheiat sau partea nu este 0 ori 1.".into());
        }
        if !matches!(
            (self.entrant(&m.a), self.entrant(&m.b)),
            (Some(Entrant::P(_)), Some(Entrant::P(_)))
        ) {
            return Err("Meciul nu are încă doi adversari cunoscuți.".into());
        }
        self.matches[mid as usize - 1].ghost = Some(side);
        self.ops.push(Op::Ghost { mid, side });
        Ok(())
    }

    // ---------- licitația de handicap ----------

    fn bid_side(&self, mid: Mid, pid: Pid) -> Result<usize, String> {
        let m = self.get(mid).ok_or("Meci necunoscut.")?;
        if m.status.is_closed() {
            return Err("Meciul este deja încheiat.".into());
        }
        match (self.entrant(&m.a), self.entrant(&m.b)) {
            (Some(Entrant::P(x)), Some(Entrant::P(_))) if x == pid => Ok(0),
            (Some(Entrant::P(_)), Some(Entrant::P(y))) if y == pid => Ok(1),
            _ => Err(format!(
                "„{}” nu joacă în meciul M{mid}.",
                self.name_of(pid)
            )),
        }
    }

    pub fn bid_commit(&mut self, mid: Mid, pid: Pid, commitment: &str) -> Result<(), String> {
        let side = self.bid_side(mid, pid)?;
        if !is_hash(commitment) {
            return Err("Amprentă invalidă.".into());
        }
        let b = &mut self.matches[mid as usize - 1].bids;
        if b.commit.iter().all(|c| c.is_some()) {
            return Err("Ambele oferte sunt depuse; nu mai pot fi schimbate.".into());
        }
        b.commit[side] = Some(commitment.to_string());
        Ok(())
    }

    /// Arbitrul anulează licitația unui meci neîncheiat (de pildă după o amprentă greșită).
    pub fn bid_reset(&mut self, mid: Mid) -> Result<(), String> {
        let m = self
            .matches
            .get_mut(mid.wrapping_sub(1) as usize)
            .ok_or("Meci necunoscut.")?;
        if m.status.is_closed() {
            return Err("Meciul este deja încheiat.".into());
        }
        m.bids = Bids::default();
        Ok(())
    }

    /// Dezvăluie oferta. Întoarce ofertele (A, B) când le are pe amândouă.
    pub fn bid_reveal(
        &mut self,
        mid: Mid,
        pid: Pid,
        bid: u8,
        nonce: &str,
    ) -> Result<Option<[u8; 2]>, String> {
        let side = self.bid_side(mid, pid)?;
        let b = &mut self.matches[mid as usize - 1].bids;
        if b.commit.iter().any(|c| c.is_none()) {
            return Err("Oferta se dezvăluie după ce au depus amândoi.".into());
        }
        if bid > 2 || b.commit[side].as_deref() != Some(bid_commitment(bid, nonce).as_str()) {
            return Err("Oferta dezvăluită nu corespunde amprentei depuse.".into());
        }
        b.reveal[side] = Some(bid);
        Ok(match b.reveal {
            [Some(x), Some(y)] => Some([x, y]),
            _ => None,
        })
    }

    // ---------- predicții angajate ----------

    pub fn predict_commit(&mut self, mid: Mid, who: &str, commitment: &str) -> Result<(), String> {
        let who = who.trim();
        let m = self.get(mid).ok_or("Meci necunoscut.")?;
        if m.status != Status::Pending || m.shadow.leg.iter().any(|l| l.is_some()) {
            return Err("Predicțiile se depun înainte ca meciul să aibă vreun rezultat.".into());
        }
        if who.is_empty() || who.chars().count() > 24 || !is_hash(commitment) {
            return Err("Nume lipsă, prea lung, sau amprentă invalidă.".into());
        }
        if self
            .predictions
            .iter()
            .any(|p| p.mid == mid && p.who.eq_ignore_ascii_case(who))
        {
            return Err(
                "Sub acest nume există deja o predicție pentru meci; ea nu se mai schimbă.".into(),
            );
        }
        if self.predictions.len() >= 2000 {
            return Err("Prea multe predicții pentru acest turneu.".into());
        }
        self.predictions.push(Prediction {
            mid,
            who: who.to_string(),
            commit: commitment.to_string(),
            reveal: None,
        });
        Ok(())
    }

    pub fn predict_reveal(
        &mut self,
        mid: Mid,
        who: &str,
        pick: u8,
        prob: u8,
        nonce: &str,
    ) -> Result<(), String> {
        let m = self.get(mid).ok_or("Meci necunoscut.")?;
        if m.status != Status::Confirmed {
            return Err("Predicția se dezvăluie după ce meciul are un scor oficial.".into());
        }
        let p = self
            .predictions
            .iter_mut()
            .find(|p| p.mid == mid && p.who.eq_ignore_ascii_case(who.trim()))
            .ok_or("Nu există nicio predicție depusă sub acest nume pentru meci.")?;
        if pick > 1
            || !(50..=100).contains(&prob)
            || nonce.len() > 64
            || prediction_commitment(mid, pick, prob, nonce) != p.commit
        {
            return Err("Predicția dezvăluită nu corespunde amprentei depuse.".into());
        }
        p.reveal = Some((pick, prob, nonce.to_string()));
        Ok(())
    }

    /// Clasamentul spectatorilor după scorul Brier mediu (mai mic = mai bine calibrat):
    /// (nume, predicții numărate, scor). O predicție nedezvăluită după meci primește scorul cel mai rău.
    pub fn predict_board(&self) -> Vec<(String, u32, f64)> {
        let mut acc: Vec<(String, u32, f64)> = Vec::new();
        for p in &self.predictions {
            let Some(m) = self.get(p.mid).filter(|m| m.status == Status::Confirmed) else {
                continue;
            };
            let a_won = matches!((m.winner, self.entrant(&m.a)), (Some(w), Some(a)) if w == a);
            let score = match (&p.reveal, m.winner) {
                (Some((pick, prob, _)), Some(_)) => {
                    let right = (*pick == 0) == a_won;
                    let q = *prob as f64 / 100.0;
                    (q - if right { 1.0 } else { 0.0 }).powi(2)
                }
                (Some(_), None) => 0.25,
                (None, _) => 1.0,
            };
            match acc.iter_mut().find(|r| r.0.eq_ignore_ascii_case(&p.who)) {
                Some(r) => {
                    r.1 += 1;
                    r.2 += score;
                }
                None => acc.push((p.who.clone(), 1, score)),
            }
        }
        for r in &mut acc {
            r.2 /= r.1 as f64;
        }
        acc.sort_by(|a, b| a.2.total_cmp(&b.2).then(b.1.cmp(&a.1)).then(a.0.cmp(&b.0)));
        acc
    }

    // ---------- șansele de titlu și regizorul automat ----------

    fn champion(&self) -> Option<Pid> {
        match standings::standings(self) {
            Standings::Table(rows) => rows.first().map(|r| r.id),
            Standings::Placement(v) => v.first().map(|x| x.1),
            Standings::Groups { .. } => standings::placement(self).first().map(|x| x.1),
        }
    }

    fn win_score(&self) -> Score {
        (self.best_of.map(|b| b / 2 + 1).unwrap_or(1), 0)
    }

    /// Joacă la întâmplare restul turneului, după ratingurile curente; întoarce campionul.
    fn play_out(&self, strength: &HashMap<Pid, f64>, rng: &mut Mix) -> Option<Pid> {
        let mut t = self.clone();
        for _ in 0..10_000 {
            let open: Vec<(Mid, Pid, Pid)> = t
                .matches
                .iter()
                .filter(|m| !m.status.is_closed())
                .filter_map(|m| match (t.entrant(&m.a), t.entrant(&m.b)) {
                    (Some(Entrant::P(x)), Some(Entrant::P(y))) => Some((m.id, x, y)),
                    _ => None,
                })
                .collect();
            if open.is_empty() {
                match t.next_round_inner() {
                    Ok(r) if r == TIEBREAK || !t.is_complete() => continue,
                    _ => break,
                }
            }
            let (w, l) = t.win_score();
            for (mid, x, y) in open {
                let e = 1.0 / (1.0 + 10f64.powf((strength[&y] - strength[&x]) / 400.0));
                let s = if rng.unit() < e { (w, l) } else { (l, w) };
                if t.resolve_inner(mid, s).is_err() {
                    return None;
                }
            }
        }
        t.champion()
    }

    /// Șansele de titlu ale fiecărui participant, din `trials` continuări simulate.
    pub fn title_odds(&self, trials: u32, seed: u64) -> Vec<(Pid, f64)> {
        let strength: HashMap<Pid, f64> = crate::rating::elo(self, 24.0)
            .into_iter()
            .map(|(p, _, now)| (p, now))
            .collect();
        let mut wins: HashMap<Pid, u32> = HashMap::new();
        let mut rng = Mix(seed);
        let mut done = 0u32;
        for _ in 0..trials {
            if let Some(c) = self.play_out(&strength, &mut rng) {
                *wins.entry(c).or_default() += 1;
                done += 1;
            }
        }
        let mut out: Vec<(Pid, f64)> = self
            .participants
            .iter()
            .map(|p| {
                (
                    p.id,
                    wins.get(&p.id).copied().unwrap_or(0) as f64 / done.max(1) as f64,
                )
            })
            .collect();
        out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        out
    }

    /// Cât schimbă un meci șansele de titlu: jumătate din suma diferențelor dintre
    /// „câștigă A” și „câștigă B”, între 0 și 1.
    pub fn leverage(&self, mid: Mid, trials: u32, seed: u64) -> Option<f64> {
        let (w, l) = self.win_score();
        let mut odds = Vec::new();
        for s in [(w, l), (l, w)] {
            let mut t = self.clone();
            t.resolve_inner(mid, s).ok()?;
            odds.push(t.title_odds(trials, seed));
        }
        let b: HashMap<Pid, f64> = odds[1].iter().copied().collect();
        Some(odds[0].iter().map(|(p, x)| (x - b[p]).abs()).sum::<f64>() / 2.0)
    }

    /// Meciul deschis, cu ambii adversari cunoscuți, care schimbă cel mai mult șansele de titlu.
    pub fn hot_match(&self, trials: u32, seed: u64) -> Option<(Mid, f64)> {
        self.matches
            .iter()
            .filter(|m| !m.status.is_closed())
            .filter(|m| {
                matches!(
                    (self.entrant(&m.a), self.entrant(&m.b)),
                    (Some(Entrant::P(_)), Some(Entrant::P(_)))
                )
            })
            .filter_map(|m| self.leverage(m.id, trials, seed).map(|v| (m.id, v)))
            .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
    }
}
