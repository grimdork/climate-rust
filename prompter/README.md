# climate-prompter
A simple, interactive tool for terminal-based user input.

`climate-prompter` makes it easy to ask questions in the terminal, handle default answers when the user just hits Enter, and securely hide sensitive input like passwords.

## Usage

```rust
use climate_prompter::{Prompter, Question};

let mut pr = Prompter::new(&[
    Question { question: "Username".into(), default: "admin".into(), secret: false },
    Question { question: "Password".into(), default: String::new(), secret: true },
]);

pr.ask().unwrap();
println!("User: {}", pr.answers[0]);
println!("Pass: {}", pr.answers[1]);
```

Output:
```
Username [admin]: alice
Password []:
User: alice
Pass: s3cret
```

If the user presses Enter without typing anything, the default value is kept.

### Secret input

Any question with `secret: true` suppresses terminal echo, so typed characters are not visible. This uses raw terminal ioctl — no external dependencies.

### Testing with custom I/O

For testing or automation, use `new_with_reader` to inject a custom input source:

```rust
use std::io::BufReader;

let input = "testuser\n".as_bytes();
let fake_pass = || Ok("testpass".to_string());

let mut pr = Prompter::new_with_reader(
    &[Question { question: "User".into(), default: "admin".into(), secret: false },
      Question { question: "Pass".into(), default: String::new(), secret: true }],
    Box::new(BufReader::new(input)),
    Box::new(std::io::sink()),
    Some(Box::new(fake_pass)),
);

pr.ask().unwrap();
println!("{}", pr.answers[0]); // "testuser"
println!("{}", pr.answers[1]); // "testpass"
```

## Notes

- Stdlib only.
- Unix-only for secret input (terminal echo manipulation via ioctl).
