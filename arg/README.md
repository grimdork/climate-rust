# climate-arg
A minimalist command-line argument and option parser.

`climate-arg` handles flags, subcommands, and positional arguments with zero dependencies. Short and long options (`-v`/`--verbose`), combined short flags (`-abc`), choice restriction, environment variable parsing, and bash completion generation are all built in.

## Usage

```rust
use climate_arg::*;

let mut opt = Options::new("greet", "Say hello to someone");
opt.set_default_help(true);
opt.set_option(GroupDefault, "v", "verbose", "Show more details.",
    false, false, VarType::Bool, &[] as &[&str]);
opt.set_positional("name", "Name to greet.", "world", true, VarType::String);

match opt.parse(std::env::args().skip(1).collect()) {
    Ok(()) => {},
    Err(e) => eprintln!("Error: {e}"),
}

if opt.get_bool("verbose") {
    println!("Debug: Starting greeting...");
}
println!("Hello, {}!", opt.get_pos_string("name"));
```

### Retrieving values

```rust
opt.get_bool("v")       // or `opt.get_bool("verbose")`
opt.get_string("mode")
opt.get_int("port")
opt.get_float("ratio")
```

Short and long names both work for lookup.

### Positional arguments

```rust
opt.set_positional("PASSWORD", "The password to hash.", "", true, VarType::String);
opt.set_positional("ROUNDS", "Hash rounds.", "50000", false, VarType::Int);

// Slice positional — consumes all remaining args
opt.set_positional("FILES", "Input files.", "", false, VarType::StringSlice);
```

Retrieve with `get_pos_string`, `get_pos_int`, `get_pos_float`, `get_pos_bool`, and their slice variants.

### Subcommands

```rust
let cmd = opt.set_command("serve", "Start the server.", GroupDefault,
    None, &[] as &[&str]);
cmd.set_option(GroupDefault, "p", "port", "Listen port.",
    "8080", false, VarType::Int, &[] as &[&str]);
```

### Environment variable parsing

Map long option names to environment variables:

```rust
opt.parse_environment("", ",");         // --host reads from HOST
opt.parse_environment("myapp", ",");    // --host reads from MYAPP_HOST
```

Slice types use the delimiter (default `,`) to split values.

## Features
- Short & long flags: `-v` or `--verbose`
- Combined short flags: `-abc` (last one can take a value)
- Subcommands with aliases
- Positional arguments (including slice types)
- Choice restriction on options
- Environment variable parsing
- Bash completion generation

## Variable types

| Type | Getter |
| :--- | :--- |
| `VarBool` | `get_bool` / `get_pos_bool` |
| `VarInt` | `get_int` / `get_pos_int` |
| `VarIntSlice` | `get_pos_int_slice` |
| `VarFloat` | `get_float` / `get_pos_float` |
| `VarFloatSlice` | `get_pos_float_slice` |
| `VarString` | `get_string` / `get_pos_string` |
| `VarStringSlice` | `get_string_slice` / `get_pos_string_slice` |

## Error handling

- `ArgError::NonFatal` — nothing to do (e.g. empty args). Not an error; callers should continue or print help.
- `ArgError::NoArgs` — no arguments provided.
- `ArgError::CommandRun` — a subcommand was matched and executed.
- `ArgError::IllegalChoice` — value not in the allowed choices list.
- `ArgError::MissingRequired` — a required option was not provided.
- `ArgError::MissingParam` — an option that expects a value didn't get one.
- `ArgError::UnknownOption` — unrecognised flag encountered.

## Notes

- Stdlib only.
- Unix-focused (Linux, macOS, BSD).
