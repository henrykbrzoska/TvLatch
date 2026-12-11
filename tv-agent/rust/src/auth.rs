//! Generowanie kodów parowania i tokenów (etap 2).
//!
//! Źródłem losowości jest CSPRNG systemu operacyjnego (`getrandom`:
//! `getrandom(2)` na Linux/Android, `BCryptGenRandom` na Windows itd.).

use getrandom::fill;

/// Największa wielokrotność 1_000_000 mieszcząca się w u32 — losowanie
/// powyżej tej wartości jest odrzucane, żeby `% 1_000_000` nie dawało
/// nierównomiernego rozkładu (modulo bias).
const CODE_BIAS_LIMIT: u32 = (u32::MAX / 1_000_000) * 1_000_000;

/// Losowe bajty z CSPRNG systemu. Awaria źródła systemowego jest nieodwracalna
/// (brak bezpiecznej wartości zastępczej), więc panikujemy zamiast zwracać słabe dane.
fn random_bytes<const N: usize>() -> [u8; N] {
    let mut buf = [0u8; N];
    fill(&mut buf).expect("system CSPRNG (getrandom) unavailable");
    buf
}

/// 6-cyfrowy kod parowania (z zerami wiodącymi), np. `"048213"`.
pub fn gen_code() -> String {
    loop {
        let v = u32::from_le_bytes(random_bytes::<4>());
        if v < CODE_BIAS_LIMIT {
            return format!("{:06}", v % 1_000_000);
        }
    }
}

/// Token: 32 znaki hex (128 bitów z CSPRNG).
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
