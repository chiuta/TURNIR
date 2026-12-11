//! Un bot DUEL minimal în WebAssembly. Contractul este descris în docs/BOT-WASM.md:
//! pagina (sau `duel`, în linia de comandă) scrie starea jocului în zona întoarsă
//! de `state()`, apoi cheamă `think(n, me)`, care întoarce tastele apăsate.
#![no_std]
#![allow(dead_code)]

mod logic {
    include!("logic.rs");
}
mod mix {
    include!("mix.rs");
}

static mut STATE: [i32; 1024] = [0; 1024];

#[no_mangle]
pub extern "C" fn state() -> *mut i32 {
    core::ptr::addr_of_mut!(STATE) as *mut i32
}

/// Varianta obișnuită: botul joacă.
#[cfg(not(any(feature = "hang", feature = "selftest")))]
#[no_mangle]
pub extern "C" fn think(n: i32, me: i32) -> i32 {
    // Singurul acces la zona de stare; gazda nu scrie în ea în timpul apelului.
    let s: &[i32; 1024] = unsafe { &*core::ptr::addr_of!(STATE) };
    logic::decide(s, n.max(0) as usize, (me & 1) as usize)
}

/// Varianta care nu răspunde niciodată, pentru a proba oprirea botului.
#[cfg(feature = "hang")]
#[no_mangle]
pub extern "C" fn think(_n: i32, _me: i32) -> i32 {
    #[allow(clippy::empty_loop)]
    loop {}
}

/// Varianta de probă pentru interpretor: un calcul cu multe feluri de instrucțiuni.
#[cfg(feature = "selftest")]
#[no_mangle]
pub extern "C" fn think(n: i32, me: i32) -> i32 {
    mix::mix(n as u32, me as u32) as i32
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}
