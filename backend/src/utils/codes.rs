//! Kode acak yang terlihat pengguna (kode booking, kode tiket, referensi pembayaran) dan
//! tanda tangan HMAC untuk payload QR tiket.

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// Alfabet Crockford base32: tanpa I, L, O, U agar tidak tertukar saat dibaca/diketik.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

/// Kode acak `len` karakter (maks 25) dari sumber acak kriptografis (UUID v4 / OS RNG).
pub fn random_code(len: usize) -> String {
    assert!(len <= 25, "at most 25 characters (125 random bits)");
    let bytes = *uuid::Uuid::new_v4().as_bytes();
    let mut value = u128::from_be_bytes(bytes);
    (0..len)
        .map(|_| {
            let c = ALPHABET[(value & 31) as usize] as char;
            value >>= 5;
            c
        })
        .collect()
}

type HmacSha256 = Hmac<Sha256>;

fn mac(secret: &str, code: &str) -> HmacSha256 {
    let mut mac =
        HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC accepts any key length");
    mac.update(code.as_bytes());
    mac
}

/// Payload QR tiket: `KODE.tanda_tangan` (HMAC-SHA256, base64url).
pub fn sign_ticket(secret: &str, code: &str) -> String {
    let sig = mac(secret, code).finalize().into_bytes();
    format!("{code}.{}", URL_SAFE_NO_PAD.encode(sig))
}

/// Memeriksa payload QR. Mengembalikan kode tiket jika tanda tangannya sah
/// (perbandingan constant-time).
pub fn verify_ticket(secret: &str, payload: &str) -> Option<String> {
    let (code, sig) = payload.trim().split_once('.')?;
    let sig = URL_SAFE_NO_PAD.decode(sig).ok()?;
    mac(secret, code).verify_slice(&sig).ok()?;
    Some(code.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_have_requested_length_and_alphabet() {
        let code = random_code(10);
        assert_eq!(code.len(), 10);
        assert!(code.bytes().all(|b| ALPHABET.contains(&b)));
        assert_ne!(random_code(12), random_code(12));
    }

    #[test]
    fn ticket_signatures_verify_and_reject_tampering() {
        let secret = "s".repeat(32);
        let payload = sign_ticket(&secret, "TK123");
        assert_eq!(verify_ticket(&secret, &payload).as_deref(), Some("TK123"));
        assert!(verify_ticket(&secret, &payload.replace("TK123", "TK124")).is_none());
        assert!(verify_ticket(&"x".repeat(32), &payload).is_none());
        assert!(verify_ticket(&secret, "garbage").is_none());
    }
}
