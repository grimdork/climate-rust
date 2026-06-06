use std::collections::HashMap;
use std::fmt::Display;
use std::io::{self, Write};
use std::sync::RwLock;
use std::time::{SystemTime, UNIX_EPOCH};

pub type TokenFunc = fn(modifier: &str) -> Option<String>;

#[derive(Default)]
pub struct Options {
    pub sort_maps: bool,
    pub disable_colour: bool,
}

static TOKENS: Lazy<RwLock<HashMap<&'static str, TokenFunc>>> =
    Lazy::new(|| RwLock::new(default_tokens()));

static ALIASES: Lazy<RwLock<HashMap<&'static str, &'static str>>> =
    Lazy::new(|| RwLock::new(default_aliases()));

// ── Default tokens ──────────────────────────────────────────────────────────

fn default_tokens() -> HashMap<&'static str, TokenFunc> {
    let mut m: HashMap<&'static str, TokenFunc> = HashMap::new();
    m.insert("date", |m| {
        if m.is_empty() {
            Some(rfc2822_date())
        } else {
            None
        }
    });
    m.insert("tzdate", tzdate);
    m.insert("time", |m| {
        if m.is_empty() {
            Some(time_str())
        } else {
            None
        }
    });
    m.insert("stamp", |m| {
        if m.is_empty() {
            Some(rfc3339_stamp())
        } else {
            None
        }
    });
    m.insert("year", |m| {
        if m.is_empty() {
            Some(year_str())
        } else {
            None
        }
    });
    m.insert("month", |m| {
        if m.is_empty() {
            Some(month_name())
        } else {
            None
        }
    });
    m.insert("monthnum", |m| {
        if m.is_empty() {
            Some(month_num())
        } else {
            None
        }
    });
    m.insert("day", |m| {
        if m.is_empty() {
            Some(day_str())
        } else {
            None
        }
    });
    m.insert("dow", |m| {
        if m.is_empty() {
            Some(weekday_short())
        } else {
            None
        }
    });
    m.insert("dayofweek", |m| {
        if m.is_empty() {
            Some(weekday_long())
        } else {
            None
        }
    });
    m.insert("hour", |m| {
        if m.is_empty() {
            Some(hour_str())
        } else {
            None
        }
    });
    m.insert("min", |m| {
        if m.is_empty() {
            Some(min_str())
        } else {
            None
        }
    });
    m.insert("sec", |m| {
        if m.is_empty() {
            Some(sec_str())
        } else {
            None
        }
    });
    m.insert("tzoffset", tzoffset);
    m.insert("tzsecs", tzsecs);
    m.insert("tzname", tzname);
    m.insert("logstamp", |m| {
        if m.is_empty() {
            Some(logstamp_str())
        } else {
            None
        }
    });
    m
}

fn default_aliases() -> HashMap<&'static str, &'static str> {
    let mut m = HashMap::new();
    m.insert("danger", "red bold");
    m.insert("warning", "yellow bold");
    m.insert("info", "blue");
    m.insert("success", "green");
    m.insert("muted", "dim");
    m
}

// ── Time helpers ─────────────────────────────────────────────────────────────

fn epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn epoch_micros() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_micros() as u64
}

fn split_time(secs: u64) -> (u64, u64, u64, u64, u64, u64, u64) {
    let days = secs / 86400;
    let t = secs % 86400;
    let h = t / 3600;
    let m = (t % 3600) / 60;
    let s = t % 60;

    let (yr, mo, d, wd) = climate_loglines::days_to_date(days);
    (yr, mo, d, wd, h, m, s)
}

fn rfc2822_date() -> String {
    let s = epoch_secs();
    let (y, mo, d, wd, h, m, sec) = split_time(s);
    let wds = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let mos = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{} {} {:02} {:02}:{:02}:{:02} {}",
        wds[wd as usize], mos[(mo - 1) as usize], d, h, m, sec, y
    )
}

fn time_str() -> String {
    let s = epoch_secs();
    let (_, _, _, _, h, m, sec) = split_time(s);
    format!("{h:02}:{m:02}:{sec:02}")
}

fn rfc3339_stamp() -> String {
    rfc2822_date()
}

fn year_str() -> String {
    let (y, _, _, _, _, _, _) = split_time(epoch_secs());
    format!("{y}")
}

fn month_name() -> String {
    let mos = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let (_, mo, _, _, _, _, _) = split_time(epoch_secs());
    mos[(mo - 1) as usize].to_string()
}

fn month_num() -> String {
    let (_, mo, _, _, _, _, _) = split_time(epoch_secs());
    format!("{mo:02}")
}

fn day_str() -> String {
    let (_, _, d, _, _, _, _) = split_time(epoch_secs());
    format!("{d:02}")
}

fn weekday_short() -> String {
    let wds = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let (_, _, _, wd, _, _, _) = split_time(epoch_secs());
    wds[wd as usize].to_string()
}

fn weekday_long() -> String {
    let wds = [
        "Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday",
    ];
    let (_, _, _, wd, _, _, _) = split_time(epoch_secs());
    wds[wd as usize].to_string()
}

fn hour_str() -> String {
    let (_, _, _, _, h, _, _) = split_time(epoch_secs());
    format!("{h:02}")
}

fn min_str() -> String {
    let (_, _, _, _, _, m, _) = split_time(epoch_secs());
    format!("{m:02}")
}

fn sec_str() -> String {
    let (_, _, _, _, _, _, s) = split_time(epoch_secs());
    format!("{s:02}")
}

fn tzoffset(_modifier: &str) -> Option<String> {
    Some("+0000".to_string())
}

fn tzsecs(_modifier: &str) -> Option<String> {
    Some("0".to_string())
}

fn tzname(_modifier: &str) -> Option<String> {
    Some("UTC".to_string())
}

fn tzdate(_modifier: &str) -> Option<String> {
    Some(rfc2822_date())
}

fn logstamp_str() -> String {
    let us = epoch_micros();
    let secs = us / 1_000_000;
    let micro = us % 1_000_000;
    let (y, mo, d, wd, h, m, s) = split_time(secs);
    let wds = ["Sun", "Mon", "Tue", "Wed", "Thu", "Fri", "Sat"];
    let mos = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    format!(
        "{} {} {:02} {:02}:{:02}:{:02}.{:06} {}",
        wds[wd as usize], mos[(mo - 1) as usize], d, h, m, s, micro, y
    )
}

// ── Colour escape helpers ────────────────────────────────────────────────────

fn token_escape(tok: &str) -> Option<&'static str> {
    match tok {
        "@" | "reset" => Some("\x1b[0m"),
        "bold" => Some("\x1b[1m"),
        "dim" => Some("\x1b[2m"),
        "italic" => Some("\x1b[3m"),
        "underline" => Some("\x1b[4m"),
        "inverse" | "invert" => Some("\x1b[7m"),
        "hidden" => Some("\x1b[8m"),
        "black" => Some("\x1b[30m"),
        "red" => Some("\x1b[31m"),
        "green" => Some("\x1b[32m"),
        "yellow" => Some("\x1b[33m"),
        "blue" => Some("\x1b[34m"),
        "magenta" => Some("\x1b[35m"),
        "cyan" => Some("\x1b[36m"),
        "white" => Some("\x1b[37m"),
        "bgblack" => Some("\x1b[40m"),
        "bgred" => Some("\x1b[41m"),
        "bggreen" => Some("\x1b[42m"),
        "bgyellow" => Some("\x1b[43m"),
        "bgblue" => Some("\x1b[44m"),
        "bgmagenta" => Some("\x1b[45m"),
        "bgcyan" => Some("\x1b[46m"),
        "bgwhite" => Some("\x1b[47m"),
        _ => None,
    }
}

// ── Rendering ────────────────────────────────────────────────────────────────

fn strip_ansi(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            while let Some(&c) = chars.peek() {
                chars.next();
                if c == 'm' {
                    break;
                }
            }
        } else {
            out.push(ch);
        }
    }
    out
}

fn colour_enabled() -> bool {
    std::env::var("NO_COLOR").is_err()
}

fn render_with_chars(
    open: char,
    close: char,
    _opts: &Options,
    format: &str,
    args: &[&dyn Display],
) -> String {
    let mut out = String::with_capacity(format.len());
    let mut arg_idx = 0;
    let chars: Vec<char> = format.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch != open && ch != close {
            out.push(ch);
            i += 1;
            continue;
        }
        if ch == open {
            if i + 1 < chars.len() && chars[i + 1] == open {
                out.push(open);
                i += 2;
                continue;
            }
            if i + 1 < chars.len() && chars[i + 1] == close {
                if arg_idx < args.len() {
                    use std::fmt::Write;
                    let _ = write!(out, "{}", args[arg_idx]);
                    arg_idx += 1;
                } else {
                    out.push(open);
                    out.push(close);
                }
                i += 2;
                continue;
            }
            let mut j = i + 1;
            while j < chars.len() && chars[j] != close {
                j += 1;
            }
            if j >= chars.len() {
                out.push(open);
                i += 1;
                continue;
            }
            let token: String = chars[i + 1..j].iter().collect();
            if write_token(&mut out, &token, 0) {
                i = j + 1;
                continue;
            }
            out.push(open);
            out.push_str(&token);
            out.push(close);
            i = j + 1;
            continue;
        }
        if i + 1 < chars.len() && chars[i + 1] == close {
            out.push(close);
            i += 2;
            continue;
        }
        out.push(close);
        i += 1;
    }

    for j in arg_idx..args.len() {
        if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
        use std::fmt::Write;
        let _ = write!(out, "{}", args[j]);
    }

    out
}

fn write_token(out: &mut String, tok: &str, depth: usize) -> bool {
    if depth > 8 {
        return false;
    }
    let tok_lower = tok.to_lowercase();

    if let Ok(aliases) = ALIASES.read()
        && let Some(&exp) = aliases.get(tok_lower.as_str()) {
        for part in exp.split_whitespace() {
            write_token(out, part, depth + 1);
        }
        return true;
    }

    let (name, modifier) = split_token(&tok_lower);
    if let Ok(tokens) = TOKENS.read()
        && let Some(&func) = tokens.get(name.as_str())
        && let Some(v) = func(&modifier) {
        out.push_str(&v);
        return true;
    }

    if let Some(esc) = token_escape(&tok_lower) {
        if colour_enabled() {
            out.push_str(esc);
        }
        return true;
    }

    false
}

fn split_token(tok: &str) -> (String, String) {
    if let Some(idx) = tok.find(':') {
        (tok[..idx].to_string(), tok[idx + 1..].to_string())
    } else {
        (tok.to_string(), String::new())
    }
}

// ── Public API ───────────────────────────────────────────────────────────────

pub fn render(format: &str, args: &[&dyn Display]) -> String {
    render_with_chars('{', '}', &Options::default(), format, args)
}

pub fn render_plain(format: &str, args: &[&dyn Display]) -> String {
    strip_ansi(&render_with_chars('{', '}', &Options::default(), format, args))
}

pub fn fprint(w: &mut dyn Write, format: &str, args: &[&dyn Display]) -> io::Result<()> {
    write!(w, "{}", render(format, args))
}

pub fn fprintln(w: &mut dyn Write, format: &str, args: &[&dyn Display]) -> io::Result<()> {
    let s = render(format, args);
    if !s.ends_with('\n') {
        writeln!(w, "{s}")
    } else {
        write!(w, "{s}")
    }
}

pub fn flog(w: &mut dyn Write, format: &str, args: &[&dyn Display]) -> io::Result<()> {
    write!(w, "{}", render_plain(format, args))
}

pub fn flogln(w: &mut dyn Write, format: &str, args: &[&dyn Display]) -> io::Result<()> {
    let s = render_plain(format, args);
    if !s.ends_with('\n') {
        writeln!(w, "{s}")
    } else {
        write!(w, "{s}")
    }
}

pub fn print(format: &str, args: &[&dyn Display]) {
    let _ = fprint(&mut io::stdout(), format, args);
}

pub fn println(format: &str, args: &[&dyn Display]) {
    let _ = fprintln(&mut io::stdout(), format, args);
}

pub fn log(format: &str, args: &[&dyn Display]) {
    let _ = flog(&mut io::stdout(), format, args);
}

pub fn logln(format: &str, args: &[&dyn Display]) {
    let _ = flogln(&mut io::stdout(), format, args);
}

pub fn add_alias(name: &'static str, expansion: &'static str) {
    if let Ok(mut a) = ALIASES.write() {
        a.insert(name, expansion);
    }
}

pub fn delete_alias(name: &str) {
    if let Ok(mut a) = ALIASES.write() {
        a.remove(name);
    }
}

pub fn add_token(name: &'static str, func: TokenFunc) {
    if let Ok(mut t) = TOKENS.write() {
        t.insert(name, func);
    }
}

pub fn delete_token(name: &str) {
    if let Ok(mut t) = TOKENS.write() {
        t.remove(name);
    }
}

// ── Lazy polyfill (no once_cell dep) ─────────────────────────────────────────

struct Lazy<T> {
    cell: std::sync::OnceLock<T>,
    init: fn() -> T,
}

impl<T> Lazy<T> {
    const fn new(init: fn() -> T) -> Self {
        Lazy {
            cell: std::sync::OnceLock::new(),
            init,
        }
    }
}

impl<T> std::ops::Deref for Lazy<T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.cell.get_or_init(self.init)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── Basic placeholder tests ───────────────────────────────────────────────

    #[test]
    fn test_placeholder_single() {
        let result = render("Hello {}", &[&"world"]);
        assert_eq!(result, "Hello world");
    }

    #[test]
    fn test_placeholder_multiple() {
        let result = render("{} and {}", &[&"first", &"second"]);
        assert_eq!(result, "first and second");
    }

    #[test]
    fn test_placeholder_extra_args_appended() {
        let result = render("{}", &[&"a", &"b", &"c"]);
        assert_eq!(result, "a b c");
    }

    #[test]
    fn test_placeholder_missing_arg_leaves_unchanged() {
        let result = render("a {} b {}", &[&"x"]);
        assert_eq!(result, "a x b {}");
    }

    #[test]
    fn test_escape_doubled_delimiters() {
        let result = render("{{red}}", &[] as &[&dyn Display]);
        assert_eq!(result, "{red}");
    }

    // ── Display / Error type support ──────────────────────────────────────────

    struct TestDisplay(i32);
    impl std::fmt::Display for TestDisplay {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "val:{}", self.0)
        }
    }

    #[test]
    fn test_custom_display_type() {
        let result = render("value = {}", &[&TestDisplay(42)]);
        assert_eq!(result, "value = val:42");
    }

    #[test]
    fn test_error_type_in_placeholder() {
        let err: Box<dyn std::error::Error> = "oops".into();
        let result = render("error: {}", &[&err]);
        assert_eq!(result, "error: oops");
    }

    // ── Colour / style tokens ─────────────────────────────────────────────────

    #[test]
    fn test_colour_tokens() {
        let result = render("{red}error{@}", &[] as &[&dyn Display]);
        assert!(result.contains('\x1b'));
    }

    #[test]
    fn test_unknown_token_passes_through() {
        let result = render("{notacolour}hi", &[] as &[&dyn Display]);
        assert_eq!(result, "{notacolour}hi");
    }

    #[test]
    fn test_multiple_style_tokens() {
        let result = render("{bold}{red}warn{@}", &[] as &[&dyn Display]);
        assert!(result.contains("\x1b[1m"));
        assert!(result.contains("\x1b[31m"));
        assert!(result.contains("\x1b[0m"));
    }

    #[test]
    fn test_plain_text_strips_ansi() {
        let coloured = render("{red}text{@}", &[] as &[&dyn Display]);
        let plain = render_plain("{red}text{@}", &[] as &[&dyn Display]);
        assert!(coloured.contains('\x1b'));
        assert!(!plain.contains('\x1b'));
    }

    // ── Writer variants ───────────────────────────────────────────────────────

    #[test]
    fn test_fprint_writes_to_buffer() {
        let mut buf = Vec::new();
        fprint(&mut buf, "hello {}", &[&"world"]).unwrap();
        assert_eq!(String::from_utf8(buf).unwrap(), "hello world");
    }

    #[test]
    fn test_fprintln_appends_newline() {
        let mut buf = Vec::new();
        fprintln(&mut buf, "hello", &[] as &[&dyn Display]).unwrap();
        assert_eq!(String::from_utf8(buf).unwrap(), "hello\n");
    }

    #[test]
    fn test_fprintln_no_double_newline() {
        let mut buf = Vec::new();
        fprintln(&mut buf, "hello\n", &[] as &[&dyn Display]).unwrap();
        assert_eq!(String::from_utf8(buf).unwrap(), "hello\n");
    }

    #[test]
    fn test_flog_removes_ansi() {
        let mut buf = Vec::new();
        flog(&mut buf, "{red}text{@}", &[] as &[&dyn Display]).unwrap();
        let out = String::from_utf8(buf).unwrap();
        assert!(!out.contains('\x1b'));
    }

    #[test]
    fn test_flogln_removes_ansi_adds_newline() {
        let mut buf = Vec::new();
        flogln(&mut buf, "{green}ok{@}", &[] as &[&dyn Display]).unwrap();
        let out = String::from_utf8(buf).unwrap();
        assert!(!out.contains('\x1b'));
        assert!(out.ends_with('\n'));
    }

    // ── Alias registry ───────────────────────────────────────────────────────

    #[test]
    fn test_predefined_alias_danger() {
        let result = render("{danger}uh oh{@}", &[] as &[&dyn Display]);
        assert!(result.contains("\x1b[31m"));
        assert!(result.contains("\x1b[1m"));
    }

    #[test]
    fn test_add_and_use_custom_alias() {
        add_alias("note", "magenta italic");
        let result = render("{note}reminder{@}", &[] as &[&dyn Display]);
        assert!(result.contains("\x1b[35m"));
        assert!(result.contains("\x1b[3m"));
        delete_alias("note");
    }

    #[test]
    fn test_delete_alias_falls_back() {
        add_alias("tmp", "bold");
        delete_alias("tmp");
        let result = render("{tmp}x", &[] as &[&dyn Display]);
        assert_eq!(result, "{tmp}x");
    }

    // ── Custom token registry ─────────────────────────────────────────────────

    #[test]
    fn test_add_and_use_custom_token() {
        add_token("appname", |m| {
            if m == "short" { Some("c".into()) } else { Some("climate".into()) }
        });
        let result = render("{appname}", &[] as &[&dyn Display]);
        assert_eq!(result, "climate");
        let result2 = render("{appname:short}", &[] as &[&dyn Display]);
        assert_eq!(result2, "c");
        delete_token("appname");
    }

    #[test]
    fn test_delete_token_removes() {
        add_token("tmp", |_| Some("x".into()));
        delete_token("tmp");
        let result = render("{tmp}", &[] as &[&dyn Display]);
        assert_eq!(result, "{tmp}");
    }

    // ── Time tokens (smoke tests) ─────────────────────────────────────────────

    #[test]
    fn test_time_token() {
        let result = render("{time}", &[] as &[&dyn Display]);
        // HH:MM:SS format
        assert_eq!(result.len(), 8);
        assert_eq!(result.chars().nth(2).unwrap(), ':');
        assert_eq!(result.chars().nth(5).unwrap(), ':');
    }

    #[test]
    fn test_date_token() {
        let result = render("{date}", &[] as &[&dyn Display]);
        // e.g. "Tue Jan 14 14:32:11 2025"
        assert!(result.len() > 20);
    }

    #[test]
    fn test_year_token() {
        let result = render("{year}", &[] as &[&dyn Display]);
        let y: u64 = result.parse().unwrap();
        assert!(y >= 2024);
    }

    // ── Edge cases ────────────────────────────────────────────────────────────

    #[test]
    fn test_empty_format_string() {
        let result = render("", &[] as &[&dyn Display]);
        assert_eq!(result, "");
    }

    #[test]
    fn test_no_placeholders() {
        let result = render("plain text", &[] as &[&dyn Display]);
        assert_eq!(result, "plain text");
    }

    #[test]
    fn test_no_args_at_all() {
        let result = render("static {}", &[] as &[&dyn Display]);
        assert_eq!(result, "static {}");
    }

    // ── Strip ANSI ────────────────────────────────────────────────────────────

    #[test]
    fn test_strip_ansi_removes_all_escapes() {
        let input = "\x1b[31mred\x1b[0m";
        let result = strip_ansi(input);
        assert_eq!(result, "red");
    }

    #[test]
    fn test_strip_ansi_preserves_plain() {
        let input = "hello world";
        let result = strip_ansi(input);
        assert_eq!(result, "hello world");
    }
}
