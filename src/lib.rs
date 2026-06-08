//! # foundry-baseconv
//!
//! From-scratch base **2..36** conversion of arbitrary-length non-negative integers in pure,
//! zero-dependency Rust that also compiles to WebAssembly. Uses digit-array math (repeated division
//! on a `Vec` of digits), so it handles numbers far larger than `u128`. Part of the Foundry Tools
//! engines — behind the in-browser Base Converter.
//!
//! ```
//! assert_eq!(foundry_baseconv::convert("ff", 16, 10).unwrap(), "255");
//! ```

#![forbid(unsafe_code)]

const DIGITS: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";

fn digit_value(c: char) -> Option<u32> {
    let c = c.to_ascii_lowercase();
    match c {
        '0'..='9' => Some(c as u32 - '0' as u32),
        'a'..='z' => Some(c as u32 - 'a' as u32 + 10),
        _ => None,
    }
}

/// Convert `value` (a non-negative integer string in `from_base`) to `to_base`.
/// Bases must be 2..=36. Leading/trailing whitespace and `_` separators are ignored.
/// Returns a lowercase string, or an error for bad bases / invalid digits.
pub fn convert(value: &str, from_base: u32, to_base: u32) -> Result<String, String> {
    if !(2..=36).contains(&from_base) || !(2..=36).contains(&to_base) {
        return Err("bases must be in 2..=36".into());
    }
    let cleaned: String = value.chars().filter(|c| !c.is_whitespace() && *c != '_').collect();
    if cleaned.is_empty() {
        return Err("empty number".into());
    }

    // parse into big-endian digit array (each entry < from_base)
    let mut num: Vec<u32> = Vec::with_capacity(cleaned.len());
    for c in cleaned.chars() {
        let d = digit_value(c).ok_or_else(|| format!("invalid digit '{}'", c))?;
        if d >= from_base {
            return Err(format!("digit '{}' is not valid for base {}", c, from_base));
        }
        num.push(d);
    }

    // repeatedly divide the whole number (in from_base) by to_base, collecting remainders
    let mut out: Vec<u8> = Vec::new();
    // strip a single all-zero case up front
    if num.iter().all(|&d| d == 0) {
        return Ok("0".into());
    }
    let mut digits = num; // working big-endian digits in `from_base`
    while !digits.is_empty() {
        let mut quotient: Vec<u32> = Vec::with_capacity(digits.len());
        let mut rem: u64 = 0;
        for &d in &digits {
            let acc = rem * from_base as u64 + d as u64;
            quotient.push((acc / to_base as u64) as u32);
            rem = acc % to_base as u64;
        }
        out.push(DIGITS[rem as usize]);
        // trim leading zeros of quotient
        let first_nonzero = quotient.iter().position(|&d| d != 0).unwrap_or(quotient.len());
        digits = quotient[first_nonzero..].to_vec();
    }
    out.reverse();
    Ok(String::from_utf8(out).unwrap())
}

/// Convert `value` (in `from_base`) to binary, octal, decimal and hex at once.
pub fn to_common(value: &str, from_base: u32) -> Result<(String, String, String, String), String> {
    Ok((
        convert(value, from_base, 2)?,
        convert(value, from_base, 8)?,
        convert(value, from_base, 10)?,
        convert(value, from_base, 16)?,
    ))
}

/// WebAssembly bindings (only built for wasm32).
#[cfg(target_arch = "wasm32")]
mod wasm {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    pub fn convert(value: &str, from_base: u32, to_base: u32) -> Result<String, JsError> {
        super::convert(value, from_base, to_base).map_err(|e| JsError::new(&e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_roundtrips() {
        assert_eq!(convert("ff", 16, 10).unwrap(), "255");
        assert_eq!(convert("255", 10, 16).unwrap(), "ff");
        assert_eq!(convert("11111111", 2, 16).unwrap(), "ff");
        assert_eq!(convert("0", 10, 2).unwrap(), "0");
        assert_eq!(convert("z", 36, 10).unwrap(), "35");
        assert_eq!(convert("10", 2, 10).unwrap(), "2");
    }

    #[test]
    fn big_integer_beyond_u128() {
        // 41-digit decimal > u128::MAX, verified against Node BigInt
        let dec = "12345678901234567890123456789012345678901";
        let b36 = convert(dec, 10, 36).unwrap();
        assert_eq!(b36, "f9v37e7dypp8ct9prnx26cgdh1");
        // round-trip back to decimal
        assert_eq!(convert(&b36, 36, 10).unwrap(), dec);
    }

    #[test]
    fn cross_base_roundtrip_property() {
        let dec = "987654321987654321987654321";
        for base in [2u32, 7, 16, 32, 36] {
            let conv = convert(dec, 10, base).unwrap();
            assert_eq!(convert(&conv, base, 10).unwrap(), dec, "base {}", base);
        }
    }

    #[test]
    fn rejects_invalid() {
        assert!(convert("9", 2, 10).is_err()); // 9 not valid in base 2
        assert!(convert("g", 16, 10).is_err()); // g not valid in base 16
        assert!(convert("10", 1, 10).is_err()); // base < 2
        assert!(convert("10", 10, 37).is_err()); // base > 36
        assert!(convert("", 10, 2).is_err()); // empty
    }

    #[test]
    fn ignores_separators_and_whitespace() {
        assert_eq!(convert(" ff_ff ", 16, 10).unwrap(), "65535");
    }
}
