//! Statistici și momente-cheie, găsite automat prin resimularea unui replay.
//! Pentru că replay-ul este date, nu video, „montajul” este un calcul.

use crate::game::{event, Duel, ROUND_FRAMES};
use crate::replay::Replay;
use crate::rollback::Game;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Eschivă prin proiectil.
    Dodge,
    /// Rundă câștigată după ce jucătorul rămăsese cu un punct de viață, iar adversarul avea mai mult.
    Comeback,
    /// Rundă câștigată fără nicio lovitură primită.
    Perfect,
    /// Rundă încheiată în mai puțin de cinci secunde.
    Fast,
    /// Lovitura decisivă în ultimele trei secunde ale rundei.
    LastSecond,
    /// Runda care a decis meciul, cu ambii jucători la o rundă de victorie.
    Decider,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Dodge => "eschivă prin proiectil",
            Kind::Comeback => "revenire de la un punct de viață",
            Kind::Perfect => "rundă perfectă",
            Kind::Fast => "rundă fulger",
            Kind::LastSecond => "lovitură în ultimele secunde",
            Kind::Decider => "runda decisivă",
        }
    }
    fn weight(self) -> u32 {
        match self {
            Kind::Decider => 90,
            Kind::Comeback => 80,
            Kind::LastSecond => 70,
            Kind::Perfect => 50,
            Kind::Fast => 40,
            Kind::Dodge => 20,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Moment {
    pub frame: u32,
    pub kind: Kind,
    pub player: u8,
    /// Cât de interesant este momentul (mai mare = mai sus în rezumat).
    pub score: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub shots: [u32; 2],
    pub hits: [u32; 2],
    pub dodges: [u32; 2],
    /// (cadrul final, câștigătorul sau 2 pentru egal) pentru fiecare rundă.
    pub rounds: Vec<(u32, u8)>,
}

impl Stats {
    /// Precizia unui jucător, în procente întregi.
    pub fn accuracy(&self, p: usize) -> u32 {
        (self.hits[p] * 100).checked_div(self.shots[p]).unwrap_or(0)
    }
}

/// Resimulează replay-ul și întoarce statisticile și momentele, cele mai interesante primele.
#[allow(clippy::needless_range_loop)]
pub fn analyse(rep: &Replay) -> (Stats, Vec<Moment>) {
    let mut g: Duel = rep.start();
    let mut st = Stats::default();
    let mut moments = Vec::new();
    // Starea rundei curente.
    let mut was_down = [false; 2];
    let mut took_hit = [false; 2];
    let mut last_hit_frame = 0u32;
    for inp in &rep.inputs {
        if g.over {
            break;
        }
        let before = g.score;
        let round_frame = g.round_frame;
        g.step(*inp);
        let e = g.events;
        for p in 0..2 {
            let (shot, hit_me, dodge) = if p == 0 {
                (event::SHOT_A, event::HIT_A, event::DODGE_A)
            } else {
                (event::SHOT_B, event::HIT_B, event::DODGE_B)
            };
            if e & shot != 0 {
                st.shots[p] += 1;
            }
            if e & hit_me != 0 {
                st.hits[1 - p] += 1;
                took_hit[p] = true;
                last_hit_frame = g.frame;
            }
            if e & dodge != 0 {
                st.dodges[p] += 1;
                // O eschivă lungă atinge proiectilul mai multe cadre la rând: se numără o dată.
                let fresh = moments
                    .iter()
                    .rev()
                    .find(|m: &&Moment| m.kind == Kind::Dodge && m.player == p as u8)
                    .map(|m| g.frame - m.frame > 20)
                    .unwrap_or(true);
                if fresh {
                    moments.push(Moment {
                        frame: g.frame,
                        kind: Kind::Dodge,
                        player: p as u8,
                        score: Kind::Dodge.weight(),
                    });
                } else {
                    st.dodges[p] -= 1;
                }
            }
        }
        if e & event::ROUND_END == 0 {
            let (a, b) = (g.players[0].hp, g.players[1].hp);
            if a == 1 && b >= 2 {
                was_down[0] = true;
            }
            if b == 1 && a >= 2 {
                was_down[1] = true;
            }
            continue;
        }
        let winner = if g.score[0] > before[0] {
            0u8
        } else if g.score[1] > before[1] {
            1
        } else {
            2
        };
        st.rounds.push((g.frame, winner));
        if winner < 2 {
            let w = winner as usize;
            let mut add = |kind: Kind, frame: u32| {
                moments.push(Moment {
                    frame,
                    kind,
                    player: winner,
                    score: kind.weight(),
                });
            };
            if was_down[w] {
                add(Kind::Comeback, g.frame);
            }
            if !took_hit[w] && took_hit[1 - w] {
                add(Kind::Perfect, g.frame);
            }
            if round_frame < 300 {
                add(Kind::Fast, g.frame);
            }
            if round_frame + 1 < ROUND_FRAMES
                && round_frame + 180 >= ROUND_FRAMES
                && last_hit_frame == g.frame
            {
                add(Kind::LastSecond, g.frame);
            }
            if g.over && before[0] + 1 == g.target && before[1] + 1 == g.target {
                add(Kind::Decider, g.frame);
            }
        }
        was_down = [false; 2];
        took_hit = [false; 2];
    }
    moments.sort_by(|a, b| b.score.cmp(&a.score).then(a.frame.cmp(&b.frame)));
    (st, moments)
}

/// Rezumat text, pentru terminal sau pentru pagină.
pub fn summary(rep: &Replay) -> String {
    let (st, moments) = analyse(rep);
    let mut out = String::new();
    for p in 0..2 {
        out.push_str(&format!(
            "{}: {} focuri, {} lovituri ({}% precizie), {} eschive prin proiectil\n",
            rep.names[p],
            st.shots[p],
            st.hits[p],
            st.accuracy(p),
            st.dodges[p]
        ));
    }
    out.push_str(&format!("Runde: {}\n", st.rounds.len()));
    for m in moments.iter().take(8) {
        let secs = m.frame / 60;
        out.push_str(&format!(
            "  {:>2}:{:02}  {} — {}\n",
            secs / 60,
            secs % 60,
            m.kind.label(),
            rep.names[(m.player as usize).min(1)]
        ));
    }
    out
}
