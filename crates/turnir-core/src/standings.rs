//! Clasamente: tabel de puncte (grupe, elvețian) și locuri finale (eliminare).

use crate::model::*;
use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct Row {
    pub id: Pid,
    pub place: u32,
    pub played: u32,
    pub w: u32,
    pub d: u32,
    pub l: u32,
    pub gf: u32,
    pub ga: u32,
    pub points: u32,
    /// Suma punctelor adversarilor întâlniți (departajare în sistemul elvețian).
    pub buchholz: u32,
    /// Puncte din meciurile directe cu cei aflați la egalitate de puncte.
    pub h2h: u32,
    /// Victorii în meciurile de baraj ale grupei.
    pub tb: u32,
}

pub enum Standings {
    Table(Vec<Row>),
    /// (loc, participant); `None` = încă în joc.
    Placement(Vec<(Option<u32>, Pid)>),
    /// Tabelele grupelor și, după generare, locurile din eliminatorii.
    Groups {
        tables: Vec<(u32, Vec<Row>)>,
        playoff: Vec<(Option<u32>, Pid)>,
    },
}

pub fn standings(t: &Tournament) -> Standings {
    if t.format == Format::Groups {
        Standings::Groups {
            tables: (1..=t.groups.max(1))
                .map(|g| (g, table_group(t, g)))
                .collect(),
            playoff: if t.has_playoff() {
                placement(t)
            } else {
                Vec::new()
            },
        }
    } else if t.format.is_elimination() {
        Standings::Placement(placement(t))
    } else {
        Standings::Table(table(t))
    }
}

pub fn table(t: &Tournament) -> Vec<Row> {
    table_group(t, 0)
}

/// Tabelul unei grupe (0 = turneul fără grupe).
pub fn table_group(t: &Tournament, group: u32) -> Vec<Row> {
    let mut rows: HashMap<Pid, Row> = t
        .participants
        .iter()
        .filter(|p| p.group == group)
        .map(|p| {
            (
                p.id,
                Row {
                    id: p.id,
                    ..Row::default()
                },
            )
        })
        .collect();
    let mut opponents: Vec<(Pid, Pid, u32, u32)> = Vec::new();
    for m in t
        .matches
        .iter()
        .filter(|m| m.group == group && matches!(m.section, Section::Group | Section::Swiss))
    {
        if m.tiebreak {
            // Barajul nu aduce puncte; doar decide ordinea celor doi.
            if let (Status::Confirmed, Some(Entrant::P(w))) = (m.status, m.winner) {
                if let Some(r) = rows.get_mut(&w) {
                    r.tb += 1;
                }
            }
            continue;
        }
        match m.status {
            Status::Auto => {
                if let Some(Entrant::P(w)) = m.winner {
                    let r = rows.get_mut(&w).unwrap();
                    r.w += 1;
                    r.points += t.points_win;
                }
            }
            Status::Confirmed => {
                let (Some(Entrant::P(x)), Some(Entrant::P(y)), Some((sa, sb))) =
                    (t.entrant(&m.a), t.entrant(&m.b), m.score)
                else {
                    continue;
                };
                if let Some(side) = m.ghost {
                    // Absent, dar reprezentat: absentul pierde oricum; cel prezent
                    // ia victoria dacă a bătut fantoma, altfel un egal.
                    let (present, absent, pf, pa) = if side == 1 {
                        (x, y, sa, sb)
                    } else {
                        (y, x, sb, sa)
                    };
                    let r = rows.get_mut(&absent).unwrap();
                    r.played += 1;
                    r.l += 1;
                    let r = rows.get_mut(&present).unwrap();
                    r.played += 1;
                    r.gf += pf;
                    r.ga += pa;
                    if pf > pa {
                        r.w += 1;
                        r.points += t.points_win;
                    } else {
                        r.d += 1;
                        r.points += t.points_draw;
                    }
                    continue;
                }
                opponents.push((x, y, sa, sb));
                for (me, f, a) in [(x, sa, sb), (y, sb, sa)] {
                    let r = rows.get_mut(&me).unwrap();
                    r.played += 1;
                    r.gf += f;
                    r.ga += a;
                    if f > a {
                        r.w += 1;
                        r.points += t.points_win;
                    } else if f == a {
                        r.d += 1;
                        r.points += t.points_draw;
                    } else {
                        r.l += 1;
                    }
                }
            }
            _ => {}
        }
    }
    let pts: HashMap<Pid, u32> = rows.iter().map(|(k, v)| (*k, v.points)).collect();
    for &(x, y, sa, sb) in &opponents {
        rows.get_mut(&x).unwrap().buchholz += pts[&y];
        rows.get_mut(&y).unwrap().buchholz += pts[&x];
        // Rezultatele directe între participanți aflați la egalitate de puncte.
        if pts[&x] == pts[&y] {
            let (px, py) = if sa > sb {
                (t.points_win, 0)
            } else if sa == sb {
                (t.points_draw, t.points_draw)
            } else {
                (0, t.points_win)
            };
            rows.get_mut(&x).unwrap().h2h += px;
            rows.get_mut(&y).unwrap().h2h += py;
        }
    }
    let seed: HashMap<Pid, u32> = t.participants.iter().map(|p| (p.id, p.seed)).collect();
    let swiss = t.format == Format::Swiss;
    let mut v: Vec<Row> = rows.into_values().collect();
    v.sort_by(|a, b| {
        b.points
            .cmp(&a.points)
            .then_with(|| {
                if swiss {
                    b.buchholz.cmp(&a.buchholz)
                } else {
                    std::cmp::Ordering::Equal
                }
            })
            .then_with(|| b.h2h.cmp(&a.h2h))
            .then_with(|| (b.gf as i64 - b.ga as i64).cmp(&(a.gf as i64 - a.ga as i64)))
            .then_with(|| b.gf.cmp(&a.gf))
            .then_with(|| b.tb.cmp(&a.tb))
            .then_with(|| seed[&a.id].cmp(&seed[&b.id]))
    });
    for (i, r) in v.iter_mut().enumerate() {
        r.place = i as u32 + 1;
    }
    v
}

/// Locurile într-un turneu eliminatoriu: cine iese în aceeași etapă împarte locul.
pub fn placement(t: &Tournament) -> Vec<(Option<u32>, Pid)> {
    // Meciul care decide titlul: ultima finală efectiv jucată.
    let fmt = t.elim_format();
    // După grupe, clasamentul eliminatoriilor îi cuprinde doar pe calificați.
    let in_playoff = |id: Pid| {
        t.format != Format::Groups
            || t.matches.iter().any(|m| {
                m.section == Section::Winners && (m.a == Slot::P(id) || m.b == Slot::P(id))
            })
    };
    let decider: Option<&Match> = match fmt {
        Format::DoubleElim => t
            .matches
            .iter()
            .rev()
            .find(|m| m.section == Section::GrandFinal && m.status.is_decided()),
        _ => t
            .matches
            .iter()
            .filter(|m| m.section == Section::Winners)
            .max_by_key(|m| m.round)
            .filter(|m| m.status.is_decided()),
    };
    let title_settled = decider.is_some()
        && t.matches
            .iter()
            .filter(|m| {
                m.section == Section::GrandFinal
                    || (fmt == Format::SingleElim && m.section == Section::Winners)
            })
            .all(|m| m.status.is_closed());
    let mut keys: Vec<(Pid, Option<(u32, u32)>)> = Vec::new();
    for p in t.participants.iter().filter(|p| in_playoff(p.id)) {
        let me = Some(Entrant::P(p.id));
        let mut key: Option<(u32, u32)> = None;
        for m in &t.matches {
            if !m.status.is_decided() {
                continue;
            }
            let k = match (fmt, m.section) {
                (Format::SingleElim, Section::Winners) if m.loser == me => Some((m.stage, 0)),
                (Format::SingleElim, Section::ThirdPlace) if m.winner == me => Some((m.stage, 1)),
                (Format::DoubleElim, Section::Losers) if m.loser == me => Some((m.stage, 0)),
                _ => None,
            };
            if let Some(k) = k {
                key = Some(key.map_or(k, |old| old.max(k)));
            }
        }
        if title_settled {
            if let Some(d) = decider {
                if d.winner == me {
                    key = Some((u32::MAX, 0));
                } else if d.loser == me {
                    key = Some((u32::MAX - 1, 0));
                }
            }
        }
        keys.push((p.id, key));
    }
    let seed: HashMap<Pid, u32> = t.participants.iter().map(|p| (p.id, p.seed)).collect();
    keys.sort_by(|a, b| match (a.1, b.1) {
        (None, None) => seed[&a.0].cmp(&seed[&b.0]),
        (None, _) => std::cmp::Ordering::Less,
        (_, None) => std::cmp::Ordering::Greater,
        (Some(x), Some(y)) => y.cmp(&x).then_with(|| seed[&a.0].cmp(&seed[&b.0])),
    });
    let mut out = Vec::new();
    for (i, (id, key)) in keys.iter().enumerate() {
        let place = key.map(|k| {
            let first_same = keys.iter().position(|(_, kk)| *kk == Some(k)).unwrap_or(i);
            first_same as u32 + 1
        });
        out.push((place, *id));
    }
    out
}
