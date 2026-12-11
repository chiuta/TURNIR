//! Licitația de handicap: la egalitate, fiecare parte spune în secret cu câte
//! vieți mai puțin acceptă să joace. Cine cedează mai mult joacă așa, dar
//! primește avantajul egalului: rundele încheiate la egalitate sunt ale lui.
//! Oferta se depune ca amprentă și se dezvăluie după ce au depus amândoi.

use crate::game::{Rules, MAX_HP};
use crate::sha256;

/// Cea mai mare ofertă: jucătorul rămâne cu o singură viață.
pub const MAX_BID: u8 = MAX_HP - 1;

/// Amprenta unei oferte; `nonce` este un șir ales de jucător, ținut secret până la dezvăluire.
pub fn commit(bid: u8, nonce: &str) -> String {
    sha256::hex(format!("LICITATIE\n{bid}\n{nonce}").as_bytes())
}

/// Regulile meciului decisiv din cele două oferte (A, B). Oferte egale: reguli standard.
pub fn rules(bids: [u8; 2]) -> Rules {
    let (a, b) = (bids[0].min(MAX_BID), bids[1].min(MAX_BID));
    let mut r = Rules::default();
    if a > b {
        r.hp[0] = MAX_HP - a;
        r.odds = 1;
    } else if b > a {
        r.hp[1] = MAX_HP - b;
        r.odds = 2;
    }
    r
}
