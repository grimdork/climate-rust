# climate-ini
A compact INI parser/serializer with typed values, environment overrides, and schema hints.

`climate-ini` provides typed getters (bool, int, float, string), environment-aware overrides, deterministic marshalling, and numeric parsing enhancements (hex, localized decimals, underscores).

## Usage

### Simple Unmarshal + getters

```rust
use climate_ini;

let data = "\
i=42
f=3.14
name=example
enabled=true
";

let cfg = climate_ini::unmarshal(data).unwrap();
println!("{}", cfg.get_int("", "i"));       // 42
println!("{}", cfg.get_float("", "f"));     // 3.14
println!("{}", cfg.get_string("", "name"));  // example
println!("{}", cfg.get_bool("", "enabled"));
```

Top-level properties use `section == ""` in the `get_*` helpers.

### Type declarations and Parse

Use `declare_type` for deterministic typing:

```rust
let mut cfg = climate_ini::INI::new();
cfg.declare_type("", "port", climate_ini::FieldType::Int);
cfg.declare_type("db", "timeout", climate_ini::FieldType::Float);

let data = "port=0x1F\n[db]\ntimeout=3,5\n";
cfg.parse(data).unwrap();

println!("{}", cfg.get_int("", "port"));       // 31 (hex parsed)
println!("{}", cfg.get_float("db", "timeout")); // 3.5 (comma decimal)
```

### Environment overrides

```rust
cfg.set_env_first(true);
cfg.force_upper();
// If DEBUG=true is set in the environment, get_bool reflects that
println!("{}", cfg.get_bool("", "debug"));
```

### Marshal and Save

```rust
cfg.set("", "a", "1");
cfg.set("sec", "b", "2");
let out = cfg.marshal();
cfg.save("config.ini").unwrap();
```

## Notes

- Stdlib only.
- Numeric parsing: hex (`0x...`), comma-as-decimal (`3,14`), underscores (`1_000`).
- Empty input (`unmarshal("")`) returns an error.
