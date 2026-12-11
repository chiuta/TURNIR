//! Netcode rollback pentru doi jucători, generic peste orice joc determinist.
//!
//! Principiul (public, descris în literatura despre netcode): fiecare parte
//! simulează imediat cu intrarea locală și cu o *predicție* a intrării
//! adversarului (ultima cunoscută). Când sosesc intrările reale și diferă de
//! predicție, starea se întoarce la ultimul cadru confirmat și se resimulează
//! până în prezent. Implementarea este proprie; nu derivă din codul vreunei
//! biblioteci existente.

use std::collections::HashMap;

/// Un joc determinist pentru doi jucători, cu un octet de intrare pe jucător și cadru.
pub trait Game: Clone {
    fn step(&mut self, inputs: [u8; 2]);
    fn checksum(&self) -> u64;
    fn finished(&self) -> bool;
}

/// La câte cadre confirmate se schimbă sume de control între părți.
pub const CHECK_EVERY: u32 = 32;
/// Câte intrări încap într-un mesaj.
pub const MAX_INPUTS_PER_MSG: usize = 64;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub rollbacks: u32,
    pub max_depth: u32,
    pub resim_frames: u64,
    pub stalls: u32,
}

/// Mesajul schimbat între părți la fiecare cadru.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Msg {
    /// Primul cadru al adversarului pe care expeditorul încă nu îl are.
    pub ack: u32,
    /// Cadrul primei intrări din `inputs`.
    pub start: u32,
    pub inputs: Vec<u8>,
    /// Suma de control a stării confirmate la cadrul `sum_frame` (0 = niciuna).
    pub sum_frame: u32,
    pub sum: u64,
}

pub struct Session<G: Game> {
    local: usize,
    delay: u32,
    window: u32,
    confirmed: G,
    confirmed_frame: u32,
    head: G,
    head_frame: u32,
    inputs: [Vec<u8>; 2],
    /// Intrarea adversarului folosită efectiv la simularea fiecărui cadru din `head`.
    used: Vec<u8>,
    peer_ack: u32,
    sums: HashMap<u32, u64>,
    remote_sums: HashMap<u32, u64>,
    last_sum: (u32, u64),
    finish_frame: Option<u32>,
    /// Primul cadru la care sumele de control ale celor două părți diferă.
    pub desync: Option<u32>,
    pub stats: Stats,
}

impl<G: Game> Session<G> {
    /// `local` = 0 sau 1; `delay` = cadre de întârziere a intrării locale;
    /// `window` = câte cadre se poate simula înaintea confirmării.
    pub fn new(game: G, local: usize, delay: u32, window: u32) -> Self {
        let local = local.min(1);
        let delay = delay.min(30);
        let mut inputs = [Vec::new(), Vec::new()];
        // Primele `delay` cadre ale fiecărei părți sunt neutre, prin convenție.
        inputs[0] = vec![0; delay as usize];
        inputs[1] = vec![0; delay as usize];
        Session {
            local,
            delay,
            window: window.clamp(1, 120),
            confirmed: game.clone(),
            confirmed_frame: 0,
            head: game,
            head_frame: 0,
            inputs,
            used: Vec::new(),
            peer_ack: 0,
            sums: HashMap::new(),
            remote_sums: HashMap::new(),
            last_sum: (0, 0),
            finish_frame: None,
            desync: None,
            stats: Stats::default(),
        }
    }

    fn remote(&self) -> usize {
        1 - self.local
    }

    /// Starea prezentă (cu predicții) — cea care se afișează.
    pub fn head(&self) -> &G {
        &self.head
    }

    /// Ultima stare pentru care se cunosc intrările ambelor părți.
    pub fn confirmed(&self) -> &G {
        &self.confirmed
    }

    pub fn head_frame(&self) -> u32 {
        self.head_frame
    }

    pub fn confirmed_frame(&self) -> u32 {
        self.confirmed_frame
    }

    /// Meciul s-a încheiat în starea confirmată.
    pub fn done(&self) -> bool {
        self.finish_frame.is_some()
    }

    /// Adversarul a primit toate intrările de care are nevoie ca să încheie și el.
    pub fn peer_caught_up(&self) -> bool {
        self.finish_frame
            .map(|f| self.peer_ack >= f)
            .unwrap_or(false)
    }

    fn sim_head(&mut self) {
        let f = self.head_frame as usize;
        let r = self.remote();
        let remote_in = match self.inputs[r].get(f) {
            Some(&v) => v,
            // Predicție: adversarul repetă ultima intrare cunoscută.
            None => self.inputs[r].last().copied().unwrap_or(0),
        };
        if self.used.len() <= f {
            self.used.resize(f + 1, 0);
        }
        self.used[f] = remote_in;
        let mut arr = [0u8; 2];
        arr[self.local] = self.inputs[self.local][f];
        arr[r] = remote_in;
        self.head.step(arr);
        self.head_frame += 1;
    }

    /// Avansează un cadru cu intrarea locală dată. Întoarce `false` dacă a stat
    /// pe loc (prea departe de ultimul cadru confirmat) — intrarea nu s-a consumat.
    pub fn tick(&mut self, local_input: u8) -> bool {
        if self.head_frame - self.confirmed_frame >= self.window {
            self.stats.stalls += 1;
            return false;
        }
        // Intrarea de acum se aplică peste `delay` cadre.
        debug_assert_eq!(
            self.inputs[self.local].len() as u32,
            self.head_frame + self.delay
        );
        self.inputs[self.local].push(local_input);
        self.sim_head();
        self.confirm();
        true
    }

    /// Avansează starea confirmată cât timp se cunosc intrările ambelor părți.
    fn confirm(&mut self) {
        let r = self.remote();
        while self.confirmed_frame < self.head_frame
            && (self.confirmed_frame as usize) < self.inputs[r].len()
        {
            let f = self.confirmed_frame as usize;
            self.confirmed.step([self.inputs[0][f], self.inputs[1][f]]);
            self.confirmed_frame += 1;
            if self.finish_frame.is_none() && self.confirmed.finished() {
                self.finish_frame = Some(self.confirmed_frame);
            }
            if self.confirmed_frame.is_multiple_of(CHECK_EVERY) {
                let sum = self.confirmed.checksum();
                self.sums.insert(self.confirmed_frame, sum);
                self.last_sum = (self.confirmed_frame, sum);
                self.compare(self.confirmed_frame);
            }
        }
    }

    fn compare(&mut self, frame: u32) {
        if let (Some(a), Some(b)) = (self.sums.get(&frame), self.remote_sums.get(&frame)) {
            if a != b && self.desync.is_none() {
                self.desync = Some(frame);
            }
        }
    }

    /// Primește un mesaj de la adversar.
    pub fn on_msg(&mut self, m: &Msg) {
        if m.inputs.len() > MAX_INPUTS_PER_MSG {
            return;
        }
        self.peer_ack = self
            .peer_ack
            .max(m.ack.min(self.inputs[self.local].len() as u32));
        let r = self.remote();
        let before = self.inputs[r].len();
        // Se acceptă doar continuarea exactă a ceea ce avem; restul e duplicat sau prematur.
        if (m.start as usize) <= before {
            let skip = before - m.start as usize;
            // Nu se acumulează intrări nelimitat înaintea prezentului.
            let room =
                (self.head_frame + self.window + self.delay + MAX_INPUTS_PER_MSG as u32) as usize;
            for &v in m.inputs.iter().skip(skip) {
                if self.inputs[r].len() >= room {
                    break;
                }
                self.inputs[r].push(v);
            }
        }
        if m.sum_frame != 0
            && m.sum_frame.is_multiple_of(CHECK_EVERY)
            && self.remote_sums.len() < 100_000
        {
            self.remote_sums.insert(m.sum_frame, m.sum);
            self.compare(m.sum_frame);
        }
        let after = self.inputs[r].len();
        // A greșit predicția vreunui cadru deja simulat?
        let end = after.min(self.head_frame as usize);
        let first_wrong = (before..end).find(|&f| self.used[f] != self.inputs[r][f]);
        self.confirm();
        if let Some(wrong) = first_wrong {
            let target = self.head_frame;
            // Adâncimea: câte cadre deja afișate s-au dovedit greșite.
            let depth = target - wrong as u32;
            self.head = self.confirmed.clone();
            self.head_frame = self.confirmed_frame;
            while self.head_frame < target {
                self.sim_head();
            }
            self.stats.rollbacks += 1;
            self.stats.max_depth = self.stats.max_depth.max(depth);
            self.stats.resim_frames += (target - self.confirmed_frame) as u64;
        }
    }

    /// Mesajul de trimis acum: intrările locale pe care adversarul încă nu le are.
    pub fn outgoing(&self) -> Msg {
        let mine = &self.inputs[self.local];
        let start = (self.peer_ack as usize).min(mine.len());
        let end = (start + MAX_INPUTS_PER_MSG).min(mine.len());
        Msg {
            ack: self.inputs[self.remote()].len() as u32,
            start: start as u32,
            inputs: mine[start..end].to_vec(),
            sum_frame: self.last_sum.0,
            sum: self.last_sum.1,
        }
    }

    /// Intrările confirmate ale meciului încheiat, cadru cu cadru (pentru replay).
    pub fn confirmed_inputs(&self) -> Vec<[u8; 2]> {
        let n = self.finish_frame.unwrap_or(self.confirmed_frame) as usize;
        (0..n)
            .map(|f| [self.inputs[0][f], self.inputs[1][f]])
            .collect()
    }
}
