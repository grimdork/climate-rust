use std::env;

fn strip_quotes(s: &str) -> &str {
    let s = s.trim();
    if s.len() >= 2 {
        let bytes = s.as_bytes();
        if (bytes[0] == b'\'' && bytes[s.len() - 1] == b'\'')
            || (bytes[0] == b'"' && bytes[s.len() - 1] == b'"')
        {
            return &s[1..s.len() - 1];
        }
    }
    s
}

/// Returns the value of the environment variable `key`, or `alt` if unset.
pub fn get(key: &str, alt: &str) -> String {
    env::var(key).unwrap_or_else(|_| alt.to_string())
}

/// Returns `true`/`false` for truthy/falsy values, or `alt` if unset or unrecognised.
///
/// Recognised truthy values: `true`, `yes`, `on`, `1`, `t`
/// Recognised falsy values: `false`, `no`, `off`, `0`, `f`
pub fn get_bool(key: &str, alt: bool) -> bool {
    let v = match env::var(key) {
        Ok(v) => strip_quotes(&v).to_lowercase(),
        Err(_) => return alt,
    };
    if v.is_empty() {
        return alt;
    }
    match v.as_str() {
        "true" | "yes" | "on" | "1" | "t" => true,
        "false" | "no" | "off" | "0" | "f" => false,
        _ => alt,
    }
}

/// Returns the parsed `i64` value, or `alt` if unset or malformed.
///
/// Supports hex (`0x...`), octal (`0o...`), and binary (`0b...`) prefixes.
/// Underscores in numeric literals are ignored.
pub fn get_int(key: &str, alt: i64) -> i64 {
    let v = match env::var(key) {
        Ok(v) => strip_quotes(&v).replace('_', ""),
        Err(_) => return alt,
    };
    if v.is_empty() {
        return alt;
    }
    i64::from_str_radix_checked(&v).unwrap_or(alt)
}

/// Returns the parsed `f64` value, or `alt` if unset or malformed.
///
/// Underscores in numeric literals are ignored.
/// Commas are converted to dots when no dot is present (European decimal).
/// NaN and Inf values return `alt`.
pub fn get_float(key: &str, alt: f64) -> f64 {
    let v = match env::var(key) {
        Ok(v) => strip_quotes(&v).replace('_', ""),
        Err(_) => return alt,
    };
    if v.is_empty() {
        return alt;
    }
    let v = if v.contains(',') && !v.contains('.') {
        v.replace(',', ".")
    } else {
        v
    };
    match v.parse::<f64>() {
        Ok(x) if x.is_finite() => x,
        _ => alt,
    }
}

trait FromStrRadixChecked: Sized {
    fn from_str_radix_checked(s: &str) -> Option<Self>;
}

impl FromStrRadixChecked for i64 {
    fn from_str_radix_checked(s: &str) -> Option<Self> {
        let s = s.trim();
        if s.is_empty() {
            return None;
        }
        if s.len() > 2 {
            let (prefix, radix) = match &s[..2] {
                "0x" | "0X" => (&s[2..], 16),
                "0o" | "0O" => (&s[2..], 8),
                "0b" | "0B" => (&s[2..], 2),
                _ => (s, 10),
            };
            i64::from_str_radix(prefix, radix).ok()
        } else {
            s.parse().ok()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_and_fallback() {
        assert_eq!(get("UNLIKELY_VAR_XXXX", "fallback"), "fallback");
    }

    #[test]
    fn test_get_bool_truthy() {
        assert!(get_bool("UNLIKELY_VAR_XXXX", true));
        assert!(!get_bool("UNLIKELY_VAR_XXXX", false));
    }

    #[test]
    fn test_get_bool_parsing() {
        for val in ["true", "yes", "on", "1", "t"] {
            unsafe { std::env::set_var("CLIMATE_TEST_BOOL", val) };
            assert!(get_bool("CLIMATE_TEST_BOOL", false), "expected true for {val}");
        }
        for val in ["false", "no", "off", "0", "f"] {
            unsafe { std::env::set_var("CLIMATE_TEST_BOOL", val) };
            assert!(!get_bool("CLIMATE_TEST_BOOL", true), "expected false for {val}");
        }
        unsafe { std::env::remove_var("CLIMATE_TEST_BOOL") };
    }

    #[test]
    fn test_get_int_hex() {
        unsafe { std::env::set_var("CLIMATE_TEST_INT", "0xFF") };
        assert_eq!(get_int("CLIMATE_TEST_INT", 0), 255);
        unsafe { std::env::remove_var("CLIMATE_TEST_INT") };
    }

    #[test]
    fn test_get_int_underscore() {
        unsafe { std::env::set_var("CLIMATE_TEST_INT", "1_000_000") };
        assert_eq!(get_int("CLIMATE_TEST_INT", 0), 1_000_000);
        unsafe { std::env::remove_var("CLIMATE_TEST_INT") };
    }

    #[test]
    fn test_get_float_comma() {
        unsafe { std::env::set_var("CLIMATE_TEST_FLOAT", "3,14") };
        assert!((get_float("CLIMATE_TEST_FLOAT", 0.0) - 3.14).abs() < 1e-10);
        unsafe { std::env::remove_var("CLIMATE_TEST_FLOAT") };
    }

    #[test]
    fn test_strip_quotes() {
        assert_eq!(strip_quotes("'hello'"), "hello");
        assert_eq!(strip_quotes("\"hello\""), "hello");
        assert_eq!(strip_quotes("hello"), "hello");
    }
}
