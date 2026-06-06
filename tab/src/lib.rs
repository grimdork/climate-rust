//! Elastic tabbed columns for terminal output.
//!
//! Splits text into rows and columns, measures column widths, and pads
//! everything into aligned output — no external dependencies.

use std::fmt::Write;

/// Formats whitespace-separated text into aligned columns.
///
/// If `two_col_mode` is `true`, the first word of each line is treated as
/// column one and the remainder of the line as column two.
pub fn tabulate(input: &str, two_col_mode: bool) -> Result<String, String> {
    let rows = split_columns(input, two_col_mode)?;
    format_rows(&rows)
}

/// Parses CSV input and returns it as aligned columns.
///
/// The first row is treated as a header and separated from the data by
/// a dashed line. Supports quoted fields and commas inside values.
pub fn tabulate_csv(input: &str) -> Result<String, String> {
    let mut reader = csv::Reader::new(input);
    let rows = reader.read_all().map_err(|e| format!("CSV error: {e}"))?;
    if rows.is_empty() {
        return Ok(String::new());
    }

    let max_widths = rows.iter().fold(vec![0usize; rows[0].len()], |widths, row| {
        widths
            .into_iter()
            .enumerate()
            .map(|(i, w)| {
                if i < row.len() && row[i].len() > w {
                    row[i].len()
                } else {
                    w
                }
            })
            .collect()
    });

    let dashes: Vec<String> = max_widths
        .iter()
        .map(|&w| "-".repeat(w))
        .collect();

    let mut out = String::new();
    writeln!(out, "{}", rows[0].join("\t")).ok();
    writeln!(out, "{}", dashes.join("\t")).ok();
    for row in &rows[1..] {
        writeln!(out, "{}", row.join("\t")).ok();
    }

    tabulate_tsv(&out)
}

/// Parses TSV (tab-separated) input and preserves empty cells.
pub fn tabulate_tsv(input: &str) -> Result<String, String> {
    let rows = split_columns_tsv(input)?;
    format_rows(&rows)
}

/// Splits whitespace-delimited text into rows and columns.
///
/// If `two_col_mode` is `true`, the first word becomes column one and
/// the rest of the line becomes column two.
pub fn split_columns(input: &str, two_col_mode: bool) -> Result<Vec<Vec<String>>, String> {
    let mut rows = Vec::new();
    for line in input.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let fields: Vec<String> = if two_col_mode {
            let mut parts = line.split_whitespace();
            if let Some(first) = parts.next() {
                let rest: Vec<&str> = parts.collect();
                if rest.is_empty() {
                    vec![first.to_string(), String::new()]
                } else {
                    vec![first.to_string(), rest.join(" ")]
                }
            } else {
                continue;
            }
        } else {
            line.split_whitespace().map(|s| s.to_string()).collect()
        };
        if !fields.is_empty() {
            rows.push(fields);
        }
    }
    Ok(rows)
}

/// Splits TSV input into rows, preserving empty cells.
pub fn split_columns_tsv(input: &str) -> Result<Vec<Vec<String>>, String> {
    let mut rows = Vec::new();
    for line in input.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let fields: Vec<String> = line.split('\t').map(|s| s.to_string()).collect();
        rows.push(fields);
    }
    Ok(rows)
}

fn format_rows(rows: &[Vec<String>]) -> Result<String, String> {
    if rows.is_empty() {
        return Ok(String::new());
    }

    let num_cols = rows.iter().map(|r| r.len()).max().unwrap_or(0);
    let mut widths = vec![0usize; num_cols];

    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            if i < widths.len() && cell.len() > widths[i] {
                widths[i] = cell.len();
            }
        }
    }

    let mut out = String::new();
    for row in rows {
        for (i, cell) in row.iter().enumerate() {
            if i > 0 {
                out.push_str("  ");
            }
            out.push_str(cell);
            if i < row.len() - 1 {
                let padding = widths[i].saturating_sub(cell.len());
                for _ in 0..padding {
                    out.push(' ');
                }
            }
        }
        out.push('\n');
    }
    Ok(out)
}

// ── Minimal CSV reader (no deps) ────────────────────────────────────────────

mod csv {
    pub struct Reader<'a> {
        input: &'a str,
        pos: usize,
    }

    impl<'a> Reader<'a> {
        pub fn new(input: &'a str) -> Self {
            Reader { input, pos: 0 }
        }

        pub fn read_all(&mut self) -> Result<Vec<Vec<String>>, String> {
            let mut rows = Vec::new();
            let bytes = self.input.as_bytes();
            while self.pos < bytes.len() {
                let row = self.read_row()?;
                rows.push(row);
            }
            Ok(rows)
        }

        fn read_row(&mut self) -> Result<Vec<String>, String> {
            let mut fields = Vec::new();
            let bytes = self.input.as_bytes();

            loop {
                // Skip leading whitespace (but not newlines)
                while self.pos < bytes.len()
                    && (bytes[self.pos] == b' ' || bytes[self.pos] == b'\t')
                {
                    self.pos += 1;
                }

                if self.pos >= bytes.len() || bytes[self.pos] == b'\n' {
                    // End of row
                    if self.pos < bytes.len() && bytes[self.pos] == b'\n' {
                        self.pos += 1;
                    }
                    if fields.is_empty() && self.pos > 0 {
                        // Single empty field row
                        fields.push(String::new());
                    }
                    break;
                }

                if bytes[self.pos] == b'\r' {
                    self.pos += 1;
                    if self.pos < bytes.len() && bytes[self.pos] == b'\n' {
                        self.pos += 1;
                    }
                    break;
                }

                // Read a field
                if bytes[self.pos] == b'"' {
                    fields.push(self.read_quoted_field()?);
                } else {
                    fields.push(self.read_unquoted_field());
                }

                // After a field, expect comma or end of row
                if self.pos < bytes.len() && bytes[self.pos] == b',' {
                    self.pos += 1;
                    // Trailing comma: push an empty field for the implied empty value
                    if self.pos >= bytes.len()
                        || bytes[self.pos] == b'\n'
                        || bytes[self.pos] == b'\r'
                    {
                        fields.push(String::new());
                    }
                } else {
                    // End of row
                    if self.pos < bytes.len() && bytes[self.pos] == b'\n' {
                        self.pos += 1;
                    } else if self.pos < bytes.len() && bytes[self.pos] == b'\r' {
                        self.pos += 1;
                        if self.pos < bytes.len() && bytes[self.pos] == b'\n' {
                            self.pos += 1;
                        }
                    }
                    break;
                }
            }

            Ok(fields)
        }

        fn read_quoted_field(&mut self) -> Result<String, String> {
            let bytes = self.input.as_bytes();
            let mut field = String::new();
            self.pos += 1; // skip opening quote
            loop {
                if self.pos >= bytes.len() {
                    return Err("unterminated quoted field".into());
                }
                if bytes[self.pos] == b'"' {
                    self.pos += 1;
                    if self.pos < bytes.len() && bytes[self.pos] == b'"' {
                        field.push('"');
                        self.pos += 1;
                    } else {
                        return Ok(field);
                    }
                } else {
                    field.push(bytes[self.pos] as char);
                    self.pos += 1;
                }
            }
        }

        fn read_unquoted_field(&mut self) -> String {
            let bytes = self.input.as_bytes();
            let start = self.pos;
            while self.pos < bytes.len()
                && bytes[self.pos] != b','
                && bytes[self.pos] != b'\n'
                && bytes[self.pos] != b'\r'
            {
                self.pos += 1;
            }
            let field = &self.input[start..self.pos];
            field.trim().to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_split_columns() {
        let rows = split_columns("a b c\n1 2 3", false).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], vec!["a", "b", "c"]);
        assert_eq!(rows[1], vec!["1", "2", "3"]);
    }

    #[test]
    fn test_two_col_mode() {
        let rows = split_columns("serve Start the server\nconfig Show config", true).unwrap();
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0][0], "serve");
        assert_eq!(rows[0][1], "Start the server");
    }

    #[test]
    fn test_tsv_preserves_empties() {
        let rows = split_columns_tsv("a\tb\tc\n1\t\t3\n4\t5\t").unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0], vec!["a", "b", "c"]);
        assert_eq!(rows[1], vec!["1", "", "3"]);
        assert_eq!(rows[2], vec!["4", "5", ""]);
    }

    #[test]
    fn test_tabulate() {
        let input = "Name Role Status\nAlice Admin Active\nBob User Offline";
        let output = tabulate(input, false).unwrap();
        assert!(output.contains("Name"));
        assert!(output.contains("Alice"));
        assert!(output.contains("Admin"));
    }

    #[test]
    fn test_tabulate_tsv() {
        let tsv = "a\tb\tc\n1\t\t3\n4\t5\t\n";
        let output = tabulate_tsv(tsv).unwrap();
        assert!(output.contains("1"));
        assert!(output.contains("4"));
    }

    #[test]
    fn test_csv_quoted() {
        let csv = "Name,Role,Status\nAlice,Admin,Active\n\"Eve, Jr\",Guest,Pending";
        let output = tabulate_csv(csv).unwrap();
        assert!(output.contains("Eve, Jr"));
        assert!(output.contains("Guest"));
    }

    #[test]
    fn test_csv_header_with_dashes() {
        let csv = "Name,Role\nAlice,Admin";
        let output = tabulate_csv(csv).unwrap();
        assert!(output.contains("----"));
    }

    #[test]
    fn test_split_columns_single_line() {
        let rows = split_columns("hello world", false).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0], vec!["hello", "world"]);
    }
}
