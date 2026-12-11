//! Un adversar automat simplu și determinist: decide doar din starea jocului,
//! deci poate fi folosit în teste reproductibile și în demonstrații. Tot aici
//! stau „simțurile” comune botului, scripturilor și fantomelor.

use crate::game::{input, obstacles, Duel, PLAYER_R};

pub fn dir_bits(dx: i32, dy: i32) -> u8 {
    let mut b = 0;
    if dx > 0 {
        b |= input::RIGHT;
    }
    if dx < 0 {
        b |= input::LEFT;
    }
    if dy > 0 {
        b |= input::DOWN;
    }
    if dy < 0 {
        b |= input::UP;
    }
    b
}

/// Segmentul dintre două puncte trece printr-un obstacol? (eșantionare grosieră)
pub fn line_blocked(ax: i32, ay: i32, bx: i32, by: i32, m: u8) -> bool {
    (1..16).any(|k| {
        let (x, y) = (ax + (bx - ax) * k / 16, ay + (by - ay) * k / 16);
        obstacles(m)
            .iter()
            .any(|&(x0, y0, x1, y1)| x > x0 && x < x1 && y > y0 && y < y1)
    })
}

/// Direcția de țintire spre adversar, pe una dintre cele 8 direcții.
pub fn aim(d: &Duel, me: usize) -> (i32, i32) {
    let (p, o) = (d.players[me], d.players[1 - me]);
    let (dx, dy) = (o.x - p.x, o.y - p.y);
    let ax = if dx.abs() * 2 > dy.abs() {
        dx.signum()
    } else {
        0
    };
    let ay = if dy.abs() * 2 > dx.abs() {
        dy.signum()
    } else {
        0
    };
    (ax, ay)
}

/// Direcția celui mai apropiat proiectil inamic aflat la mai puțin de 1 400 de unități.
pub fn threat(d: &Duel, me: usize) -> Option<(i32, i32)> {
    let p = d.players[me];
    d.bullets
        .iter()
        .filter(|b| b.owner as usize != me)
        .map(|b| {
            let (ex, ey) = ((b.x - p.x) as i64, (b.y - p.y) as i64);
            (ex * ex + ey * ey, b)
        })
        .filter(|(d2, _)| *d2 < 1_400i64 * 1_400)
        .min_by_key(|(d2, _)| *d2)
        .map(|(_, b)| (b.dx as i32, b.dy as i32))
}

/// Intrarea botului `me` (0 sau 1). `style` îi schimbă ritmul și agresivitatea.
pub fn bot_input(d: &Duel, me: usize, style: u8) -> u8 {
    if d.over {
        return 0;
    }
    if d.intermission > 0 {
        // La draft, botul alege o mutație după ceas.
        if d.picker as usize == me {
            return [input::UP, input::RIGHT, input::DOWN, input::LEFT]
                [((d.frame / 16 + style as u32) % 4) as usize];
        }
        return 0;
    }
    let (p, o) = (d.players[me], d.players[1 - me]);
    let (dx, dy) = (o.x - p.x, o.y - p.y);
    let (ax, ay) = aim(d, me);
    let period = 36 + (style as u32 % 5) * 9;
    let phase = (d.frame / period + me as u32 + style as u32) % 4;
    let side = if (d.frame / (period * 3) + style as u32).is_multiple_of(2) {
        1
    } else {
        -1
    };
    let dist2 = dx as i64 * dx as i64 + dy as i64 * dy as i64;
    let near = dist2 < 2_500i64 * 2_500;

    // Un proiectil inamic aproape? Eschivă perpendiculară.
    if let Some((bx, by)) = threat(d, me) {
        let mut out = dir_bits(-by * side, bx * side);
        if p.dash_cd == 0 {
            out |= input::DASH;
        }
        return out;
    }

    let (mx, my) = if line_blocked(p.x, p.y, o.x, o.y, d.muts) {
        // Ocolește obstacolul pe o parte.
        (-ay * side + ax, ax * side + ay)
    } else {
        match phase {
            0 | 2 if !near => (ax, ay),
            1 => (-ay * side, ax * side),
            3 if near => (-ax, -ay),
            _ => (ax, ay),
        }
    };
    let mut out = dir_bits(mx.signum(), my.signum());
    // Trage când privește spre adversar; mișcarea de țintire reorientează jucătorul.
    let aligned = mx.signum() == ax && my.signum() == ay && (ax != 0 || ay != 0);
    if p.fire_cd <= 1 && !aligned && d.frame.is_multiple_of(3 + style as u32 % 3) {
        out = dir_bits(ax, ay);
    }
    if p.fire_cd == 0 && (out & 0x0F) == dir_bits(ax, ay) && (dist2 > (PLAYER_R as i64 * 2).pow(2))
    {
        out |= input::FIRE;
    }
    out
}
