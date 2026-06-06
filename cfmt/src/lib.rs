use std::io::{self, IsTerminal, Write};

// ── ANSI constants ──────────────────────────────────────────────────────────

pub const RESET: &str = "\x1b[0m";
pub const BLACK: &str = "\x1b[30;1m";
pub const RED: &str = "\x1b[31;1m";
pub const GREEN: &str = "\x1b[32;1m";
pub const YELLOW: &str = "\x1b[33;1m";
pub const BLUE: &str = "\x1b[34;1m";
pub const MAGENTA: &str = "\x1b[35;1m";
pub const CYAN: &str = "\x1b[36;1m";
pub const WHITE: &str = "\x1b[37;1m";

pub const GREY: &str = "\x1b[90;1m";
pub const LIGHT_RED: &str = "\x1b[91;1m";
pub const LIGHT_GREEN: &str = "\x1b[92;1m";
pub const LIGHT_YELLOW: &str = "\x1b[93;1m";
pub const LIGHT_BLUE: &str = "\x1b[94;1m";
pub const LIGHT_MAGENTA: &str = "\x1b[95;1m";
pub const LIGHT_CYAN: &str = "\x1b[96;1m";
pub const LIGHT_WHITE: &str = "\x1b[97;1m";

pub const BG_BLACK: &str = "\x1b[40m";
pub const BG_RED: &str = "\x1b[41m";
pub const BG_GREEN: &str = "\x1b[42m";
pub const BG_YELLOW: &str = "\x1b[43m";
pub const BG_BLUE: &str = "\x1b[44m";
pub const BG_MAGENTA: &str = "\x1b[45m";
pub const BG_CYAN: &str = "\x1b[46m";
pub const BG_WHITE: &str = "\x1b[47m";
pub const BG_GREY: &str = "\x1b[100m";
pub const BG_LIGHT_RED: &str = "\x1b[101m";
pub const BG_LIGHT_GREEN: &str = "\x1b[102m";
pub const BG_LIGHT_YELLOW: &str = "\x1b[103m";
pub const BG_LIGHT_BLUE: &str = "\x1b[104m";
pub const BG_LIGHT_MAGENTA: &str = "\x1b[105m";
pub const BG_LIGHT_CYAN: &str = "\x1b[106m";
pub const BG_LIGHT_WHITE: &str = "\x1b[107m";

pub const BOLD: &str = "\x1b[1m";
pub const FUZZY: &str = "\x1b[2;1m";
pub const ITALIC: &str = "\x1b[3;1m";
pub const UNDERSCORE: &str = "\x1b[4;1m";
pub const BLINK: &str = "\x1b[5;1m";
pub const FAST_BLINK: &str = "\x1b[6;1m";
pub const REVERSE: &str = "\x1b[7;1m";
pub const CONCEALED: &str = "\x1b[8;1m";
pub const STRIKETHROUGH: &str = "\x1b[9;1m";

// ── Tag resolution ──────────────────────────────────────────────────────────

fn tag_code(key: &str) -> Option<&'static str> {
    match key {
        "reset" => Some(RESET),
        "black" => Some(BLACK),
        "red" => Some(RED),
        "green" => Some(GREEN),
        "yellow" => Some(YELLOW),
        "blue" => Some(BLUE),
        "magenta" => Some(MAGENTA),
        "cyan" => Some(CYAN),
        "white" => Some(WHITE),
        "grey" | "gray" => Some(GREY),
        "lred" => Some(LIGHT_RED),
        "lgreen" => Some(LIGHT_GREEN),
        "lyellow" => Some(LIGHT_YELLOW),
        "lblue" => Some(LIGHT_BLUE),
        "lmagenta" => Some(LIGHT_MAGENTA),
        "lcyan" => Some(LIGHT_CYAN),
        "lwhite" => Some(LIGHT_WHITE),
        "bgblack" => Some(BG_BLACK),
        "bgred" => Some(BG_RED),
        "bggreen" => Some(BG_GREEN),
        "bgyellow" => Some(BG_YELLOW),
        "bgblue" => Some(BG_BLUE),
        "bgmagenta" => Some(BG_MAGENTA),
        "bgcyan" => Some(BG_CYAN),
        "bgwhite" => Some(BG_WHITE),
        "bggrey" | "bggray" => Some(BG_GREY),
        "bglred" => Some(BG_LIGHT_RED),
        "bglgreen" => Some(BG_LIGHT_GREEN),
        "bglyellow" => Some(BG_LIGHT_YELLOW),
        "bglblue" => Some(BG_LIGHT_BLUE),
        "bglmagenta" => Some(BG_LIGHT_MAGENTA),
        "bglcyan" => Some(BG_LIGHT_CYAN),
        "bglwhite" => Some(BG_LIGHT_WHITE),
        "bold" => Some(BOLD),
        "fuzzy" => Some(FUZZY),
        "italic" => Some(ITALIC),
        "under" => Some(UNDERSCORE),
        "blink" => Some(BLINK),
        "fast" => Some(FAST_BLINK),
        "reverse" => Some(REVERSE),
        "conceal" => Some(CONCEALED),
        "strike" => Some(STRIKETHROUGH),
        _ => None,
    }
}

// ── Parsing ──────────────────────────────────────────────────────────────────

fn parse_keyword(s: &str) -> (&str, &str) {
    let s = &s[1..];
    let end = s
        .bytes()
        .position(|b| !b.is_ascii_lowercase())
        .unwrap_or(s.len());
    let rest = &s[end..];
    (&s[..end], rest)
}

fn strip_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    let bytes = s.as_bytes();
    while i < s.len() {
        if bytes[i] == b'%' && i + 1 < s.len() && bytes[i + 1].is_ascii_lowercase() {
            let (key, rest) = parse_keyword(&s[i..]);
            if tag_code(key).is_some() {
                i = s.len() - rest.len();
                continue;
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

fn colour_inner<W: Write>(dst: &mut W, s: &str) -> io::Result<()> {
    if !should_colour() {
        return write!(dst, "{}", strip_tags(s));
    }

    let mut i = 0;
    let bytes = s.as_bytes();
    while i < s.len() {
        if bytes[i] == b'%' && i + 1 < s.len() && bytes[i + 1].is_ascii_lowercase() {
            let (key, rest) = parse_keyword(&s[i..]);
            let mut matched: Option<&'static str> = None;
            let mut remainder = "";
            for len in (1..=key.len()).rev() {
                if let Some(code) = tag_code(&key[..len]) {
                    matched = Some(code);
                    remainder = &key[len..];
                    break;
                }
            }
            if let Some(code) = matched {
                dst.write_all(code.as_bytes())?;
                i = s.len() - rest.len() - remainder.len();
            } else {
                dst.write_all(b"%")?;
                dst.write_all(key.as_bytes())?;
                i = s.len() - rest.len();
            }
        } else {
            dst.write_all(&bytes[i..i + 1])?;
            i += 1;
        }
    }
    Ok(())
}

fn should_colour() -> bool {
    if std::env::var("NO_COLOR").is_ok() {
        return false;
    }
    io::stdout().is_terminal()
}

// ── Public API ───────────────────────────────────────────────────────────────

pub fn is_terminal() -> bool {
    io::stdout().is_terminal()
}

pub fn print(s: &str) {
    let _ = colour_inner(&mut io::stdout(), s);
}

pub fn println(s: &str) {
    let mut out = io::stdout();
    let _ = colour_inner(&mut out, s);
    let _ = writeln!(out);
}

pub fn sprintf(s: &str) -> String {
    let mut buf = Vec::new();
    let _ = colour_inner(&mut buf, s);
    String::from_utf8(buf).unwrap_or_else(|_| s.to_string())
}

/// Prints `\n` to reset the line and then writes `s` with colour.
/// Useful for overwriting progress output.
pub fn println_reset(s: &str) {
    let mut out = io::stdout();
    let _ = writeln!(out);
    let _ = colour_inner(&mut out, s);
    let _ = writeln!(out);
}

// ── Macros ───────────────────────────────────────────────────────────────────

#[macro_export]
macro_rules! cfmt_print {
    ($fmt:literal $(, $arg:expr)* $(,)?) => {
        $crate::print(&format!($fmt $(, $arg)*))
    };
}

#[macro_export]
macro_rules! cfmt_println {
    ($fmt:literal $(, $arg:expr)* $(,)?) => {
        $crate::println(&format!($fmt $(, $arg)*))
    };
}

#[macro_export]
macro_rules! cfmt_sprintf {
    ($fmt:literal $(, $arg:expr)* $(,)?) => {
        $crate::sprintf(&format!($fmt $(, $arg)*))
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_keyword() {
        let (key, rest) = parse_keyword("%red hello");
        assert_eq!(key, "red");
        assert_eq!(rest, " hello");

        let (key, rest) = parse_keyword("%reset");
        assert_eq!(key, "reset");
        assert_eq!(rest, "");

        let (key, rest) = parse_keyword("%bold text");
        assert_eq!(key, "bold");
        assert_eq!(rest, " text");

        let (key, rest) = parse_keyword("%lred!");
        assert_eq!(key, "lred");
        assert_eq!(rest, "!");
    }

    #[test]
    fn test_tag_mapping() {
        assert_eq!(tag_code("red"), Some(RED));
        assert_eq!(tag_code("bold"), Some(BOLD));
        assert_eq!(tag_code("grey"), Some(GREY));
        assert_eq!(tag_code("gray"), Some(GREY));
        assert_eq!(tag_code("unknown"), None);
    }

    #[test]
    fn test_strip_tags() {
        let out = strip_tags("hello %red world");
        assert_eq!(out, "hello  world");
    }

    #[test]
    fn test_strip_multiple_tags() {
        let out = strip_tags("%red hello %bold world%reset");
        assert_eq!(out, " hello  world");
    }

    #[test]
    fn test_strip_tags_no_tags() {
        let out = strip_tags("plain text");
        assert_eq!(out, "plain text");
    }

    #[test]
    fn test_sprintf_no_colour() {
        let out = sprintf("Hello %s");
        assert_eq!(out, "Hello %s");
    }

    #[test]
    fn test_print_writes_to_buffer() {
        use std::io::Write;
        let mut buf = Vec::new();
        let _ = write!(buf, "{}", sprintf("%bold text"));
        let out = String::from_utf8(buf).unwrap();
        assert!(out.contains("text"));
    }

    #[test]
    fn test_no_color_env() {
        unsafe { std::env::set_var("NO_COLOR", "1") };
        assert!(!should_colour());
        unsafe { std::env::remove_var("NO_COLOR") };
    }
}
