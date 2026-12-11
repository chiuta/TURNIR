//! Simularea jocului DUEL: arenă 1v1 văzută de sus, proiectile și eschive.
//!
//! Totul este aritmetică pe întregi, fără virgulă mobilă și fără surse externe
//! de hazard: aceleași intrări dau aceeași stare, bit cu bit, pe orice mașină.
//! Pe această proprietate se sprijină atât netcode-ul rollback, cât și
//! verificarea replay-urilor.

use crate::rollback::Game;

pub const ARENA_W: i32 = 16_000;
pub const ARENA_H: i32 = 9_000;
pub const PLAYER_R: i32 = 300;
pub const BULLET_R: i32 = 80;
const SPEED: i32 = 90;
const DASH_SPEED: i32 = 260;
const DASH_FRAMES: u16 = 8;
pub const DASH_COOLDOWN: u16 = 90;
const BULLET_SPEED: i32 = 220;
const BULLET_TTL: u16 = 120;
const FIRE_COOLDOWN: u16 = 24;
pub const MAX_HP: u8 = 3;
pub const ROUND_FRAMES: u32 = 60 * 30;
const INTERMISSION: u16 = 60;
/// 1/√2 în virgulă fixă (×256), pentru mișcarea pe diagonală.
const DIAG: i32 = 181;

/// Biții unei intrări (un octet pe jucător și cadru).
pub mod input {
    pub const UP: u8 = 1;
    pub const DOWN: u8 = 2;
    pub const LEFT: u8 = 4;
    pub const RIGHT: u8 = 8;
    pub const FIRE: u8 = 16;
    pub const DASH: u8 = 32;
}

/// Mutații ale regulilor (se pot combina).
pub mod muts {
    /// Proiectile mai rapide.
    pub const FAST_BULLETS: u8 = 1;
    /// Eschiva se reîncarcă de două ori mai repede.
    pub const QUICK_DASH: u8 = 2;
    /// Altă așezare a obstacolelor.
    pub const ALT_ARENA: u8 = 4;
    /// Cadență de foc mai mare.
    pub const RAPID_FIRE: u8 = 8;
    pub const ALL: u8 = 15;
    pub const NAMES: [&str; 4] = [
        "proiectile rapide",
        "eschivă rapidă",
        "arenă schimbată",
        "foc rapid",
    ];
}

/// Evenimentele ultimului cadru (nu fac parte din suma de control).
pub mod event {
    pub const HIT_A: u8 = 1;
    pub const HIT_B: u8 = 2;
    pub const DODGE_A: u8 = 4;
    pub const DODGE_B: u8 = 8;
    pub const SHOT_A: u8 = 16;
    pub const SHOT_B: u8 = 32;
    pub const ROUND_END: u8 = 64;
}

/// Obstacole fixe: (x0, y0, x1, y1).
pub const OBSTACLES: [(i32, i32, i32, i32); 3] = [
    (7_000, 3_500, 9_000, 5_500),
    (3_500, 1_500, 4_300, 3_000),
    (11_700, 6_000, 12_500, 7_500),
];
const OBSTACLES_ALT: [(i32, i32, i32, i32); 3] = [
    (7_400, 4_100, 8_600, 4_900),
    (5_000, 1_000, 5_800, 4_000),
    (10_200, 5_000, 11_000, 8_000),
];

/// Obstacolele active pentru un set de mutații.
pub fn obstacles(m: u8) -> &'static [(i32, i32, i32, i32); 3] {
    if m & muts::ALT_ARENA != 0 {
        &OBSTACLES_ALT
    } else {
        &OBSTACLES
    }
}

/// Poziții de start simetrice; se alege una pe rundă.
const SPAWNS: [((i32, i32), (i32, i32)); 4] = [
    ((1_500, 4_500), (14_500, 4_500)),
    ((1_500, 1_200), (14_500, 7_800)),
    ((1_500, 7_800), (14_500, 1_200)),
    ((5_500, 4_500), (10_500, 4_500)),
];

/// Regulile unui meci, fixate la început și trecute în replay.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    /// Viața de start a fiecărui jucător (1–3): handicapul transparent.
    pub hp: [u8; 2],
    /// Învinsul rundei alege, în pauză, o mutație a regulilor.
    pub draft: bool,
    /// Mutațiile active de la început.
    pub muts: u8,
    /// Avantajul egalului: rundele încheiate la egalitate merg la jucătorul A (1) sau B (2); 0 = nimeni.
    pub odds: u8,
}

impl Default for Rules {
    fn default() -> Self {
        Rules {
            odds: 0,
            hp: [MAX_HP, MAX_HP],
            draft: false,
            muts: 0,
        }
    }
}

impl Rules {
    /// Codul compact al regulilor; 0 = regulile standard.
    pub fn code(self) -> u16 {
        let h = |x: u8| (MAX_HP - x.clamp(1, MAX_HP)) as u16;
        h(self.hp[0])
            | h(self.hp[1]) << 2
            | (self.draft as u16) << 4
            | ((self.muts & muts::ALL) as u16) << 5
            | (self.odds.min(2) as u16) << 9
    }

    pub fn from_code(c: u16) -> Rules {
        let h = |v: u16| MAX_HP - (v & 3).min(2) as u8;
        Rules {
            hp: [h(c), h(c >> 2)],
            draft: c & 16 != 0,
            muts: (c >> 5) as u8 & muts::ALL,
            odds: ((c >> 9) & 3).min(2) as u8,
        }
    }

    /// Descriere pe scurt, pentru afișaj și jurnal.
    pub fn describe(self) -> String {
        let mut parts = Vec::new();
        if self.hp != [MAX_HP, MAX_HP] {
            parts.push(format!("handicap: viață {}–{}", self.hp[0], self.hp[1]));
        }
        if self.draft {
            parts.push("draft de reguli".to_string());
        }
        for (i, n) in muts::NAMES.iter().enumerate() {
            if self.muts & (1 << i) != 0 {
                parts.push(n.to_string());
            }
        }
        if self.odds > 0 {
            parts.push(format!(
                "egalul rundei merge la {}",
                if self.odds == 1 { "A" } else { "B" }
            ));
        }
        if parts.is_empty() {
            "reguli standard".to_string()
        } else {
            parts.join(", ")
        }
    }
}

/// Handicapul recomandat din diferența de rating: (viața favoritului, viața celuilalt).
/// Tabel public: sub 100 de puncte niciun handicap; de la 100, favoritul pornește
/// cu 2 puncte de viață; de la 250, cu unul singur.
pub fn handicap_for(rating_diff: f64) -> (u8, u8) {
    let d = rating_diff.abs();
    if d >= 250.0 {
        (1, MAX_HP)
    } else if d >= 100.0 {
        (2, MAX_HP)
    } else {
        (MAX_HP, MAX_HP)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Player {
    pub x: i32,
    pub y: i32,
    pub fx: i8,
    pub fy: i8,
    pub hp: u8,
    pub fire_cd: u16,
    pub dash_cd: u16,
    pub dash_t: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bullet {
    pub x: i32,
    pub y: i32,
    pub dx: i8,
    pub dy: i8,
    pub owner: u8,
    pub ttl: u16,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Duel {
    pub frame: u32,
    pub players: [Player; 2],
    pub bullets: Vec<Bullet>,
    pub score: [u8; 2],
    pub rounds_played: u8,
    pub round_frame: u32,
    /// Cadre rămase din pauza dintre runde (0 = se joacă).
    pub intermission: u16,
    pub target: u8,
    pub max_rounds: u8,
    pub rng: u64,
    pub over: bool,
    pub rules: Rules,
    /// Mutațiile active acum.
    pub muts: u8,
    /// Cine alege mutația în pauza curentă (2 = nimeni).
    pub picker: u8,
    /// Ultima direcție apăsată de cel care alege.
    pub pick: u8,
    /// Evenimentele cadrului tocmai simulat (vezi `event`).
    pub events: u8,
}

/// Amestecă sămânța (pasul public „splitmix64”), ca semințe apropiate să dea
/// meciuri diferite. Un xorshift nu are voie să pornească din 0.
fn mix_seed(seed: u64) -> u64 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    if z == 0 {
        0x9E37_79B9_7F4A_7C15
    } else {
        z
    }
}

/// Un cerc de rază `r` în (x, y) iese din arenă sau atinge un obstacol?
pub fn blocked(x: i32, y: i32, r: i32, m: u8) -> bool {
    if x - r < 0 || y - r < 0 || x + r > ARENA_W || y + r > ARENA_H {
        return true;
    }
    obstacles(m)
        .iter()
        .any(|&(x0, y0, x1, y1)| x + r > x0 && x - r < x1 && y + r > y0 && y - r < y1)
}

impl Duel {
    /// `target` = runde necesare pentru victorie (1..=50), cu regulile standard.
    pub fn new(seed: u64, target: u8) -> Self {
        Self::with_rules(seed, target, Rules::default())
    }

    pub fn with_rules(seed: u64, target: u8, rules: Rules) -> Self {
        let target = target.clamp(1, 50);
        let rules = Rules::from_code(rules.code());
        let mut d = Duel {
            frame: 0,
            players: [Player {
                x: 0,
                y: 0,
                fx: 1,
                fy: 0,
                hp: MAX_HP,
                fire_cd: 0,
                dash_cd: 0,
                dash_t: 0,
            }; 2],
            bullets: Vec::new(),
            score: [0, 0],
            rounds_played: 0,
            round_frame: 0,
            intermission: 0,
            target,
            max_rounds: target.saturating_mul(4).saturating_add(1),
            rng: mix_seed(seed),
            over: false,
            rules,
            muts: rules.muts,
            picker: 2,
            pick: 0,
            events: 0,
        };
        d.spawn();
        d
    }

    fn next_rand(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }

    fn spawn(&mut self) {
        let k = (self.next_rand() % SPAWNS.len() as u64) as usize;
        let flip = self.next_rand() & 1 == 1;
        let (a, b) = SPAWNS[k];
        let (a, b) = if flip { (b, a) } else { (a, b) };
        for (i, pos) in [a, b].into_iter().enumerate() {
            let other = if i == 0 { b } else { a };
            self.players[i] = Player {
                x: pos.0,
                y: pos.1,
                fx: if other.0 >= pos.0 { 1 } else { -1 },
                fy: 0,
                hp: self.rules.hp[i],
                fire_cd: FIRE_COOLDOWN,
                dash_cd: 0,
                dash_t: 0,
            };
        }
        self.bullets.clear();
        self.round_frame = 0;
    }

    fn end_round(&mut self, winner: Option<usize>) {
        self.events |= event::ROUND_END;
        // Avantajul egalului (licitația de handicap): runda egală are totuși un câștigător.
        let winner = winner.or(match self.rules.odds {
            1 => Some(0),
            2 => Some(1),
            _ => None,
        });
        if let Some(w) = winner {
            self.score[w] += 1;
        }
        self.rounds_played += 1;
        if self.score.iter().any(|&s| s >= self.target) || self.rounds_played >= self.max_rounds {
            self.over = true;
        } else {
            self.intermission = INTERMISSION;
            // La draft, învinsul rundei alege mutația următoare.
            self.picker = match winner {
                Some(w) if self.rules.draft => 1 - w as u8,
                _ => 2,
            };
            self.pick = 0;
        }
    }

    /// Câștigătorul meciului, dacă s-a încheiat și nu e egal.
    pub fn winner(&self) -> Option<usize> {
        if !self.over || self.score[0] == self.score[1] {
            None
        } else if self.score[0] > self.score[1] {
            Some(0)
        } else {
            Some(1)
        }
    }

    fn step_player(&mut self, i: usize, inp: u8) {
        let m = self.muts;
        let dash_cd = if m & muts::QUICK_DASH != 0 {
            DASH_COOLDOWN / 2
        } else {
            DASH_COOLDOWN
        };
        let fire_cd = if m & muts::RAPID_FIRE != 0 {
            14
        } else {
            FIRE_COOLDOWN
        };
        let p = &mut self.players[i];
        let dx = (inp & input::RIGHT != 0) as i32 - (inp & input::LEFT != 0) as i32;
        let dy = (inp & input::DOWN != 0) as i32 - (inp & input::UP != 0) as i32;
        p.fire_cd = p.fire_cd.saturating_sub(1);
        p.dash_cd = p.dash_cd.saturating_sub(1);
        if dx != 0 || dy != 0 {
            p.fx = dx as i8;
            p.fy = dy as i8;
            if inp & input::DASH != 0 && p.dash_cd == 0 {
                p.dash_t = DASH_FRAMES;
                p.dash_cd = dash_cd;
            }
        }
        let moving = dx != 0 || dy != 0 || p.dash_t > 0;
        if moving {
            let (mx, my) = if dx != 0 || dy != 0 {
                (dx, dy)
            } else {
                (p.fx as i32, p.fy as i32)
            };
            let mut v = if p.dash_t > 0 { DASH_SPEED } else { SPEED };
            if mx != 0 && my != 0 {
                v = v * DIAG / 256;
            }
            // Axele se rezolvă separat, ca jucătorul să alunece de-a lungul pereților.
            if !blocked(p.x + mx * v, p.y, PLAYER_R, m) {
                p.x += mx * v;
            }
            if !blocked(p.x, p.y + my * v, PLAYER_R, m) {
                p.y += my * v;
            }
        }
        p.dash_t = p.dash_t.saturating_sub(1);
        if inp & input::FIRE != 0 && p.fire_cd == 0 {
            p.fire_cd = fire_cd;
            let (fx, fy) = (p.fx, p.fy);
            let b = Bullet {
                x: p.x + fx as i32 * (PLAYER_R + BULLET_R),
                y: p.y + fy as i32 * (PLAYER_R + BULLET_R),
                dx: fx,
                dy: fy,
                owner: i as u8,
                ttl: BULLET_TTL,
            };
            self.bullets.push(b);
            self.events |= if i == 0 { event::SHOT_A } else { event::SHOT_B };
        }
    }

    fn step_bullets(&mut self) {
        let mut hits = [0u8; 2];
        let mut dodges = [false; 2];
        let players = self.players;
        let m = self.muts;
        let speed = if m & muts::FAST_BULLETS != 0 {
            320
        } else {
            BULLET_SPEED
        };
        self.bullets.retain_mut(|b| {
            let mut v = speed;
            if b.dx != 0 && b.dy != 0 {
                v = v * DIAG / 256;
            }
            b.x += b.dx as i32 * v;
            b.y += b.dy as i32 * v;
            b.ttl -= 1;
            if b.ttl == 0 || blocked(b.x, b.y, BULLET_R, m) {
                return false;
            }
            let t = 1 - b.owner as usize;
            let (ex, ey) = ((b.x - players[t].x) as i64, (b.y - players[t].y) as i64);
            let reach = (PLAYER_R + BULLET_R) as i64;
            if ex * ex + ey * ey <= reach * reach {
                // În timpul eschivei jucătorul nu poate fi lovit, dar proiectilul trece mai departe.
                if players[t].dash_t > 0 {
                    dodges[t] = true;
                    return true;
                }
                hits[t] += 1;
                return false;
            }
            true
        });
        for (t, &h) in hits.iter().enumerate() {
            if h > 0 {
                self.players[t].hp = self.players[t].hp.saturating_sub(h);
                self.events |= if t == 0 { event::HIT_A } else { event::HIT_B };
            }
            if dodges[t] {
                self.events |= if t == 0 {
                    event::DODGE_A
                } else {
                    event::DODGE_B
                };
            }
        }
    }

    /// Octeții stării, în ordine fixă (pentru suma de control).
    fn hash_into(&self, h: &mut u64) {
        let mut put = |v: u64| {
            for b in v.to_le_bytes() {
                *h ^= b as u64;
                *h = h.wrapping_mul(0x0000_0100_0000_01B3);
            }
        };
        put(self.frame as u64);
        for p in &self.players {
            put(p.x as u32 as u64);
            put(p.y as u32 as u64);
            put(p.fx as u8 as u64 | (p.fy as u8 as u64) << 8 | (p.hp as u64) << 16);
            put(p.fire_cd as u64 | (p.dash_cd as u64) << 16 | (p.dash_t as u64) << 32);
        }
        put(self.bullets.len() as u64);
        for b in &self.bullets {
            put(b.x as u32 as u64);
            put(b.y as u32 as u64);
            put(b.dx as u8 as u64
                | (b.dy as u8 as u64) << 8
                | (b.owner as u64) << 16
                | (b.ttl as u64) << 24);
        }
        put(self.score[0] as u64
            | (self.score[1] as u64) << 8
            | (self.rounds_played as u64) << 16
            | (self.over as u64) << 24);
        put(self.round_frame as u64 | (self.intermission as u64) << 32);
        put(self.rng);
        // Regulile standard nu adaugă nimic, ca replay-urile vechi să rămână valabile.
        if self.rules.code() != 0 {
            put(self.rules.code() as u64
                | (self.muts as u64) << 16
                | (self.picker as u64) << 24
                | (self.pick as u64) << 32);
        }
    }
}

impl Game for Duel {
    fn step(&mut self, inputs: [u8; 2]) {
        if self.over {
            return;
        }
        self.events = 0;
        self.frame += 1;
        if self.intermission > 0 {
            if self.picker < 2 {
                let dir = inputs[self.picker as usize] & 0x0F;
                if dir != 0 {
                    self.pick = dir;
                }
            }
            self.intermission -= 1;
            if self.intermission == 0 {
                if self.picker < 2 && self.pick != 0 {
                    let bit = if self.pick & input::UP != 0 {
                        muts::FAST_BULLETS
                    } else if self.pick & input::RIGHT != 0 {
                        muts::QUICK_DASH
                    } else if self.pick & input::DOWN != 0 {
                        muts::ALT_ARENA
                    } else {
                        muts::RAPID_FIRE
                    };
                    self.muts ^= bit;
                }
                self.picker = 2;
                self.pick = 0;
                self.spawn();
            }
            return;
        }
        self.round_frame += 1;
        self.step_player(0, inputs[0]);
        self.step_player(1, inputs[1]);
        self.step_bullets();
        let dead = [self.players[0].hp == 0, self.players[1].hp == 0];
        if dead[0] || dead[1] {
            self.end_round(match dead {
                [true, true] => None,
                [true, false] => Some(1),
                _ => Some(0),
            });
        } else if self.round_frame >= ROUND_FRAMES {
            let (a, b) = (self.players[0].hp, self.players[1].hp);
            self.end_round(if a > b {
                Some(0)
            } else if b > a {
                Some(1)
            } else {
                None
            });
        }
    }

    /// FNV-1a pe 64 de biți peste întreaga stare.
    fn checksum(&self) -> u64 {
        let mut h = 0xCBF2_9CE4_8422_2325u64;
        self.hash_into(&mut h);
        h
    }

    fn finished(&self) -> bool {
        self.over
    }
}

/// Redare ASCII a unui cadru (pentru terminal).
pub fn render_ascii(d: &Duel, cols: usize, rows: usize) -> String {
    let mut grid = vec![vec![b' '; cols]; rows];
    let cell = |x: i32, y: i32| {
        let c = ((x.clamp(0, ARENA_W - 1) as i64 * cols as i64) / ARENA_W as i64) as usize;
        let r = ((y.clamp(0, ARENA_H - 1) as i64 * rows as i64) / ARENA_H as i64) as usize;
        (r.min(rows - 1), c.min(cols - 1))
    };
    for &(x0, y0, x1, y1) in obstacles(d.muts) {
        let (r0, c0) = cell(x0, y0);
        let (r1, c1) = cell(x1 - 1, y1 - 1);
        for row in grid.iter_mut().take(r1 + 1).skip(r0) {
            for ch in row.iter_mut().take(c1 + 1).skip(c0) {
                *ch = b'#';
            }
        }
    }
    for b in &d.bullets {
        let (r, c) = cell(b.x, b.y);
        grid[r][c] = b'*';
    }
    for (i, p) in d.players.iter().enumerate() {
        let (r, c) = cell(p.x, p.y);
        grid[r][c] = if i == 0 { b'A' } else { b'B' };
    }
    let mut out = format!("+{}+\n", "-".repeat(cols));
    for row in grid {
        out.push('|');
        out.push_str(&String::from_utf8_lossy(&row));
        out.push_str("|\n");
    }
    out.push_str(&format!("+{}+\n", "-".repeat(cols)));
    out.push_str(&format!(
        "cadru {} · scor {}–{} · viață A {} / B {}{}\n",
        d.frame,
        d.score[0],
        d.score[1],
        d.players[0].hp,
        d.players[1].hp,
        if d.over { " · încheiat" } else { "" }
    ));
    out
}
