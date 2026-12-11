//! Ratinguri: Elo (formula clasică) și Glicko-2 (după lucrarea publică a lui
//! Mark Glickman, „Example of the Glicko-2 system”). Implementare proprie.

use crate::model::*;
use std::collections::HashMap;

const SCALE: f64 = 173.7178;

/// Meciurile confirmate, ca (A, B, rezultatul lui A: 1 / 0.5 / 0).
fn results(t: &Tournament) -> Vec<(Pid, Pid, f64)> {
    t.matches
        .iter()
        // Meciurile contra unei fantome nu spun nimic despre tăria absentului.
        .filter(|m| m.status == Status::Confirmed && m.ghost.is_none())
        .filter_map(|m| match (t.entrant(&m.a), t.entrant(&m.b), m.score) {
            (Some(Entrant::P(x)), Some(Entrant::P(y)), Some((a, b))) => Some((
                x,
                y,
                if a > b {
                    1.0
                } else if a == b {
                    0.5
                } else {
                    0.0
                },
            )),
            _ => None,
        })
        .collect()
}

/// Elo cu K fix, aplicat meci cu meci. Întoarce (participant, înainte, după).
pub fn elo(t: &Tournament, k: f64) -> Vec<(Pid, f64, f64)> {
    let mut r: HashMap<Pid, f64> = t.participants.iter().map(|p| (p.id, p.rating)).collect();
    for (x, y, s) in results(t) {
        let (rx, ry) = (r[&x], r[&y]);
        let ex = 1.0 / (1.0 + 10f64.powf((ry - rx) / 400.0));
        r.insert(x, rx + k * (s - ex));
        r.insert(y, ry + k * ((1.0 - s) - (1.0 - ex)));
    }
    t.participants
        .iter()
        .map(|p| (p.id, p.rating, r[&p.id]))
        .collect()
}

/// O perioadă de rating Glicko-2 pentru un jucător.
/// `games`: (ratingul adversarului, RD-ul adversarului, scorul obținut).
/// Întoarce (rating, RD, volatilitate) noi.
pub fn glicko2_update(
    rating: f64,
    rd: f64,
    vol: f64,
    games: &[(f64, f64, f64)],
    tau: f64,
) -> (f64, f64, f64) {
    let mu = (rating - 1500.0) / SCALE;
    let phi = rd / SCALE;
    if games.is_empty() {
        let phi_new = (phi * phi + vol * vol).sqrt();
        return (rating, phi_new * SCALE, vol);
    }
    let mut v_inv = 0.0;
    let mut sum = 0.0;
    for &(r_j, rd_j, s) in games {
        let mu_j = (r_j - 1500.0) / SCALE;
        let phi_j = rd_j / SCALE;
        let g = 1.0
            / (1.0 + 3.0 * phi_j * phi_j / (std::f64::consts::PI * std::f64::consts::PI)).sqrt();
        let e = 1.0 / (1.0 + (-g * (mu - mu_j)).exp());
        v_inv += g * g * e * (1.0 - e);
        sum += g * (s - e);
    }
    let v = 1.0 / v_inv;
    let delta = v * sum;
    let a = (vol * vol).ln();
    let f = |x: f64| {
        let ex = x.exp();
        let num = ex * (delta * delta - phi * phi - v - ex);
        let den = 2.0 * (phi * phi + v + ex).powi(2);
        num / den - (x - a) / (tau * tau)
    };
    let mut big_a = a;
    let mut big_b = if delta * delta > phi * phi + v {
        (delta * delta - phi * phi - v).ln()
    } else {
        let mut k = 1.0;
        while f(a - k * tau) < 0.0 {
            k += 1.0;
        }
        a - k * tau
    };
    let (mut fa, mut fb) = (f(big_a), f(big_b));
    let mut guard = 0;
    while (big_b - big_a).abs() > 1e-6 && guard < 200 {
        let c = big_a + (big_a - big_b) * fa / (fb - fa);
        let fc = f(c);
        if fc * fb <= 0.0 {
            big_a = big_b;
            fa = fb;
        } else {
            fa /= 2.0;
        }
        big_b = c;
        fb = fc;
        guard += 1;
    }
    let vol_new = (big_a / 2.0).exp();
    let phi_star = (phi * phi + vol_new * vol_new).sqrt();
    let phi_new = 1.0 / (1.0 / (phi_star * phi_star) + 1.0 / v).sqrt();
    let mu_new = mu + phi_new * phi_new * sum;
    (mu_new * SCALE + 1500.0, phi_new * SCALE, vol_new)
}

/// Glicko-2 pe întregul turneu ca o singură perioadă. Întoarce (participant, rating, RD, volatilitate).
pub fn glicko2(t: &Tournament, tau: f64) -> Vec<(Pid, f64, f64, f64)> {
    let base: HashMap<Pid, (f64, f64)> = t
        .participants
        .iter()
        .map(|p| (p.id, (p.rating, p.rd)))
        .collect();
    let mut games: HashMap<Pid, Vec<(f64, f64, f64)>> = HashMap::new();
    for (x, y, s) in results(t) {
        games
            .entry(x)
            .or_default()
            .push((base[&y].0, base[&y].1, s));
        games
            .entry(y)
            .or_default()
            .push((base[&x].0, base[&x].1, 1.0 - s));
    }
    t.participants
        .iter()
        .map(|p| {
            let g = games.get(&p.id).map(|v| v.as_slice()).unwrap_or(&[]);
            let (r, rd, vol) = glicko2_update(p.rating, p.rd, p.vol, g, tau);
            (p.id, r, rd, vol)
        })
        .collect()
}
