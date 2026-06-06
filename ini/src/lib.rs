use std::collections::HashMap;
use std::fmt::Write;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::RwLock;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FieldType {
    Bool,
    Int,
    Float,
    String,
}

#[derive(Clone, Debug)]
pub struct Field {
    pub raw: String,
    pub field_type: FieldType,
    pub bool_val: bool,
    pub int_val: i64,
    pub float_val: f64,
}

impl Field {
    pub fn get_bool(&self) -> bool {
        self.bool_val
    }
    pub fn get_int(&self) -> i64 {
        self.int_val
    }
    pub fn get_float(&self) -> f64 {
        self.float_val
    }
    pub fn get_string(&self) -> &str {
        &self.raw
    }
}

#[derive(Clone, Debug)]
pub struct Section {
    pub fields: HashMap<String, Field>,
    pub order: Vec<String>,
}

impl Section {
    fn new() -> Self {
        Section {
            fields: HashMap::new(),
            order: Vec::new(),
        }
    }

    pub fn get_bool(&self, key: &str, alt: bool) -> bool {
        self.fields
            .get(&key.to_lowercase())
            .map(|f| f.bool_val)
            .unwrap_or(alt)
    }

    pub fn get_int(&self, key: &str, alt: i64) -> i64 {
        self.fields
            .get(&key.to_lowercase())
            .map(|f| f.int_val)
            .unwrap_or(alt)
    }

    pub fn get_float(&self, key: &str, alt: f64) -> f64 {
        self.fields
            .get(&key.to_lowercase())
            .map(|f| f.float_val)
            .unwrap_or(alt)
    }

    pub fn get_string(&self, key: &str, alt: &str) -> String {
        self.fields
            .get(&key.to_lowercase())
            .map(|f| f.raw.clone())
            .unwrap_or_else(|| alt.to_string())
    }
}

struct IniInner {
    sections: HashMap<String, Section>,
    section_order: Vec<String>,
    properties: HashMap<String, Field>,
    property_order: Vec<String>,
    expected_types: HashMap<String, HashMap<String, FieldType>>,
    env_first: bool,
    force_upper: bool,
    file_perm: u32,
}

pub struct Ini {
    inner: RwLock<IniInner>,
}

impl Default for Ini {
    fn default() -> Self {
        Self::new()
    }
}

impl Ini {
    pub fn new() -> Self {
        Ini {
            inner: RwLock::new(IniInner {
                sections: HashMap::new(),
                section_order: Vec::new(),
                properties: HashMap::new(),
                property_order: Vec::new(),
                expected_types: HashMap::new(),
                env_first: false,
                force_upper: false,
                file_perm: 0o644,
            }),
        }
    }

    pub fn set_env_first(&self, on: bool) {
        self.inner.write().unwrap_or_else(|e| e.into_inner()).env_first = on;
    }

    pub fn force_upper(&self) {
        self.inner.write().unwrap_or_else(|e| e.into_inner()).force_upper = true;
    }

    pub fn set_secure(&self, secure: bool) {
        let mode = if secure { 0o600 } else { 0o644 };
        self.inner.write().unwrap_or_else(|e| e.into_inner()).file_perm = mode;
    }

    pub fn declare_type(&self, section: &str, key: &str, field_type: FieldType) {
        let mut inner = self.inner.write().unwrap_or_else(|e| e.into_inner());
        let sec_map = inner
            .expected_types
            .entry(section.to_lowercase())
            .or_default();
        sec_map.insert(key.to_lowercase(), field_type);
    }

    pub fn set(&self, section: &str, key: &str, value: &str) {
        let mut inner = self.inner.write().unwrap_or_else(|e| e.into_inner());
        let key_lower = key.to_lowercase();
        let sec_lower = section.to_lowercase();

        let field_type = inner
            .expected_types
            .get(&sec_lower)
            .and_then(|m| m.get(&key_lower))
            .copied()
            .unwrap_or(FieldType::String);

        let raw = normalise_numeric(value);
        let (bool_val, int_val, float_val) = parse_typed(&raw);
        let field = Field {
            raw,
            field_type,
            bool_val,
            int_val,
            float_val,
        };

        if section.is_empty() {
            inner.properties.insert(key_lower.clone(), field);
            if !inner.property_order.contains(&key_lower) {
                inner.property_order.push(key_lower);
            }
        } else {
            if !inner.sections.contains_key(&sec_lower) {
                inner.section_order.push(sec_lower.clone());
            }
            let sec = inner
                .sections
                .entry(sec_lower.clone())
                .or_insert_with(Section::new);
            if !sec.order.contains(&key_lower) {
                sec.order.push(key_lower.clone());
            }
            sec.fields.insert(key_lower, field);
        }
    }

    pub fn parse(&self, input: &str) -> Result<(), String> {
        let reader = BufReader::new(input.as_bytes());
        let mut current_section = String::new();

        for (line_no, line_result) in reader.lines().enumerate() {
            let line = line_result.map_err(|e| format!("line {}: {e}", line_no + 1))?;
            let line = line.trim().to_string();

            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }

            if line.starts_with('[') && line.ends_with(']') {
                current_section = line[1..line.len() - 1].trim().to_lowercase();
                continue;
            }

            if let Some(eq_pos) = line.find('=') {
                let key = line[..eq_pos].trim();
                let value = line[eq_pos + 1..].trim();
                if key.is_empty() {
                    continue;
                }
                self.set(&current_section, key, value);
            }
        }

        Ok(())
    }

    pub fn get_string(&self, section: &str, key: &str) -> String {
        let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
        if inner.env_first && let Some(v) = self.env_lookup(&inner, key) {
            return v;
        }
        if section.is_empty() {
            inner
                .properties
                .get(&key.to_lowercase())
                .map(|f| f.raw.clone())
                .unwrap_or_default()
        } else {
            inner
                .sections
                .get(&section.to_lowercase())
                .and_then(|s| s.fields.get(&key.to_lowercase()))
                .map(|f| f.raw.clone())
                .unwrap_or_default()
        }
    }

    pub fn get_bool(&self, section: &str, key: &str) -> bool {
        let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
        if inner.env_first && let Some(v) = self.env_lookup(&inner, key) {
            return climate_env::get_bool(&v, false);
        }
        if section.is_empty() {
            inner
                .properties
                .get(&key.to_lowercase())
                .map(|f| f.bool_val)
                .unwrap_or(false)
        } else {
            inner
                .sections
                .get(&section.to_lowercase())
                .and_then(|s| s.fields.get(&key.to_lowercase()))
                .map(|f| f.bool_val)
                .unwrap_or(false)
        }
    }

    pub fn get_int(&self, section: &str, key: &str) -> i64 {
        let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
        if inner.env_first && let Some(v) = self.env_lookup(&inner, key) {
            return climate_env::get_int(&v, 0);
        }
        if section.is_empty() {
            inner
                .properties
                .get(&key.to_lowercase())
                .map(|f| f.int_val)
                .unwrap_or(0)
        } else {
            inner
                .sections
                .get(&section.to_lowercase())
                .and_then(|s| s.fields.get(&key.to_lowercase()))
                .map(|f| f.int_val)
                .unwrap_or(0)
        }
    }

    pub fn get_float(&self, section: &str, key: &str) -> f64 {
        let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
        if inner.env_first && let Some(v) = self.env_lookup(&inner, key) {
            return climate_env::get_float(&v, 0.0);
        }
        if section.is_empty() {
            inner
                .properties
                .get(&key.to_lowercase())
                .map(|f| f.float_val)
                .unwrap_or(0.0)
        } else {
            inner
                .sections
                .get(&section.to_lowercase())
                .and_then(|s| s.fields.get(&key.to_lowercase()))
                .map(|f| f.float_val)
                .unwrap_or(0.0)
        }
    }

    pub fn marshal(&self) -> String {
        let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
        let mut out = String::new();

        let prop_keys: Vec<&String> = inner.property_order.iter().collect();
        for key in &prop_keys {
            if let Some(field) = inner.properties.get(key.as_str()) {
                let _ = writeln!(out, "{} = {}", key, field.raw);
            }
        }
        if !prop_keys.is_empty() {
            out.push('\n');
        }

        for sec_name in &inner.section_order {
            if let Some(section) = inner.sections.get(sec_name) {
                let _ = writeln!(out, "[{sec_name}]");
                for key in &section.order {
                    if let Some(field) = section.fields.get(key) {
                        let _ = writeln!(out, "{} = {}", key, field.raw);
                    }
                }
                out.push('\n');
            }
        }

        out
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let data = self.marshal();

        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            use std::io::Write;
            let perm = {
                let inner = self.inner.read().unwrap_or_else(|e| e.into_inner());
                inner.file_perm
            };
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(perm)
                .open(path)
                .map_err(|e| format!("create error: {e}"))?;
            f.write_all(data.as_bytes())
                .map_err(|e| format!("write error: {e}"))?;
        }

        #[cfg(not(unix))]
        {
            fs::write(path, &data).map_err(|e| format!("write error: {e}"))?;
        }

        Ok(())
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let data = fs::read_to_string(path).map_err(|e| format!("read error: {e}"))?;
        let ini = Self::new();
        ini.parse(&data)?;
        Ok(ini)
    }

    fn env_lookup(&self, inner: &IniInner, key: &str) -> Option<String> {
        let env_key = if inner.force_upper {
            key.to_uppercase()
        } else {
            key.to_string()
        };
        std::env::var(&env_key).ok()
    }
}

fn parse_typed(raw: &str) -> (bool, i64, f64) {
    let raw = raw.trim();
    let bool_val = matches!(raw.to_lowercase().as_str(), "true" | "yes" | "1" | "on");
    let int_val = raw.parse::<i64>().unwrap_or(0);
    let float_val = raw.parse::<f64>().unwrap_or(0.0);
    (bool_val, int_val, float_val)
}

fn normalise_numeric(raw: &str) -> String {
    let raw = raw.trim();
    if (raw.starts_with('"') && raw.ends_with('"'))
        || (raw.starts_with('\'') && raw.ends_with('\''))
    {
        raw[1..raw.len() - 1].to_string()
    } else {
        raw.to_string()
    }
}

pub fn unmarshal(input: &str) -> Result<Ini, String> {
    if input.trim().is_empty() {
        return Err("empty input".into());
    }
    let ini = Ini::new();
    ini.parse(input)?;
    Ok(ini)
}

#[cfg(test)]
mod tests {
    use super::*;

    // ── Basic parse / getters ─────────────────────────────────────────────────

    #[test]
    fn test_parse_basic() {
        let ini = unmarshal("port=8080\n[server]\nmax=1024").unwrap();
        assert_eq!(ini.get_string("", "port"), "8080");
        assert_eq!(ini.get_int("server", "max"), 1024);
    }

    #[test]
    fn test_get_bool_true() {
        let ini = unmarshal("enabled=true").unwrap();
        assert!(ini.get_bool("", "enabled"));
    }

    #[test]
    fn test_get_bool_false() {
        let ini = unmarshal("enabled=no").unwrap();
        assert!(!ini.get_bool("", "enabled"));
    }

    #[test]
    fn test_get_float() {
        let ini = unmarshal("ratio=3.14").unwrap();
        assert!((ini.get_float("", "ratio") - 3.14).abs() < 1e-10);
    }

    #[test]
    fn test_get_missing_key_returns_default() {
        let ini = Ini::new();
        assert_eq!(ini.get_string("", "nope"), "");
        assert_eq!(ini.get_int("", "nope"), 0);
        assert!((ini.get_float("", "nope") - 0.0).abs() < 1e-10);
        assert!(!ini.get_bool("", "nope"));
    }

    // ── Marshal round-trip ────────────────────────────────────────────────────

    #[test]
    fn test_marshal_roundtrip() {
        let ini = Ini::new();
        ini.set("", "port", "8080");
        ini.set("server", "max", "1024");
        let s = ini.marshal();
        assert!(s.contains("port = 8080"));
        assert!(s.contains("[server]"));
        assert!(s.contains("max = 1024"));
    }

    // ── Load / Save file I/O ──────────────────────────────────────────────────

    #[test]
    fn test_save_and_load_roundtrip() {
        let dir = std::env::temp_dir().join("climate_ini_test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("test.ini");

        let ini = Ini::new();
        ini.set("", "key", "value");
        ini.set("sec", "a", "1");
        ini.save(&path).unwrap();

        let loaded = Ini::load(&path).unwrap();
        assert_eq!(loaded.get_string("", "key"), "value");
        assert_eq!(loaded.get_string("sec", "a"), "1");

        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn test_load_nonexistent_returns_err() {
        let path = std::env::temp_dir().join("climate_ini_test_does_not_exist.ini");
        let result = Ini::load(&path);
        assert!(result.is_err());
    }

    // ── SetSecure ─────────────────────────────────────────────────────────────

    #[test]
    fn test_set_secure() {
        let ini = Ini::new();
        assert_eq!(
            {
                let inner = ini.inner.read().unwrap_or_else(|e| e.into_inner());
                inner.file_perm
            },
            0o644,
        );
        ini.set_secure(true);
        assert_eq!(
            {
                let inner = ini.inner.read().unwrap_or_else(|e| e.into_inner());
                inner.file_perm
            },
            0o600,
        );
    }

    // ── DeclareType (smoke tests — hex/comma parsing not in Rust port) ────────

    #[test]
    fn test_declare_type_smoke() {
        let ini = Ini::new();
        ini.declare_type("", "key", FieldType::Int);
        ini.set("", "key", "42");
        assert_eq!(ini.get_int("", "key"), 42);
    }

    // ── Comments parsing ──────────────────────────────────────────────────────

    #[test]
    fn test_comment_with_semicolon() {
        let ini = unmarshal("; comment\nkey=val\n").unwrap();
        assert_eq!(ini.get_string("", "key"), "val");
    }

    #[test]
    fn test_comment_with_hash() {
        let ini = unmarshal("# comment\nkey=val\n").unwrap();
        assert_eq!(ini.get_string("", "key"), "val");
    }

    // ── Env override ──────────────────────────────────────────────────────────

    #[test]
    fn test_env_override() {
        unsafe { std::env::set_var("CLIMATE_INI_TEST", "overridden") };
        let ini = Ini::new();
        ini.set_env_first(true);
        ini.set("", "CLIMATE_INI_TEST", "original");
        assert_eq!(ini.get_string("", "CLIMATE_INI_TEST"), "overridden");
        unsafe { std::env::remove_var("CLIMATE_INI_TEST") };
    }

    #[test]
    fn test_force_upper_env_lookup() {
        unsafe { std::env::set_var("MYKEY", "upper") };
        let ini = Ini::new();
        ini.set_env_first(true);
        ini.force_upper();
        ini.set("", "mykey", "lower");
        assert_eq!(ini.get_string("", "mykey"), "upper");
        unsafe { std::env::remove_var("MYKEY") };
    }

    // ── Empty / error ─────────────────────────────────────────────────────────

    #[test]
    fn test_unmarshal_empty_error() {
        assert!(unmarshal("").is_err());
    }

    #[test]
    fn test_parse_empty_section() {
        let ini = unmarshal("[empty]\n").unwrap();
        assert_eq!(ini.get_string("empty", "x"), "");
    }

    // ── Concurrent access ─────────────────────────────────────────────────────

    #[test]
    fn test_concurrent_access() {
        let ini = std::sync::Arc::new(Ini::new());
        ini.set("sec", "k1", "v1");

        let mut handles = vec![];
        for i in 0..4 {
            let ini = ini.clone();
            handles.push(std::thread::spawn(move || {
                for j in 0..100 {
                    ini.set("sec", &format!("k_{i}_{j}"), "v");
                    let _ = ini.get_string("sec", &format!("k_{i}_{j}"));
                }
            }));
        }

        for h in handles {
            h.join().unwrap();
        }
    }
}
