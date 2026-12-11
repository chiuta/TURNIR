//! Modelul de date al unui turneu. Totul este serializabil în JSON.

use serde::{Deserialize, Serialize};

/// Identificator de participant.
pub type Pid = u32;
/// Identificator de meci (indexul în listă + 1).
pub type Mid = u32;
/// Scor în orientarea meciului: (partea A, partea B).
pub type Score = (u32, u32);

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    SingleElim,
    DoubleElim,
    RoundRobin,
    Swiss,
    /// Grupe fiecare-cu-fiecare, urmate de eliminatorii.
    Groups,
}

impl Format {
    pub fn is_elimination(self) -> bool {
        matches!(self, Format::SingleElim | Format::DoubleElim)
    }
    pub fn label(self) -> &'static str {
        match self {
            Format::SingleElim => "Eliminare simplă",
            Format::DoubleElim => "Eliminare dublă",
            Format::RoundRobin => "Grupă (fiecare cu fiecare)",
            Format::Swiss => "Sistem elvețian",
            Format::Groups => "Grupe + eliminatorii",
        }
    }
}

/// De unde vine ocupantul unui loc dintr-un meci.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    P(Pid),
    Bye,
    WinnerOf(Mid),
    LoserOf(Mid),
}

/// Ocupantul efectiv al unui loc, după rezolvare.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Entrant {
    P(Pid),
    Bye,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Section {
    Winners,
    Losers,
    GrandFinal,
    ThirdPlace,
    Group,
    Swiss,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    /// Niciun raport încă.
    Pending,
    /// O singură parte a raportat.
    Reported,
    /// Cele două rapoarte diferă; decide arbitrul.
    Disputed,
    /// Scor confirmat (ambele părți sau arbitrul).
    Confirmed,
    /// Decis automat (adversar liber).
    Auto,
    /// Nu se mai joacă (ex.: a doua finală mare, când nu e nevoie).
    Skipped,
}

impl Status {
    pub fn is_decided(self) -> bool {
        matches!(self, Status::Confirmed | Status::Auto)
    }
    pub fn is_closed(self) -> bool {
        matches!(self, Status::Confirmed | Status::Auto | Status::Skipped)
    }
    pub fn label(self) -> &'static str {
        match self {
            Status::Pending => "în așteptare",
            Status::Reported => "raportat de o parte",
            Status::Disputed => "DISPUTĂ",
            Status::Confirmed => "confirmat",
            Status::Auto => "liber",
            Status::Skipped => "nu se joacă",
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Match {
    pub id: Mid,
    pub section: Section,
    pub round: u32,
    /// Ordinea etapei în care pierzătorul este eliminat (pentru clasament).
    pub stage: u32,
    pub a: Slot,
    pub b: Slot,
    pub report_a: Option<Score>,
    pub report_b: Option<Score>,
    pub score: Option<Score>,
    pub winner: Option<Entrant>,
    pub loser: Option<Entrant>,
    pub draw: bool,
    pub status: Status,
    /// A doua finală mare (se joacă doar dacă pierde campionul tabloului principal).
    pub if_reset: bool,
    /// Numărul grupei (1 = A); 0 în afara fazei grupelor.
    #[serde(default)]
    pub group: u32,
    /// Ora programată, „AAAA-LL-ZZ HH:MM”, în ora locală a organizatorului.
    #[serde(default)]
    pub when: Option<String>,
    /// Stația (calculator, consolă, masă, server) unde se joacă.
    #[serde(default)]
    pub station: Option<String>,
    /// Replay-ul meciului (base64), când scorul vine dintr-un replay resimulat.
    #[serde(default)]
    pub replay: Option<String>,
    /// Participanții care au resimulat replay-ul și au obținut aceeași sumă de control.
    #[serde(default)]
    pub attest: Vec<Pid>,
    /// Meci de baraj: departajează o egalitate perfectă la limita calificării dintr-o grupă.
    #[serde(default)]
    pub tiebreak: bool,
    /// Duelul cu umbra: benzile și manșele celor două părți.
    #[serde(default, skip_serializing_if = "Shadow::is_empty")]
    pub shadow: Shadow,
    /// Licitația de handicap (duel-ul decisiv se joacă după regulile care ies din ea).
    #[serde(default, skip_serializing_if = "Bids::is_empty")]
    pub bids: Bids,
    /// „Absent, dar reprezentat”: partea (0 = A, 1 = B) jucată de fantoma participantului absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ghost: Option<u8>,
    /// Fantoma înghețată în clipa în care absentul a fost declarat reprezentat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ghost_model: Option<String>,
}

/// Starea unui meci jucat ca duel cu umbra (indicele 0 = partea A, 1 = partea B).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Shadow {
    /// Banda fiecărei părți (replay contra botului de referință, base64).
    pub tape: [Option<String>; 2],
    /// Manșa fiecărei părți contra benzii adversarului (base64).
    pub leg: [Option<String>; 2],
    /// Momentul (secunde UTC) în care partea a primit banda adversarului; 0 = încă nu.
    pub started: [u64; 2],
}

impl Shadow {
    pub fn is_empty(&self) -> bool {
        *self == Shadow::default()
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Participant {
    pub id: Pid,
    pub name: String,
    pub seed: u32,
    pub rating: f64,
    pub rd: f64,
    pub vol: f64,
    /// Cod personal pentru raportarea scorurilor din interfața web.
    #[serde(default)]
    pub code: String,
    #[serde(default)]
    pub group: u32,
    /// Lotul echipei (jucători), opțional.
    #[serde(default)]
    pub roster: Vec<String>,
}

/// O intrare din jurnalul înlănțuit prin SHA-256.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct LogEntry {
    pub seq: u32,
    /// Secunde de la 1970-01-01 UTC.
    pub time: u64,
    pub actor: String,
    pub action: String,
    pub prev: String,
    pub hash: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Tournament {
    pub name: String,
    pub game: String,
    pub team_size: u32,
    pub format: Format,
    /// „Cel mai bun din N”; `None` = scor liber (ex.: goluri).
    pub best_of: Option<u32>,
    /// Egalurile sunt permise (doar în grupe și elvețian).
    pub draws: bool,
    pub third_place: bool,
    pub double_rr: bool,
    pub gf_reset: bool,
    pub swiss_rounds: u32,
    pub points_win: u32,
    pub points_draw: u32,
    pub participants: Vec<Participant>,
    pub matches: Vec<Match>,
    pub started: bool,
    pub next_pid: Pid,
    /// Meciul ales pentru transmisie.
    #[serde(default)]
    pub featured: Option<Mid>,
    /// Scor în direct (meci, A, B), doar pentru afișaj.
    #[serde(default)]
    pub live: Option<(Mid, u32, u32)>,
    #[serde(default)]
    pub log: Vec<LogEntry>,
    /// Faza grupelor: numărul de grupe și câți se califică din fiecare.
    #[serde(default)]
    pub groups: u32,
    #[serde(default)]
    pub advance: u32,
    /// Formatul eliminatoriilor de după grupe.
    #[serde(default = "default_playoff")]
    pub playoff: Format,
    /// Câți jurați trebuie să resimuleze un replay înainte ca scorul să devină oficial (0 = fără juriu).
    #[serde(default)]
    pub jury: u32,
    /// Sistem elvețian „informațional”: împerecheri care reduc cel mai mult incertitudinea ratingurilor.
    #[serde(default)]
    pub swiss_info: bool,
    /// Duelul cu umbra: numărul de runde câștigătoare pe bandă și pe manșă (0 = format obișnuit).
    #[serde(default)]
    pub shadow: u32,
    /// Umbra vie: în manșă nu joacă banda oarbă, ci o fantomă învățată din ea.
    #[serde(default)]
    pub shadow_live: bool,
    /// Cheia publică Ed25519 a organizatorului (hex), dacă jurnalul este semnat.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pubkey: Option<String>,
    /// Ultima semnătură: până la ce intrare din jurnal și semnătura (hex).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seal: Option<(u32, String)>,
    /// Tragerea la sorți cu toți participanții.
    #[serde(default, skip_serializing_if = "Draw::is_empty")]
    pub draw: Draw,
    /// Operațiile care au construit tabloul, în ordine: turneul se poate reface din ele.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub ops: Vec<Op>,
    /// Predicțiile spectatorilor, depuse ca amprente.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub predictions: Vec<Prediction>,
    /// Participanții retrași sau descalificați după start.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub withdrawn: Vec<Pid>,
}

/// Tragerea la sorți: fiecare participant depune amprenta unui cuvânt secret,
/// apoi îl dezvăluie; ordinea capilor de serie iese din toate cuvintele la un loc.
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Draw {
    pub commits: std::collections::BTreeMap<Pid, String>,
    pub reveals: std::collections::BTreeMap<Pid, String>,
    pub closed: bool,
    /// Sămânța rezultată (hex), după aplicare.
    pub seed: Option<String>,
}

impl Draw {
    pub fn is_empty(&self) -> bool {
        *self == Draw::default()
    }
}

/// O operație care schimbă tabloul.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub enum Op {
    Add {
        name: String,
        seed: Option<u32>,
        rating: Option<f64>,
    },
    Draw {
        drop_missing: bool,
    },
    Start,
    Report {
        mid: Mid,
        by: Pid,
        score: Score,
    },
    Resolve {
        mid: Mid,
        score: Score,
    },
    Reopen {
        mid: Mid,
    },
    Next,
    Ghost {
        mid: Mid,
        side: u8,
    },
    /// Un participant se retrage sau este descalificat: meciurile lui rămase se pierd la masa verde.
    Withdraw {
        pid: Pid,
    },
}

/// Predicția unui spectator pentru un meci.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Prediction {
    pub mid: Mid,
    pub who: String,
    pub commit: String,
    /// După meci: (partea aleasă 0/1, încrederea în procente 50–100, cuvântul secret).
    pub reveal: Option<(u8, u8, String)>,
}

/// Licitația de handicap a unui meci: amprentele și ofertele dezvăluite (A, B).
#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Bids {
    pub commit: [Option<String>; 2],
    pub reveal: [Option<u8>; 2],
}

impl Bids {
    pub fn is_empty(&self) -> bool {
        *self == Bids::default()
    }
}

fn default_playoff() -> Format {
    Format::SingleElim
}

/// Litera grupei: 1 → A, 2 → B…
pub fn group_letter(g: u32) -> String {
    if (1..=26).contains(&g) {
        ((b'A' + (g - 1) as u8) as char).to_string()
    } else {
        g.to_string()
    }
}
