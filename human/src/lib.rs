/// Formats an unsigned 64-bit number into a human-readable byte string.
///
/// When `si` is `true`, uses 1000-based prefixes (kB, MB, GB...).
/// When `si` is `false`, uses 1024-based binary prefixes (kiB, MiB, GiB...).
pub fn uint(n: u64, si: bool) -> String {
    let num = n as f64;
    let unit: f64 = if si { 1000.0 } else { 1024.0 };

    if num < unit {
        return format!("{:.0} B", num);
    }

    let exp = (num.log(unit) as usize).min(6);

    let (pre, suffix) = if si {
        let prefixes = ["k", "M", "G", "T", "P", "E"];
        (prefixes[exp - 1], "B")
    } else {
        let prefixes = ["Ki", "Mi", "Gi", "Ti", "Pi", "Ei"];
        (prefixes[exp - 1], "B")
    };

    let val = num / unit.powi(exp as i32);

    if val == val.floor() {
        format!("{:.0} {}{}", val, pre, suffix)
    } else {
        format!("{:.1} {}{}", val, pre, suffix)
    }
}

/// Formats a floating-point value into a human-readable byte string.
///
/// `prec` controls decimal places. `si` selects 1000 vs 1024-based scaling.
pub fn float(f: f64, prec: usize, si: bool) -> String {
    let unit = if si { 1000.0 } else { 1024.0 };

    if f < unit {
        if f == f.floor() {
            return format!("{:.0} B", f);
        }
        return format!("{:.prec$} B", f);
    }

    let exp = (f.log(unit) as usize).clamp(1, 6);
    let (pre, suffix) = if si {
        let prefixes = ["k", "M", "G", "T", "P", "E"];
        (prefixes[exp - 1], "B")
    } else {
        let prefixes = ["Ki", "Mi", "Gi", "Ti", "Pi", "Ei"];
        (prefixes[exp - 1], "B")
    };
    let val = f / unit.powi(exp as i32);

    if val == val.floor() {
        format!("{:.0} {}{}", val, pre, suffix)
    } else {
        format!("{:.prec$} {}{}", val, pre, suffix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bytes() {
        assert_eq!(uint(0, false), "0 B");
        assert_eq!(uint(1, false), "1 B");
        assert_eq!(uint(512, false), "512 B");
        assert_eq!(uint(999, true), "999 B");
    }

    #[test]
    fn test_binary() {
        assert_eq!(uint(1024, false), "1 KiB");
        assert_eq!(uint(1536, false), "1.5 KiB");
        assert_eq!(uint(1048576, false), "1 MiB");
        assert_eq!(uint(1572864, false), "1.5 MiB");
        assert_eq!(uint(1073741824, false), "1 GiB");
        assert_eq!(uint(1099511627776, false), "1 TiB");
    }

    #[test]
    fn test_si() {
        assert_eq!(uint(1000, true), "1 kB");
        assert_eq!(uint(1500, true), "1.5 kB");
        assert_eq!(uint(1000000, true), "1 MB");
        assert_eq!(uint(1500000, true), "1.5 MB");
        assert_eq!(uint(1000000000, true), "1 GB");
        assert_eq!(uint(1000000000000, true), "1 TB");
    }

    #[test]
    fn test_whole_numbers() {
        assert_eq!(uint(1048576, false), "1 MiB");
        assert_eq!(uint(1000000, true), "1 MB");
    }

    #[test]
    fn test_float_binary() {
        assert_eq!(float(1536.0, 1, false), "1.5 KiB");
        assert_eq!(float(1048576.0, 1, false), "1 MiB");
        // Non-whole value
        assert_eq!(float(1572864.0, 1, false), "1.5 MiB");
    }

    #[test]
    fn test_float_si() {
        assert_eq!(float(1500.0, 1, true), "1.5 kB");
        assert_eq!(float(1000000.0, 1, true), "1 MB");
    }

    #[test]
    fn test_float_zero() {
        assert_eq!(float(0.0, 0, false), "0 B");
        assert_eq!(float(0.0, 0, true), "0 B");
    }

    #[test]
    fn test_uint_large_values() {
        // PiB and EiB
        assert_eq!(uint(1125899906842624, false), "1 PiB");
        assert_eq!(uint(1152921504606846976, false), "1 EiB");
        // PB and EB
        assert_eq!(uint(1000000000000000, true), "1 PB");
        assert_eq!(uint(1000000000000000000, true), "1 EB");
    }
}
