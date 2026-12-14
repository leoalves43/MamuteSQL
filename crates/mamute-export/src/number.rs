//! Spreadsheet/SQL cells arrive as the server's text; this decides which are safe to treat as numbers.

/// True for plain decimals that survive a round trip through a 64-bit float: no leading zeros
/// (`007` is a code, not a number), no exponent, at most 15 significant digits (Excel's limit).
pub fn is_plain_number(text: &str) -> bool {
    let unsigned = text.strip_prefix('-').unwrap_or(text);
    let (whole, fraction) = unsigned
        .split_once('.')
        .map_or((unsigned, None), |(w, f)| (w, Some(f)));
    let digits_only =
        |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    if !digits_only(whole) || fraction.is_some_and(|part| !digits_only(part)) {
        return false;
    }
    let leading_zero = whole.len() > 1 && whole.starts_with('0');
    let significant = whole.trim_start_matches('0').len() + fraction.map_or(0, str::len);
    let negative_zero =
        text.starts_with('-') && !text.bytes().any(|byte| (b'1'..=b'9').contains(&byte));
    !leading_zero && !negative_zero && significant <= 15
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_plain_integers_and_decimals() {
        for text in ["0", "5", "-12", "3.14", "0.5", "-0.25", "123456789012345"] {
            assert!(is_plain_number(text), "{text}");
        }
    }

    #[test]
    fn rejects_codes_exponents_and_oversized_values() {
        for text in [
            "007",
            "1e5",
            "1,5",
            "",
            "-",
            ".5",
            "5.",
            "1234567890123456",
            "-0",
            "abc",
            "0x10",
            "+5",
            " 5",
        ] {
            assert!(!is_plain_number(text), "{text:?}");
        }
    }
}
