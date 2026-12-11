//! Programul meciurilor: oră și stație, manual sau automat.
//!
//! Orele sunt „AAAA-LL-ZZ HH:MM” în ora locală a organizatorului; nu se fac
//! conversii de fus orar.

use crate::model::*;
use std::collections::HashMap;

/// Zile de la 1970-01-01 pentru o dată civilă (algoritm public, Howard Hinnant).
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
}

/// „AAAA-LL-ZZ HH:MM” (sau cu „T” între dată și oră) → minute de la 1970.
pub fn parse_when(s: &str) -> Result<i64, String> {
    let bad = || format!("Oră invalidă „{s}”; forma corectă este AAAA-LL-ZZ HH:MM.");
    let s2 = s.trim().replace('T', " ");
    let (date, time) = s2.split_once(' ').ok_or_else(bad)?;
    let dp: Vec<i64> = date
        .split('-')
        .map(|x| x.parse::<i64>())
        .collect::<Result<_, _>>()
        .map_err(|_| bad())?;
    let tp: Vec<i64> = time
        .split(':')
        .take(2)
        .map(|x| x.parse::<i64>())
        .collect::<Result<_, _>>()
        .map_err(|_| bad())?;
    if dp.len() != 3 || tp.len() != 2 {
        return Err(bad());
    }
    let (y, m, d, h, mi) = (dp[0], dp[1], dp[2], tp[0], tp[1]);
    if !(1970..=9999).contains(&y)
        || !(1..=12).contains(&m)
        || !(1..=31).contains(&d)
        || !(0..24).contains(&h)
        || !(0..60).contains(&mi)
    {
        return Err(bad());
    }
    let days = days_from_civil(y, m, d);
    if civil_from_days(days) != (y, m, d) {
        return Err(bad());
    }
    Ok(days * 1440 + h * 60 + mi)
}

pub fn format_when(minutes: i64) -> String {
    let (y, m, d) = civil_from_days(minutes.div_euclid(1440));
    let r = minutes.rem_euclid(1440);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}", r / 60, r % 60)
}

impl Tournament {
    /// Programează manual un meci; `None` șterge valoarea.
    pub fn set_schedule(
        &mut self,
        mid: Mid,
        when: Option<&str>,
        station: Option<&str>,
    ) -> Result<(), String> {
        let when = match when.map(str::trim).filter(|w| !w.is_empty()) {
            Some(w) => Some(format_when(parse_when(w)?)),
            None => None,
        };
        let station = station
            .map(str::trim)
            .filter(|x| !x.is_empty())
            .map(|x| x.chars().take(40).collect::<String>());
        let m = self
            .matches
            .get_mut((mid as usize).wrapping_sub(1))
            .ok_or_else(|| format!("Meciul M{mid} nu există."))?;
        m.when = when;
        m.station = station;
        Ok(())
    }

    /// Programează automat toate meciurile nejucate: etapă cu etapă, câte
    /// `stations` meciuri simultan, la fiecare `slot_minutes`. Un meci nu este
    /// pus niciodată înaintea meciurilor din care îi vin adversarii. Între etape
    /// se lasă `pause_minutes` de pauză.
    /// Programare automată obișnuită (vezi `auto_schedule_with`).
    pub fn auto_schedule(
        &mut self,
        start: &str,
        slot_minutes: u32,
        stations: u32,
        pause_minutes: u32,
    ) -> Result<usize, String> {
        self.auto_schedule_with(start, slot_minutes, stations, pause_minutes, false)
    }

    /// Cu `fair`, în fiecare etapă joacă întâi cei care au stat cel mai mult de la meciul lor dinainte.
    pub fn auto_schedule_with(
        &mut self,
        start: &str,
        slot_minutes: u32,
        stations: u32,
        pause_minutes: u32,
        fair: bool,
    ) -> Result<usize, String> {
        if !self.started {
            return Err("Turneul nu a început.".into());
        }
        if slot_minutes == 0 || slot_minutes > 24 * 60 {
            return Err("Durata unui meci trebuie să fie între 1 și 1440 de minute.".into());
        }
        if pause_minutes > 24 * 60 {
            return Err("Pauza dintre etape poate fi de cel mult 1440 de minute.".into());
        }
        if stations == 0 || stations > 512 {
            return Err("Numărul de stații trebuie să fie între 1 și 512.".into());
        }
        let t0 = parse_when(start)?;
        let base = self
            .matches
            .iter()
            .filter(|m| matches!(m.section, Section::Group | Section::Swiss))
            .map(|m| m.round)
            .max()
            .unwrap_or(0);
        let mut depth: HashMap<Mid, u32> = HashMap::new();
        for m in &self.matches {
            let d = if matches!(m.section, Section::Group | Section::Swiss) {
                m.round
            } else {
                let dep = |s: &Slot| match *s {
                    Slot::WinnerOf(i) | Slot::LoserOf(i) => depth.get(&i).copied().unwrap_or(base),
                    _ => base,
                };
                dep(&m.a).max(dep(&m.b)) + 1
            };
            depth.insert(m.id, d);
        }
        let mut todo: Vec<(u32, Mid)> = self
            .matches
            .iter()
            .filter(|m| !m.status.is_closed())
            .map(|m| (depth[&m.id], m.id))
            .collect();
        todo.sort();
        let mut at = t0;
        let mut last: HashMap<Pid, i64> = HashMap::new();
        let mut i = 0;
        let mut count = 0;
        while i < todo.len() {
            let d = todo[i].0;
            let wave: Vec<Mid> = todo[i..]
                .iter()
                .take_while(|x| x.0 == d)
                .map(|x| x.1)
                .collect();
            i += wave.len();
            let mut wave = wave;
            if fair {
                // Cine a jucat cel mai recent intră ultimul în etapă.
                let rested = |mid: &Mid| {
                    let m = &self.matches[*mid as usize - 1];
                    [m.a, m.b]
                        .iter()
                        .filter_map(|s| match self.entrant(s) {
                            Some(Entrant::P(p)) => last.get(&p).copied(),
                            _ => None,
                        })
                        .max()
                        .unwrap_or(i64::MIN)
                };
                wave.sort_by_key(|mid| (rested(mid), *mid));
            }
            if count > 0 {
                at += pause_minutes as i64;
            }
            for chunk in wave.chunks(stations as usize) {
                for (k, &mid) in chunk.iter().enumerate() {
                    for sl in [
                        self.matches[mid as usize - 1].a,
                        self.matches[mid as usize - 1].b,
                    ] {
                        if let Some(Entrant::P(p)) = self.entrant(&sl) {
                            last.insert(p, at);
                        }
                    }
                    let m = &mut self.matches[mid as usize - 1];
                    m.when = Some(format_when(at));
                    m.station = Some(format!("Stația {}", k + 1));
                    count += 1;
                }
                at += slot_minutes as i64;
            }
        }
        Ok(count)
    }

    /// Indicele de echitate al programului: pentru fiecare participant cu cel puțin
    /// două meciuri programate, cea mai scurtă pauză dintre două meciuri ale lui
    /// (în minute). Întoarce lista și diferența dintre cel mai odihnit și cel mai
    /// puțin odihnit: 0 = program perfect echitabil.
    pub fn schedule_fairness(&self) -> (Vec<(Pid, usize, i64)>, i64) {
        let mut times: HashMap<Pid, Vec<i64>> = HashMap::new();
        for m in &self.matches {
            let Some(t) = m.when.as_deref().and_then(|w| parse_when(w).ok()) else {
                continue;
            };
            for s in [m.a, m.b] {
                if let Some(Entrant::P(p)) = self.entrant(&s) {
                    times.entry(p).or_default().push(t);
                }
            }
        }
        let mut rows: Vec<(Pid, usize, i64)> = times
            .into_iter()
            .filter(|(_, v)| v.len() >= 2)
            .map(|(p, mut v)| {
                v.sort();
                (
                    p,
                    v.len(),
                    v.windows(2).map(|w| w[1] - w[0]).min().unwrap_or(0),
                )
            })
            .collect();
        rows.sort_by_key(|r| (r.2, r.0));
        let spread = match (rows.first(), rows.last()) {
            (Some(lo), Some(hi)) => hi.2 - lo.2,
            _ => 0,
        };
        (rows, spread)
    }

    /// Nepotriviri în program: un meci pus înaintea (sau odată cu) meciul din
    /// care îi vine un adversar, aceeași stație sau același participant în două
    /// meciuri la aceeași oră. Sunt avertismente; programul rămâne cum l-a scris arbitrul.
    pub fn schedule_conflicts(&self) -> Vec<String> {
        let mut out = Vec::new();
        let open: Vec<&Match> = self
            .matches
            .iter()
            .filter(|m| !m.status.is_closed() && m.when.is_some())
            .collect();
        let at = |m: &Match| m.when.as_deref().and_then(|w| parse_when(w).ok());
        for m in &open {
            for s in [m.a, m.b] {
                if let Slot::WinnerOf(i) | Slot::LoserOf(i) = s {
                    let Some(src) = self.get(i).filter(|x| !x.status.is_closed()) else {
                        continue;
                    };
                    if let (Some(t1), Some(t0)) = (at(m), at(src)) {
                        if t1 <= t0 {
                            out.push(format!(
                                "M{} ({}) nu poate începe înainte să se termine M{} ({}), din care îi vine un adversar.",
                                m.id,
                                m.when.as_deref().unwrap_or(""),
                                i,
                                src.when.as_deref().unwrap_or("")
                            ));
                        }
                    }
                }
            }
        }
        for (i, m) in open.iter().enumerate() {
            for n in &open[i + 1..] {
                if at(m) != at(n) {
                    continue;
                }
                let when = m.when.as_deref().unwrap_or("");
                if m.station.is_some() && m.station == n.station {
                    out.push(format!(
                        "M{} și M{} sunt amândouă la {} pe „{}”.",
                        m.id,
                        n.id,
                        when,
                        m.station.as_deref().unwrap_or("")
                    ));
                }
                for s in [m.a, m.b] {
                    if let Some(Entrant::P(p)) = self.entrant(&s) {
                        if [n.a, n.b]
                            .iter()
                            .any(|x| self.entrant(x) == Some(Entrant::P(p)))
                        {
                            out.push(format!(
                                "„{}” are două meciuri la {}: M{} și M{}.",
                                self.name_of(p),
                                when,
                                m.id,
                                n.id
                            ));
                        }
                    }
                }
            }
        }
        out
    }

    /// Înlocuiește lotul unui participant.
    pub fn set_roster(&mut self, id: Pid, roster: &[String]) -> Result<(), String> {
        let clean: Vec<String> = roster
            .iter()
            .map(|r| r.trim().chars().take(60).collect::<String>())
            .filter(|r| !r.is_empty())
            .collect();
        if clean.len() > 50 {
            return Err("Un lot poate avea cel mult 50 de jucători.".into());
        }
        let p = self
            .participants
            .iter_mut()
            .find(|p| p.id == id)
            .ok_or("Participant necunoscut.")?;
        p.roster = clean;
        Ok(())
    }
}
