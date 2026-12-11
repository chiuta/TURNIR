//! Studiu prin simulare: cât de bine ordonează participanții sistemul elvețian
//! standard față de cel „informațional”, când tăria reală este cunoscută.

use turnir_core::standings::table;
use turnir_core::{Entrant, Format, Pid, Tournament};

pub struct Outcome {
    /// Corelația Spearman medie dintre clasamentul final și tăria reală.
    pub rho: f64,
    pub rho_se: f64,
    /// Cât de des cel mai tare jucător termină primul, respectiv în primii trei.
    pub top1: f64,
    pub top3: f64,
}

struct Rng(u64);

impl Rng {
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
    /// Aproximativ normal standard (suma a 12 uniforme).
    fn normal(&mut self) -> f64 {
        (0..12).map(|_| self.unit()).sum::<f64>() - 6.0
    }
}

/// Joacă un turneu elvețian întreg; întoarce (Spearman, locul celui mai tare).
fn one(players: u32, rounds: u32, info: bool, rng: &mut Rng) -> (f64, usize) {
    let mut t = Tournament::new("studiu", "generic", 1, Format::Swiss);
    t.best_of = Some(1);
    t.swiss_rounds = rounds;
    t.swiss_info = info;
    let mut strength: Vec<f64> = Vec::new();
    for i in 0..players {
        // Ordinea înscrierii nu spune nimic despre tărie: capii de serie sunt la întâmplare.
        t.add(&format!("J{i}"), None, None).unwrap();
        strength.push(1500.0 + 200.0 * rng.normal());
    }
    let s = |p: Pid| strength[p as usize - 1];
    t.start().unwrap();
    loop {
        let open: Vec<(u32, Pid, Pid)> = t
            .matches
            .iter()
            .filter(|m| !m.status.is_closed())
            .filter_map(|m| match (t.entrant(&m.a), t.entrant(&m.b)) {
                (Some(Entrant::P(x)), Some(Entrant::P(y))) => Some((m.id, x, y)),
                _ => None,
            })
            .collect();
        for (mid, x, y) in open {
            let e = 1.0 / (1.0 + 10f64.powf((s(y) - s(x)) / 400.0));
            let score = if rng.unit() < e { (1, 0) } else { (0, 1) };
            t.resolve(mid, score).unwrap();
        }
        if t.next_round().is_err() {
            break;
        }
    }
    let order: Vec<Pid> = table(&t).iter().map(|r| r.id).collect();
    let mut by_strength: Vec<Pid> = (1..=players).collect();
    by_strength.sort_by(|a, b| s(*b).total_cmp(&s(*a)));
    let n = players as f64;
    let rank_true = |p: Pid| by_strength.iter().position(|x| *x == p).unwrap() as f64;
    let d2: f64 = order
        .iter()
        .enumerate()
        .map(|(i, p)| (i as f64 - rank_true(*p)).powi(2))
        .sum();
    let rho = 1.0 - 6.0 * d2 / (n * (n * n - 1.0));
    let best_place = order.iter().position(|p| *p == by_strength[0]).unwrap();
    (rho, best_place)
}

/// Rulează studiul; rezultatul [0] este varianta standard, [1] cea informațională.
/// Ambele variante primesc aceiași jucători (aceeași sămânță pe turneu).
pub fn run(players: u32, rounds: u32, trials: u32, seed: u64) -> [Outcome; 2] {
    [false, true].map(|info| {
        let (mut sum, mut sq, mut top1, mut top3) = (0.0, 0.0, 0u32, 0u32);
        for k in 0..trials {
            let mut rng = Rng(seed.wrapping_mul(0x1000_0000_01B3).wrapping_add(k as u64));
            let (rho, place) = one(players, rounds, info, &mut rng);
            sum += rho;
            sq += rho * rho;
            top1 += (place == 0) as u32;
            top3 += (place < 3) as u32;
        }
        let n = trials as f64;
        let mean = sum / n;
        let var = (sq / n - mean * mean).max(0.0);
        Outcome {
            rho: mean,
            rho_se: (var / n).sqrt(),
            top1: top1 as f64 / n,
            top3: top3 as f64 / n,
        }
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn study_is_deterministic_and_sane() {
        let a = super::run(8, 3, 20, 7);
        let b = super::run(8, 3, 20, 7);
        for i in 0..2 {
            assert_eq!(a[i].rho, b[i].rho);
            assert!(
                a[i].rho > 0.0 && a[i].rho <= 1.0,
                "clasamentul trebuie să urmeze tăria"
            );
            assert!(a[i].top3 >= a[i].top1);
        }
    }
}
