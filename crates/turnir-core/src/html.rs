//! Export într-o singură pagină HTML statică, fără dependențe externe.

use crate::model::*;
use crate::standings::{standings, Standings};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

const CSS: &str = "
:root{--bg:#f6f5f1;--fg:#1c1b19;--card:#fff;--line:#d9d6cd;--mute:#6d6a62;--acc:#0b6e4f;--warn:#b3261e}
@media(prefers-color-scheme:dark){:root{--bg:#141412;--fg:#ecebe6;--card:#1f1e1b;--line:#3a3833;--mute:#a09c92;--acc:#5fd3a6;--warn:#ff8a80}}
*{box-sizing:border-box}body{margin:0;padding:1rem;background:var(--bg);color:var(--fg);font:16px/1.45 system-ui,sans-serif}
h1{margin:.2rem 0;font-size:1.6rem}h2{margin:1.6rem 0 .6rem;font-size:1.15rem}
.meta{color:var(--mute);margin:0 0 1rem}
table{border-collapse:collapse;width:100%;max-width:46rem;background:var(--card)}
th,td{padding:.4rem .6rem;border-bottom:1px solid var(--line);text-align:right}
th:nth-child(2),td:nth-child(2){text-align:left}th{font-size:.8rem;color:var(--mute);font-weight:600}
.bracket{display:flex;gap:1rem;overflow-x:auto;padding-bottom:.5rem;align-items:stretch}
.col{min-width:14rem;display:flex;flex-direction:column;justify-content:space-around;gap:.6rem}
h3{margin:1.1rem 0 .3rem;font-size:1rem}
.col h3{margin:0;font-size:.8rem;color:var(--mute);font-weight:600}
.m{background:var(--card);border:1px solid var(--line);border-radius:.5rem;padding:.35rem .5rem;font-size:.92rem}
.m .when{font-size:.72rem;color:var(--mute)}
.m .id{font-size:.72rem;color:var(--mute);display:flex;justify-content:space-between}
.m .row{display:flex;justify-content:space-between;gap:.5rem}.m .win{font-weight:700;color:var(--acc)}
.m.disp{border-color:var(--warn)}.m.disp .id span:last-child{color:var(--warn);font-weight:700}
.m.skip{opacity:.5}footer{margin-top:2rem;color:var(--mute);font-size:.8rem}
";

fn match_card(t: &Tournament, m: &Match) -> String {
    let (sa, sb) = match m.score {
        Some((a, b)) => (a.to_string(), b.to_string()),
        None => (String::new(), String::new()),
    };
    let wa = m.winner.is_some() && m.winner == t.entrant(&m.a) && m.status.is_decided();
    let wb = m.winner.is_some() && m.winner == t.entrant(&m.b) && m.status.is_decided();
    let cls = match m.status {
        Status::Disputed => " disp",
        Status::Skipped => " skip",
        _ => "",
    };
    let sched = match (&m.when, &m.station) {
        (Some(w), Some(st)) => format!("<div class=\"when\">{} · {}</div>", esc(w), esc(st)),
        (Some(w), None) => format!("<div class=\"when\">{}</div>", esc(w)),
        (None, Some(st)) => format!("<div class=\"when\">{}</div>", esc(st)),
        _ => String::new(),
    };
    format!(
        "<div class=\"m{cls}\"><div class=\"id\"><span>M{}</span><span>{}</span></div>{sched}\
<div class=\"row{}\"><span>{}</span><span>{}</span></div>\
<div class=\"row{}\"><span>{}</span><span>{}</span></div></div>",
        m.id,
        m.status.label(),
        if wa { " win" } else { "" },
        esc(&t.slot_label(&m.a)),
        sa,
        if wb { " win" } else { "" },
        esc(&t.slot_label(&m.b)),
        sb,
    )
}

pub fn export(t: &Tournament) -> String {
    let mut h = String::new();
    h.push_str("<!DOCTYPE html><html lang=\"ro\"><head><meta charset=\"utf-8\">");
    h.push_str("<meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">");
    h.push_str(&format!(
        "<title>{}</title><style>{CSS}</style></head><body>",
        esc(&t.name)
    ));
    h.push_str(&format!("<h1>{}</h1>", esc(&t.name)));
    let bo = match t.best_of {
        Some(n) => format!("cel mai bun din {n}"),
        None => "scor liber".to_string(),
    };
    h.push_str(&format!(
        "<p class=\"meta\">{} · {} · {}v{} · {} · {} participanți{}</p>",
        esc(&t.game),
        t.format.label(),
        t.team_size,
        t.team_size,
        bo,
        t.participants.len(),
        if t.is_complete() { " · încheiat" } else { "" }
    ));

    h.push_str("<h2>Clasament</h2>");
    let table_html = |rows: &[crate::standings::Row], swiss: bool| {
        let mut o = String::from(
            "<table><tr><th>Loc</th><th>Participant</th><th>J</th><th>V</th><th>E</th><th>Î</th><th>Scor</th><th>Pct</th>",
        );
        if swiss {
            o.push_str("<th>Buchholz</th>");
        }
        o.push_str("</tr>");
        for r in rows {
            o.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}</td><td>{}–{}</td><td><b>{}</b></td>",
                r.place,
                esc(t.name_of(r.id)),
                r.played,
                r.w,
                r.d,
                r.l,
                r.gf,
                r.ga,
                r.points
            ));
            if swiss {
                o.push_str(&format!("<td>{}</td>", r.buchholz));
            }
            o.push_str("</tr>");
        }
        o.push_str("</table>");
        o
    };
    let placement_html = |rows: &[(Option<u32>, Pid)]| {
        let mut o =
            String::from("<table><tr><th>Loc</th><th>Participant</th><th>Cap de serie</th></tr>");
        for (place, id) in rows {
            let seed = t.participant(*id).map(|p| p.seed).unwrap_or(0);
            let pl = place
                .map(|p| p.to_string())
                .unwrap_or_else(|| "în joc".to_string());
            o.push_str(&format!(
                "<tr><td>{}</td><td>{}</td><td>{}</td></tr>",
                pl,
                esc(t.name_of(*id)),
                seed
            ));
        }
        o.push_str("</table>");
        o
    };
    match standings(t) {
        Standings::Table(rows) => h.push_str(&table_html(&rows, t.format == Format::Swiss)),
        Standings::Placement(rows) => h.push_str(&placement_html(&rows)),
        Standings::Groups { tables, playoff } => {
            if !playoff.is_empty() {
                h.push_str("<h3>Eliminatorii</h3>");
                h.push_str(&placement_html(&playoff));
            }
            for (g, rows) in tables {
                h.push_str(&format!("<h3>Grupa {}</h3>", group_letter(g)));
                h.push_str(&table_html(&rows, false));
            }
        }
    }

    let mut blocks: Vec<(String, Vec<&Match>)> = Vec::new();
    let double = t.elim_format() == Format::DoubleElim;
    for (section, title) in [
        (
            Section::Winners,
            if double { "Tablou principal" } else { "Tablou" },
        ),
        (Section::Losers, "Tablou secundar"),
        (Section::GrandFinal, "Finala mare"),
        (Section::ThirdPlace, "Finala mică"),
        (Section::Swiss, "Meciuri"),
    ] {
        blocks.push((
            title.to_string(),
            t.matches.iter().filter(|m| m.section == section).collect(),
        ));
    }
    let max_group = t.matches.iter().map(|m| m.group).max().unwrap_or(0);
    for g in 0..=max_group {
        let title = if g == 0 {
            "Meciuri".to_string()
        } else {
            format!("Grupa {} — meciuri", group_letter(g))
        };
        blocks.push((
            title,
            t.matches
                .iter()
                .filter(|m| m.section == Section::Group && m.group == g)
                .collect(),
        ));
    }
    for (title, ms) in blocks {
        if ms.is_empty() {
            continue;
        }
        let section = ms[0].section;
        h.push_str(&format!("<h2>{}</h2><div class=\"bracket\">", esc(&title)));
        let rounds: std::collections::BTreeSet<u32> = ms.iter().map(|m| m.round).collect();
        for r in rounds {
            let col: Vec<&&Match> = ms.iter().filter(|m| m.round == r).collect();
            if col.is_empty() {
                continue;
            }
            h.push_str(&format!(
                "<div class=\"col\"><h3>{}</h3>",
                esc(&t.round_label(section, r))
            ));
            for m in col {
                h.push_str(&match_card(t, m));
            }
            h.push_str("</div>");
        }
        h.push_str("</div>");
    }
    if t.participants.iter().any(|p| !p.roster.is_empty()) {
        h.push_str("<h2>Loturi</h2>");
        for p in t.participants.iter().filter(|p| !p.roster.is_empty()) {
            h.push_str(&format!(
                "<p><b>{}</b>: {}</p>",
                esc(&p.name),
                p.roster
                    .iter()
                    .map(|r| esc(r))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }
    h.push_str("<footer>Generat cu TURNIR — software liber, Apache-2.0.</footer></body></html>");
    h
}
