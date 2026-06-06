# climate-cfmt
Simple ANSI colour formatting using printf-style templates.

`climate-cfmt` lets you add colour and style to terminal output using a `%keyword` syntax. It handles ANSI escape codes for you, keeping your code free of messy control characters. Respects the `NO_COLOR` environment variable.

## Usage

```rust
use climate_cfmt;

// Print and Printf work like their std counterparts — no automatic newline
climate_cfmt::print("%red Error:%reset file not found: '%s'\n", filename);
climate_cfmt::print("%green Success!%reset Configuration loaded\n");

// Println adds a newline
climate_cfmt::println("%bold %yellow Warning:%reset This action is permanent.");
```

### Printf with format verbs

Colour tags and standard format verbs work together:

```rust
climate_cfmt::printf("%cyan Status:%reset %s (%d items)", status, count);
```

### NO_COLOR support

`climate-cfmt` respects the `NO_COLOR` environment variable. If set, or if stdout is not a terminal, all colour tags are stripped and output is plain text.

## Available Tags

| Category | Tags |
| :--- | :--- |
| Reset | `%reset` |
| Text | `%black`, `%red`, `%green`, `%yellow`, `%blue`, `%magenta`, `%cyan`, `%white` |
| Light text | `%grey`/`%gray`, `%lred`, `%lgreen`, `%lyellow`, `%lblue`, `%lmagenta`, `%lcyan`, `%lwhite` |
| Background | `%bgblack`, `%bgred`, `%bggreen`, `%bgyellow`, `%bgblue`, `%bgmagenta`, `%bgcyan`, `%bgwhite` |
| Light bg | `%bggrey`/`%bggray`, `%bglred`, `%bglgreen`, `%bglyellow`, `%bglblue`, `%bglmagenta`, `%bglcyan`, `%bglwhite` |
| Styles | `%bold`, `%fuzzy`, `%italic`, `%under`, `%blink`, `%fast`, `%reverse`, `%conceal`, `%strike` |

## Notes

- Stdlib only.
- Unknown tags pass through as literal text.
