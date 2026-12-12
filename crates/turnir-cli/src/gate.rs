//! Poarta prin care un replay DUEL devine scor de turneu: verificare prin
//! resimulare, potrivirea cu meciul, păstrarea replay-ului și, dacă turneul
//! cere juriu, atestările participanților care l-au resimulat independent.

use duel_core::auction;
use duel_core::ghost::Ghost;
use duel_core::replay::{Replay, Verified};
use duel_core::shadow;
use turnir_core::{b64, Entrant, Mid, Pid, Tournament};

#[derive(Debug)]
pub struct Accepted {
    pub score: (u32, u32),
    pub official: bool,
    /// Linia pentru jurnalul de arbitraj.
    pub log: String,
}

fn entrants(t: &Tournament, mid: Mid) -> Result<(Pid, Pid), String> {
    let m = t
        .get(mid)
        .ok_or_else(|| format!("Meciul M{mid} nu există."))?;
    if m.status.is_closed() {
        return Err(format!("Meciul M{mid} este deja încheiat."));
    }
    match (t.entrant(&m.a), t.entrant(&m.b)) {
        (Some(Entrant::P(x)), Some(Entrant::P(y))) => Ok((x, y)),
        _ => Err(format!("Meciul M{mid} nu are încă ambii adversari.")),
    }
}

/// Verifică replay-ul și îl potrivește cu meciul; întoarce scorul în orientarea meciului.
pub fn check(
    t: &Tournament,
    mid: Mid,
    bytes: &[u8],
) -> Result<(Replay, Verified, (u32, u32)), String> {
    let (x, y) = entrants(t, mid)?;
    let rep = Replay::from_bytes(bytes)?;
    let v = rep.verify()?;
    let m = &t.matches[mid as usize - 1];
    if let Some(side) = m.ghost {
        return check_ghost(t, mid, side, [x, y], rep, v);
    }
    // Licitația de handicap: odată începută, meciul se joacă doar pe regulile ieșite din ea.
    let auctioned = !m.bids.is_empty();
    let bids = match m.bids.reveal {
        [Some(a), Some(b)] => Some([a, b]),
        _ if auctioned => {
            return Err(format!(
                "Meciul M{mid} are o licitație de handicap neîncheiată; întâi se dezvăluie ambele oferte."
            ))
        }
        _ => None,
    };
    // Numele din replay trebuie să fie exact cei doi adversari ai meciului.
    let (a, b) = (t.name_of(x).to_lowercase(), t.name_of(y).to_lowercase());
    let names = [rep.names[0].to_lowercase(), rep.names[1].to_lowercase()];
    let score = if names == [a.clone(), b.clone()] {
        (v.score[0] as u32, v.score[1] as u32)
    } else if names == [b, a] {
        (v.score[1] as u32, v.score[0] as u32)
    } else {
        return Err(format!(
            "Replay-ul este între „{}” și „{}”, nu între adversarii meciului M{mid}.",
            rep.names[0], rep.names[1]
        ));
    };
    if let Some([a, b]) = bids {
        let swapped = names[0] != t.name_of(x).to_lowercase();
        let want = auction::rules(if swapped { [b, a] } else { [a, b] });
        if rep.rules != want {
            return Err(format!(
                "Replay-ul nu s-a jucat pe regulile ieșite din licitație ({}).",
                want.describe()
            ));
        }
    }
    if let Some(bo) = t.best_of {
        if rep.target as u32 != bo / 2 + 1 {
            return Err(format!(
                "Replay-ul s-a jucat până la {} runde, dar meciul este „cel mai bun din {bo}”.",
                rep.target
            ));
        }
    }
    t.validate_score(score, t.is_elim_match(mid))?;
    Ok((rep, v, score))
}

// ---------- absent, dar reprezentat ----------

/// Sămânța impusă a meciului contra fantomei.
pub fn ghost_seed(t: &Tournament, mid: Mid) -> u64 {
    let h = turnir_core::sha256::digest(format!("FANTOMA\n{}\n{mid}", t.name).as_bytes());
    u64::from_be_bytes(h[..8].try_into().unwrap())
}

/// Până la câte runde se joacă un meci contra fantomei.
pub fn ghost_target(t: &Tournament) -> u8 {
    t.best_of.map(|b| (b / 2 + 1).min(50) as u8).unwrap_or(2)
}

/// Antrenează fantoma unui participant din replay-urile lui păstrate în turneu
/// (în ordinea meciurilor) și din cele aduse de arbitru.
pub fn train_ghost(t: &Tournament, pid: Pid, extra: &[Vec<u8>]) -> Result<(Ghost, usize), String> {
    let name = t.name_of(pid).to_lowercase();
    let mut reps: Vec<(Replay, usize)> = Vec::new();
    let stored = t
        .matches
        .iter()
        .filter(|m| m.ghost.is_none() && m.status == turnir_core::Status::Confirmed)
        .filter_map(|m| m.replay.as_deref().and_then(b64::decode));
    for bytes in stored.chain(extra.iter().cloned()) {
        let Ok(rep) = Replay::from_bytes(&bytes) else {
            continue;
        };
        if rep.verify().is_err() {
            continue;
        }
        if let Some(side) = (0..2).find(|s| rep.names[*s].to_lowercase() == name) {
            reps.push((rep, side));
        }
    }
    if reps.is_empty() {
        return Err(format!(
            "Nu există niciun replay valid al lui „{}” din care să-i fie făcută fantoma; scorul îl decide arbitrul.",
            t.name_of(pid)
        ));
    }
    let data: Vec<(&Replay, usize)> = reps.iter().map(|(r, s)| (r, *s)).collect();
    Ok((Ghost::train(t.name_of(pid), &data), reps.len()))
}

/// Declară participantul `absent` reprezentat de fantoma lui în meciul `mid`.
pub fn represent(
    t: &mut Tournament,
    mid: Mid,
    absent: Pid,
    extra: &[Vec<u8>],
) -> Result<String, String> {
    if t.shadow > 0 {
        return Err(
            "În duelul cu umbra, absentul are deja banda lui; fantoma nu se folosește.".into(),
        );
    }
    let (x, y) = entrants(t, mid)?;
    let side = match absent {
        p if p == x => 0u8,
        p if p == y => 1,
        _ => {
            return Err(format!(
                "„{}” nu joacă în meciul M{mid}.",
                t.name_of(absent)
            ))
        }
    };
    let (ghost, n) = train_ghost(t, absent, extra)?;
    t.set_ghost(mid, side)?;
    t.matches[mid as usize - 1].ghost_model = Some(ghost.to_text());
    Ok(format!(
        "M{mid}: „{}” este reprezentat de fantoma lui (din {n} replay-uri, {} situații cunoscute)",
        t.name_of(absent),
        ghost.coverage()
    ))
}

/// Ce trebuie să știe cel prezent ca să joace contra fantomei.
pub fn ghost_info(t: &Tournament, mid: Mid) -> Option<serde_json::Value> {
    let m = t.get(mid)?;
    let side = m.ghost? as usize;
    let model = m.ghost_model.clone()?;
    let (Some(Entrant::P(x)), Some(Entrant::P(y))) = (t.entrant(&m.a), t.entrant(&m.b)) else {
        return None;
    };
    let ids = [x, y];
    Some(serde_json::json!({
        "match": mid,
        "seed": ghost_seed(t, mid).to_string(),
        "target": ghost_target(t),
        "present": t.name_of(ids[1 - side]),
        "absent": t.name_of(ids[side]),
        "ghost": model,
    }))
}

fn check_ghost(
    t: &Tournament,
    mid: Mid,
    side: u8,
    ids: [Pid; 2],
    rep: Replay,
    v: Verified,
) -> Result<(Replay, Verified, (u32, u32)), String> {
    let m = &t.matches[mid as usize - 1];
    let model = m
        .ghost_model
        .as_deref()
        .ok_or("Meciul nu are fantoma păstrată.")?;
    let ghost = Ghost::from_text(model)?;
    let present = t.name_of(ids[1 - side as usize]);
    if rep.names[0].to_lowercase() != present.to_lowercase() {
        return Err(format!(
            "Meciul contra fantomei trebuie jucat de „{present}” pe partea A, nu de „{}”.",
            rep.names[0]
        ));
    }
    shadow::check_vs_ghost(&rep, &ghost, ghost_seed(t, mid), ghost_target(t))?;
    let (p, g) = (v.score[0] as u32, v.score[1] as u32);
    let score = if side == 1 { (p, g) } else { (g, p) };
    t.validate_score(score, false)?;
    Ok((rep, v, score))
}

/// Găsește meciul deschis ai cărui adversari sunt exact cei doi din replay
/// (pentru replay-uri sosite fără numărul meciului, de exemplu din coduri QR).
pub fn find_match(t: &Tournament, bytes: &[u8]) -> Result<Mid, String> {
    let rep = Replay::from_bytes(bytes)?;
    let mut want = [rep.names[0].to_lowercase(), rep.names[1].to_lowercase()];
    want.sort();
    let hits: Vec<Mid> = t
        .matches
        .iter()
        .filter(|m| !m.status.is_closed() && m.replay.is_none())
        .filter(|m| match (t.entrant(&m.a), t.entrant(&m.b)) {
            (Some(Entrant::P(x)), Some(Entrant::P(y))) => {
                let mut have = [t.name_of(x).to_lowercase(), t.name_of(y).to_lowercase()];
                have.sort();
                have == want
            }
            _ => false,
        })
        .map(|m| m.id)
        .collect();
    match hits.as_slice() {
        [one] => Ok(*one),
        [] => Err(format!(
            "Niciun meci deschis între „{}” și „{}”.",
            rep.names[0], rep.names[1]
        )),
        _ => Err("Mai multe meciuri deschise între acești adversari; alege meciul de mână.".into()),
    }
}

/// Depune un replay pentru un meci. Fără juriu, scorul devine oficial pe loc.
pub fn submit(t: &mut Tournament, mid: Mid, bytes: &[u8]) -> Result<Accepted, String> {
    if t.shadow > 0 {
        return Err(
            "În duelul cu umbra, scorul vine din cele două manșe, nu dintr-un replay obișnuit."
                .into(),
        );
    }
    let (rep, v, score) = check(t, mid, bytes)?;
    let encoded = b64::encode(bytes);
    let idx = mid as usize - 1;
    if let Some(old) = &t.matches[idx].replay {
        if *old == encoded {
            return Err("Acest replay a fost deja depus.".into());
        }
        return Err("Pentru acest meci există deja un alt replay; decide arbitrul.".into());
    }
    t.matches[idx].replay = Some(encoded.clone());
    t.matches[idx].attest.clear();
    let what = format!(
        "{} cadre, sumă {:016x}, {}",
        v.frames,
        v.sum,
        rep.rules.describe()
    );
    if t.jury == 0 {
        // Confirmarea șterge replay-ul depus; aici scorul vine chiar din el, deci îl punem la loc.
        t.resolve(mid, score)?;
        t.matches[idx].replay = Some(encoded);
        Ok(Accepted {
            score,
            official: true,
            log: format!("decizie M{mid} {}-{} din replay, {what}", score.0, score.1),
        })
    } else {
        Ok(Accepted {
            score,
            official: false,
            log: format!(
                "replay depus M{mid} {}-{}, {what}; așteaptă {} jurați",
                score.0, score.1, t.jury
            ),
        })
    }
}

/// Depune un replay cu codul unui jucător al meciului, fără arbitru și fără juriu.
///
/// Un replay dovedește că intrările dau scorul, nu și că adversarul le-a apăsat: oricine poate
/// înregistra un meci între doi boți sub numele celor doi. De aceea depunerea unei singure
/// părți valorează cât raportul ei de scor. Scorul devine oficial abia când și cealaltă parte
/// depune același replay ori raportează același scor (sau când decide arbitrul).
pub fn submit_by_player(
    t: &mut Tournament,
    mid: Mid,
    pid: Pid,
    bytes: &[u8],
) -> Result<Accepted, String> {
    if t.shadow > 0 {
        return Err(
            "În duelul cu umbra, scorul vine din cele două manșe, nu dintr-un replay obișnuit."
                .into(),
        );
    }
    let (rep, v, score) = check(t, mid, bytes)?;
    let (x, y) = entrants(t, mid)?;
    if pid != x && pid != y {
        return Err(format!("„{}” nu joacă în meciul M{mid}.", t.name_of(pid)));
    }
    let encoded = b64::encode(bytes);
    let idx = mid as usize - 1;
    let mine = if pid == x {
        t.matches[idx].report_a
    } else {
        t.matches[idx].report_b
    };
    if let Some(old) = &t.matches[idx].replay {
        if *old != encoded {
            return Err("Pentru acest meci există deja un alt replay; decide arbitrul.".into());
        }
        if mine == Some(score) {
            return Err("Acest replay a fost deja depus.".into());
        }
    }
    let what = format!(
        "{} cadre, sumă {:016x}, {}",
        v.frames,
        v.sum,
        rep.rules.describe()
    );
    let status = t.report(mid, pid, score)?;
    // Confirmarea șterge replay-ul; în toate cazurile el rămâne păstrat lângă meci.
    t.matches[idx].replay = Some(encoded);
    t.matches[idx].attest.clear();
    let official = status == turnir_core::Status::Confirmed;
    let log = match status {
        turnir_core::Status::Confirmed => format!(
            "decizie M{mid} {}-{} din replay confirmat de ambii jucători, {what}",
            score.0, score.1
        ),
        turnir_core::Status::Disputed => format!(
            "replay depus M{mid} {}-{}, {what}; adversarul a raportat alt scor, decide arbitrul",
            score.0, score.1
        ),
        _ => format!(
            "replay depus M{mid} {}-{}, {what}; așteaptă confirmarea adversarului (același replay sau același scor) ori decizia arbitrului",
            score.0, score.1
        ),
    };
    Ok(Accepted {
        score,
        official,
        log,
    })
}

/// Replay-ul păstrat al unui meci.
pub fn stored(t: &Tournament, mid: Mid) -> Option<Vec<u8>> {
    t.get(mid)
        .and_then(|m| m.replay.as_deref())
        .and_then(b64::decode)
}

/// Atestarea unui jurat: a resimulat replay-ul pe dispozitivul lui și a obținut
/// suma de control `sum_hex`. Întoarce linia de jurnal și dacă scorul a devenit oficial.
pub fn attest(
    t: &mut Tournament,
    mid: Mid,
    juror: Pid,
    sum_hex: &str,
) -> Result<(String, bool), String> {
    if t.jury == 0 {
        return Err(
            "Turneul nu folosește juriu; scorul îl confirmă adversarul sau arbitrul.".into(),
        );
    }
    let (x, y) = entrants(t, mid)?;
    if juror == x || juror == y {
        return Err("Jucătorii meciului nu pot fi jurați în propriul meci.".into());
    }
    let bytes = stored(t, mid).ok_or_else(|| format!("Meciul M{mid} nu are un replay depus."))?;
    if t.matches[mid as usize - 1].attest.contains(&juror) {
        return Err("Ai atestat deja acest meci.".into());
    }
    let (_, v, score) = check(t, mid, &bytes)?;
    if !sum_hex
        .trim()
        .eq_ignore_ascii_case(&format!("{:016x}", v.sum))
    {
        return Err(
            "Suma ta de control diferă de a replay-ului depus; atestarea nu a fost primită.".into(),
        );
    }
    t.matches[mid as usize - 1].attest.push(juror);
    let count = t.matches[mid as usize - 1].attest.len() as u32;
    let mut log = format!(
        "atestare M{mid} de „{}” ({count}/{})",
        t.name_of(juror),
        t.jury
    );
    let official = count >= t.jury;
    if official {
        let i = mid as usize - 1;
        let (replay, jurors) = (t.matches[i].replay.clone(), t.matches[i].attest.clone());
        t.resolve(mid, score)?;
        t.matches[i].replay = replay;
        t.matches[i].attest = jurors;
        log.push_str(&format!(" → scor oficial {}-{}", score.0, score.1));
    }
    Ok((log, official))
}

// ---------- duelul cu umbra ----------

/// Secunde acordate peste durata manșei, de la primirea benzii până la depunere.
pub const LEG_GRACE: u64 = 90;

/// Sămânța pe care se înregistrează benzile unui meci: aceeași pentru ambele părți,
/// derivată din numele turneului și numărul meciului, deci nimeni nu o poate alege.
pub fn tape_seed(t: &Tournament, mid: Mid) -> u64 {
    let h = turnir_core::sha256::digest(format!("BANDA\n{}\n{mid}", t.name).as_bytes());
    u64::from_be_bytes(h[..8].try_into().unwrap())
}

/// Partea (0 = A, 1 = B) pe care joacă participantul în meciul deschis `mid`.
fn side_of(t: &Tournament, mid: Mid, pid: Pid) -> Result<(usize, Pid), String> {
    if t.shadow == 0 {
        return Err("Turneul nu este un duel cu umbra.".into());
    }
    let (x, y) = entrants(t, mid)?;
    if pid == x {
        Ok((0, y))
    } else if pid == y {
        Ok((1, x))
    } else {
        Err(format!("„{}” nu joacă în meciul M{mid}.", t.name_of(pid)))
    }
}

/// Depune banda unei părți. Poate fi înlocuită până când adversarul o primește.
pub fn submit_tape(t: &mut Tournament, mid: Mid, pid: Pid, bytes: &[u8]) -> Result<String, String> {
    let (side, _) = side_of(t, mid, pid)?;
    let rep = Replay::from_bytes(bytes)?;
    shadow::check_tape(&rep, tape_seed(t, mid), t.shadow as u8)?;
    if rep.names[0].to_lowercase() != t.name_of(pid).to_lowercase() {
        return Err(format!(
            "Banda este semnată „{}”, nu „{}”.",
            rep.names[0],
            t.name_of(pid)
        ));
    }
    let sh = &mut t.matches[mid as usize - 1].shadow;
    if sh.started[1 - side] != 0 {
        return Err("Adversarul a primit deja banda ta; nu mai poate fi schimbată.".into());
    }
    if sh.started[side] != 0 {
        return Err(
            "Ai primit deja banda adversarului; banda ta nu mai poate fi schimbată.".into(),
        );
    }
    let again = sh.tape[side].is_some();
    sh.tape[side] = Some(b64::encode(bytes));
    Ok(format!(
        "bandă {} M{mid}, {} cadre",
        if again { "înlocuită" } else { "depusă" },
        rep.inputs.len()
    ))
}

/// Începe manșa: întoarce banda adversarului și pornește ceasul. O a doua cerere
/// întoarce aceeași bandă, fără să repornească ceasul (linia de jurnal e goală).
pub fn leg_start(
    t: &mut Tournament,
    mid: Mid,
    pid: Pid,
    now: u64,
) -> Result<(String, String), String> {
    let (side, _) = side_of(t, mid, pid)?;
    let sh = &mut t.matches[mid as usize - 1].shadow;
    if sh.tape[side].is_none() {
        return Err("Depune întâi banda ta; abia apoi primești banda adversarului.".into());
    }
    let tape = sh.tape[1 - side]
        .clone()
        .ok_or("Adversarul nu și-a depus încă banda.")?;
    if sh.leg[side].is_some() {
        return Err("Ți-ai jucat deja manșa.".into());
    }
    if sh.started[side] != 0 {
        return Ok((tape, String::new()));
    }
    sh.started[side] = now.max(1);
    Ok((tape, format!("manșă începută M{mid}")))
}

/// Scorul meciului din cele două manșe, în orientarea meciului. La egalitate de
/// runde, punctul de departajare merge la cel care și-a încheiat manșa în mai
/// puține cadre, apoi la capul de serie mai bun.
fn shadow_score(
    t: &Tournament,
    mid: Mid,
    legs: [&Replay; 2],
) -> Result<((u32, u32), String), String> {
    let (x, y) = entrants(t, mid)?;
    let (va, vb) = (legs[0].verify()?, legs[1].verify()?);
    let mut a = va.score[0] as u32 + vb.score[1] as u32;
    let mut b = va.score[1] as u32 + vb.score[0] as u32;
    let mut note = format!(
        "manșa A {}-{} în {} cadre, manșa B {}-{} în {} cadre",
        va.score[0], va.score[1], va.frames, vb.score[0], vb.score[1], vb.frames
    );
    if a == b {
        let seed = |p: Pid| {
            t.participant(p)
                .map(|q| (q.seed, q.id))
                .unwrap_or((u32::MAX, p))
        };
        let a_wins = match va.frames.cmp(&vb.frames) {
            std::cmp::Ordering::Less => true,
            std::cmp::Ordering::Greater => false,
            std::cmp::Ordering::Equal => seed(x) < seed(y),
        };
        if a_wins {
            a += 1;
        } else {
            b += 1;
        }
        note.push_str("; egalitate, punct de departajare");
    }
    Ok(((a, b), note))
}

/// Depune manșa unei părți. Când există ambele manșe, scorul devine oficial.
pub fn submit_leg(
    t: &mut Tournament,
    mid: Mid,
    pid: Pid,
    bytes: &[u8],
    now: u64,
) -> Result<String, String> {
    let (side, _) = side_of(t, mid, pid)?;
    let idx = mid as usize - 1;
    let sh = t.matches[idx].shadow.clone();
    if sh.leg[side].is_some() {
        return Err("Ți-ai depus deja manșa.".into());
    }
    if sh.started[side] == 0 {
        return Err("Manșa nu a fost începută: cere întâi banda adversarului.".into());
    }
    let tape_bytes = sh.tape[1 - side]
        .as_deref()
        .and_then(b64::decode)
        .ok_or("Lipsește banda adversarului.")?;
    let tape = Replay::from_bytes(&tape_bytes)?;
    let leg = Replay::from_bytes(bytes)?;
    if t.shadow_live {
        shadow::check_leg_live(&leg, &tape)?;
    } else {
        shadow::check_leg(&leg, &tape)?;
    }
    if leg.names[0].to_lowercase() != t.name_of(pid).to_lowercase() {
        return Err(format!(
            "Manșa este semnată „{}”, nu „{}”.",
            leg.names[0],
            t.name_of(pid)
        ));
    }
    let allowed = leg.inputs.len() as u64 / 60 + LEG_GRACE;
    let took = now.saturating_sub(sh.started[side]);
    if took > allowed {
        return Err(format!(
            "Manșa a sosit după {took} s de la primirea benzii; limita pentru durata ei este {allowed} s. Decide arbitrul."
        ));
    }
    t.matches[idx].shadow.leg[side] = Some(b64::encode(bytes));
    let mut log = format!(
        "manșă depusă M{mid}, {} cadre, după {took} s",
        leg.inputs.len()
    );
    let other = t.matches[idx].shadow.leg[1 - side]
        .as_deref()
        .and_then(b64::decode);
    if let Some(ob) = other {
        let orep = Replay::from_bytes(&ob)?;
        let legs = if side == 0 {
            [&leg, &orep]
        } else {
            [&orep, &leg]
        };
        let (score, note) = shadow_score(t, mid, legs)?;
        t.resolve(mid, score)?;
        log.push_str(&format!(" → scor oficial {}-{} ({note})", score.0, score.1));
    }
    Ok(log)
}

/// Starea duelului cu umbra pentru un meci: sămânță, țintă, ce s-a depus.
pub fn shadow_info(t: &Tournament, mid: Mid) -> Option<serde_json::Value> {
    let m = t.get(mid)?;
    if t.shadow == 0 {
        return None;
    }
    let has = |v: &[Option<String>; 2]| [v[0].is_some(), v[1].is_some()];
    Some(serde_json::json!({
        "match": mid,
        "seed": tape_seed(t, mid).to_string(),
        "target": t.shadow,
        "a": t.slot_label(&m.a),
        "b": t.slot_label(&m.b),
        "tape": has(&m.shadow.tape),
        "leg": has(&m.shadow.leg),
        "started": [m.shadow.started[0] != 0, m.shadow.started[1] != 0],
        "grace": LEG_GRACE,
        "live": t.shadow_live,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use duel_core::bot::bot_input;
    use duel_core::game::Duel;
    use duel_core::rollback::Game;
    use turnir_core::{Format, Status};

    fn tape(seed: u64, target: u8, style: u8, name: &str) -> Vec<u8> {
        let mut g = Duel::new(seed, target);
        let mut log = Vec::new();
        while !g.over {
            let inp = [bot_input(&g, 0, style), bot_input(&g, 1, shadow::TAPE_BOT)];
            log.push(inp);
            g.step(inp);
        }
        Replay::record(seed, target, [name.into(), "Bot".into()], log).to_bytes()
    }

    fn leg(tape_b64: &str, style: u8, name: &str) -> Vec<u8> {
        let t = Replay::from_bytes(&b64::decode(tape_b64).unwrap()).unwrap();
        let (_, log) = shadow::play_leg(&t, |d| bot_input(d, 0, style));
        Replay::record(t.seed, t.target, [name.into(), "umbra".into()], log).to_bytes()
    }

    fn setup() -> Tournament {
        let mut t = Tournament::new("Umbre", "DUEL", 1, Format::SingleElim);
        t.best_of = None;
        t.shadow = 2;
        t.add("Ana", None, None).unwrap();
        t.add("Bogdan", None, None).unwrap();
        t.start().unwrap();
        t
    }

    fn bot_match(seed: u64, names: [&str; 2]) -> Vec<u8> {
        let mut g = Duel::new(seed, 2);
        let mut log = Vec::new();
        while !g.over {
            let inp = [bot_input(&g, 0, 1), bot_input(&g, 1, 4)];
            log.push(inp);
            g.step(inp);
        }
        Replay::record(seed, 2, names.map(String::from), log).to_bytes()
    }

    /// Un jucător nu-și poate face singur scorul oficial dintr-un replay înregistrat de el.
    #[test]
    fn one_player_replay_needs_the_opponent() {
        let mut t = Tournament::new("Dovadă", "DUEL", 1, Format::SingleElim);
        t.best_of = Some(3);
        t.add("Ana", None, None).unwrap();
        t.add("Bogdan", None, None).unwrap();
        t.start().unwrap();
        let r = bot_match(1, ["Ana", "Bogdan"]);
        let acc = submit_by_player(&mut t, 1, 1, &r).unwrap();
        assert!(!acc.official);
        assert_eq!(t.matches[0].status, Status::Reported);
        assert!(t.matches[0].replay.is_some());
        assert!(t.matches[0].score.is_none());
        // Aceeași parte nu îl poate „confirma” a doua oară, iar un terț nu îl poate atesta.
        assert!(submit_by_player(&mut t, 1, 1, &r)
            .unwrap_err()
            .contains("deja depus"));
        assert!(attest(&mut t, 1, 1, "0").is_err());
        // Alt replay de la adversar: rămâne la arbitru.
        let other = bot_match(2, ["Ana", "Bogdan"]);
        assert!(submit_by_player(&mut t, 1, 2, &other).is_err());
        assert_eq!(t.matches[0].status, Status::Reported);
        // Același replay de la adversar: scor oficial, replay păstrat.
        let acc = submit_by_player(&mut t, 1, 2, &r).unwrap();
        assert!(acc.official);
        assert_eq!(t.matches[0].status, Status::Confirmed);
        assert_eq!(t.matches[0].score, Some(acc.score));
        assert!(t.matches[0].replay.is_some());

        // Adversarul poate confirma și raportând același scor; alt scor duce la dispută.
        let mut t = Tournament::new("Dovadă", "DUEL", 1, Format::SingleElim);
        t.best_of = Some(3);
        t.add("Ana", None, None).unwrap();
        t.add("Bogdan", None, None).unwrap();
        t.start().unwrap();
        let acc = submit_by_player(&mut t, 1, 1, &r).unwrap();
        let wrong = (acc.score.1, acc.score.0);
        assert_eq!(t.report(1, 2, wrong).unwrap(), Status::Disputed);
        assert_eq!(t.report(1, 2, acc.score).unwrap(), Status::Confirmed);
        // Arbitrul (linia de comandă, codul de arbitru) decide în continuare singur.
        let mut t = Tournament::new("Dovadă", "DUEL", 1, Format::SingleElim);
        t.best_of = Some(3);
        t.add("Ana", None, None).unwrap();
        t.add("Bogdan", None, None).unwrap();
        t.start().unwrap();
        assert!(submit(&mut t, 1, &r).unwrap().official);
    }

    #[test]
    fn shadow_match_end_to_end() {
        let mut t = setup();
        let seed = tape_seed(&t, 1);
        assert_ne!(seed, tape_seed(&t, 2));
        let (ta, tb) = (tape(seed, 2, 1, "Ana"), tape(seed, 2, 4, "Bogdan"));
        // Reguli de ordine.
        assert!(leg_start(&mut t, 1, 1, 100).is_err(), "fără bandă proprie");
        assert!(
            submit_tape(&mut t, 1, 1, &tape(seed + 1, 2, 1, "Ana")).is_err(),
            "altă sămânță"
        );
        assert!(
            submit_tape(&mut t, 1, 1, &tape(seed, 3, 1, "Ana")).is_err(),
            "altă țintă"
        );
        assert!(submit_tape(&mut t, 1, 1, &tb).is_err(), "banda altcuiva");
        assert!(submit_tape(&mut t, 1, 1, &ta).unwrap().contains("depusă"));
        assert!(submit_tape(&mut t, 1, 1, &ta)
            .unwrap()
            .contains("înlocuită"));
        assert!(
            leg_start(&mut t, 1, 1, 100).is_err(),
            "adversarul nu are bandă"
        );
        submit_tape(&mut t, 1, 2, &tb).unwrap();
        assert!(submit(&mut t, 1, &ta).is_err(), "replay obișnuit refuzat");
        // Ana primește banda lui Bogdan; ceasul pornește o singură dată.
        let (got, log) = leg_start(&mut t, 1, 1, 1000).unwrap();
        assert!(!log.is_empty());
        let (again, log2) = leg_start(&mut t, 1, 1, 5000).unwrap();
        assert_eq!(got, again);
        assert!(log2.is_empty());
        assert_eq!(t.matches[0].shadow.started[0], 1000);
        assert!(submit_tape(&mut t, 1, 2, &tb).is_err(), "banda e înghețată");
        let la = leg(&got, 2, "Ana");
        // Manșa contra propriei benzi sau semnată de altcineva este respinsă.
        let own = b64::encode(&ta);
        assert!(submit_leg(&mut t, 1, 1, &leg(&own, 2, "Ana"), 1010).is_err());
        assert!(submit_leg(&mut t, 1, 1, &leg(&got, 2, "Bogdan"), 1010).is_err());
        // Prea târziu.
        assert!(submit_leg(&mut t, 1, 1, &la, 1000 + 100_000).is_err());
        assert!(submit_leg(&mut t, 1, 1, &la, 1030)
            .unwrap()
            .contains("depusă"));
        assert!(
            submit_leg(&mut t, 1, 1, &la, 1031).is_err(),
            "o singură manșă"
        );
        assert_eq!(t.matches[0].status, Status::Pending);
        // Bogdan.
        assert!(submit_leg(&mut t, 1, 2, &la, 1040).is_err(), "neîncepută");
        let (got_b, _) = leg_start(&mut t, 1, 2, 2000).unwrap();
        let lb = leg(&got_b, 3, "Bogdan");
        let log = submit_leg(&mut t, 1, 2, &lb, 2020).unwrap();
        assert!(log.contains("scor oficial"), "{log}");
        let m = &t.matches[0];
        assert_eq!(m.status, Status::Confirmed);
        // Scorul este suma rundelor din cele două manșe (plus eventualul punct de departajare).
        let va = Replay::from_bytes(&la).unwrap().verify().unwrap();
        let vb = Replay::from_bytes(&lb).unwrap().verify().unwrap();
        let (a, b) = (
            va.score[0] as u32 + vb.score[1] as u32,
            va.score[1] as u32 + vb.score[0] as u32,
        );
        let (sa, sb) = m.score.unwrap();
        if a == b {
            assert_eq!(sa + sb, a + b + 1);
        } else {
            assert_eq!((sa, sb), (a, b));
        }
        assert_ne!(sa, sb);
        assert!(
            m.shadow.leg.iter().all(|l| l.is_some()),
            "manșele rămân păstrate"
        );
        // Fișierul se scrie și se citește la fel.
        let back: Tournament = serde_json::from_str(&serde_json::to_string(&t).unwrap()).unwrap();
        assert_eq!(back.matches[0].shadow, t.matches[0].shadow);
        assert!(
            !serde_json::to_string(&Tournament::new("x", "y", 1, Format::Swiss))
                .unwrap()
                .contains("tape")
        );
    }
}
