//! SEMN — SHA-512 (FIPS 180-4) și semnături Ed25519 (RFC 8032), ca înveliș subțire
//! peste crate-urile RustCrypto `sha2` și `ed25519-dalek` (auditate, folosite larg).
//!
//! API-ul public (`sha512`, `public_key`, `sign`, `verify`, `hex`, `unhex`) este
//! neschimbat; semnăturile Ed25519 sunt deterministe (RFC 8032), deci jurnalele
//! semnate anterior se verifică în continuare. Implementarea scrisă de mână se
//! află în istoricul git (ramura `main`).
//!
//! `verify` folosește `verify_strict` (respinge chei de ordin mic și semnături
//! nemalleabile), mai strict decât RFC 8032, dar acceptă tot ce produce `sign`.

use ed25519_dalek::{Signature, SigningKey, VerifyingKey};
use sha2::{Digest, Sha512};

pub fn sha512(data: &[u8]) -> [u8; 64] {
    Sha512::digest(data).into()
}

/// Cheia publică a unei chei private (sămânța de 32 de octeți).
pub fn public_key(seed: &[u8; 32]) -> [u8; 32] {
    SigningKey::from_bytes(seed).verifying_key().to_bytes()
}

pub fn sign(seed: &[u8; 32], msg: &[u8]) -> [u8; 64] {
    use ed25519_dalek::Signer;
    SigningKey::from_bytes(seed).sign(msg).to_bytes()
}

pub fn verify(public: &[u8; 32], msg: &[u8], sig: &[u8; 64]) -> bool {
    let Ok(key) = VerifyingKey::from_bytes(public) else {
        return false;
    };
    key.verify_strict(msg, &Signature::from_bytes(sig)).is_ok()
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
