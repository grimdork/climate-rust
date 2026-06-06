# climate-env
Lightweight environment variable helpers with fallbacks and typed parsing.

`climate-env` provides simple helpers to fetch environment variables with sensible defaults and common parsing conveniences (underscores in numbers, hex ints, localized decimals).

## API

- `get(key, alt) -> String` — Returns the environment value if the variable is set. If not set, returns `alt`.
- `get_bool(key, alt) -> bool` — Returns `true` only for explicit truthy values (`true`/`yes`/`on`/`1`/`t`). On parse failure, returns `false`.
- `get_int(key, alt) -> i64` — Supports `+`/`-`, underscores, and `0x`/`0X` hex. On parse failure, returns `0`.
- `get_float(key, alt) -> f64` — Supports underscores and treats a single comma as decimal separator when no dot is present. On parse failure, returns `0.0`.

## Examples

```rust
use climate_env;

let host = climate_env::get("DB_HOST", "localhost");
let debug = climate_env::get_bool("DEBUG", false);
let port = climate_env::get_int("PORT", 5432);
let timeout = climate_env::get_float("REQUEST_TIMEOUT", 1.5);
```

Integration with `ini`:

```rust
let val = env::get("SOME_KEY", &cfg.get_string("", "some_key"));
let num = env::get_int("NUM_KEY", cfg.get_int("", "num_key"));
```

## Notes

- Stdlib only.
- Parsing helpers distinguish unset (returns `alt`) from set-but-invalid (returns `false`/`0`/`0.0`).
