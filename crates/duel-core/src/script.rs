//! Un limbaj mic pentru boți scriși de participanți (liga de boți).
//!
//! Un script este o listă de reguli, evaluate de sus în jos la fiecare cadru;
//! prima regulă a cărei condiție e adevărată dă acțiunile:
//!
//! ```text
//! # ferește-te, apoi trage
//! când pericol și eschiva == 0 : lateral eschiva
//! când zid : ocol
//! când aliniat și foc == 0 : spre foc
//! când dist > 4000 : spre
//! altfel : lateral
//! ```
//!
//! După acțiuni, o regulă poate schimba una dintre cele patru celule de memorie
//! `m0`–`m3`, păstrate de la un cadru la altul: `când pericol : lateral ; m0 = m0 + 1`.
//!
//! Limbajul nu are bucle, memoria are patru numere, iar mărimea unui script e
//! limitată, deci fiecare bot face un număr mărginit de pași pe cadru și este determinist.
//! Diacriticele sunt opționale (`când` = `cand`, `și` = `si`).

use crate::bot::{aim, dir_bits, line_blocked, threat};
use crate::game::{input, Duel};

pub const MAX_SOURCE: usize = 8 * 1024;
pub const MAX_RULES: usize = 64;
const MAX_NODES: usize = 400;

#[derive(Clone, Debug, PartialEq)]
enum Expr {
    Num(i64),
    Var(Var),
    Neg(Box<Expr>),
    Not(Box<Expr>),
    Bin(Op, Box<Expr>, Box<Expr>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Op {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Var {
    Dx,
    Dy,
    Dist,
    Hp,
    EnemyHp,
    FireCd,
    DashCd,
    EnemyDash,
    Threat,
    Aligned,
    Wall,
    Frame,
    RoundFrame,
    Me,
    X,
    Y,
    Score,
    EnemyScore,
    Mem(u8),
}

const VARS: [(&str, Var, &str); 18] = [
    (
        "dx",
        Var::Dx,
        "distanța pe orizontală până la adversar (pozitiv = e la dreapta)",
    ),
    (
        "dy",
        Var::Dy,
        "distanța pe verticală până la adversar (pozitiv = e mai jos)",
    ),
    (
        "dist",
        Var::Dist,
        "distanța până la adversar (cea mai mare dintre |dx| și |dy|)",
    ),
    ("viata", Var::Hp, "punctele mele de viață"),
    (
        "viata_adv",
        Var::EnemyHp,
        "punctele de viață ale adversarului",
    ),
    (
        "foc",
        Var::FireCd,
        "cadre până pot trage din nou (0 = pot trage)",
    ),
    (
        "eschiva",
        Var::DashCd,
        "cadre până pot face eschivă (0 = pot)",
    ),
    (
        "eschiva_adv",
        Var::EnemyDash,
        "cadre până poate adversarul să facă eschivă",
    ),
    (
        "pericol",
        Var::Threat,
        "1 dacă un proiectil inamic e aproape",
    ),
    (
        "aliniat",
        Var::Aligned,
        "1 dacă adversarul e exact pe una dintre cele 8 direcții de tragere",
    ),
    (
        "zid",
        Var::Wall,
        "1 dacă un obstacol stă între mine și adversar",
    ),
    (
        "cadru",
        Var::Frame,
        "numărul cadrului de la începutul meciului",
    ),
    ("timp", Var::RoundFrame, "cadre trecute din runda curentă"),
    ("eu", Var::Me, "0 dacă sunt jucătorul A, 1 dacă sunt B"),
    ("x", Var::X, "poziția mea pe orizontală (0–16000)"),
    ("y", Var::Y, "poziția mea pe verticală (0–9000)"),
    ("scor", Var::Score, "rundele mele câștigate"),
    ("scor_adv", Var::EnemyScore, "rundele câștigate de adversar"),
];

#[derive(Clone, Copy, Debug, PartialEq)]
enum Act {
    Bits(u8),
    Toward,
    Away,
    Side,
    Side2,
    Around,
}

const ACTS: [(&str, Act, &str); 11] = [
    ("sus", Act::Bits(input::UP), "mergi în sus"),
    ("jos", Act::Bits(input::DOWN), "mergi în jos"),
    ("stanga", Act::Bits(input::LEFT), "mergi la stânga"),
    ("dreapta", Act::Bits(input::RIGHT), "mergi la dreapta"),
    (
        "foc",
        Act::Bits(input::FIRE),
        "trage în direcția în care privești",
    ),
    (
        "eschiva",
        Act::Bits(input::DASH),
        "eschivă în direcția de mers",
    ),
    ("spre", Act::Toward, "mergi spre adversar"),
    ("fuga", Act::Away, "îndepărtează-te de adversar"),
    (
        "lateral",
        Act::Side,
        "mergi perpendicular pe direcția spre adversar (sau pe proiectil, la pericol)",
    ),
    (
        "lateral2",
        Act::Side2,
        "ca `lateral`, dar pe partea cealaltă",
    ),
    ("ocol", Act::Around, "ocolește obstacolul dintre voi"),
];

/// Documentația limbajului, generată din tabelele de mai sus.
pub fn reference() -> String {
    let mut s = String::from("Variabile:\n");
    for (n, _, d) in VARS {
        s.push_str(&format!("  {n:<12} {d}\n"));
    }
    s.push_str("Acțiuni (se pot combina, despărțite prin spațiu):\n");
    for (n, _, d) in ACTS {
        s.push_str(&format!("  {n:<12} {d}\n"));
    }
    s.push_str("Operatori: + - * / %  < <= > >= == !=  și sau nu  ( )\n");
    s.push_str("Memorie: m0, m1, m2, m3 (pornesc de la 0 la fiecare meci). După acțiuni, „; m0 = expresie”.\n");
    s.push_str(
        "  Exemplu: când pericol : lateral ; m0 = m0 + 1   (numără cadrele petrecute în pericol)\n",
    );
    s
}

#[derive(Clone, Debug, PartialEq)]
struct Rule {
    cond: Option<Expr>,
    acts: Vec<Act>,
    /// Atribuiri în memorie: (celula, expresia), aplicate când regula e aleasă.
    sets: Vec<(u8, Expr)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Script {
    rules: Vec<Rule>,
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(i64),
    Id(String),
    Sym(&'static str),
}

/// Litere mici, fără diacritice.
fn fold(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'ă' | 'â' => 'a',
            'î' => 'i',
            'ș' | 'ş' => 's',
            'ț' | 'ţ' => 't',
            c => c,
        })
        .collect()
}

fn tokenize(s: &str) -> Result<Vec<Tok>, String> {
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch.is_ascii_digit() {
            let mut v: i64 = 0;
            while i < c.len() && c[i].is_ascii_digit() {
                v = v
                    .saturating_mul(10)
                    .saturating_add(c[i] as i64 - '0' as i64);
                i += 1;
            }
            if v > 1_000_000_000 {
                return Err("număr prea mare".into());
            }
            out.push(Tok::Num(v));
        } else if ch.is_ascii_alphabetic() || ch == '_' {
            let st = i;
            while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == '_') {
                i += 1;
            }
            out.push(Tok::Id(c[st..i].iter().collect()));
        } else {
            let two: String = c[i..(i + 2).min(c.len())].iter().collect();
            let sym = ["<=", ">=", "==", "!="].into_iter().find(|s| *s == two);
            if let Some(s) = sym {
                out.push(Tok::Sym(s));
                i += 2;
            } else {
                let one = ["+", "-", "*", "/", "%", "<", ">", "(", ")"]
                    .into_iter()
                    .find(|s| s.starts_with(ch));
                match one {
                    Some(s) => out.push(Tok::Sym(s)),
                    None => return Err(format!("caracter neașteptat „{ch}”")),
                }
                i += 1;
            }
        }
    }
    Ok(out)
}

/// `m0`–`m3` → indicele celulei de memorie.
fn mem_cell(name: &str) -> Option<u8> {
    match name {
        "m0" => Some(0),
        "m1" => Some(1),
        "m2" => Some(2),
        "m3" => Some(3),
        _ => None,
    }
}

struct Parser<'a> {
    t: &'a [Tok],
    i: usize,
    nodes: &'a mut usize,
}

impl Parser<'_> {
    fn node(&mut self) -> Result<(), String> {
        *self.nodes += 1;
        if *self.nodes > MAX_NODES {
            Err("script prea complex".into())
        } else {
            Ok(())
        }
    }
    fn sym(&mut self, s: &str) -> bool {
        if matches!(self.t.get(self.i), Some(Tok::Sym(x)) if *x == s) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn word(&mut self, w: &str) -> bool {
        if matches!(self.t.get(self.i), Some(Tok::Id(x)) if x == w) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn bin(&mut self, op: Op, a: Expr, b: Expr) -> Result<Expr, String> {
        self.node()?;
        Ok(Expr::Bin(op, Box::new(a), Box::new(b)))
    }
    fn or(&mut self) -> Result<Expr, String> {
        let mut e = self.and()?;
        while self.word("sau") {
            let r = self.and()?;
            e = self.bin(Op::Or, e, r)?;
        }
        Ok(e)
    }
    fn and(&mut self) -> Result<Expr, String> {
        let mut e = self.not()?;
        while self.word("si") {
            let r = self.not()?;
            e = self.bin(Op::And, e, r)?;
        }
        Ok(e)
    }
    fn not(&mut self) -> Result<Expr, String> {
        if self.word("nu") {
            self.node()?;
            return Ok(Expr::Not(Box::new(self.not()?)));
        }
        self.cmp()
    }
    fn cmp(&mut self) -> Result<Expr, String> {
        let e = self.sum()?;
        for (s, op) in [
            ("<=", Op::Le),
            (">=", Op::Ge),
            ("==", Op::Eq),
            ("!=", Op::Ne),
            ("<", Op::Lt),
            (">", Op::Gt),
        ] {
            if self.sym(s) {
                let r = self.sum()?;
                return self.bin(op, e, r);
            }
        }
        Ok(e)
    }
    fn sum(&mut self) -> Result<Expr, String> {
        let mut e = self.term()?;
        loop {
            let op = if self.sym("+") {
                Op::Add
            } else if self.sym("-") {
                Op::Sub
            } else {
                return Ok(e);
            };
            let r = self.term()?;
            e = self.bin(op, e, r)?;
        }
    }
    fn term(&mut self) -> Result<Expr, String> {
        let mut e = self.factor()?;
        loop {
            let op = if self.sym("*") {
                Op::Mul
            } else if self.sym("/") {
                Op::Div
            } else if self.sym("%") {
                Op::Rem
            } else {
                return Ok(e);
            };
            let r = self.factor()?;
            e = self.bin(op, e, r)?;
        }
    }
    fn factor(&mut self) -> Result<Expr, String> {
        self.node()?;
        if self.sym("-") {
            return Ok(Expr::Neg(Box::new(self.factor()?)));
        }
        if self.sym("(") {
            let e = self.or()?;
            if !self.sym(")") {
                return Err("lipsește „)”".into());
            }
            return Ok(e);
        }
        match self.t.get(self.i).cloned() {
            Some(Tok::Num(v)) => {
                self.i += 1;
                Ok(Expr::Num(v))
            }
            Some(Tok::Id(name)) => {
                self.i += 1;
                if let Some(k) = mem_cell(&name) {
                    return Ok(Expr::Var(Var::Mem(k)));
                }
                VARS.iter()
                    .find(|(n, _, _)| *n == name)
                    .map(|(_, v, _)| Expr::Var(*v))
                    .ok_or_else(|| format!("variabilă necunoscută „{name}”"))
            }
            _ => Err("condiție incompletă".into()),
        }
    }
}

impl Script {
    /// Compilează un script; eroarea spune linia și cauza.
    pub fn parse(src: &str) -> Result<Script, String> {
        if src.len() > MAX_SOURCE {
            return Err(format!("Script prea lung (maximum {MAX_SOURCE} octeți)."));
        }
        let mut rules = Vec::new();
        let mut nodes = 0usize;
        for (ln, raw) in src.lines().enumerate() {
            let err = |m: String| format!("Linia {}: {m}.", ln + 1);
            let line = fold(raw.split('#').next().unwrap_or(""));
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let (head, tail) = line
                .split_once(':')
                .ok_or_else(|| err("lipsește „:” între condiție și acțiuni".into()))?;
            let head = head.trim();
            let cond = if head == "altfel" {
                None
            } else if let Some(c) = head.strip_prefix("cand ") {
                let toks = tokenize(c).map_err(&err)?;
                let mut p = Parser {
                    t: &toks,
                    i: 0,
                    nodes: &mut nodes,
                };
                let e = p.or().map_err(&err)?;
                if p.i != toks.len() {
                    return Err(err("condiție cu resturi neînțelese".into()));
                }
                Some(e)
            } else {
                return Err(err("o regulă începe cu „când” sau „altfel”".into()));
            };
            let mut parts = tail.split(';');
            let act_part = parts.next().unwrap_or("");
            let mut sets = Vec::new();
            for a in parts {
                let (cell, expr) = a.split_once('=').ok_or_else(|| {
                    err("după „;” urmează o atribuire, de exemplu m0 = m0 + 1".into())
                })?;
                // „==” la început ar însemna comparație, nu atribuire.
                if expr.starts_with('=') {
                    return Err(err("atribuirea se scrie cu un singur „=”".into()));
                }
                let k = mem_cell(cell.trim())
                    .ok_or_else(|| err("se pot schimba doar celulele m0, m1, m2 și m3".into()))?;
                let toks = tokenize(expr).map_err(&err)?;
                let mut p = Parser {
                    t: &toks,
                    i: 0,
                    nodes: &mut nodes,
                };
                let e = p.or().map_err(&err)?;
                if p.i != toks.len() {
                    return Err(err("atribuire cu resturi neînțelese".into()));
                }
                sets.push((k, e));
            }
            if sets.len() > 4 {
                return Err(err("prea multe atribuiri pe o regulă (maximum 4)".into()));
            }
            let mut acts = Vec::new();
            for w in act_part.split_whitespace() {
                let a = ACTS
                    .iter()
                    .find(|(n, _, _)| *n == w)
                    .ok_or_else(|| err(format!("acțiune necunoscută „{w}”")))?;
                acts.push(a.1);
            }
            if acts.len() > 6 {
                return Err(err("prea multe acțiuni pe o regulă (maximum 6)".into()));
            }
            rules.push(Rule { cond, acts, sets });
            if rules.len() > MAX_RULES {
                return Err(format!("Prea multe reguli (maximum {MAX_RULES})."));
            }
        }
        if rules.is_empty() {
            return Err("Scriptul nu are nicio regulă.".into());
        }
        Ok(Script { rules })
    }

    /// Intrarea botului pentru jucătorul `me`, fără memorie (celulele sunt zero).
    pub fn input(&self, d: &Duel, me: usize) -> u8 {
        self.input_mem(d, me, &mut [0; 4])
    }

    /// Intrarea botului, cu memoria lui: atribuirile regulii alese se aplică la final,
    /// toate calculate din valorile de dinainte.
    pub fn input_mem(&self, d: &Duel, me: usize, mem: &mut [i64; 4]) -> u8 {
        if d.over || d.intermission > 0 {
            return 0;
        }
        let env = Env::new(d, me, *mem);
        for r in &self.rules {
            let ok = match &r.cond {
                None => true,
                Some(e) => env.eval(e) != 0,
            };
            if ok {
                for (k, e) in &r.sets {
                    mem[*k as usize] = env.eval(e);
                }
                return env.act(&r.acts);
            }
        }
        0
    }
}

/// Un bot cu script și memorie proprie; memoria se golește la începutul fiecărui meci.
#[derive(Clone, Debug, PartialEq)]
pub struct ScriptBot {
    pub script: Script,
    mem: [i64; 4],
    last_frame: u32,
}

impl ScriptBot {
    pub fn new(script: Script) -> Self {
        ScriptBot {
            script,
            mem: [0; 4],
            last_frame: 0,
        }
    }

    pub fn input(&mut self, d: &Duel, me: usize) -> u8 {
        if d.frame < self.last_frame {
            self.mem = [0; 4];
        }
        self.last_frame = d.frame;
        self.script.input_mem(d, me, &mut self.mem)
    }
}

struct Env<'a> {
    d: &'a Duel,
    me: usize,
    aim: (i32, i32),
    threat: Option<(i32, i32)>,
    wall: bool,
    side: i32,
    mem: [i64; 4],
}

impl<'a> Env<'a> {
    fn new(d: &'a Duel, me: usize, mem: [i64; 4]) -> Self {
        let (p, o) = (d.players[me], d.players[1 - me]);
        Env {
            d,
            me,
            aim: aim(d, me),
            threat: threat(d, me),
            wall: line_blocked(p.x, p.y, o.x, o.y, d.muts),
            // Partea de ocolire se schimbă la fiecare două secunde, ca botul să nu rămână blocat.
            side: if (d.frame / 120).is_multiple_of(2) {
                1
            } else {
                -1
            },
            mem,
        }
    }

    fn var(&self, v: Var) -> i64 {
        let (p, o) = (self.d.players[self.me], self.d.players[1 - self.me]);
        let (dx, dy) = ((o.x - p.x) as i64, (o.y - p.y) as i64);
        match v {
            Var::Dx => dx,
            Var::Dy => dy,
            Var::Dist => dx.abs().max(dy.abs()),
            Var::Hp => p.hp as i64,
            Var::EnemyHp => o.hp as i64,
            Var::FireCd => p.fire_cd as i64,
            Var::DashCd => p.dash_cd as i64,
            Var::EnemyDash => o.dash_cd as i64,
            Var::Threat => self.threat.is_some() as i64,
            Var::Aligned => {
                (dx.abs() < 250 || dy.abs() < 250 || (dx.abs() - dy.abs()).abs() < 350) as i64
            }
            Var::Wall => self.wall as i64,
            Var::Frame => self.d.frame as i64,
            Var::RoundFrame => self.d.round_frame as i64,
            Var::Me => self.me as i64,
            Var::X => p.x as i64,
            Var::Y => p.y as i64,
            Var::Score => self.d.score[self.me] as i64,
            Var::EnemyScore => self.d.score[1 - self.me] as i64,
            Var::Mem(k) => self.mem[k as usize & 3],
        }
    }

    fn eval(&self, e: &Expr) -> i64 {
        match e {
            Expr::Num(v) => *v,
            Expr::Var(v) => self.var(*v),
            Expr::Neg(a) => self.eval(a).wrapping_neg(),
            Expr::Not(a) => (self.eval(a) == 0) as i64,
            Expr::Bin(op, a, b) => {
                let x = self.eval(a);
                // „și” / „sau” nu evaluează partea a doua dacă nu e nevoie.
                match op {
                    Op::And if x == 0 => return 0,
                    Op::Or if x != 0 => return 1,
                    _ => {}
                }
                let y = self.eval(b);
                match op {
                    Op::Add => x.wrapping_add(y),
                    Op::Sub => x.wrapping_sub(y),
                    Op::Mul => x.wrapping_mul(y),
                    // Împărțirea la zero dă 0, nu o eroare.
                    Op::Div => x.checked_div(y).unwrap_or(0),
                    Op::Rem => x.checked_rem(y).unwrap_or(0),
                    Op::Lt => (x < y) as i64,
                    Op::Le => (x <= y) as i64,
                    Op::Gt => (x > y) as i64,
                    Op::Ge => (x >= y) as i64,
                    Op::Eq => (x == y) as i64,
                    Op::Ne => (x != y) as i64,
                    Op::And | Op::Or => (y != 0) as i64,
                }
            }
        }
    }

    fn act(&self, acts: &[Act]) -> u8 {
        let (ax, ay) = self.aim;
        let mut out = 0u8;
        for a in acts {
            out |= match *a {
                Act::Bits(b) => b,
                Act::Toward => dir_bits(ax, ay),
                Act::Away => dir_bits(-ax, -ay),
                Act::Side | Act::Side2 => {
                    let s = if matches!(a, Act::Side) { 1 } else { -1 };
                    // La pericol, „lateral” înseamnă perpendicular pe proiectil.
                    let (bx, by) = self.threat.unwrap_or((ax, ay));
                    dir_bits(-by * s, bx * s)
                }
                Act::Around => dir_bits(
                    (-ay * self.side + ax).signum(),
                    (ax * self.side + ay).signum(),
                ),
            };
        }
        // Direcții opuse apăsate împreună se anulează.
        if out & (input::LEFT | input::RIGHT) == (input::LEFT | input::RIGHT) {
            out &= !(input::LEFT | input::RIGHT);
        }
        if out & (input::UP | input::DOWN) == (input::UP | input::DOWN) {
            out &= !(input::UP | input::DOWN);
        }
        out
    }
}

/// Un bot de exemplu, ca punct de plecare pentru participanți.
pub const EXAMPLE: &str = "# Bot de exemplu: ferește-te, ocolește, trage.\n\
când pericol și eschiva == 0 : lateral eschiva\n\
când pericol : lateral\n\
când zid : ocol\n\
când aliniat și foc == 0 : spre foc\n\
când dist > 4500 : spre\n\
când dist < 1500 : fuga\n\
când cadru % 120 < 60 : lateral\n\
altfel : lateral2\n";
