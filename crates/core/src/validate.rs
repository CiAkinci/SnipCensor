//! Checksum and shape validators. Purely local: nothing is ever looked up.

/// Luhn checksum over ASCII digits.
pub fn luhn(digits: &[u8]) -> bool {
    if digits.len() < 12 || digits.iter().all(|d| *d == digits[0]) {
        return false;
    }
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, d)| {
            let d = (d - b'0') as u32;
            match (i % 2 == 1, d * 2) {
                (true, x) if x > 9 => x - 9,
                (true, x) => x,
                _ => d,
            }
        })
        .sum();
    sum % 10 == 0
}

/// Expected IBAN length per country (SWIFT IBAN registry).
pub fn iban_length(country: &str) -> Option<usize> {
    Some(match country {
        "NO" => 15,
        "BE" => 16,
        "DK" | "FI" | "NL" => 18,
        "SI" | "MK" => 19,
        "AT" | "EE" | "LT" | "LU" | "XK" | "KZ" => 20,
        "CH" | "LI" | "HR" | "LV" => 21,
        "GB" | "IE" | "DE" | "BG" | "ME" | "RS" | "BH" | "GE" | "BA" => 22,
        "AE" | "GI" | "IL" => 23,
        "ES" | "SE" | "PT" | "CZ" | "SK" | "RO" | "SA" | "TN" | "AD" | "MD" | "PK" => 24,
        "TR" => 26,
        "FR" | "GR" | "IT" | "MC" | "SM" | "IS" => 27,
        "PL" | "HU" | "CY" | "AL" | "LB" => 28,
        "BR" | "UA" => 29,
        "MT" => 31,
        _ => return None,
    })
}

/// Country length and ISO 7064 mod-97 check on a compact, uppercase IBAN.
pub fn iban(s: &str) -> bool {
    if !s.is_ascii() || s.len() < 15 || iban_length(&s[..2]) != Some(s.len()) {
        return false;
    }
    let mut rem: u32 = 0;
    for b in s[4..].bytes().chain(s[..4].bytes()) {
        rem = match b {
            b'0'..=b'9' => (rem * 10 + (b - b'0') as u32) % 97,
            b'A'..=b'Z' => (rem * 100 + (b - b'A') as u32 + 10) % 97,
            _ => return false,
        };
    }
    rem == 1
}

/// Does this look like machine-generated material rather than a word?
/// Mixed digits and letters, or irregular casing inside the run.
pub fn looks_random(s: &str) -> bool {
    let (mut digits, mut upper, mut lower) = (0, 0, 0);
    let mut case_flips = 0;
    let mut prev: Option<char> = None;
    for c in s.chars() {
        if c.is_ascii_digit() {
            digits += 1;
        } else if c.is_uppercase() {
            upper += 1;
            if prev.is_some_and(|p| p.is_lowercase()) {
                case_flips += 1;
            }
        } else if c.is_lowercase() {
            lower += 1;
        }
        prev = Some(c);
    }
    let letters = upper + lower;
    (digits >= 1 && letters >= 2) || (case_flips >= 2 && lower >= 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn luhn_known_values() {
        assert!(luhn(b"4242424242424242"));
        assert!(luhn(b"378282246310005"));
        assert!(!luhn(b"4242424242424241"));
        assert!(!luhn(b"0000000000000000"));
    }

    #[test]
    fn iban_documentation_examples() {
        assert!(iban("GB82WEST12345698765432"));
        assert!(iban("TR330006100519786457841326"));
        assert!(iban("DE89370400440532013000"));
        assert!(!iban("GB82WEST12345698765431"));
        assert!(!iban("TR33000610051978645784132")); // one digit short
        assert!(!iban("ZZ82WEST12345698765432"));
    }

    #[test]
    fn randomness_heuristic() {
        assert!(looks_random("tY8uI1oP3aS6dF"));
        assert!(!looks_random("authentication"));
        assert!(!looks_random("Documentation"));
        assert!(!looks_random("20261227"));
    }
}
