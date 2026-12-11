//! Ce s-a schimbat între două stări ale aceluiași turneu (sau între două turnee).

use turnir_core::{Entrant, Match, Tournament};

fn who(t: &Tournament, e: Option<Entrant>) -> String {
    match e {
        Some(Entrant::P(id)) => t.name_of(id).to_string(),
        Some(Entrant::Bye) => "liber".into(),
        None => "—".into(),
    }
}

fn describe(t: &Tournament, m: &Match) -> String {
    let score = m
        .score
        .map(|s| format!("{}–{}", s.0, s.1))
        .unwrap_or_else(|| "fără scor".into());
    format!(
        "{} vs {}, {score}, câștigă {} ({:?})",
        who(t, t.entrant(&m.a)),
        who(t, t.entrant(&m.b)),
        who(t, m.winner),
        m.status
    )
}

pub fn diff(a: &Tournament, b: &Tournament) -> Vec<String> {
    let mut out = Vec::new();
    let common = a.ops.iter().zip(&b.ops).take_while(|(x, y)| x == y).count();
    if !a.ops.is_empty() || !b.ops.is_empty() {
        if common == a.ops.len() && common == b.ops.len() {
            out.push(format!("Aceleași {common} operații."));
        } else if common == a.ops.len() {
            out.push(format!(
                "B continuă A: {} operații în plus ({}).",
                b.ops.len() - common,
                b.ops[common..]
                    .iter()
                    .map(|o| format!("{o:?}"))
                    .take(3)
                    .collect::<Vec<_>>()
                    .join("; ")
            ));
        } else if common == b.ops.len() {
            out.push(format!(
                "A continuă B: {} operații în plus.",
                a.ops.len() - common
            ));
        } else {
            out.push(format!(
                "Istoriile se despart după {common} operații: A urmează cu {:?}, B cu {:?}.",
                a.ops[common], b.ops[common]
            ));
        }
    }
    for p in &a.participants {
        if b.find(&p.name).is_none() {
            out.push(format!("Doar în A: participantul „{}”.", p.name));
        }
    }
    for p in &b.participants {
        if a.find(&p.name).is_none() {
            out.push(format!("Doar în B: participantul „{}”.", p.name));
        }
    }
    for w in &b.withdrawn {
        if let Some(p) = b.participant(*w) {
            if a.find(&p.name)
                .and_then(|id| a.withdrawn.contains(&id).then_some(()))
                .is_none()
            {
                out.push(format!("În B, „{}” este retras.", p.name));
            }
        }
    }
    for ma in &a.matches {
        let Some(mb) = b.get(ma.id) else {
            out.push(format!("M{}: există doar în A.", ma.id));
            continue;
        };
        let (da, db) = (describe(a, ma), describe(b, mb));
        if da != db {
            out.push(format!("M{}: A = {da}; B = {db}", ma.id));
        }
    }
    for mb in &b.matches {
        if a.get(mb.id).is_none() {
            out.push(format!("M{}: există doar în B.", mb.id));
        }
    }
    if out.is_empty() {
        out.push("Nicio deosebire.".into());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use turnir_core::Format;

    fn base() -> Tournament {
        let mut t = Tournament::new("T", "duel", 1, Format::SingleElim);
        t.best_of = Some(3);
        for n in ["A", "B", "C", "D"] {
            t.add(n, None, None).unwrap();
        }
        t.start().unwrap();
        t
    }

    #[test]
    fn identical_then_progress_then_fork() {
        let a = base();
        assert_eq!(
            diff(&a, &a.clone()),
            vec!["Aceleași 5 operații.".to_string(),]
        );
        let mut b = a.clone();
        b.resolve(1, (2, 0)).unwrap();
        let d = diff(&a, &b);
        assert!(d[0].starts_with("B continuă A: 1 operații"), "{d:?}");
        assert!(d.iter().any(|l| l.starts_with("M1:")));
        let mut c = a.clone();
        c.resolve(1, (0, 2)).unwrap();
        let d = diff(&b, &c);
        assert!(d[0].contains("se despart după 5 operații"), "{d:?}");
    }
}
