# climate-fx
Small `{}`-style formatting with ANSI and time tokens.

`climate-fx` is a tiny formatter for CLI output. It replaces `{}` placeholders with values, supports colour and style tokens such as `{red}` and `{bold}`, can insert date and time values with tokens like `{time}` and `{stamp}`, and includes plain-text rendering helpers for logs and file output.

## Usage

### Basic formatting

```rust
use climate_fx;

climate_fx::println("Hello, {}!", vec!["Boss"]);
climate_fx::print("Count: {}", vec![42]);

let s = climate_fx::sprint("Joined: {} and {}", vec!["first", "second"]);
let plain = climate_fx::render_plain("{green}OK{@} {}", vec!["done"]);
```

### Colours and styles

```rust
climate_fx::println("{red}Error:{@} {}", vec!["file not found"]);
climate_fx::println("{bold}{yellow}Warning:{@} something happened");
climate_fx::println("{success}Done{@}");
```

Tokens are case-insensitive. Use `{@}` or `{reset}` to clear formatting.

### Log-safe output

`render_plain`, `log`, and `logln` strip ANSI escape codes from the result:

```rust
climate_fx::logln("{magenta}Coloured in terminal, plain in logs{@}");
let plain = climate_fx::render_plain("{red}Error:{@} {}", vec!["boom"]);
```

Use writer variants for custom destinations:

```rust
let mut buf = Vec::new();
climate_fx::fprint(&mut buf, "{green}Status:{@} {}", vec!["ready"]);
climate_fx::flogln(&mut buf, "{magenta}Plain in logs{@}");
```

### Time tokens

```rust
climate_fx::println("[{time}] Started", vec![]);
climate_fx::println("Zone: {tzname} ({tzoffset})", vec![]);
climate_fx::println("Stamp: {stamp}", vec![]);
```

Available tokens: `{date}`, `{tzdate}`, `{time}`, `{stamp}`, `{logstamp}`, `{year}`, `{month}`, `{monthnum}`, `{day}`, `{dow}` / `{dayofweek}`, `{hour}`, `{min}`, `{sec}`, `{tzoffset}`, `{tzsecs}`, `{tzname}`.

### Predefined aliases

- `danger` → `red bold`
- `warning` → `yellow bold`
- `info` → `blue`
- `success` → `green`
- `muted` → `dim`

### Custom tokens and aliases

```rust
climate_fx::add_alias("note", "magenta italic");
climate_fx::println("{note}Remember this{@}", vec![]);

climate_fx::add_token("app", |modifier| {
    match modifier {
        "short" => Some("climate".to_string()),
        "" => Some("github.com/grimdork/climate".to_string()),
        _ => None,
    }
});
climate_fx::println("Running {app:short}", vec![]);
```

## Render options

Use `render_with_options` for per-call configuration:

```rust
use climate_fx::Options;
let out = climate_fx::render_with_options(
    Options { sort_maps: true, disable_colour: false, delims: None },
    "{}",
    vec![std::collections::HashMap::from([("b", 2), ("a", 1)])],
);
```

## Notes

- `{}` is replaced by the next argument.
- Extra arguments are appended with spaces.
- Missing arguments leave `{}` unchanged.
- `error` values and types with `Display` use their own string output.
- Unsupported values render as `<unsupported>`.
- Unknown tokens are left unchanged.
- Setting `NO_COLOR` suppresses ANSI output automatically.
- Stdlib only.
