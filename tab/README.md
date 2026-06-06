# climate-tab
Clean, elastic tabbed columns for terminal output.

`climate-tab` takes a string of text and formats it into aligned columns. Supports whitespace-split columns, two-column mode (first word vs rest), CSV with quoting, and TSV with empty-cell preservation.

## Usage

### Full column mode

Every whitespace boundary becomes a column break:

```rust
use climate_tab;

let input = "Name Role Status\nAlice Admin Active\nBob User Offline";
let output = climate_tab::tabulate(input, false).unwrap();
print!("{output}");
// Name   Role   Status
// Alice  Admin  Active
// Bob    User   Offline
```

### Two-column mode

The first word is column one, everything else is column two:

```rust
let input = "serve Start the web server\nconfig Show current configuration";
let output = climate_tab::tabulate(input, true).unwrap();
print!("{output}");
// serve   Start the web server
// config  Show current configuration
```

### SplitColumns

If you need the parsed rows without formatting:

```rust
let rows = climate_tab::split_columns(input, false).unwrap();
// rows is Vec<Vec<String>>
```

### CSV input

Parse CSV with proper quoting support. The first row becomes a header with a separator line:

```rust
let csv = "Name,Role,Status\nAlice,Admin,Active\n\"Eve, Jr\",Guest,Pending";
let output = climate_tab::tabulate_csv(csv).unwrap();
print!("{output}");
// Name     Role   Status
// -------  -----  -------
// Alice    Admin  Active
// Eve, Jr  Guest  Pending
```

### TSV input

Tab-separated values, preserving empty cells between consecutive tabs:

```rust
let tsv = "a\tb\tc\n1\t\t3\n4\t5\t\n";
let output = climate_tab::tabulate_tsv(tsv).unwrap();
print!("{output}");
// a   b   c
// 1       3
// 4   5
```

## Notes

- Stdlib only.
- CSV mode handles quoted fields with embedded commas.
- TSV mode preserves empty cells; whitespace-split does not.
