//! DUEL — joc competitiv de arenă 1v1, clean-room.
//!
//! - `game`: simularea deterministă (doar întregi), cu reguli, handicap și draft;
//! - `rollback`: netcode rollback generic pentru doi jucători;
//! - `net`: codificarea pachetelor, angajamentul pentru sămânță, rețea simulată;
//! - `replay`: înregistrare și verificare prin resimulare;
//! - `analysis`: statistici și momente-cheie găsite automat într-un replay;
//! - `bot`: adversar automat determinist;
//! - `script`: limbaj mic pentru boți scriși de participanți (liga de boți);
//! - `ghost`: „fantome” care imită stilul unui jucător din replay-urile lui;
//! - `shadow`: duelul cu umbra (benzi și manșe, pentru turnee prin corespondență);
//! - `sha256`: amprente (FIPS 180-4).

pub mod analysis;
pub mod auction;
pub mod bot;
pub mod game;
pub mod ghost;
pub mod midi;
pub mod net;
pub mod neuro;
pub mod replay;
pub mod rollback;
pub mod script;
pub mod sha256;
pub mod shadow;
pub mod style;
pub mod wasm;
