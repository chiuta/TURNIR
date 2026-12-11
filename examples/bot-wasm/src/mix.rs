// Un calcul fără rost, dar cu de toate: întregi pe 32 și 64 de biți, împărțiri,
// rotiri, numărări de biți, tabel de funcții, recursie, memorie, copieri.
// Testele îl rulează în interpretor și nativ și cer același rezultat.

fn f_a(x: u32) -> u32 {
    x.rotate_left(5) ^ 0x9E37_79B9
}
fn f_b(x: u32) -> u32 {
    x.wrapping_mul(2_654_435_761).wrapping_add(x >> 7)
}
fn f_c(x: u32) -> u32 {
    (x as i32 >> 3) as u32 ^ x.swap_bytes()
}
fn fib(n: u32) -> u64 {
    if n < 2 {
        n as u64
    } else {
        fib(n - 1).wrapping_add(fib(n - 2))
    }
}

#[inline(never)]
pub fn mix(seed: u32, rounds: u32) -> u32 {
    let table: [fn(u32) -> u32; 3] = [f_a, f_b, f_c];
    let mut buf = [0u32; 64];
    let mut h: u64 = seed as u64 | 0x1_0000_0000;
    let mut x = seed ^ 0xDEAD_BEEF;
    for i in 0..rounds {
        x = table[(x % 3) as usize](x.wrapping_add(i));
        let k = (x & 63) as usize;
        buf[k] = buf[k].wrapping_add(x) ^ (i as u8 as i8 as i32 as u32);
        h = h.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(x as u64);
        h ^= h >> 29;
        match x % 7 {
            0 => h = h.rotate_left(13),
            1 => x ^= (h >> 32) as u32,
            2 => x = x.wrapping_add(x.leading_zeros() * 31 + x.trailing_zeros() * 17 + x.count_ones()),
            3 => h = (h as i64 / ((x | 1) as i64)) as u64 ^ h,
            4 => x = (x as i32 % ((i | 1) as i32 + 7)) as u32 ^ x,
            5 => {
                buf.copy_within(0..32, 32);
                buf[..8].fill(x);
            }
            _ => h = h.wrapping_add(fib(x % 12)) ^ ((x as i16) as i64 as u64),
        }
    }
    let mut out = (h ^ (h >> 32)) as u32 ^ x;
    for (i, v) in buf.iter().enumerate() {
        out = out.rotate_left(3) ^ v.wrapping_mul(i as u32 + 1);
    }
    out
}
