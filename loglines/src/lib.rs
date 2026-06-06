//! Simple timestamped logging helpers.
//!
//! Uses `climate-cfmt` for colourised output (`cmsg!`).

/// Prints a formatted info message to stdout with a timestamp prefix.
#[macro_export]
macro_rules! msg {
    ($($arg:tt)*) => {{
        let now = $crate::now_string();
        let msg = format!($($arg)*);
        println!("{now}:{msg}");
    }};
}

/// Prints a formatted error message to stderr with a timestamp prefix.
#[macro_export]
macro_rules! err {
    ($($arg:tt)*) => {{
        let now = $crate::now_string();
        let msg = format!($($arg)*);
        eprintln!("{now}:{msg}");
    }};
}

/// Prints a colourised message to stdout with a timestamp prefix.
///
/// Timestamp is grey; message body is cyan. Respects `NO_COLOR`.
#[macro_export]
macro_rules! cmsg {
    ($($arg:tt)*) => {{
        use std::io::Write;
        let now = $crate::now_string();
        let msg = format!($($arg)*);
        climate_cfmt::println(&format!("%grey{now}:%reset %cyan{msg}%reset"));
    }};
}

/// Returns a detailed timestamp string in the format:
/// `"Wed Oct 25 14:30:00.123456 2026"`
pub fn now_string() -> String {
    let dur = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = dur.as_secs();
    let micros = dur.subsec_micros();

    // Use the `time` module via simple math — no external dep
    let days_since_epoch = secs / 86400;
    let time_secs = secs % 86400;
    let hours = time_secs / 3600;
    let minutes = (time_secs % 3600) / 60;
    let seconds = time_secs % 60;

    // Approximate date from days since epoch (1970-01-01)
    let (year, month, day, weekday_idx) = days_to_date(days_since_epoch);

    let weekdays = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let months = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun",
        "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];

    format!(
        "{} {} {:02} {:02}:{:02}:{:02}.{:06} {:04}",
        weekdays[weekday_idx as usize],
        months[(month - 1) as usize],
        day,
        hours,
        minutes,
        seconds,
        if micros > 0 { micros } else { 0 },
        year,
    )
}

// ── Date calculation (no deps) ───────────────────────────────────────────────

pub fn days_to_date(days: u64) -> (u64, u64, u64, u64) {
    // Algorithm from Howard Hinnant
    let z = days + 719468;
    let era = z / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };

    // Day of week (Sunday = 0, ... Saturday = 6)
    let weekday = (days + 4) % 7; // 1970-01-01 was Thursday

    (y, m, d, weekday)
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_now_string_format() {
        let s = crate::now_string();
        assert!(s.len() > 20);
        assert!(s.contains(':'));
    }

    #[test]
    fn test_days_to_date_epoch() {
        let (y, m, d, wd) = crate::days_to_date(0);
        assert_eq!(y, 1970);
        assert_eq!(m, 1);
        assert_eq!(d, 1);
        // 1970-01-01 was Thursday (Sun=0 => 4)
        assert_eq!(wd, 4);
    }

    #[test]
    fn test_days_to_date_year_boundary() {
        // 1971-01-01 = 365 days after epoch
        let (y, m, d, _) = crate::days_to_date(365);
        assert_eq!(y, 1971);
        assert_eq!(m, 1);
        assert_eq!(d, 1);
    }

    #[test]
    fn test_days_to_date_leap_year() {
        // 2024-02-29
        let (y, m, d, _) = crate::days_to_date(19782);
        assert_eq!(y, 2024);
        assert_eq!(m, 2);
        assert_eq!(d, 29);
    }

    #[test]
    fn test_days_to_date_post_leap() {
        // 2024-03-01 = day after leap day
        let (y, m, d, _) = crate::days_to_date(19783);
        assert_eq!(y, 2024);
        assert_eq!(m, 3);
        assert_eq!(d, 1);
    }

    #[test]
    fn test_days_to_date_consistency() {
        // Day 365 = 1971-01-01 (first full year boundary)
        let (y1, m1, d1, _) = crate::days_to_date(365);
        assert_eq!((y1, m1, d1), (1971, 1, 1));

        // Adding 365 days from a known point should advance one year
        let (y2, m2, d2, _) = crate::days_to_date(365 + 365);
        assert_eq!((y2, m2, d2), (1972, 1, 1));

        // Adding 366 (leap year 1972) more days
        let (y3, m3, d3, _) = crate::days_to_date(365 + 365 + 366);
        assert_eq!((y3, m3, d3), (1973, 1, 1));

        // 2024-01-01
        let (y4, _m4, _d4, _) = crate::days_to_date(19723);
        assert_eq!(y4, 2024);
    }
}
