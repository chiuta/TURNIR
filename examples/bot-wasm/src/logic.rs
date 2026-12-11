// Logica botului-exemplu. Fișierul este inclus și de testele interpretorului,
// care verifică, cadru cu cadru, că botul compilat în WebAssembly decide la fel
// ca același cod compilat nativ.

const UP: i32 = 1;
const DOWN: i32 = 2;
const LEFT: i32 = 4;
const RIGHT: i32 = 8;
const FIRE: i32 = 16;
const DASH: i32 = 32;

pub fn decide(s: &[i32], n: usize, me: usize) -> i32 {
    let n = n.min(s.len());
    if n < 42 || s[5] > 0 {
        return 0;
    }
    let (mine, other) = (9 + 8 * me, 9 + 8 * (1 - me));
    let (x, y) = (s[mine], s[mine + 1]);
    let (dx, dy) = (s[other] - x, s[other + 1] - y);
    // Proiectilele: după obstacole vine numărul lor, apoi (x, y, proprietar).
    let at = 29 + 4 * s[28].clamp(0, 8) as usize;
    let count = if at < n { s[at].max(0) as usize } else { 0 };
    for i in 0..count {
        let b = at + 1 + 3 * i;
        if b + 2 >= n {
            break;
        }
        if s[b + 2] as usize != me && (s[b] - x).abs() < 1400 && (s[b + 1] - y).abs() < 1400 {
            // Ferește-te perpendicular pe direcția din care vine.
            let side = if (s[b] - x).abs() > (s[b + 1] - y).abs() {
                if y > 4500 {
                    UP
                } else {
                    DOWN
                }
            } else if x > 8000 {
                LEFT
            } else {
                RIGHT
            };
            return side | if s[mine + 6] == 0 { DASH } else { 0 };
        }
    }
    let toward_x = if dx > 0 { RIGHT } else { LEFT };
    let toward_y = if dy > 0 { DOWN } else { UP };
    let fire = if s[mine + 5] == 0 { FIRE } else { 0 };
    if dy.abs() < 350 {
        toward_x | fire
    } else if dx.abs() < 350 {
        toward_y | fire
    } else if dx.abs() < dy.abs() {
        toward_x
    } else {
        toward_y
    }
}
