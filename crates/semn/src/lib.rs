//! SEMN — SHA-512 (FIPS 180-4) și semnături Ed25519 (RFC 8032), scrise direct
//! din standardele publice, fără dependențe.
//!
//! Operațiile cu cheia privată sunt scrise fără ramuri și fără indici care să
//! depindă de secret (selecții prin mască, număr fix de pași). Compilatorul nu
//! garantează însă timp constant, iar codul nu a fost auditat: cheia privată
//! se folosește pe mașina organizatorului, nu pe un serviciu public.
#![allow(clippy::needless_range_loop)]

const K: [u64; 80] = [
    0x428a2f98d728ae22,
    0x7137449123ef65cd,
    0xb5c0fbcfec4d3b2f,
    0xe9b5dba58189dbbc,
    0x3956c25bf348b538,
    0x59f111f1b605d019,
    0x923f82a4af194f9b,
    0xab1c5ed5da6d8118,
    0xd807aa98a3030242,
    0x12835b0145706fbe,
    0x243185be4ee4b28c,
    0x550c7dc3d5ffb4e2,
    0x72be5d74f27b896f,
    0x80deb1fe3b1696b1,
    0x9bdc06a725c71235,
    0xc19bf174cf692694,
    0xe49b69c19ef14ad2,
    0xefbe4786384f25e3,
    0x0fc19dc68b8cd5b5,
    0x240ca1cc77ac9c65,
    0x2de92c6f592b0275,
    0x4a7484aa6ea6e483,
    0x5cb0a9dcbd41fbd4,
    0x76f988da831153b5,
    0x983e5152ee66dfab,
    0xa831c66d2db43210,
    0xb00327c898fb213f,
    0xbf597fc7beef0ee4,
    0xc6e00bf33da88fc2,
    0xd5a79147930aa725,
    0x06ca6351e003826f,
    0x142929670a0e6e70,
    0x27b70a8546d22ffc,
    0x2e1b21385c26c926,
    0x4d2c6dfc5ac42aed,
    0x53380d139d95b3df,
    0x650a73548baf63de,
    0x766a0abb3c77b2a8,
    0x81c2c92e47edaee6,
    0x92722c851482353b,
    0xa2bfe8a14cf10364,
    0xa81a664bbc423001,
    0xc24b8b70d0f89791,
    0xc76c51a30654be30,
    0xd192e819d6ef5218,
    0xd69906245565a910,
    0xf40e35855771202a,
    0x106aa07032bbd1b8,
    0x19a4c116b8d2d0c8,
    0x1e376c085141ab53,
    0x2748774cdf8eeb99,
    0x34b0bcb5e19b48a8,
    0x391c0cb3c5c95a63,
    0x4ed8aa4ae3418acb,
    0x5b9cca4f7763e373,
    0x682e6ff3d6b2b8a3,
    0x748f82ee5defb2fc,
    0x78a5636f43172f60,
    0x84c87814a1f0ab72,
    0x8cc702081a6439ec,
    0x90befffa23631e28,
    0xa4506cebde82bde9,
    0xbef9a3f7b2c67915,
    0xc67178f2e372532b,
    0xca273eceea26619c,
    0xd186b8c721c0c207,
    0xeada7dd6cde0eb1e,
    0xf57d4f7fee6ed178,
    0x06f067aa72176fba,
    0x0a637dc5a2c898a6,
    0x113f9804bef90dae,
    0x1b710b35131c471b,
    0x28db77f523047d84,
    0x32caab7b40c72493,
    0x3c9ebe0a15c9bebc,
    0x431d67c49c100d4c,
    0x4cc5d4becb3e42b6,
    0x597f299cfc657e2a,
    0x5fcb6fab3ad6faec,
    0x6c44198c4a475817,
];

pub fn sha512(data: &[u8]) -> [u8; 64] {
    let mut h: [u64; 8] = [
        0x6a09e667f3bcc908,
        0xbb67ae8584caa73b,
        0x3c6ef372fe94f82b,
        0xa54ff53a5f1d36f1,
        0x510e527fade682d1,
        0x9b05688c2b3e6c1f,
        0x1f83d9abfb41bd6b,
        0x5be0cd19137e2179,
    ];
    let mut msg = data.to_vec();
    let bits = (data.len() as u128) * 8;
    msg.push(0x80);
    while msg.len() % 128 != 112 {
        msg.push(0);
    }
    msg.extend_from_slice(&bits.to_be_bytes());
    let mut w = [0u64; 80];
    for block in msg.chunks(128) {
        for (i, c) in block.chunks(8).enumerate() {
            w[i] = u64::from_be_bytes(c.try_into().unwrap());
        }
        for i in 16..80 {
            let s0 = w[i - 15].rotate_right(1) ^ w[i - 15].rotate_right(8) ^ (w[i - 15] >> 7);
            let s1 = w[i - 2].rotate_right(19) ^ w[i - 2].rotate_right(61) ^ (w[i - 2] >> 6);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let mut v = h;
        for i in 0..80 {
            let s1 = v[4].rotate_right(14) ^ v[4].rotate_right(18) ^ v[4].rotate_right(41);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7]
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(K[i])
                .wrapping_add(w[i]);
            let s0 = v[0].rotate_right(28) ^ v[0].rotate_right(34) ^ v[0].rotate_right(39);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [
                t1.wrapping_add(t2),
                v[0],
                v[1],
                v[2],
                v[3].wrapping_add(t1),
                v[4],
                v[5],
                v[6],
            ];
        }
        for i in 0..8 {
            h[i] = h[i].wrapping_add(v[i]);
        }
    }
    let mut out = [0u8; 64];
    for (i, x) in h.iter().enumerate() {
        out[i * 8..i * 8 + 8].copy_from_slice(&x.to_be_bytes());
    }
    out
}

// ---------- corpul numerelor modulo p = 2^255 − 19 ----------

type Fe = [u64; 4];
const P: Fe = [
    0xFFFF_FFFF_FFFF_FFED,
    u64::MAX,
    u64::MAX,
    0x7FFF_FFFF_FFFF_FFFF,
];
const TWO_P: Fe = [0xFFFF_FFFF_FFFF_FFDA, u64::MAX, u64::MAX, u64::MAX];
const ONE: Fe = [1, 0, 0, 0];
const ZERO: Fe = [0; 4];

/// Mască plină (toți biții 1) dacă a ≥ b, altfel 0; fără ramuri.
fn geq_mask(a: &Fe, b: &Fe) -> u64 {
    let mut borrow = 0u64;
    for i in 0..4 {
        let (x, b1) = a[i].overflowing_sub(b[i]);
        let (_, b2) = x.overflowing_sub(borrow);
        borrow = (b1 | b2) as u64;
    }
    borrow.wrapping_sub(1)
}

fn geq(a: &Fe, b: &Fe) -> bool {
    geq_mask(a, b) != 0
}

/// `x` dacă masca e plină, `y` dacă e zero.
fn select(mask: u64, x: &Fe, y: &Fe) -> Fe {
    [
        (x[0] & mask) | (y[0] & !mask),
        (x[1] & mask) | (y[1] & !mask),
        (x[2] & mask) | (y[2] & !mask),
        (x[3] & mask) | (y[3] & !mask),
    ]
}

fn raw_sub(a: &Fe, b: &Fe) -> Fe {
    let mut r = [0u64; 4];
    let mut borrow = 0u64;
    for i in 0..4 {
        let (x, b1) = a[i].overflowing_sub(b[i]);
        let (y, b2) = x.overflowing_sub(borrow);
        r[i] = y;
        borrow = (b1 | b2) as u64;
    }
    r
}

/// Reprezentantul canonic, în [0, p). O valoare sub 2^256 = 2p + 38 cere cel mult două scăderi.
fn canon(a: &Fe) -> Fe {
    let mut r = *a;
    for _ in 0..2 {
        let m = geq_mask(&r, &P);
        r = select(m, &raw_sub(&r, &P), &r);
    }
    r
}

/// Adună `c·38` (2^256 ≡ 38 mod p). Transportul inițial este cel mult 39; după
/// prima trecere poate rămâne cel mult 1, iar a doua îl stinge. Mereu două treceri.
fn fold(mut r: Fe, mut carry: u128) -> Fe {
    for _ in 0..2 {
        let mut acc = carry * 38;
        for limb in r.iter_mut() {
            acc += *limb as u128;
            *limb = acc as u64;
            acc >>= 64;
        }
        carry = acc;
    }
    r
}

fn add(a: &Fe, b: &Fe) -> Fe {
    let mut r = [0u64; 4];
    let mut acc = 0u128;
    for i in 0..4 {
        acc += a[i] as u128 + b[i] as u128;
        r[i] = acc as u64;
        acc >>= 64;
    }
    fold(r, acc)
}

fn sub(a: &Fe, b: &Fe) -> Fe {
    add(a, &raw_sub(&TWO_P, &canon(b)))
}

fn mul(a: &Fe, b: &Fe) -> Fe {
    let mut t = [0u64; 8];
    for i in 0..4 {
        let mut carry = 0u128;
        for j in 0..4 {
            let acc = t[i + j] as u128 + (a[i] as u128) * (b[j] as u128) + carry;
            t[i + j] = acc as u64;
            carry = acc >> 64;
        }
        t[i + 4] = carry as u64;
    }
    let mut r = [0u64; 4];
    let mut acc = 0u128;
    for i in 0..4 {
        acc += t[i] as u128 + (t[i + 4] as u128) * 38;
        r[i] = acc as u64;
        acc >>= 64;
    }
    fold(r, acc)
}

/// a^e, cu exponentul dat ca 4 membre little-endian.
fn pow(a: &Fe, e: &Fe) -> Fe {
    let mut r = ONE;
    for i in (0..256).rev() {
        r = mul(&r, &r);
        if (e[i / 64] >> (i % 64)) & 1 == 1 {
            r = mul(&r, a);
        }
    }
    r
}

fn inv(a: &Fe) -> Fe {
    pow(a, &raw_sub(&P, &[2, 0, 0, 0]))
}

fn fe_from(bytes: &[u8; 32]) -> Fe {
    let mut r = [0u64; 4];
    for (i, c) in bytes.chunks(8).enumerate() {
        r[i] = u64::from_le_bytes(c.try_into().unwrap());
    }
    r
}

fn fe_bytes(a: &Fe) -> [u8; 32] {
    let c = canon(a);
    let mut out = [0u8; 32];
    for i in 0..4 {
        out[i * 8..i * 8 + 8].copy_from_slice(&c[i].to_le_bytes());
    }
    out
}

fn is_zero(a: &Fe) -> bool {
    canon(a) == ZERO
}

// ---------- curba edwards25519 ----------

/// Punct în coordonate extinse (X, Y, Z, T), cu x = X/Z, y = Y/Z, xy = T/Z.
#[derive(Clone, Copy)]
struct Pt(Fe, Fe, Fe, Fe);

fn d() -> Fe {
    // d = −121665 / 121666
    let num = sub(&ZERO, &[121_665, 0, 0, 0]);
    mul(&num, &inv(&[121_666, 0, 0, 0]))
}

fn padd(p: &Pt, q: &Pt, d2: &Fe) -> Pt {
    let a = mul(&sub(&p.1, &p.0), &sub(&q.1, &q.0));
    let b = mul(&add(&p.1, &p.0), &add(&q.1, &q.0));
    let c = mul(&mul(&p.3, d2), &q.3);
    let dd = mul(&add(&p.2, &p.2), &q.2);
    let (e, f, g, h) = (sub(&b, &a), sub(&dd, &c), add(&dd, &c), add(&b, &a));
    Pt(mul(&e, &f), mul(&g, &h), mul(&f, &g), mul(&e, &h))
}

/// Înmulțire cu scalarul: la fiecare bit se face și dublarea, și adunarea,
/// iar rezultatul se alege prin mască.
fn scalar_mul(p: &Pt, k: &[u8; 32], d2: &Fe) -> Pt {
    let mut r = Pt(ZERO, ONE, ONE, ZERO);
    for i in (0..256).rev() {
        r = padd(&r, &r, d2);
        let t = padd(&r, p, d2);
        let m = 0u64.wrapping_sub(((k[i / 8] >> (i % 8)) & 1) as u64);
        r = Pt(
            select(m, &t.0, &r.0),
            select(m, &t.1, &r.1),
            select(m, &t.2, &r.2),
            select(m, &t.3, &r.3),
        );
    }
    r
}

fn encode(p: &Pt) -> [u8; 32] {
    let zi = inv(&p.2);
    let (x, y) = (canon(&mul(&p.0, &zi)), mul(&p.1, &zi));
    let mut out = fe_bytes(&y);
    out[31] |= ((x[0] & 1) as u8) << 7;
    out
}

fn decode(bytes: &[u8; 32]) -> Option<Pt> {
    let sign = bytes[31] >> 7;
    let mut yb = *bytes;
    yb[31] &= 0x7F;
    let y = fe_from(&yb);
    if geq(&y, &P) {
        return None;
    }
    let dd = d();
    let y2 = mul(&y, &y);
    let (u, v) = (sub(&y2, &ONE), add(&mul(&dd, &y2), &ONE));
    // x = u·v³·(u·v⁷)^((p−5)/8)
    let v3 = mul(&mul(&v, &v), &v);
    let v7 = mul(&mul(&v3, &v3), &v);
    let e = [
        0xFFFF_FFFF_FFFF_FFFD,
        u64::MAX,
        u64::MAX,
        0x0FFF_FFFF_FFFF_FFFF,
    ];
    let mut x = mul(&mul(&u, &v3), &pow(&mul(&u, &v7), &e));
    let vx2 = mul(&v, &mul(&x, &x));
    if !is_zero(&sub(&vx2, &u)) {
        if !is_zero(&add(&vx2, &u)) {
            return None;
        }
        // √−1 = 2^((p−1)/4)
        let q = [
            0xFFFF_FFFF_FFFF_FFFB,
            u64::MAX,
            u64::MAX,
            0x1FFF_FFFF_FFFF_FFFF,
        ];
        x = mul(&x, &pow(&[2, 0, 0, 0], &q));
    }
    let mut x = canon(&x);
    if x == ZERO && sign == 1 {
        // Date publice (o cheie publică sau R dintr-o semnătură): ramurile nu scurg nimic.
        return None;
    }
    if (x[0] & 1) as u8 != sign {
        x = raw_sub(&P, &x);
    }
    Some(Pt(x, y, ONE, mul(&x, &y)))
}

fn base() -> Pt {
    let mut b = [0x66u8; 32];
    b[0] = 0x58;
    decode(&b).expect("punctul de bază")
}

// ---------- scalari modulo ordinul grupului ----------

/// L = 2^252 + 27742317777372353535851937790883648493
const L: Fe = [
    0x5812_631A_5CF5_D3ED,
    0x14DE_F9DE_A2F7_9CD6,
    0,
    0x1000_0000_0000_0000,
];

/// Reduce un număr little-endian de orice lungime modulo L.
fn mod_l(bytes: &[u8]) -> [u8; 32] {
    let mut r: Fe = ZERO;
    for i in (0..bytes.len() * 8).rev() {
        // r < L < 2^253, deci dublarea nu depășește 256 de biți.
        let bit = ((bytes[i / 8] >> (i % 8)) & 1) as u64;
        r = [
            r[0] << 1 | bit,
            r[1] << 1 | r[0] >> 63,
            r[2] << 1 | r[1] >> 63,
            r[3] << 1 | r[2] >> 63,
        ];
        r = select(geq_mask(&r, &L), &raw_sub(&r, &L), &r);
    }
    let mut out = [0u8; 32];
    for i in 0..4 {
        out[i * 8..i * 8 + 8].copy_from_slice(&r[i].to_le_bytes());
    }
    out
}

/// (r + k·a) mod L
fn mul_add(k: &[u8; 32], a: &[u8; 32], r: &[u8; 32]) -> [u8; 32] {
    let (k, a, r) = (fe_from(k), fe_from(a), fe_from(r));
    let mut t = [0u64; 9];
    for i in 0..4 {
        let mut carry = 0u128;
        for j in 0..4 {
            let acc = t[i + j] as u128 + (k[i] as u128) * (a[j] as u128) + carry;
            t[i + j] = acc as u64;
            carry = acc >> 64;
        }
        t[i + 4] = carry as u64;
    }
    let mut acc = 0u128;
    for i in 0..9 {
        acc += t[i] as u128 + if i < 4 { r[i] as u128 } else { 0 };
        t[i] = acc as u64;
        acc >>= 64;
    }
    let mut bytes = [0u8; 72];
    for i in 0..9 {
        bytes[i * 8..i * 8 + 8].copy_from_slice(&t[i].to_le_bytes());
    }
    mod_l(&bytes)
}

fn expand(seed: &[u8; 32]) -> ([u8; 32], [u8; 32]) {
    let h = sha512(seed);
    let mut a: [u8; 32] = h[..32].try_into().unwrap();
    a[0] &= 248;
    a[31] &= 127;
    a[31] |= 64;
    (a, h[32..].try_into().unwrap())
}

/// Cheia publică a unei chei private (sămânța de 32 de octeți).
pub fn public_key(seed: &[u8; 32]) -> [u8; 32] {
    let (a, _) = expand(seed);
    let d2 = add(&d(), &d());
    encode(&scalar_mul(&base(), &a, &d2))
}

pub fn sign(seed: &[u8; 32], msg: &[u8]) -> [u8; 64] {
    let (a, prefix) = expand(seed);
    let d2 = add(&d(), &d());
    let b = base();
    let public = encode(&scalar_mul(&b, &a, &d2));
    let r = mod_l(&sha512(&[&prefix[..], msg].concat()));
    let big_r = encode(&scalar_mul(&b, &r, &d2));
    let k = mod_l(&sha512(&[&big_r[..], &public[..], msg].concat()));
    let s = mul_add(&k, &a, &r);
    let mut out = [0u8; 64];
    out[..32].copy_from_slice(&big_r);
    out[32..].copy_from_slice(&s);
    out
}

pub fn verify(public: &[u8; 32], msg: &[u8], sig: &[u8; 64]) -> bool {
    let (rb, sb): ([u8; 32], [u8; 32]) =
        (sig[..32].try_into().unwrap(), sig[32..].try_into().unwrap());
    if geq(&fe_from(&sb), &L) {
        return false;
    }
    let (Some(a), Some(r)) = (decode(public), decode(&rb)) else {
        return false;
    };
    let d2 = add(&d(), &d());
    let k = mod_l(&sha512(&[&rb[..], &public[..], msg].concat()));
    let left = scalar_mul(&base(), &sb, &d2);
    let right = padd(&r, &scalar_mul(&a, &k, &d2), &d2);
    encode(&left) == encode(&right)
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn unhex<const N: usize>(s: &str) -> Option<[u8; N]> {
    let s = s.trim();
    if s.len() != N * 2 || !s.is_ascii() {
        return None;
    }
    let mut out = [0u8; N];
    for i in 0..N {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}
