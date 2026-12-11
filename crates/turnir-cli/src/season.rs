//! Clasamentul unui sezon: mai multe turnee, fiecare verificat prin reluarea operațiilor,
//! unul după altul; ratingul Glicko-2 al fiecărui jucător trece de la un turneu la următorul.

use crate::{load, Registry};
use std::collections::BTreeMap;
use turnir_core::{rating, Entrant};

#[derive(Default, Clone)]
pub struct Line {
    pub name: String,
    pub tournaments: u32,
    pub wins: u32,
    pub losses: u32,
}

pub struct Season {
    pub rows: Vec<(Line, f64, f64)>,
    pub registry: Registry,
    pub notes: Vec<String>,
}

pub fn run(files: &[String], start: Registry) -> Result<Season, String> {
    let mut reg = start;
    let mut lines: BTreeMap<String, Line> = BTreeMap::new();
    let mut notes = Vec::new();
    for f in files {
        let mut t = load(f)?;
        match t.verify_ops() {
            Ok(Some(_)) => {}
            Ok(None) => notes.push(format!(
                "{f}: fără operații înregistrate, tabloul nu s-a putut verifica prin reluare"
            )),
            Err(e) => return Err(format!("{f}: {e}")),
        }
        for p in &mut t.participants {
            if let Some((r, rd, vol)) = reg.get(&p.name.to_lowercase()) {
                p.rating = *r;
                p.rd = *rd;
                p.vol = *vol;
            }
        }
        for (id, r, rd, vol) in rating::glicko2(&t, 0.5) {
            reg.insert(t.name_of(id).to_lowercase(), (r, rd, vol));
        }
        for p in &t.participants {
            let l = lines.entry(p.name.to_lowercase()).or_insert_with(|| Line {
                name: p.name.clone(),
                ..Default::default()
            });
            l.tournaments += 1;
        }
        for m in t.matches.iter().filter(|m| m.status.is_closed() && !m.draw) {
            if let (Some(Entrant::P(w)), Some(Entrant::P(l))) = (m.winner, m.loser) {
                if let Some(x) = lines.get_mut(&t.name_of(w).to_lowercase()) {
                    x.wins += 1;
                }
                if let Some(x) = lines.get_mut(&t.name_of(l).to_lowercase()) {
                    x.losses += 1;
                }
            }
        }
    }
    let mut rows: Vec<(Line, f64, f64)> = lines
        .into_iter()
        .map(|(k, l)| {
            let (r, rd, _) = reg.get(&k).copied().unwrap_or((1500.0, 350.0, 0.06));
            (l, r, rd)
        })
        .collect();
    rows.sort_by(|a, b| b.1.total_cmp(&a.1));
    Ok(Season {
        rows,
        registry: reg,
        notes,
    })
}

pub fn print(s: &Season) {
    println!(
        "{:<4} {:<22} {:>9} {:>6} {:>9} {:>8}",
        "Loc", "Jucător", "Glicko-2", "±RD", "Turnee", "V–Î"
    );
    for (i, (l, r, rd)) in s.rows.iter().enumerate() {
        println!(
            "{:<4} {:<22} {:>9.0} {:>6.0} {:>9} {:>4}–{:<3}",
            i + 1,
            l.name,
            r,
            rd,
            l.tournaments,
            l.wins,
            l.losses
        );
    }
    for n in &s.notes {
        println!("Notă: {n}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use turnir_core::{Format, Tournament};

    fn play(path: &std::path::Path, winner_first: bool) {
        let mut t = Tournament::new("T", "duel", 1, Format::SingleElim);
        t.best_of = Some(3);
        for n in ["Ana", "Bob"] {
            t.add(n, None, None).unwrap();
        }
        t.start().unwrap();
        let (mid, x, y) = (1, 1, 2);
        let score = if winner_first { (2, 0) } else { (0, 2) };
        t.report(mid, x, score).unwrap();
        t.report(mid, y, score).unwrap();
        std::fs::write(path, serde_json::to_string(&t).unwrap()).unwrap();
    }

    #[test]
    fn rating_carries_over_between_tournaments() {
        let d = std::env::temp_dir().join(format!("turnir-season-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let (a, b) = (d.join("a.turnir"), d.join("b.turnir"));
        play(&a, true);
        play(&b, true);
        let one = run(&[a.to_string_lossy().into()], Registry::new()).unwrap();
        let two = run(
            &[a.to_string_lossy().into(), b.to_string_lossy().into()],
            Registry::new(),
        )
        .unwrap();
        let (r1, r2) = (one.rows[0].1, two.rows[0].1);
        assert_eq!(two.rows[0].0.name, "Ana");
        assert!(r2 > r1, "{r1} {r2}");
        assert_eq!((two.rows[0].0.wins, two.rows[0].0.tournaments), (2, 2));
        std::fs::remove_dir_all(&d).ok();
    }
}
