//! Parsing of numbers with SPICE-style scale suffixes.
//!
//! Examples: `1k` = 1000, `2.2u` = 2.2e-6, `10meg` = 1e7, `1e-3` = 0.001.
//!
//! Following SPICE convention, suffixes are case-insensitive, so `m` and `M` both mean
//! milli (1e-3). Mega is written `meg`. Supported suffixes:
//! `f` 1e-15, `p` 1e-12, `n` 1e-9, `u` 1e-6, `m` 1e-3, `k` 1e3, `meg` 1e6, `g` 1e9, `t` 1e12.
//! Trailing unit names such as `1kohm` are rejected on purpose, to keep the rules simple.

use std::fmt;

/// Why a string could not be parsed as a number with a scale suffix.
#[derive(Debug, PartialEq, Eq)]
pub enum SiError {
    /// The text was empty or only whitespace.
    Empty,
    /// The numeric part was missing, malformed, or not a finite number.
    InvalidNumber(String),
    /// The text after the number is not a known scale suffix.
    UnknownSuffix(String),
}

impl fmt::Display for SiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SiError::Empty => write!(f, "empty value"),
            SiError::InvalidNumber(s) => write!(f, "'{s}' is not a valid finite number"),
            SiError::UnknownSuffix(s) => write!(
                f,
                "unknown suffix '{s}' (use f, p, n, u, m, k, meg, g or t)"
            ),
        }
    }
}

impl std::error::Error for SiError {}

fn multiplier(suffix: &str) -> Option<f64> {
    Some(match suffix {
        "" => 1.0,
        "f" => 1e-15,
        "p" => 1e-12,
        "n" => 1e-9,
        "u" => 1e-6,
        "m" => 1e-3,
        "k" => 1e3,
        "meg" => 1e6,
        "g" => 1e9,
        "t" => 1e12,
        _ => return None,
    })
}

/// Parse a number with an optional SPICE-style scale suffix.
pub fn parse_si(text: &str) -> Result<f64, SiError> {
    let s = text.trim().to_ascii_lowercase();
    if s.is_empty() {
        return Err(SiError::Empty);
    }
    // Longest prefix that is a valid number; the rest must be a scale suffix.
    let split = (1..=s.len())
        .rev()
        .filter(|&i| s.is_char_boundary(i))
        .find(|&i| s[..i].parse::<f64>().is_ok());
    let split = split.ok_or_else(|| SiError::InvalidNumber(text.trim().to_string()))?;
    let value: f64 = s[..split].parse().expect("prefix was checked above");
    let factor =
        multiplier(&s[split..]).ok_or_else(|| SiError::UnknownSuffix(s[split..].to_string()))?;
    let result = value * factor;
    if result.is_finite() {
        Ok(result)
    } else {
        Err(SiError::InvalidNumber(text.trim().to_string()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-12 * b.abs().max(1e-30)
    }

    #[test]
    fn plain_numbers() {
        assert_eq!(parse_si("0"), Ok(0.0));
        assert_eq!(parse_si("  42 "), Ok(42.0));
        assert_eq!(parse_si("-1k"), Ok(-1000.0));
        assert!(close(parse_si("1e-3").unwrap(), 1e-3));
        assert!(close(parse_si("1.5e3").unwrap(), 1500.0));
    }

    #[test]
    fn scale_suffixes() {
        assert!(close(parse_si("1k").unwrap(), 1e3));
        assert!(close(parse_si("2.2u").unwrap(), 2.2e-6));
        assert!(close(parse_si("5m").unwrap(), 5e-3));
        assert!(close(parse_si("10meg").unwrap(), 1e7));
        assert!(close(parse_si("330p").unwrap(), 330e-12));
        assert!(close(parse_si("4.7n").unwrap(), 4.7e-9));
        assert!(close(parse_si("1g").unwrap(), 1e9));
        assert!(close(parse_si("1t").unwrap(), 1e12));
        assert!(close(parse_si("3f").unwrap(), 3e-15));
    }

    #[test]
    fn suffixes_are_case_insensitive_and_m_means_milli() {
        assert!(close(parse_si("1K").unwrap(), 1e3));
        assert!(close(parse_si("1M").unwrap(), 1e-3)); // SPICE convention
        assert!(close(parse_si("1MEG").unwrap(), 1e6));
    }

    #[test]
    fn exponent_and_suffix_together() {
        assert!(close(parse_si("1e3k").unwrap(), 1e6));
    }

    #[test]
    fn errors() {
        assert_eq!(parse_si(""), Err(SiError::Empty));
        assert_eq!(parse_si("   "), Err(SiError::Empty));
        assert!(matches!(parse_si("abc"), Err(SiError::InvalidNumber(_))));
        assert!(matches!(parse_si("k"), Err(SiError::InvalidNumber(_))));
        assert!(matches!(parse_si("1x"), Err(SiError::UnknownSuffix(_))));
        assert!(matches!(parse_si("1kohm"), Err(SiError::UnknownSuffix(_))));
        assert!(matches!(parse_si("nan"), Err(SiError::InvalidNumber(_))));
        assert!(matches!(parse_si("inf"), Err(SiError::InvalidNumber(_))));
        assert!(matches!(parse_si("1e308t"), Err(SiError::InvalidNumber(_))));
    }

    #[test]
    fn non_ascii_does_not_panic() {
        assert!(parse_si("1µ").is_err());
        assert!(parse_si("é").is_err());
    }
}
