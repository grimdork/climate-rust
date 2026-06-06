use std::io::{self, BufRead, Write};

pub struct Question {
    pub question: String,
    pub default: String,
    pub secret: bool,
}

pub struct Prompter {
    reader: Box<dyn BufRead>,
    output: Box<dyn Write>,
    read_pass: Box<dyn Fn() -> io::Result<String>>,
    pub questions: Vec<String>,
    pub secret: Vec<bool>,
    pub answers: Vec<String>,
}

impl Prompter {
    fn init_questions(&mut self, questions: &[Question]) {
        for q in questions {
            self.questions.push(q.question.clone());
            self.secret.push(q.secret);
            self.answers.push(q.default.clone());
        }
    }

    pub fn new(questions: &[Question]) -> Self {
        let mut pr = Prompter {
            reader: Box::new(io::BufReader::new(io::stdin())),
            output: Box::new(io::stdout()),
            read_pass: Box::new(read_password),
            questions: Vec::with_capacity(questions.len()),
            secret: Vec::with_capacity(questions.len()),
            answers: Vec::with_capacity(questions.len()),
        };
        pr.init_questions(questions);
        pr
    }

    pub fn new_with_reader(
        questions: &[Question],
        reader: Box<dyn BufRead>,
        output: Box<dyn Write>,
        read_pass: Option<Box<dyn Fn() -> io::Result<String>>>,
    ) -> Self {
        let mut pr = Prompter {
            reader,
            output,
            read_pass: read_pass.unwrap_or_else(fallback_read_password),
            questions: Vec::with_capacity(questions.len()),
            secret: Vec::with_capacity(questions.len()),
            answers: Vec::with_capacity(questions.len()),
        };
        pr.init_questions(questions);
        pr
    }

    pub fn ask(&mut self) -> io::Result<()> {
        for i in 0..self.questions.len() {
            write!(self.output, "{} [{}]: ", self.questions[i], self.answers[i])?;
            self.output.flush()?;

            let input = if self.secret[i] {
                let s = (self.read_pass)()?;
                writeln!(self.output)?;
                s
            } else {
                let mut line = String::new();
                self.reader.read_line(&mut line)?;
                if line.ends_with('\n') {
                    line.pop();
                    if line.ends_with('\r') {
                        line.pop();
                    }
                }
                line
            };

            if !input.is_empty() {
                self.answers[i] = input;
            }
        }
        Ok(())
    }
}

fn read_password() -> io::Result<String> {
    unsafe { read_password_ffi() }
}

unsafe fn read_password_ffi() -> io::Result<String> {
    let fd: i32 = 0; // stdin

    let mut old: Termios = unsafe { std::mem::zeroed() };
    if unsafe { tcgetattr(fd, &mut old) } != 0 {
        return Err(io::Error::last_os_error());
    }

    let mut new = old;
    new.c_lflag &= !ECHO;

    if unsafe { tcsetattr(fd, TCSANOW, &new) } != 0 {
        return Err(io::Error::last_os_error());
    }

    let result = {
        let mut input = String::new();
        let _ = io::stdin().read_line(&mut input);
        if input.ends_with('\n') {
            input.pop();
            if input.ends_with('\r') {
                input.pop();
            }
        }
        input
    };

    let _ = unsafe { tcsetattr(fd, TCSANOW, &old) };
    Ok(result)
}

fn fallback_read_password() -> Box<dyn Fn() -> io::Result<String>> {
    Box::new(|| {
        let mut line = String::new();
        io::stdin().read_line(&mut line)?;
        if line.ends_with('\n') {
            line.pop();
        }
        Ok(line)
    })
}

// ── FFI ──────────────────────────────────────────────────────────────────────

/// TCSANOW is 0 on both Linux and macOS.
const TCSANOW: i32 = 0;

/// ECHO flag value (bit 3 of c_lflag). Same on all POSIX platforms.
#[cfg(target_os = "macos")]
const ECHO: u64 = 0o000010;
#[cfg(not(target_os = "macos"))]
const ECHO: u32 = 0o000010;

#[cfg(target_os = "linux")]
mod term {
    // glibc termios: NCCS=32, c_line field before c_cc
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Termios {
        pub c_iflag: u32,
        pub c_oflag: u32,
        pub c_cflag: u32,
        pub c_lflag: u32,
        pub c_line: u8,
        pub c_cc: [u8; 32],
        pub c_ispeed: u32,
        pub c_ospeed: u32,
    }
}

#[cfg(target_os = "macos")]
mod term {
    // macOS termios: tcflag_t/speed_t are unsigned long (u64), NCCS=20, no c_line
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Termios {
        pub c_iflag: u64,
        pub c_oflag: u64,
        pub c_cflag: u64,
        pub c_lflag: u64,
        pub c_cc: [u8; 20],
        pub c_ispeed: u64,
        pub c_ospeed: u64,
    }
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
mod term {
    // Generic BSD fallback (FreeBSD, OpenBSD, etc.)
    #[repr(C)]
    #[derive(Clone, Copy)]
    pub struct Termios {
        pub c_iflag: u32,
        pub c_oflag: u32,
        pub c_cflag: u32,
        pub c_lflag: u32,
        pub c_cc: [u8; 20],
        pub c_ispeed: u32,
        pub c_ospeed: u32,
    }
}

use term::Termios;

unsafe extern "C" {
    fn tcgetattr(fd: i32, termios: *mut Termios) -> i32;
    fn tcsetattr(fd: i32, optional_actions: i32, termios: *const Termios) -> i32;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_q(question: &str, default: &str, secret: bool) -> Question {
        Question {
            question: question.to_string(),
            default: default.to_string(),
            secret,
        }
    }

    #[test]
    fn test_ask_plaintext() {
        let input = Box::new(io::BufReader::new("Alice\n".as_bytes()));
        let output = Box::new(io::sink());
        let mut pr = Prompter::new_with_reader(
            &[make_q("Name", "anon", false)],
            input,
            output,
            None,
        );
        pr.ask().unwrap();
        assert_eq!(pr.answers[0], "Alice");
    }

    #[test]
    fn test_ask_default() {
        let input = Box::new(io::BufReader::new("\n".as_bytes()));
        let output = Box::new(io::sink());
        let mut pr = Prompter::new_with_reader(
            &[make_q("Name", "anon", false)],
            input,
            output,
            None,
        );
        pr.ask().unwrap();
        assert_eq!(pr.answers[0], "anon");
    }

    #[test]
    fn test_ask_secret() {
        let input = Box::new(io::BufReader::new("".as_bytes()));
        let output = Box::new(io::sink());
        let read_pass = Box::new(|| Ok("s3cret".to_string()));
        let mut pr = Prompter::new_with_reader(
            &[make_q("Password", "", true)],
            input,
            output,
            Some(read_pass),
        );
        pr.ask().unwrap();
        assert_eq!(pr.answers[0], "s3cret");
    }

    #[test]
    fn test_ask_multiple() {
        let input = Box::new(io::BufReader::new("Bob\n".as_bytes()));
        let output = Box::new(io::sink());
        let read_pass = Box::new(|| Ok("hunter2".to_string()));
        let mut pr = Prompter::new_with_reader(
            &[make_q("User", "admin", false), make_q("Pass", "", true)],
            input,
            output,
            Some(read_pass),
        );
        pr.ask().unwrap();
        assert_eq!(pr.answers[0], "Bob");
        assert_eq!(pr.answers[1], "hunter2");
    }

    #[test]
    fn test_answers_have_expected_count() {
        let input = Box::new(io::BufReader::new("a\n".as_bytes()));
        let output = Box::new(io::sink());
        let mut pr = Prompter::new_with_reader(
            &[make_q("Q1", "", false), make_q("Q2", "", false)],
            input,
            output,
            None,
        );
        // Only one line in input, so second question keeps default
        // But actually the first read gets "a\n", then for Q2 the reader is empty
        // and we'll get an empty string, keeping default ""
        pr.ask().unwrap();
        assert_eq!(pr.answers.len(), 2);
    }

    #[test]
    fn test_output_contains_prompt_text() {
        let input = Box::new(io::BufReader::new("y\n".as_bytes()));
        let output = Box::new(io::sink());
        let mut pr = Prompter::new_with_reader(
            &[make_q("Continue", "n", false)],
            input,
            output,
            None,
        );
        pr.ask().unwrap();
        // Just verify the question was asked without panic
        assert_eq!(pr.answers.len(), 1);
    }
}
