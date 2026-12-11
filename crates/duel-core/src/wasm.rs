//! Un interpretor WebAssembly mic, scris din specificația publică, pentru ca
//! boții .wasm să poată juca și în linia de comandă, nu doar în browser.
//!
//! Acoperă ce produce un compilator pentru un bot obișnuit: întregi pe 32 și 64
//! de biți, control structurat, apeluri (și indirecte), memorie, variabile
//! globale, operațiile de copiere și umplere a memoriei. Nu face aritmetică în
//! virgulă mobilă și nu acceptă importuri: un modul nu poate chema nimic din afară.
//! Fiecare apel are un buget de instrucțiuni, deci un bot nu poate bloca programul,
//! iar rezultatul este același pe orice mașină.
#![allow(clippy::needless_range_loop)]

use crate::game::{self, Duel};
use std::collections::HashMap;

const PAGE: usize = 65_536;
/// Memoria maximă a unui modul: 16 MB, ca în pagină.
pub const MAX_PAGES: usize = 256;
/// Bugetul de instrucțiuni pentru o decizie a botului.
pub const THINK_FUEL: u64 = 2_000_000;
/// Câți întregi primește botul cel mult (ca în pagină).
pub const VIEW_MAX: usize = 1024;
const MAX_DEPTH: u32 = 200;
const MAX_STACK: usize = 1 << 16;

struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Reader<'a> {
    fn byte(&mut self) -> Result<u8, String> {
        let v = *self.b.get(self.i).ok_or("modul trunchiat")?;
        self.i += 1;
        Ok(v)
    }
    fn u32(&mut self) -> Result<u32, String> {
        let (mut r, mut shift) = (0u64, 0);
        loop {
            let b = self.byte()?;
            r |= ((b & 0x7F) as u64) << shift;
            if b & 0x80 == 0 {
                break;
            }
            shift += 7;
            if shift > 35 {
                return Err("număr prea lung".into());
            }
        }
        Ok(r as u32)
    }
    fn i64(&mut self) -> Result<i64, String> {
        let (mut r, mut shift) = (0i64, 0u32);
        loop {
            let b = self.byte()?;
            r |= ((b & 0x7F) as i64) << shift;
            shift += 7;
            if b & 0x80 == 0 {
                if shift < 64 && b & 0x40 != 0 {
                    r |= -1i64 << shift;
                }
                break;
            }
            if shift > 70 {
                return Err("număr prea lung".into());
            }
        }
        Ok(r)
    }
    fn bytes(&mut self, n: usize) -> Result<&'a [u8], String> {
        let s = self.b.get(self.i..self.i + n).ok_or("modul trunchiat")?;
        self.i += n;
        Ok(s)
    }
    fn name(&mut self) -> Result<String, String> {
        let n = self.u32()? as usize;
        Ok(String::from_utf8_lossy(self.bytes(n)?).into_owned())
    }
}

struct Func {
    ty: usize,
    locals: usize,
    /// Partajat, ca o funcție recursivă să-și poată citi codul în fiecare apel.
    code: std::rc::Rc<Vec<u8>>,
    /// Pentru fiecare `block`/`loop`/`if` (după poziția opcodului): (poziția lui `else` sau 0, poziția lui `end`).
    ctrl: HashMap<usize, (usize, usize)>,
    /// De la `else` la `end`-ul aceluiași `if`.
    else_end: HashMap<usize, usize>,
}

/// Sare peste operanzii unei instrucțiuni; `op` a fost deja citit.
fn skip_immediates(r: &mut Reader, op: u8) -> Result<(), String> {
    match op {
        0x02..=0x04 => {
            r.i64()?;
        }
        0x0C | 0x0D | 0x10 | 0x20..=0x24 => {
            r.u32()?;
        }
        0x0E => {
            let n = r.u32()?;
            for _ in 0..=n {
                r.u32()?;
            }
        }
        0x11 => {
            r.u32()?;
            r.u32()?;
        }
        0x1C => {
            let n = r.u32()?;
            r.bytes(n as usize)?;
        }
        0x28..=0x3E => {
            r.u32()?;
            r.u32()?;
        }
        0x3F | 0x40 => {
            r.byte()?;
        }
        0x41 | 0x42 => {
            r.i64()?;
        }
        0x43 => {
            r.bytes(4)?;
        }
        0x44 => {
            r.bytes(8)?;
        }
        0xFC => match r.u32()? {
            0..=7 => {}
            8 | 10 | 12 | 14 => {
                r.u32()?;
                r.u32()?;
            }
            9 | 11 | 13 | 15..=17 => {
                r.u32()?;
            }
            _ => return Err("instrucțiune necunoscută".into()),
        },
        0x00 | 0x01 | 0x05 | 0x0B | 0x0F | 0x1A | 0x1B | 0x45..=0xC4 => {}
        _ => return Err(format!("instrucțiune nesuportată 0x{op:02x}")),
    }
    Ok(())
}

/// Hărțile de control ale unei funcții: blocurile și perechile else → end.
type Control = (HashMap<usize, (usize, usize)>, HashMap<usize, usize>);

fn analyse(code: &[u8]) -> Result<Control, String> {
    let mut r = Reader { b: code, i: 0 };
    let (mut ctrl, mut else_end) = (HashMap::new(), HashMap::new());
    let mut open: Vec<(usize, usize)> = Vec::new();
    while r.i < code.len() {
        let at = r.i;
        let op = r.byte()?;
        match op {
            0x02..=0x04 => open.push((at, 0)),
            0x05 => open.last_mut().ok_or("else fără if")?.1 = at,
            0x0B => {
                if let Some((start, els)) = open.pop() {
                    ctrl.insert(start, (els, at));
                    if els != 0 {
                        else_end.insert(els, at);
                    }
                } else if r.i != code.len() {
                    return Err("end în plus".into());
                }
            }
            _ => {}
        }
        skip_immediates(&mut r, op)?;
    }
    if !open.is_empty() {
        return Err("bloc neînchis".into());
    }
    Ok((ctrl, else_end))
}

struct Label {
    cont: usize,
    height: usize,
    arity: usize,
    is_loop: bool,
}

pub struct Instance {
    types: Vec<(usize, usize)>,
    funcs: Vec<Func>,
    pub mem: Vec<u8>,
    globals: Vec<u64>,
    table: Vec<Option<u32>>,
    exports: HashMap<String, (u8, u32)>,
    stack: Vec<u64>,
}

fn const_expr(r: &mut Reader, globals: &[u64]) -> Result<u64, String> {
    let v = match r.byte()? {
        0x41 => r.i64()? as u32 as u64,
        0x42 => r.i64()? as u64,
        0x23 => *globals.get(r.u32()? as usize).ok_or("global necunoscut")?,
        _ => return Err("expresie constantă nesuportată".into()),
    };
    if r.byte()? != 0x0B {
        return Err("expresie constantă nesuportată".into());
    }
    Ok(v)
}

impl Instance {
    pub fn load(bytes: &[u8]) -> Result<Instance, String> {
        if bytes.len() < 8 || &bytes[..4] != b"\0asm" || bytes[4..8] != [1, 0, 0, 0] {
            return Err("nu este un modul WebAssembly".into());
        }
        let mut r = Reader { b: bytes, i: 8 };
        let mut inst = Instance {
            types: Vec::new(),
            funcs: Vec::new(),
            mem: Vec::new(),
            globals: Vec::new(),
            table: Vec::new(),
            exports: HashMap::new(),
            stack: Vec::new(),
        };
        let mut func_types: Vec<usize> = Vec::new();
        while r.i < bytes.len() {
            let id = r.byte()?;
            let len = r.u32()? as usize;
            let mut s = Reader {
                b: r.bytes(len)?,
                i: 0,
            };
            match id {
                1 => {
                    for _ in 0..s.u32()? {
                        if s.byte()? != 0x60 {
                            return Err("tip necunoscut".into());
                        }
                        let p = s.u32()? as usize;
                        s.bytes(p)?;
                        let q = s.u32()? as usize;
                        s.bytes(q)?;
                        inst.types.push((p, q));
                    }
                }
                2 => {
                    if s.u32()? > 0 {
                        return Err(
                            "modulul cere importuri; un bot nu are voie să cheme nimic din afară"
                                .into(),
                        );
                    }
                }
                3 => {
                    for _ in 0..s.u32()? {
                        func_types.push(s.u32()? as usize);
                    }
                }
                4 => {
                    for _ in 0..s.u32()? {
                        s.byte()?;
                        let flags = s.byte()?;
                        let min = s.u32()? as usize;
                        if flags & 1 != 0 {
                            s.u32()?;
                        }
                        if min > 100_000 {
                            return Err("tabel prea mare".into());
                        }
                        inst.table = vec![None; min];
                    }
                }
                5 => {
                    for _ in 0..s.u32()? {
                        let flags = s.byte()?;
                        let min = s.u32()? as usize;
                        if flags & 1 != 0 {
                            s.u32()?;
                        }
                        if min > MAX_PAGES {
                            return Err("modulul cere prea multă memorie".into());
                        }
                        inst.mem = vec![0; min * PAGE];
                    }
                }
                6 => {
                    for _ in 0..s.u32()? {
                        s.byte()?;
                        s.byte()?;
                        let v = const_expr(&mut s, &inst.globals)?;
                        inst.globals.push(v);
                    }
                }
                7 => {
                    for _ in 0..s.u32()? {
                        let name = s.name()?;
                        let kind = s.byte()?;
                        let idx = s.u32()?;
                        inst.exports.insert(name, (kind, idx));
                    }
                }
                8 => return Err("modulul are o funcție de pornire; nu este acceptată".into()),
                9 => {
                    for _ in 0..s.u32()? {
                        if s.u32()? != 0 {
                            return Err("segment de tabel nesuportat".into());
                        }
                        let off = const_expr(&mut s, &inst.globals)? as usize;
                        for k in 0..s.u32()? as usize {
                            let f = s.u32()?;
                            *inst
                                .table
                                .get_mut(off + k)
                                .ok_or("segment de tabel în afara tabelului")? = Some(f);
                        }
                    }
                }
                10 => {
                    let n = s.u32()? as usize;
                    if n != func_types.len() {
                        return Err("numărul de funcții nu se potrivește".into());
                    }
                    for k in 0..n {
                        let size = s.u32()? as usize;
                        let mut b = Reader {
                            b: s.bytes(size)?,
                            i: 0,
                        };
                        let mut locals = 0usize;
                        for _ in 0..b.u32()? {
                            locals += b.u32()? as usize;
                            b.byte()?;
                        }
                        if locals > 10_000 {
                            return Err("prea multe variabile locale".into());
                        }
                        let code = b.b[b.i..].to_vec();
                        let (ctrl, else_end) = analyse(&code)?;
                        if func_types[k] >= inst.types.len() {
                            return Err("tip de funcție necunoscut".into());
                        }
                        inst.funcs.push(Func {
                            ty: func_types[k],
                            locals,
                            code: std::rc::Rc::new(code),
                            ctrl,
                            else_end,
                        });
                    }
                }
                11 => {
                    for _ in 0..s.u32()? {
                        match s.u32()? {
                            0 => {}
                            2 => {
                                s.u32()?;
                            }
                            // Segment pasiv: nu se copiază la încărcare.
                            1 => {
                                let n = s.u32()? as usize;
                                s.bytes(n)?;
                                continue;
                            }
                            _ => return Err("segment de date nesuportat".into()),
                        }
                        let off = const_expr(&mut s, &inst.globals)? as usize;
                        let n = s.u32()? as usize;
                        let data = s.bytes(n)?;
                        inst.mem
                            .get_mut(off..off + n)
                            .ok_or("date în afara memoriei")?
                            .copy_from_slice(data);
                    }
                }
                _ => {}
            }
        }
        if inst.funcs.len() != func_types.len() {
            return Err("modul fără cod".into());
        }
        Ok(inst)
    }

    /// Cheamă o funcție exportată. `fuel` scade cu fiecare instrucțiune executată.
    pub fn call(
        &mut self,
        name: &str,
        args: &[u64],
        fuel: &mut u64,
    ) -> Result<Option<u64>, String> {
        let &(kind, idx) = self
            .exports
            .get(name)
            .ok_or_else(|| format!("lipsește exportul „{name}”"))?;
        if kind != 0 {
            return Err(format!("„{name}” nu este o funcție"));
        }
        let (params, results) = self.types[self
            .funcs
            .get(idx as usize)
            .ok_or("funcție necunoscută")?
            .ty];
        if params != args.len() {
            return Err(format!("„{name}” așteaptă {params} argumente"));
        }
        self.stack.clear();
        self.stack.extend_from_slice(args);
        self.run(idx as usize, fuel, 0)?;
        Ok(if results > 0 {
            self.stack.last().copied()
        } else {
            None
        })
    }

    pub fn has_memory_export(&self) -> bool {
        matches!(self.exports.get("memory"), Some((2, _)))
    }

    fn pop(&mut self) -> Result<u64, String> {
        self.stack.pop().ok_or_else(|| "stivă goală".to_string())
    }

    fn addr(&mut self, r: &mut Reader, size: usize) -> Result<usize, String> {
        r.u32()?;
        let off = r.u32()? as u64;
        let base = self.pop()? as u32 as u64;
        let a = (base + off) as usize;
        if a + size > self.mem.len() {
            return Err("acces în afara memoriei".into());
        }
        Ok(a)
    }

    fn run(&mut self, f: usize, fuel: &mut u64, depth: u32) -> Result<(), String> {
        if depth > MAX_DEPTH {
            return Err("recursie prea adâncă".into());
        }
        let (params, results) = self.types[self.funcs[f].ty];
        if self.stack.len() < params {
            return Err("argumente lipsă".into());
        }
        let base = self.stack.len() - params;
        let mut locals: Vec<u64> = self.stack.split_off(base);
        locals.resize(params + self.funcs[f].locals, 0);
        // Codul se ține separat de restul stării, ca instrucțiunile să poată schimba memoria și stiva.
        let code = self.funcs[f].code.clone();
        self.exec(f, &code, &mut locals, base, results, fuel, depth)
    }

    #[allow(clippy::too_many_arguments)]
    fn exec(
        &mut self,
        f: usize,
        code: &[u8],
        locals: &mut [u64],
        base: usize,
        results: usize,
        fuel: &mut u64,
        depth: u32,
    ) -> Result<(), String> {
        let mut r = Reader { b: code, i: 0 };
        let mut labels: Vec<Label> = Vec::new();
        macro_rules! ret {
            () => {{
                let keep = self.stack.split_off(
                    self.stack
                        .len()
                        .checked_sub(results)
                        .ok_or("rezultat lipsă")?,
                );
                self.stack.truncate(base);
                self.stack.extend(keep);
                return Ok(());
            }};
        }
        macro_rules! branch {
            ($l:expr) => {{
                let l = $l as usize;
                if l >= labels.len() {
                    ret!();
                }
                let k = labels.len() - 1 - l;
                let (cont, height, arity, is_loop) = (
                    labels[k].cont,
                    labels[k].height,
                    labels[k].arity,
                    labels[k].is_loop,
                );
                let keep = self.stack.split_off(
                    self.stack
                        .len()
                        .checked_sub(arity)
                        .ok_or("valori lipsă la salt")?,
                );
                self.stack.truncate(height);
                self.stack.extend(keep);
                labels.truncate(if is_loop { k + 1 } else { k });
                r.i = cont;
            }};
        }
        macro_rules! bin32 {
            ($e:expr) => {{
                let b = self.pop()? as u32;
                let a = self.pop()? as u32;
                let op: fn(u32, u32) -> u32 = $e;
                self.stack.push(op(a, b) as u64);
            }};
        }
        macro_rules! bin64 {
            ($e:expr) => {{
                let b = self.pop()?;
                let a = self.pop()?;
                let op: fn(u64, u64) -> u64 = $e;
                self.stack.push(op(a, b));
            }};
        }
        loop {
            if *fuel == 0 {
                return Err("bugetul de instrucțiuni s-a terminat".into());
            }
            *fuel -= 1;
            if self.stack.len() > MAX_STACK {
                return Err("stivă prea mare".into());
            }
            let at = r.i;
            if at >= code.len() {
                ret!();
            }
            let op = r.byte()?;
            match op {
                0x00 => return Err("unreachable".into()),
                0x01 => {}
                0x02..=0x04 => {
                    let bt = r.i64()?;
                    let (p, q) = match bt {
                        -64 => (0, 0),
                        t if t < 0 => (0, 1),
                        t => *self.types.get(t as usize).ok_or("tip de bloc necunoscut")?,
                    };
                    let (els, end) = self.funcs[f].ctrl[&at];
                    if op == 0x04 {
                        let c = self.pop()? as u32;
                        let height = self.stack.len().checked_sub(p).ok_or("valori lipsă")?;
                        if c != 0 {
                            labels.push(Label {
                                cont: end + 1,
                                height,
                                arity: q,
                                is_loop: false,
                            });
                        } else if els != 0 {
                            labels.push(Label {
                                cont: end + 1,
                                height,
                                arity: q,
                                is_loop: false,
                            });
                            r.i = els + 1;
                        } else {
                            r.i = end + 1;
                        }
                    } else {
                        let height = self.stack.len().checked_sub(p).ok_or("valori lipsă")?;
                        if op == 0x03 {
                            labels.push(Label {
                                cont: r.i,
                                height,
                                arity: p,
                                is_loop: true,
                            });
                        } else {
                            labels.push(Label {
                                cont: end + 1,
                                height,
                                arity: q,
                                is_loop: false,
                            });
                        }
                    }
                }
                0x05 => {
                    // Capătul ramurii „atunci”: sari peste „altfel”.
                    labels.pop();
                    r.i = self.funcs[f].else_end[&at] + 1;
                }
                0x0B => {
                    if labels.pop().is_none() {
                        ret!();
                    }
                }
                0x0C => branch!(r.u32()?),
                0x0D => {
                    let l = r.u32()?;
                    if self.pop()? as u32 != 0 {
                        branch!(l);
                    }
                }
                0x0E => {
                    let n = r.u32()?;
                    let i = self.pop()? as u32;
                    let mut target = 0;
                    for k in 0..=n {
                        let l = r.u32()?;
                        if k == i.min(n) {
                            target = l;
                        }
                    }
                    branch!(target);
                }
                0x0F => ret!(),
                0x10 => {
                    let g = r.u32()? as usize;
                    if g >= self.funcs.len() {
                        return Err("apel către o funcție necunoscută".into());
                    }
                    self.run(g, fuel, depth + 1)?;
                }
                0x11 => {
                    let ty = r.u32()? as usize;
                    r.u32()?;
                    let i = self.pop()? as u32 as usize;
                    let g = self
                        .table
                        .get(i)
                        .copied()
                        .flatten()
                        .ok_or("apel indirect în afara tabelului")?
                        as usize;
                    if g >= self.funcs.len()
                        || self.types.get(ty) != Some(&self.types[self.funcs[g].ty])
                    {
                        return Err("apel indirect cu tip nepotrivit".into());
                    }
                    self.run(g, fuel, depth + 1)?;
                }
                0x1A => {
                    self.pop()?;
                }
                0x1B | 0x1C => {
                    if op == 0x1C {
                        let n = r.u32()?;
                        r.bytes(n as usize)?;
                    }
                    let c = self.pop()? as u32;
                    let b = self.pop()?;
                    let a = self.pop()?;
                    self.stack.push(if c != 0 { a } else { b });
                }
                0x20 => {
                    let i = r.u32()? as usize;
                    self.stack
                        .push(*locals.get(i).ok_or("variabilă locală necunoscută")?);
                }
                0x21 | 0x22 => {
                    let i = r.u32()? as usize;
                    let v = if op == 0x21 {
                        self.pop()?
                    } else {
                        *self.stack.last().ok_or("stivă goală")?
                    };
                    *locals.get_mut(i).ok_or("variabilă locală necunoscută")? = v;
                }
                0x23 => {
                    let i = r.u32()? as usize;
                    self.stack
                        .push(*self.globals.get(i).ok_or("global necunoscut")?);
                }
                0x24 => {
                    let i = r.u32()? as usize;
                    let v = self.pop()?;
                    *self.globals.get_mut(i).ok_or("global necunoscut")? = v;
                }
                0x28..=0x35 => {
                    // (octeți citiți, cu semn, rezultat pe 64 de biți)
                    let (size, signed, wide) = match op {
                        0x28 | 0x2A => (4, false, false),
                        0x29 | 0x2B => (8, false, true),
                        0x2C => (1, true, false),
                        0x2D => (1, false, false),
                        0x2E => (2, true, false),
                        0x2F => (2, false, false),
                        0x30 => (1, true, true),
                        0x31 => (1, false, true),
                        0x32 => (2, true, true),
                        0x33 => (2, false, true),
                        0x34 => (4, true, true),
                        _ => (4, false, true),
                    };
                    let a = self.addr(&mut r, size)?;
                    let mut raw = [0u8; 8];
                    raw[..size].copy_from_slice(&self.mem[a..a + size]);
                    let mut v = u64::from_le_bytes(raw);
                    if signed {
                        let sh = 64 - 8 * size as u32;
                        v = (((v << sh) as i64) >> sh) as u64;
                    }
                    self.stack.push(if wide { v } else { v as u32 as u64 });
                }
                0x36..=0x3E => {
                    let size = match op {
                        0x36 | 0x38 | 0x3E => 4,
                        0x37 | 0x39 => 8,
                        0x3A | 0x3C => 1,
                        _ => 2,
                    };
                    let v = self.pop()?;
                    let a = self.addr(&mut r, size)?;
                    self.mem[a..a + size].copy_from_slice(&v.to_le_bytes()[..size]);
                }
                0x3F => {
                    r.byte()?;
                    self.stack.push((self.mem.len() / PAGE) as u64);
                }
                0x40 => {
                    r.byte()?;
                    let add = self.pop()? as u32 as usize;
                    let old = self.mem.len() / PAGE;
                    if old + add > MAX_PAGES {
                        self.stack.push(u32::MAX as u64);
                    } else {
                        self.mem.resize((old + add) * PAGE, 0);
                        self.stack.push(old as u64);
                    }
                }
                0x41 => {
                    let v = r.i64()? as u32;
                    self.stack.push(v as u64);
                }
                0x42 => {
                    let v = r.i64()? as u64;
                    self.stack.push(v);
                }
                0x43 => {
                    let b = r.bytes(4)?;
                    self.stack
                        .push(u32::from_le_bytes(b.try_into().unwrap()) as u64);
                }
                0x44 => {
                    let b = r.bytes(8)?;
                    self.stack.push(u64::from_le_bytes(b.try_into().unwrap()));
                }
                0x45 => {
                    let a = self.pop()? as u32;
                    self.stack.push((a == 0) as u64);
                }
                0x46 => bin32!(|a, b| (a == b) as u32),
                0x47 => bin32!(|a, b| (a != b) as u32),
                0x48 => bin32!(|a, b| ((a as i32) < (b as i32)) as u32),
                0x49 => bin32!(|a, b| (a < b) as u32),
                0x4A => bin32!(|a, b| ((a as i32) > (b as i32)) as u32),
                0x4B => bin32!(|a, b| (a > b) as u32),
                0x4C => bin32!(|a, b| ((a as i32) <= (b as i32)) as u32),
                0x4D => bin32!(|a, b| (a <= b) as u32),
                0x4E => bin32!(|a, b| ((a as i32) >= (b as i32)) as u32),
                0x4F => bin32!(|a, b| (a >= b) as u32),
                0x50 => {
                    let a = self.pop()?;
                    self.stack.push((a == 0) as u64);
                }
                0x51 => bin64!(|a, b| (a == b) as u64),
                0x52 => bin64!(|a, b| (a != b) as u64),
                0x53 => bin64!(|a, b| ((a as i64) < (b as i64)) as u64),
                0x54 => bin64!(|a, b| (a < b) as u64),
                0x55 => bin64!(|a, b| ((a as i64) > (b as i64)) as u64),
                0x56 => bin64!(|a, b| (a > b) as u64),
                0x57 => bin64!(|a, b| ((a as i64) <= (b as i64)) as u64),
                0x58 => bin64!(|a, b| (a <= b) as u64),
                0x59 => bin64!(|a, b| ((a as i64) >= (b as i64)) as u64),
                0x5A => bin64!(|a, b| (a >= b) as u64),
                0x67 => {
                    let a = self.pop()? as u32;
                    self.stack.push(a.leading_zeros() as u64);
                }
                0x68 => {
                    let a = self.pop()? as u32;
                    self.stack.push(a.trailing_zeros() as u64);
                }
                0x69 => {
                    let a = self.pop()? as u32;
                    self.stack.push(a.count_ones() as u64);
                }
                0x6A => bin32!(|a, b| a.wrapping_add(b)),
                0x6B => bin32!(|a, b| a.wrapping_sub(b)),
                0x6C => bin32!(|a, b| a.wrapping_mul(b)),
                0x6D..=0x70 => {
                    let b = self.pop()? as u32;
                    let a = self.pop()? as u32;
                    if b == 0 {
                        return Err("împărțire la zero".into());
                    }
                    let v = match op {
                        0x6D => {
                            if a as i32 == i32::MIN && b as i32 == -1 {
                                return Err("depășire la împărțire".into());
                            }
                            (a as i32).wrapping_div(b as i32) as u32
                        }
                        0x6E => a / b,
                        0x6F => (a as i32).wrapping_rem(b as i32) as u32,
                        _ => a % b,
                    };
                    self.stack.push(v as u64);
                }
                0x71 => bin32!(|a, b| a & b),
                0x72 => bin32!(|a, b| a | b),
                0x73 => bin32!(|a, b| a ^ b),
                0x74 => bin32!(|a, b| a.wrapping_shl(b)),
                0x75 => bin32!(|a, b| (a as i32).wrapping_shr(b) as u32),
                0x76 => bin32!(|a, b| a.wrapping_shr(b)),
                0x77 => bin32!(|a, b| a.rotate_left(b & 31)),
                0x78 => bin32!(|a, b| a.rotate_right(b & 31)),
                0x79 => {
                    let a = self.pop()?;
                    self.stack.push(a.leading_zeros() as u64);
                }
                0x7A => {
                    let a = self.pop()?;
                    self.stack.push(a.trailing_zeros() as u64);
                }
                0x7B => {
                    let a = self.pop()?;
                    self.stack.push(a.count_ones() as u64);
                }
                0x7C => bin64!(|a, b| a.wrapping_add(b)),
                0x7D => bin64!(|a, b| a.wrapping_sub(b)),
                0x7E => bin64!(|a, b| a.wrapping_mul(b)),
                0x7F..=0x82 => {
                    let b = self.pop()?;
                    let a = self.pop()?;
                    if b == 0 {
                        return Err("împărțire la zero".into());
                    }
                    let v = match op {
                        0x7F => {
                            if a as i64 == i64::MIN && b as i64 == -1 {
                                return Err("depășire la împărțire".into());
                            }
                            (a as i64).wrapping_div(b as i64) as u64
                        }
                        0x80 => a / b,
                        0x81 => (a as i64).wrapping_rem(b as i64) as u64,
                        _ => a % b,
                    };
                    self.stack.push(v);
                }
                0x83 => bin64!(|a, b| a & b),
                0x84 => bin64!(|a, b| a | b),
                0x85 => bin64!(|a, b| a ^ b),
                0x86 => bin64!(|a, b| a.wrapping_shl(b as u32)),
                0x87 => bin64!(|a, b| (a as i64).wrapping_shr(b as u32) as u64),
                0x88 => bin64!(|a, b| a.wrapping_shr(b as u32)),
                0x89 => bin64!(|a, b| a.rotate_left((b & 63) as u32)),
                0x8A => bin64!(|a, b| a.rotate_right((b & 63) as u32)),
                0xA7 => {
                    let a = self.pop()?;
                    self.stack.push(a as u32 as u64);
                }
                0xAC => {
                    let a = self.pop()? as u32;
                    self.stack.push(a as i32 as i64 as u64);
                }
                0xAD => {
                    let a = self.pop()? as u32;
                    self.stack.push(a as u64);
                }
                0xC0 => {
                    let a = self.pop()?;
                    self.stack.push(a as i8 as i32 as u32 as u64);
                }
                0xC1 => {
                    let a = self.pop()?;
                    self.stack.push(a as i16 as i32 as u32 as u64);
                }
                0xC2 => {
                    let a = self.pop()?;
                    self.stack.push(a as i8 as i64 as u64);
                }
                0xC3 => {
                    let a = self.pop()?;
                    self.stack.push(a as i16 as i64 as u64);
                }
                0xC4 => {
                    let a = self.pop()?;
                    self.stack.push(a as i32 as i64 as u64);
                }
                0xFC => match r.u32()? {
                    10 => {
                        r.u32()?;
                        r.u32()?;
                        let n = self.pop()? as u32 as usize;
                        let src = self.pop()? as u32 as usize;
                        let dst = self.pop()? as u32 as usize;
                        if src + n > self.mem.len() || dst + n > self.mem.len() {
                            return Err("copiere în afara memoriei".into());
                        }
                        self.mem.copy_within(src..src + n, dst);
                    }
                    11 => {
                        r.u32()?;
                        let n = self.pop()? as u32 as usize;
                        let v = self.pop()? as u8;
                        let dst = self.pop()? as u32 as usize;
                        self.mem
                            .get_mut(dst..dst + n)
                            .ok_or("umplere în afara memoriei")?
                            .fill(v);
                    }
                    k => return Err(format!("instrucțiune nesuportată 0xfc {k}")),
                },
                0x5B..=0x66 | 0x8B..=0xA6 | 0xA8..=0xAB | 0xAE..=0xBF => return Err(
                    "botul folosește aritmetică în virgulă mobilă, pe care interpretorul nu o are"
                        .into(),
                ),
                _ => return Err(format!("instrucțiune nesuportată 0x{op:02x}")),
            }
        }
    }
}

/// Starea jocului ca șir de întregi: exact ce primește un bot .wasm (vezi docs/BOT-WASM.md).
pub fn view(g: &Duel, max_bullets: usize) -> Vec<i32> {
    let winner = if !g.over {
        -1
    } else {
        match g.winner() {
            Some(w) => w as i32,
            None => 2,
        }
    };
    let mut v = vec![
        g.frame as i32,
        g.over as i32,
        winner,
        g.score[0] as i32,
        g.score[1] as i32,
        g.intermission as i32,
        g.round_frame as i32,
        g.target as i32,
        g.rounds_played as i32,
    ];
    for p in &g.players {
        v.extend_from_slice(&[
            p.x,
            p.y,
            p.fx as i32,
            p.fy as i32,
            p.hp as i32,
            p.fire_cd as i32,
            p.dash_cd as i32,
            p.dash_t as i32,
        ]);
    }
    let obs = game::obstacles(g.muts);
    v.extend_from_slice(&[
        g.muts as i32,
        g.picker as i32,
        g.events as i32,
        obs.len() as i32,
    ]);
    for &(x0, y0, x1, y1) in obs {
        v.extend_from_slice(&[x0, y0, x1, y1]);
    }
    let n = g.bullets.len().min(max_bullets);
    v.push(n as i32);
    for b in g.bullets.iter().take(n) {
        v.extend_from_slice(&[b.x, b.y, b.owner as i32]);
    }
    v
}

/// Un bot .wasm gata de joc. După o eroare sau un buget depășit stă pe loc până la final.
pub struct WasmBot {
    inst: Instance,
    pub dead: Option<String>,
    /// Bugetul de instrucțiuni pe decizie; mai mic = bot „care gândește mai puțin”.
    pub fuel: u64,
    /// Câte decizii au fost pierdute pentru că bugetul nu a ajuns.
    pub skipped: u32,
}

impl WasmBot {
    pub fn load(bytes: &[u8]) -> Result<WasmBot, String> {
        if bytes.len() > 1 << 20 {
            return Err("botul .wasm este prea mare (cel mult 1 MB)".into());
        }
        let inst = Instance::load(bytes)?;
        if !inst.has_memory_export() {
            return Err("lipsește exportul „memory”".into());
        }
        for name in ["state", "think"] {
            if !matches!(inst.exports.get(name), Some((0, _))) {
                return Err(format!("lipsește exportul „{name}”"));
            }
        }
        Ok(WasmBot {
            inst,
            dead: None,
            fuel: THINK_FUEL,
            skipped: 0,
        })
    }

    fn think(&mut self, d: &Duel, me: usize) -> Result<u8, String> {
        let mut fuel = self.fuel;
        let ptr = self
            .inst
            .call("state", &[], &mut fuel)?
            .ok_or("„state” nu întoarce nimic")? as u32 as usize;
        let mut v = view(d, 64);
        v.truncate(VIEW_MAX);
        if !ptr.is_multiple_of(4) || ptr + v.len() * 4 > self.inst.mem.len() {
            return Err("zona de stare este în afara memoriei sau nealiniată".into());
        }
        for (i, x) in v.iter().enumerate() {
            self.inst.mem[ptr + i * 4..ptr + i * 4 + 4].copy_from_slice(&x.to_le_bytes());
        }
        let out = self
            .inst
            .call("think", &[v.len() as u64, me as u64], &mut fuel)?;
        Ok(out.ok_or("„think” nu întoarce nimic")? as u8 & 63)
    }

    pub fn input(&mut self, d: &Duel, me: usize) -> u8 {
        if self.dead.is_some() {
            return 0;
        }
        match self.think(d, me) {
            Ok(b) => b,
            // Cu un buget ales anume (dificultate prin buget), botul care nu termină
            // de gândit pierde doar cadrul acesta, ca la Battlecode; altfel este oprit.
            Err(e) if self.fuel < THINK_FUEL && e.contains("buget") => {
                self.skipped += 1;
                0
            }
            Err(e) => {
                self.dead = Some(e);
                0
            }
        }
    }
}
