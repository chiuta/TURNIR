//! Generarea tablourilor, propagarea rezultatelor și raportarea scorurilor.

use crate::model::*;
use crate::standings;
use std::collections::HashSet;

/// Ordinea standard a capilor de serie într-un tablou de mărime `size` (putere a lui 2):
/// 1 întâlnește ultimul, iar 1 și 2 se pot întâlni doar în finală.
pub fn seed_order(size: usize) -> Vec<u32> {
    let mut v = vec![1u32];
    while v.len() < size {
        let n = (v.len() * 2) as u32;
        v = v.iter().flat_map(|&s| [s, n + 1 - s]).collect();
    }
    v
}

/// Valoarea întoarsă de `next_round` când s-au generat meciuri de baraj.
pub const TIEBREAK: u32 = u32::MAX;

impl Tournament {
    pub fn new(name: &str, game: &str, team_size: u32, format: Format) -> Self {
        Tournament {
            name: name.to_string(),
            game: game.to_string(),
            team_size,
            format,
            best_of: Some(1),
            draws: false,
            third_place: false,
            double_rr: false,
            gf_reset: true,
            swiss_rounds: 0,
            points_win: 3,
            points_draw: 1,
            participants: Vec::new(),
            matches: Vec::new(),
            started: false,
            next_pid: 1,
            featured: None,
            live: None,
            log: Vec::new(),
            groups: 0,
            advance: 0,
            playoff: Format::SingleElim,
            jury: 0,
            swiss_info: false,
            shadow: 0,
            shadow_live: false,
            pubkey: None,
            seal: None,
            draw: Draw::default(),
            ops: Vec::new(),
            predictions: Vec::new(),
            withdrawn: Vec::new(),
        }
    }

    pub fn participant(&self, id: Pid) -> Option<&Participant> {
        self.participants.iter().find(|p| p.id == id)
    }

    pub fn name_of(&self, id: Pid) -> &str {
        self.participant(id).map(|p| p.name.as_str()).unwrap_or("?")
    }

    pub fn find(&self, name: &str) -> Option<Pid> {
        let n = name.trim().to_lowercase();
        self.participants
            .iter()
            .find(|p| p.name.to_lowercase() == n)
            .map(|p| p.id)
    }

    pub(crate) fn add_inner(
        &mut self,
        name: &str,
        seed: Option<u32>,
        rating: Option<f64>,
    ) -> Result<Pid, String> {
        if self.started {
            return Err("Turneul a început; nu se mai pot adăuga participanți.".into());
        }
        let name = name.trim();
        if name.is_empty() {
            return Err("Numele nu poate fi gol.".into());
        }
        if self.find(name).is_some() {
            return Err(format!("Există deja un participant numit „{name}”."));
        }
        let id = self.next_pid;
        self.next_pid += 1;
        self.participants.push(Participant {
            id,
            name: name.to_string(),
            seed: seed.unwrap_or(u32::MAX),
            rating: rating.unwrap_or(1500.0),
            rd: 350.0,
            vol: 0.06,
            code: String::new(),
            group: 0,
            roster: Vec::new(),
        });
        Ok(id)
    }

    pub fn get(&self, mid: Mid) -> Option<&Match> {
        self.matches.get((mid as usize).wrapping_sub(1))
    }

    /// Ocupantul efectiv al unui loc, dacă se cunoaște deja.
    pub fn entrant(&self, s: &Slot) -> Option<Entrant> {
        match *s {
            Slot::P(p) => Some(Entrant::P(p)),
            Slot::Bye => Some(Entrant::Bye),
            Slot::WinnerOf(m) => self
                .get(m)
                .filter(|x| x.status.is_decided())
                .and_then(|x| x.winner),
            Slot::LoserOf(m) => self
                .get(m)
                .filter(|x| x.status.is_decided())
                .and_then(|x| x.loser),
        }
    }

    fn push(&mut self, section: Section, round: u32, stage: u32, a: Slot, b: Slot) -> Mid {
        let id = self.matches.len() as Mid + 1;
        self.matches.push(Match {
            id,
            section,
            round,
            stage,
            a,
            b,
            report_a: None,
            report_b: None,
            score: None,
            winner: None,
            loser: None,
            draw: false,
            status: Status::Pending,
            if_reset: false,
            group: 0,
            when: None,
            station: None,
            replay: None,
            attest: Vec::new(),
            tiebreak: false,
            shadow: Shadow::default(),
            bids: Bids::default(),
            ghost: None,
            ghost_model: None,
        });
        id
    }

    /// Participanții în ordinea capilor de serie (cei fără serie, în ordinea înscrierii).
    fn seeded_ids(&self) -> Vec<Pid> {
        let mut v: Vec<&Participant> = self.participants.iter().collect();
        v.sort_by_key(|p| (p.seed, p.id));
        v.iter().map(|p| p.id).collect()
    }

    pub(crate) fn start_inner(&mut self) -> Result<(), String> {
        if self.started {
            return Err("Turneul a început deja.".into());
        }
        if self.participants.len() < 2 {
            return Err("Sunt necesari cel puțin 2 participanți.".into());
        }
        if self.format == Format::Groups {
            let g = self.groups.max(1) as usize;
            if self.advance == 0 {
                self.advance = 2;
            }
            if self.participants.len() < 2 * g {
                return Err(format!(
                    "Pentru {g} grupe sunt necesari cel puțin {} participanți.",
                    2 * g
                ));
            }
            if self.advance as usize > self.participants.len() / g {
                return Err("Se califică mai mulți decât are cea mai mică grupă.".into());
            }
            if g * (self.advance as usize) < 2 {
                return Err("Eliminatoriile au nevoie de cel puțin 2 calificați.".into());
            }
            if !matches!(self.playoff, Format::SingleElim | Format::DoubleElim) {
                return Err("Eliminatoriile pot fi doar cu eliminare simplă sau dublă.".into());
            }
            self.groups = g as u32;
        }
        let ids = self.seeded_ids();
        for (i, id) in ids.iter().enumerate() {
            if let Some(p) = self.participants.iter_mut().find(|p| p.id == *id) {
                p.seed = i as u32 + 1;
            }
        }
        self.started = true;
        match self.format {
            Format::SingleElim => self.gen_single(&ids),
            Format::DoubleElim => self.gen_double(&ids),
            Format::RoundRobin => self.gen_rr(&ids, 0),
            Format::Groups => self.gen_groups(&ids),
            Format::Swiss => {
                if self.swiss_rounds == 0 {
                    let n = ids.len() as u32;
                    self.swiss_rounds = (32 - (n - 1).leading_zeros()).max(1);
                }
                self.swiss_pair(1);
            }
        }
        self.propagate();
        Ok(())
    }

    /// Prima rundă a tabloului principal; întoarce ID-urile meciurilor pe runde.
    fn gen_winners(&mut self, ids: &[Pid], staged: bool) -> Vec<Vec<Mid>> {
        let size = ids.len().next_power_of_two().max(2);
        let order = seed_order(size);
        let slot = |s: u32| {
            if (s as usize) <= ids.len() {
                Slot::P(ids[s as usize - 1])
            } else {
                Slot::Bye
            }
        };
        let mut rounds: Vec<Vec<Mid>> = Vec::new();
        let mut cur: Vec<Mid> = Vec::new();
        for pair in order.chunks(2) {
            let st = if staged { 1 } else { 0 };
            cur.push(self.push(Section::Winners, 1, st, slot(pair[0]), slot(pair[1])));
        }
        rounds.push(cur.clone());
        let mut r = 1;
        while cur.len() > 1 {
            r += 1;
            let st = if staged { r } else { 0 };
            let next: Vec<Mid> = cur
                .chunks(2)
                .map(|c| {
                    self.push(
                        Section::Winners,
                        r,
                        st,
                        Slot::WinnerOf(c[0]),
                        Slot::WinnerOf(c[1]),
                    )
                })
                .collect();
            rounds.push(next.clone());
            cur = next;
        }
        rounds
    }

    fn gen_single(&mut self, ids: &[Pid]) {
        let rounds = self.gen_winners(ids, true);
        let k = rounds.len();
        if self.third_place && k >= 2 {
            let semis = &rounds[k - 2];
            let (s1, s2) = (semis[0], semis[1]);
            self.push(
                Section::ThirdPlace,
                1,
                k as u32 - 1,
                Slot::LoserOf(s1),
                Slot::LoserOf(s2),
            );
        }
    }

    fn gen_double(&mut self, ids: &[Pid]) {
        let wb = self.gen_winners(ids, false);
        let k = wb.len();
        let wb_final = wb[k - 1][0];
        let lb_champion: Slot = if k == 1 {
            Slot::LoserOf(wb_final)
        } else {
            // Runda 1 a tabloului secundar: învinșii din prima rundă, doi câte doi.
            let mut lr = 1u32;
            let mut cur: Vec<Mid> = wb[0]
                .chunks(2)
                .map(|c| (c[0], c[1]))
                .collect::<Vec<_>>()
                .into_iter()
                .map(|(x, y)| self.push(Section::Losers, 1, 1, Slot::LoserOf(x), Slot::LoserOf(y)))
                .collect();
            for (r, wb_round) in wb.iter().enumerate().skip(1) {
                // Învinșii din runda r+1 a tabloului principal coboară; ordinea se
                // inversează alternativ ca să întârzie reîntâlnirile.
                let mut drops: Vec<Mid> = wb_round.clone();
                if r % 2 == 1 {
                    drops.reverse();
                }
                lr += 1;
                let next: Vec<Mid> = cur
                    .iter()
                    .zip(drops.iter())
                    .map(|(&l, &w)| (l, w))
                    .collect::<Vec<_>>()
                    .into_iter()
                    .map(|(l, w)| {
                        self.push(Section::Losers, lr, lr, Slot::WinnerOf(l), Slot::LoserOf(w))
                    })
                    .collect();
                cur = next;
                if cur.len() > 1 {
                    lr += 1;
                    let next: Vec<Mid> = cur
                        .chunks(2)
                        .map(|c| (c[0], c[1]))
                        .collect::<Vec<_>>()
                        .into_iter()
                        .map(|(x, y)| {
                            self.push(
                                Section::Losers,
                                lr,
                                lr,
                                Slot::WinnerOf(x),
                                Slot::WinnerOf(y),
                            )
                        })
                        .collect();
                    cur = next;
                }
            }
            Slot::WinnerOf(cur[0])
        };
        let gf = self.push(
            Section::GrandFinal,
            1,
            1000,
            Slot::WinnerOf(wb_final),
            lb_champion,
        );
        if self.gf_reset {
            let gf2 = self.push(
                Section::GrandFinal,
                2,
                1001,
                Slot::LoserOf(gf),
                Slot::WinnerOf(gf),
            );
            self.matches[gf2 as usize - 1].if_reset = true;
        }
    }

    /// Metoda cercului: fiecare cu fiecare, câte un meci pe rundă.
    /// Formatul fazei eliminatorii (cel al turneului sau cel de după grupe).
    pub fn elim_format(&self) -> Format {
        if self.format == Format::Groups {
            self.playoff
        } else {
            self.format
        }
    }

    /// Eliminatoriile de după grupe au fost generate.
    pub fn has_playoff(&self) -> bool {
        self.matches
            .iter()
            .any(|m| !matches!(m.section, Section::Group | Section::Swiss))
    }

    /// Repartizare „în șarpe” după capii de serie, apoi fiecare-cu-fiecare în fiecare grupă.
    fn gen_groups(&mut self, ids: &[Pid]) {
        let g = self.groups as usize;
        let mut lists: Vec<Vec<Pid>> = vec![Vec::new(); g];
        for (i, &id) in ids.iter().enumerate() {
            let (row, col) = (i / g, i % g);
            let k = if row % 2 == 0 { col } else { g - 1 - col };
            lists[k].push(id);
            if let Some(p) = self.participants.iter_mut().find(|p| p.id == id) {
                p.group = k as u32 + 1;
            }
        }
        for (k, list) in lists.iter().enumerate() {
            self.gen_rr(list, k as u32 + 1);
        }
    }

    /// Calificații, în ordinea capilor de serie pentru eliminatorii: întâi toți
    /// câștigătorii de grupă, apoi locurile 2 etc. Nivelurile pare sunt rotite ca
    /// primele meciuri să nu opună echipe din aceeași grupă.
    fn qualifiers(&self) -> Vec<Pid> {
        let g = self.groups as usize;
        let tables: Vec<Vec<Pid>> = (1..=g)
            .map(|k| {
                standings::table_group(self, k as u32)
                    .iter()
                    .map(|r| r.id)
                    .collect()
            })
            .collect();
        let mut out = Vec::new();
        for tier in 0..self.advance as usize {
            for j in 0..g {
                let k = if tier % 2 == 0 { j } else { (g - j) % g };
                if let Some(&id) = tables[k].get(tier) {
                    out.push(id);
                }
            }
        }
        out
    }

    /// Mai există o etapă de generat (rundă elvețiană sau eliminatorii)?
    pub fn can_advance(&self) -> bool {
        self.started
            && self.matches.iter().all(|m| m.status.is_closed())
            && match self.format {
                Format::Swiss => self.current_round() < self.swiss_rounds,
                Format::Groups => !self.has_playoff(),
                _ => false,
            }
    }

    fn gen_rr(&mut self, ids: &[Pid], group: u32) {
        let mut arr: Vec<Option<Pid>> = ids.iter().map(|&i| Some(i)).collect();
        if arr.len() % 2 == 1 {
            arr.push(None);
        }
        let n = arr.len();
        let legs = if self.double_rr { 2 } else { 1 };
        for leg in 0..legs {
            let mut a = arr.clone();
            for r in 0..n - 1 {
                let round = (leg * (n - 1) + r) as u32 + 1;
                for i in 0..n / 2 {
                    if let (Some(x), Some(y)) = (a[i], a[n - 1 - i]) {
                        let swap = (i == 0 && r % 2 == 1) ^ (leg == 1);
                        let (x, y) = if swap { (y, x) } else { (x, y) };
                        let id = self.push(Section::Group, round, 0, Slot::P(x), Slot::P(y));
                        self.matches[id as usize - 1].group = group;
                    }
                }
                let last = a.pop().unwrap();
                a.insert(1, last);
            }
        }
    }

    pub fn current_round(&self) -> u32 {
        self.matches.iter().map(|m| m.round).max().unwrap_or(0)
    }

    fn swiss_pair(&mut self, round: u32) {
        let mut order: Vec<Pid> = if round == 1 {
            self.seeded_ids()
        } else {
            standings::table(self).iter().map(|r| r.id).collect()
        };
        // Număr impar: primește liber cel mai jos clasat care nu a mai avut.
        let mut bye: Option<Pid> = None;
        if order.len() % 2 == 1 {
            let had: HashSet<Pid> = self
                .matches
                .iter()
                .filter(|m| m.b == Slot::Bye)
                .filter_map(|m| if let Slot::P(p) = m.a { Some(p) } else { None })
                .collect();
            let pos = order
                .iter()
                .rposition(|p| !had.contains(p))
                .unwrap_or(order.len() - 1);
            bye = Some(order.remove(pos));
        }
        let mut played: HashSet<(Pid, Pid)> = HashSet::new();
        for m in &self.matches {
            if let (Slot::P(x), Slot::P(y)) = (m.a, m.b) {
                played.insert((x.min(y), x.max(y)));
            }
        }
        let pairs: Vec<(Pid, Pid)> = if round == 1 {
            let h = order.len() / 2;
            (0..h).map(|i| (order[i], order[i + h])).collect()
        } else {
            let standard = |order: &[Pid]| {
                let mut budget = 200_000u32;
                pair_no_rematch(order, &played, &mut budget)
                    .unwrap_or_else(|| order.chunks(2).map(|c| (c[0], c[1])).collect())
            };
            if self.swiss_info {
                self.pair_informative(&order, &played)
                    .unwrap_or_else(|| standard(&order))
            } else {
                standard(&order)
            }
        };
        for (x, y) in pairs {
            self.push(Section::Swiss, round, 0, Slot::P(x), Slot::P(y));
        }
        if let Some(b) = bye {
            self.push(Section::Swiss, round, 0, Slot::P(b), Slot::Bye);
        }
    }

    /// Împerechere „informațională”: alege meciurile al căror rezultat reduce cel mai
    /// mult incertitudinea ratingurilor Glicko-2. Un meci spune mult când e echilibrat
    /// (E aproape de 0,5) și când jucătorii au abatere mare; ponderea este
    /// E·(1−E)·(RD_a² + RD_b²). Se pornește lacom de la perechile cele mai valoroase,
    /// apoi se îmbunătățește prin schimburi între perechi. `None` dacă nu există
    /// împerechere fără reîntâlniri pe această cale.
    fn pair_informative(
        &self,
        order: &[Pid],
        played: &HashSet<(Pid, Pid)>,
    ) -> Option<Vec<(Pid, Pid)>> {
        let rated: std::collections::HashMap<Pid, (f64, f64)> = crate::rating::glicko2(self, 0.5)
            .into_iter()
            .map(|(id, r, rd, _)| (id, (r, rd)))
            .collect();
        let weight = |a: Pid, b: Pid| -> f64 {
            let ((ra, da), (rb, db)) = (rated[&a], rated[&b]);
            let e = 1.0 / (1.0 + 10f64.powf((rb - ra) / 400.0));
            e * (1.0 - e) * (da * da + db * db)
        };
        let free = |a: Pid, b: Pid| !played.contains(&(a.min(b), a.max(b)));
        let mut cands: Vec<(f64, Pid, Pid)> = Vec::new();
        for (i, &a) in order.iter().enumerate() {
            for &b in &order[i + 1..] {
                if free(a, b) {
                    cands.push((weight(a, b), a.min(b), a.max(b)));
                }
            }
        }
        // Ordine deterministă: pondere descrescătoare, apoi identificatori.
        cands.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(&y.1)).then(x.2.cmp(&y.2)));
        let mut used: HashSet<Pid> = HashSet::new();
        let mut pairs: Vec<(Pid, Pid)> = Vec::new();
        for (_, a, b) in cands {
            if !used.contains(&a) && !used.contains(&b) {
                used.insert(a);
                used.insert(b);
                pairs.push((a, b));
            }
        }
        if used.len() != order.len() {
            return None;
        }
        for _ in 0..64 {
            let mut improved = false;
            for i in 0..pairs.len() {
                for j in i + 1..pairs.len() {
                    let ((a, b), (c, d)) = (pairs[i], pairs[j]);
                    let now = weight(a, b) + weight(c, d);
                    for (x, y) in [((a, c), (b, d)), ((a, d), (b, c))] {
                        if free(x.0, x.1)
                            && free(y.0, y.1)
                            && weight(x.0, x.1) + weight(y.0, y.1) > now + 1e-9
                        {
                            pairs[i] = x;
                            pairs[j] = y;
                            improved = true;
                            break;
                        }
                    }
                }
            }
            if !improved {
                break;
            }
        }
        Some(pairs)
    }

    /// Meciuri de baraj: când mai mulți participanți sunt la egalitate perfectă
    /// (puncte, meci direct, golaveraj, goluri marcate) de-o parte și de alta a
    /// limitei calificării, îi departajează barajul, nu ordinea capilor de serie:
    /// un meci pentru doi, un mini-turneu fiecare-cu-fiecare pentru trei până la
    /// șase. Dacă și barajul se încheie la egalitate de victorii, decide capul de serie.
    fn gen_tiebreaks(&mut self) -> usize {
        let a = self.advance as usize;
        let mut made = 0;
        for g in 1..=self.groups {
            let rows = standings::table_group(self, g);
            if a == 0 || a >= rows.len() || self.matches.iter().any(|m| m.tiebreak && m.group == g)
            {
                continue;
            }
            let key = |r: &standings::Row| (r.points, r.h2h, r.gf as i64 - r.ga as i64, r.gf);
            let k = key(&rows[a - 1]);
            if key(&rows[a]) != k {
                continue;
            }
            let tied: Vec<Pid> = rows.iter().filter(|r| key(r) == k).map(|r| r.id).collect();
            if tied.len() > 6 {
                continue;
            }
            let mut round = self
                .matches
                .iter()
                .filter(|m| m.group == g)
                .map(|m| m.round)
                .max()
                .unwrap_or(0);
            // Metoda cercului, ca nimeni să nu joace de două ori în aceeași rundă de baraj.
            let mut arr: Vec<Option<Pid>> = tied.iter().map(|&p| Some(p)).collect();
            if arr.len() % 2 == 1 {
                arr.push(None);
            }
            let n = arr.len();
            for _ in 0..n - 1 {
                round += 1;
                for i in 0..n / 2 {
                    if let (Some(x), Some(y)) = (arr[i], arr[n - 1 - i]) {
                        let id = self.push(Section::Group, round, 0, Slot::P(x), Slot::P(y));
                        let m = &mut self.matches[id as usize - 1];
                        m.group = g;
                        m.tiebreak = true;
                        made += 1;
                    }
                }
                let last = arr.pop().unwrap();
                arr.insert(1, last);
            }
        }
        made
    }

    /// Generează etapa următoare: o rundă elvețiană (întoarce numărul ei),
    /// eliminatoriile de după grupe (0) sau meciurile de baraj ([`TIEBREAK`]).
    pub(crate) fn next_round_inner(&mut self) -> Result<u32, String> {
        if self.format == Format::Groups {
            if !self.started {
                return Err("Turneul nu a început.".into());
            }
            if self.has_playoff() {
                return Err("Eliminatoriile au fost deja generate.".into());
            }
            if self.matches.iter().any(|m| !m.status.is_closed()) {
                return Err("Faza grupelor are meciuri neîncheiate.".into());
            }
            if self.gen_tiebreaks() > 0 {
                self.propagate();
                return Ok(TIEBREAK);
            }
            let q = self.qualifiers();
            match self.playoff {
                Format::DoubleElim => self.gen_double(&q),
                _ => self.gen_single(&q),
            }
            self.propagate();
            return Ok(0);
        }
        if self.format != Format::Swiss {
            return Err("Doar sistemul elvețian are runde generate pe parcurs.".into());
        }
        if !self.started {
            return Err("Turneul nu a început.".into());
        }
        if self.matches.iter().any(|m| !m.status.is_closed()) {
            return Err("Runda curentă are meciuri neîncheiate.".into());
        }
        let r = self.current_round();
        if r >= self.swiss_rounds {
            return Err("Toate rundele au fost jucate.".into());
        }
        self.swiss_pair(r + 1);
        self.propagate();
        Ok(r + 1)
    }

    /// Avansează automat peste locurile libere și anulează finala a doua când nu e necesară.
    pub fn propagate(&mut self) {
        loop {
            let mut change: Option<(usize, Status, Option<Entrant>, Option<Entrant>)> = None;
            for (i, m) in self.matches.iter().enumerate() {
                if m.status != Status::Pending {
                    continue;
                }
                if m.if_reset {
                    if let Slot::LoserOf(g) = m.a {
                        if let Some(gf) = self.get(g) {
                            if gf.status.is_decided()
                                && gf.winner.is_some()
                                && gf.winner == self.entrant(&gf.a)
                            {
                                change = Some((i, Status::Skipped, None, None));
                                break;
                            }
                        }
                    }
                }
                if let (Some(a), Some(b)) = (self.entrant(&m.a), self.entrant(&m.b)) {
                    if a == Entrant::Bye || b == Entrant::Bye {
                        let w = if a == Entrant::Bye { b } else { a };
                        change = Some((i, Status::Auto, Some(w), Some(Entrant::Bye)));
                        break;
                    }
                }
            }
            match change {
                Some((i, st, w, l)) => {
                    let m = &mut self.matches[i];
                    m.status = st;
                    m.winner = w;
                    m.loser = l;
                }
                None => break,
            }
        }
        self.forfeit_sweep();
    }

    /// Meciurile cu un participant retras și un adversar cunoscut se pierd la masa verde:
    /// adversarul primește scorul minim câștigător (cel mai bun din n → n/2+1 la 0).
    fn forfeit_sweep(&mut self) {
        if self.withdrawn.is_empty() {
            return;
        }
        let need = self.best_of.map(|n| n / 2 + 1).unwrap_or(1);
        let mut todo = None;
        for m in &self.matches {
            if matches!(m.status, Status::Confirmed | Status::Auto | Status::Skipped) {
                continue;
            }
            if let (Some(Entrant::P(a)), Some(Entrant::P(b))) =
                (self.entrant(&m.a), self.entrant(&m.b))
            {
                let (wa, wb) = (self.withdrawn.contains(&a), self.withdrawn.contains(&b));
                if wa != wb {
                    todo = Some((m.id, (a, b), if wb { (need, 0) } else { (0, need) }));
                    break;
                }
            }
        }
        if let Some((mid, players, score)) = todo {
            self.confirm(mid, players, score);
        }
    }

    pub(crate) fn withdraw_inner(&mut self, pid: Pid) -> Result<(), String> {
        if !self.started {
            return Err("Retragerea se face după startul turneului; înainte de start participantul se scoate din listă.".into());
        }
        if self.participant(pid).is_none() {
            return Err("Participant necunoscut.".into());
        }
        if self.is_complete() {
            return Err("Turneul este încheiat; nu se mai poate retrage nimeni.".into());
        }
        if self.withdrawn.contains(&pid) {
            return Err(format!("„{}” este deja retras.", self.name_of(pid)));
        }
        self.withdrawn.push(pid);
        self.propagate();
        Ok(())
    }

    pub fn validate_score(&self, s: Score, elimination: bool) -> Result<(), String> {
        let (a, b) = s;
        match self.best_of {
            Some(n) => {
                let need = n / 2 + 1;
                if a.max(b) != need || a.min(b) >= need {
                    return Err(format!(
                        "Scor invalid pentru „cel mai bun din {n}”: câștigătorul are exact {need} victorii."
                    ));
                }
            }
            None => {
                if a == b && (!self.draws || elimination) {
                    return Err("Egalul nu este permis în acest turneu.".into());
                }
            }
        }
        Ok(())
    }

    /// Meciul trebuie să aibă un câștigător (eliminatorii sau baraj).
    pub fn is_elim_match(&self, mid: Mid) -> bool {
        self.get(mid)
            .map(|m| m.tiebreak || !matches!(m.section, Section::Group | Section::Swiss))
            .unwrap_or(false)
    }

    fn players_of(&self, mid: Mid) -> Result<(Pid, Pid), String> {
        let m = self
            .get(mid)
            .ok_or_else(|| format!("Meciul M{mid} nu există."))?;
        match m.status {
            Status::Confirmed => return Err(format!("Meciul M{mid} este deja confirmat.")),
            Status::Auto | Status::Skipped => return Err(format!("Meciul M{mid} nu se joacă.")),
            _ => {}
        }
        match (self.entrant(&m.a), self.entrant(&m.b)) {
            (Some(Entrant::P(x)), Some(Entrant::P(y))) => Ok((x, y)),
            _ => Err(format!("Meciul M{mid} nu are încă ambii adversari.")),
        }
    }

    /// Raport de scor făcut de un participant. Scorul se confirmă doar când
    /// ambele părți raportează același rezultat.
    pub(crate) fn report_inner(
        &mut self,
        mid: Mid,
        by: Pid,
        score: Score,
    ) -> Result<Status, String> {
        let (x, y) = self.players_of(mid)?;
        self.validate_score(score, self.is_elim_match(mid))?;
        if by != x && by != y {
            return Err(format!("„{}” nu joacă în meciul M{mid}.", self.name_of(by)));
        }
        let m = &mut self.matches[mid as usize - 1];
        if by == x {
            m.report_a = Some(score);
        } else {
            m.report_b = Some(score);
        }
        match (m.report_a, m.report_b) {
            (Some(ra), Some(rb)) if ra == rb => {
                self.confirm(mid, (x, y), ra);
                Ok(Status::Confirmed)
            }
            (Some(_), Some(_)) => {
                m.status = Status::Disputed;
                Ok(Status::Disputed)
            }
            _ => {
                m.status = Status::Reported;
                Ok(Status::Reported)
            }
        }
    }

    /// Decizia arbitrului: confirmă direct scorul (inclusiv într-o dispută).
    pub(crate) fn resolve_inner(&mut self, mid: Mid, score: Score) -> Result<(), String> {
        let players = self.players_of(mid)?;
        self.validate_score(score, self.is_elim_match(mid))?;
        self.confirm(mid, players, score);
        Ok(())
    }

    fn confirm(&mut self, mid: Mid, (x, y): (Pid, Pid), score: Score) {
        let m = &mut self.matches[mid as usize - 1];
        m.score = Some(score);
        m.status = Status::Confirmed;
        // Un scor stabilit pe altă cale decât replay-ul depus îl face caduc; cine
        // confirmă din replay îl pune la loc după confirmare.
        m.replay = None;
        m.attest.clear();
        if score.0 == score.1 {
            m.draw = true;
        } else if score.0 > score.1 {
            m.winner = Some(Entrant::P(x));
            m.loser = Some(Entrant::P(y));
        } else {
            m.winner = Some(Entrant::P(y));
            m.loser = Some(Entrant::P(x));
        }
        self.propagate();
    }

    /// Redeschide un meci confirmat, dacă niciun meci care depinde de el nu are
    /// deja rezultat sau raport.
    pub(crate) fn reopen_inner(&mut self, mid: Mid) -> Result<(), String> {
        let m = self
            .get(mid)
            .ok_or_else(|| format!("Meciul M{mid} nu există."))?;
        if m.status != Status::Confirmed {
            return Err("Doar un meci confirmat poate fi redeschis.".into());
        }
        let round = m.round;
        if self.format == Format::Groups && m.section == Section::Group && self.has_playoff() {
            return Err("Eliminatoriile au fost deja generate; meciurile din grupe nu mai pot fi redeschise.".into());
        }
        if self.format == Format::Swiss && self.matches.iter().any(|x| x.round > round) {
            return Err(
                "Runda următoare a fost deja generată; meciul nu mai poate fi redeschis.".into(),
            );
        }
        let mut frontier = vec![mid];
        let mut seen: HashSet<Mid> = HashSet::new();
        while let Some(x) = frontier.pop() {
            for d in &self.matches {
                let refs = |s: &Slot| matches!(*s, Slot::WinnerOf(i) | Slot::LoserOf(i) if i == x);
                if (refs(&d.a) || refs(&d.b)) && seen.insert(d.id) {
                    match d.status {
                        Status::Confirmed | Status::Reported | Status::Disputed => {
                            return Err(format!(
                                "M{} depinde de acest meci și are deja rezultat sau raport; redeschide-l întâi pe acela.",
                                d.id
                            ));
                        }
                        _ => frontier.push(d.id),
                    }
                }
            }
        }
        for d in self.matches.iter_mut() {
            if d.id == mid || matches!(d.status, Status::Auto | Status::Skipped) {
                d.status = Status::Pending;
                d.winner = None;
                d.loser = None;
                d.draw = false;
                d.score = None;
                d.report_a = None;
                d.report_b = None;
                if d.id == mid {
                    d.replay = None;
                    d.attest.clear();
                    d.shadow = Shadow::default();
                    d.bids = Bids::default();
                }
            }
        }
        self.propagate();
        Ok(())
    }

    pub fn is_complete(&self) -> bool {
        self.started
            && self.matches.iter().all(|m| m.status.is_closed())
            && (self.format != Format::Swiss || self.current_round() >= self.swiss_rounds)
            && (self.format != Format::Groups || self.has_playoff())
    }

    /// Eticheta unui loc: numele participantului sau proveniența lui.
    pub fn slot_label(&self, s: &Slot) -> String {
        match self.entrant(s) {
            Some(Entrant::P(p)) => self.name_of(p).to_string(),
            Some(Entrant::Bye) => "— liber —".to_string(),
            None => match *s {
                Slot::WinnerOf(m) => format!("Câștigător M{m}"),
                Slot::LoserOf(m) => format!("Învins M{m}"),
                _ => "?".to_string(),
            },
        }
    }

    /// Eticheta etapei unui meci, cu grupa dacă e cazul.
    pub fn match_label(&self, m: &Match) -> String {
        if m.tiebreak {
            format!("Grupa {} — Baraj", group_letter(m.group))
        } else if m.group > 0 {
            format!("Grupa {} — Runda {}", group_letter(m.group), m.round)
        } else {
            self.round_label(m.section, m.round)
        }
    }

    pub fn round_label(&self, section: Section, round: u32) -> String {
        match section {
            Section::Winners => {
                let k = self
                    .matches
                    .iter()
                    .filter(|m| m.section == Section::Winners)
                    .map(|m| m.round)
                    .max()
                    .unwrap_or(1);
                let prefix = if self.elim_format() == Format::DoubleElim {
                    "Tablou principal — "
                } else {
                    ""
                };
                let name = match k - round {
                    0 => "Finală".to_string(),
                    1 => "Semifinale".to_string(),
                    2 => "Sferturi".to_string(),
                    _ => format!("Runda {round}"),
                };
                format!("{prefix}{name}")
            }
            Section::Losers => format!("Tablou secundar — Runda {round}"),
            Section::GrandFinal => {
                if round == 1 {
                    "Finala mare".to_string()
                } else {
                    "Finala mare — meci decisiv".to_string()
                }
            }
            Section::ThirdPlace => "Finala mică (locul 3)".to_string(),
            Section::Group | Section::Swiss => format!("Runda {round}"),
        }
    }
}

/// Împerechere fără reîntâlniri, cu revenire (backtracking) și buget de pași.
fn pair_no_rematch(
    list: &[Pid],
    played: &HashSet<(Pid, Pid)>,
    budget: &mut u32,
) -> Option<Vec<(Pid, Pid)>> {
    if list.is_empty() {
        return Some(Vec::new());
    }
    let first = list[0];
    for j in 1..list.len() {
        if *budget == 0 {
            return None;
        }
        *budget -= 1;
        let other = list[j];
        if played.contains(&(first.min(other), first.max(other))) {
            continue;
        }
        let rest: Vec<Pid> = list
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != 0 && *i != j)
            .map(|(_, &p)| p)
            .collect();
        if let Some(mut v) = pair_no_rematch(&rest, played, budget) {
            v.insert(0, (first, other));
            return Some(v);
        }
    }
    None
}
