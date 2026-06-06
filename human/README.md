# climate-human
Convert large numbers into friendly, readable strings.

`climate-human` takes raw numbers and formats them into the most appropriate unit (B, KB, MB, etc.). Supports both the Binary (1024) and SI (1000) standards.

## Usage

### Binary formatting (default)

Uses base-1024 with `kiB`, `MiB`, `GiB`, `TiB`, etc.:

```rust
use climate_human;

println!("{}", climate_human::uint(1572864, false)); // "1.5 MiB"
println!("{}", climate_human::uint(1024, false));    // "1 KiB"
```

### SI formatting (decimal)

Uses base-1000 with `kB`, `MB`, `GB`, `TB`, etc.:

```rust
println!("{}", climate_human::uint(1500000, true));  // "1.5 MB"
```

### Floating-point formatting

```rust
println!("{}", climate_human::float(1536.0, 1, false)); // "1.5 KiB"
println!("{}", climate_human::float(1500.0, 1, true));  // "1.5 kB"
```

## Features
- Auto-scaling from Bytes to Exabytes.
- Smart precision — shows decimals only when necessary.
- Both binary (1024) and SI (1000) prefixes.

## Notes

- Stdlib only.
- Binary mode uses `kiB`, `MiB`, `GiB`, `TiB`, `PiB`, `EiB`.
- SI mode uses `kB`, `MB`, `GB`, `TB`, `PB`, `EB`.
