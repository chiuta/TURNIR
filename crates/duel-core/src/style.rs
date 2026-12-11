//! Amprenta de stil: cât de mult seamănă un meci cu felul în care joacă de
//! obicei un jucător și cât de regulate îi sunt reacțiile. Este un semnal
//! pentru arbitru, nu o dovadă: poate da alarme false și nu descalifică pe nimeni.

use crate::bot::threat;
use crate::neuro::{agreement, Neuro};
use crate::replay::Replay;
use crate::rollback::Game;

#[derive(Clone, Debug, PartialEq)]
pub struct Profile {
    pub frames: u32,
    /// Schimbări de taste pe secundă.
    pub changes_per_sec: f64,
    /// Reacții măsurate: de la apariția unui proiectil periculos la prima schimbare de mișcare.
    pub reactions: u32,
    /// Media și abaterea timpului de reacție, în cadre (60 pe secundă).
    pub react_mean: f64,
    pub react_sd: f64,
}

pub fn profile(rep: &Replay, side: usize) -> Profile {
    let side = side.min(1);
    let mut g = rep.start();
    let (mut frames, mut changes, mut prev) = (0u32, 0u32, 0u8);
    let mut waiting: Option<(u32, u8)> = None;
    let mut danger_before = false;
    let mut times: Vec<f64> = Vec::new();
    for inp in &rep.inputs {
        if g.over {
            break;
        }
        if g.intermission == 0 {
            let now = inp[side] & 63;
            frames += 1;
            changes += (now != prev) as u32;
            let danger = threat(&g, side).is_some();
            if danger && !danger_before && waiting.is_none() {
                waiting = Some((0, prev & 47));
            }
            if let Some((t, before)) = waiting {
                if now & 47 != before {
                    times.push(t as f64);
                    waiting = None;
                } else if t >= 60 {
                    waiting = None;
                } else {
                    waiting = Some((t + 1, before));
                }
            }
            danger_before = danger;
            prev = now;
        } else {
            waiting = None;
            danger_before = false;
        }
        g.step(*inp);
    }
    let n = times.len().max(1) as f64;
    let mean = times.iter().sum::<f64>() / n;
    let var = times.iter().map(|t| (t - mean).powi(2)).sum::<f64>() / n;
    Profile {
        frames,
        changes_per_sec: changes as f64 * 60.0 / frames.max(1) as f64,
        reactions: times.len() as u32,
        react_mean: mean,
        react_sd: var.sqrt(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Comparison {
    /// Potrivirea mișcării pe fiecare meci de referință, când rețeaua e învățată din celelalte
    /// (rețeaua neurală, fără plasa botului standard: ea distinge jucătorii mai bine decât tabelul).
    pub own: Vec<f64>,
    /// Potrivirea mișcării pe meciul cercetat, cu fantoma învățată din toate referințele.
    pub candidate: f64,
    pub profile: Profile,
    /// Semnale pentru arbitru, în cuvinte.
    pub flags: Vec<String>,
}

/// Compară meciul `cand` cu meciurile de referință ale aceluiași jucător (cel puțin două).
pub fn compare(
    name: &str,
    refs: &[(&Replay, usize)],
    cand: (&Replay, usize),
) -> Result<Comparison, String> {
    if refs.len() < 2 {
        return Err("Sunt necesare cel puțin două meciuri de referință.".into());
    }
    let mut own = Vec::new();
    for i in 0..refs.len() {
        let rest: Vec<(&Replay, usize)> = refs
            .iter()
            .enumerate()
            .filter(|(k, _)| *k != i)
            .map(|(_, r)| *r)
            .collect();
        let g = Neuro::train(name, &rest);
        own.push(agreement(|d, me| g.input_with(d, me, 0.0), &[refs[i]]).1);
    }
    let all = Neuro::train(name, refs);
    let candidate = agreement(|d, me| all.input_with(d, me, 0.0), &[cand]).1;
    let profile = profile(cand.0, cand.1);
    // Semnal în ambele sensuri: și un meci mult mai „previzibil” decât de obicei
    // arată un alt fel de joc (de pildă un jucător care apasă mai puține taste).
    let lowest = own.iter().cloned().fold(1.0, f64::min);
    let highest = own.iter().cloned().fold(0.0, f64::max);
    let mut flags = Vec::new();
    if candidate < lowest - 0.10 || candidate > highest + 0.10 {
        flags.push(format!(
            "diferă de felul obișnuit de joc: potrivire {:.0}%, față de {:.0}–{:.0}% pe meciurile de referință",
            candidate * 100.0,
            lowest * 100.0,
            highest * 100.0
        ));
    }
    if profile.reactions >= 8 && profile.react_sd < 1.0 {
        flags.push(format!(
            "reacții neobișnuit de regulate: {} reacții, abatere de {:.1} cadre",
            profile.reactions, profile.react_sd
        ));
    }
    if profile.reactions >= 8 && profile.react_mean < 6.0 {
        flags.push(format!(
            "reacții mai rapide decât poate un om: în medie {:.0} ms",
            profile.react_mean * 1000.0 / 60.0
        ));
    }
    Ok(Comparison {
        own,
        candidate,
        profile,
        flags,
    })
}
