//! TURNIR — motor clean-room pentru turnee e-sports.
//!
//! Scris exclusiv din surse publice (reguli de tablou, metoda cercului,
//! sistemul elvețian, formula Elo, lucrarea Glicko-2). Vezi `PROVENANCE.md`.

pub mod b64;
pub mod engine;
pub mod extras;
pub mod games;
pub mod html;
pub mod journal;
pub mod model;
pub mod rating;
pub mod schedule;
pub mod sha256;
pub mod standings;

pub use model::*;
