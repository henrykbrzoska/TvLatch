//! Pairing code and token generation.
//!
//! Randomness comes from the OS CSPRNG (`getrandom`:
//! `getrandom(2)` on Linux/Android, `BCryptGenRandom` on Windows, etc.).

use getrandom::fill;

/// Largest multiple of 1_000_000 that fits in u32 — draws above it are
/// rejected so that `% 1_000_000` stays uniform (no modulo bias).
const CODE_BIAS_LIMIT: u32 = (u32::MAX / 1_000_000) * 1_000_000;

/// Random bytes from the system CSPRNG. A failing system source is unrecoverable
/// (there is no safe fallback), so we panic instead of returning weak data.
fn random_bytes<const N: usize>() -> [u8; N] {
    let mut buf = [0u8; N];
    fill(&mut buf).expect("system CSPRNG (getrandom) unavailable");
    buf
}

/// 6-digit pairing code (with leading zeros), e.g. `"048213"`.
pub fn gen_code() -> String {
    loop {
        let v = u32::from_le_bytes(random_bytes::<4>());
        if v < CODE_BIAS_LIMIT {
            return format!("{:06}", v % 1_000_000);
        }
    }
}

/// Token: 32 hex characters (128 bits from the CSPRNG).
pub fn gen_token() -> String {
    random_bytes::<16>()
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_is_six_digits() {
        for _ in 0..200 {
            let c = gen_code();
            assert_eq!(c.len(), 6);
            assert!(c.chars().all(|ch| ch.is_ascii_digit()));
        }
    }

    #[test]
    fn token_is_32_hex_and_unique() {
        let a = gen_token();
        let b = gen_token();
        assert_eq!(a.len(), 32);
        assert!(a.chars().all(|ch| ch.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }
}
