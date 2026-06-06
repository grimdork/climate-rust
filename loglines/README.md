# climate-loglines
Opinionated, simple logging utilities for small CLIs and services.

`climate-loglines` provides lightweight helpers for human-friendly output: info messages to stdout, colourised info messages, and error messages to stderr. Timestamps use the format `<dayname> <mon> <day> HH:MM:SS.<micros> <year>`.

## Usage

```rust
use climate_loglines;

climate_loglines::msg!("Service started on port {}", 8080);
climate_loglines::cmsg!("Listening for requests on {}", ":8080");
climate_loglines::err!("Failed to bind: {}", error_message);
```

### now_string

```rust
let ts = climate_loglines::now_string();
println!("{ts}");
// e.g. "Tue Jan 14 14:32:11.123456 2025"
```

## Notes

- Stdlib only.
- `cmsg!` respects the `NO_COLOR` environment variable — when set, output falls back to plain text.
- The package is intentionally minimal.
