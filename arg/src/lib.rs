use std::collections::HashMap;

pub const GROUP_DEFAULT: &str = "default";

// ── Error types ─────────────────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub enum ArgError {
    CommandRun,
    Handled,
    NoArgs,
    NonFatal,
    IllegalChoice(String),
    MissingRequired(String),
    MissingParam(String),
    MissingFunc(String),
    LongShort(String),
    UnknownOption(String),
    EmptyLong,
    ShortLong(String),
    UnknownType,
    NoPlaceholder,
}

impl std::fmt::Display for ArgError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ArgError::CommandRun => write!(f, "command run"),
            ArgError::Handled => write!(f, "handled by command"),
            ArgError::NoArgs => write!(f, "no arguments provided"),
            ArgError::NonFatal => write!(f, "non-fatal"),
            ArgError::IllegalChoice(v) => write!(f, "illegal choice: {v}"),
            ArgError::MissingRequired(v) => write!(f, "missing required option: {v}"),
            ArgError::MissingParam(v) => write!(f, "missing parameter: {v}"),
            ArgError::MissingFunc(v) => write!(f, "missing function: {v}"),
            ArgError::LongShort(v) => write!(f, "-{v}: short option must be one character"),
            ArgError::UnknownOption(v) => write!(f, "unknown option: {v}"),
            ArgError::EmptyLong => write!(f, "empty long option"),
            ArgError::ShortLong(v) => write!(f, "--{v}: long option must be at least two characters"),
            ArgError::UnknownType => write!(f, "unknown type"),
            ArgError::NoPlaceholder => write!(f, "no placeholder"),
        }
    }
}

impl std::error::Error for ArgError {}

// ── Variable types ──────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VarType {
    Bool,
    Int,
    IntSlice,
    Float,
    FloatSlice,
    String,
    StringSlice,
}

#[derive(Debug, Clone)]
pub enum VarValue {
    Bool(bool),
    Int(i64),
    IntSlice(Vec<i64>),
    Float(f64),
    FloatSlice(Vec<f64>),
    String(String),
    StringSlice(Vec<String>),
}

// ── Option definition ────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct OptionDef {
    pub placeholder: String,
    pub short_name: String,
    pub long_name: String,
    pub help: String,
    pub value: Option<VarValue>,
    pub default: Option<VarValue>,
    pub choices: Vec<VarValue>,
    pub var_type: VarType,
    pub required: bool,
}

impl OptionDef {
    pub fn valid_default(&self) -> bool {
        match &self.default {
            Some(VarValue::Bool(_)) => self.var_type == VarType::Bool,
            Some(VarValue::Int(v)) => self.var_type == VarType::Int && *v != 0,
            Some(VarValue::IntSlice(v)) => self.var_type == VarType::IntSlice && !v.is_empty(),
            Some(VarValue::Float(v)) => self.var_type == VarType::Float && *v != 0.0,
            Some(VarValue::FloatSlice(v)) => self.var_type == VarType::FloatSlice && !v.is_empty(),
            Some(VarValue::String(v)) => self.var_type == VarType::String && !v.is_empty(),
            Some(VarValue::StringSlice(v)) => self.var_type == VarType::StringSlice && !v.is_empty(),
            None => false,
        }
    }
}

// ── Group ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Group {
    pub name: String,
    options: Vec<OptionDef>,
    pub commands: Vec<String>,
}

impl Group {
    pub fn len(&self) -> usize {
        self.options.len()
    }

    pub fn is_empty(&self) -> bool {
        self.options.is_empty()
    }

    pub fn get_options(&self) -> &[OptionDef] {
        &self.options
    }

    pub fn sort(&mut self) {
        self.options.sort_by(|a, b| a.short_name.cmp(&b.short_name));
    }
}

// ── Command ──────────────────────────────────────────────────────────────────

pub type ToolCommand = fn(options: &mut Options) -> Result<(), ArgError>;

#[derive(Debug, Clone)]
pub struct Command {
    pub name: String,
    pub help: String,
    pub func: Option<ToolCommand>,
    pub options: Option<Box<Options>>,
    pub aliases: Vec<String>,
}

// ── Options ──────────────────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct Options {
    short: HashMap<String, OptionDef>,
    long: HashMap<String, OptionDef>,
    positional: Vec<OptionDef>,
    posmap: HashMap<String, usize>,
    groups: HashMap<String, Group>,
    commands_map: HashMap<String, Command>,
    group_order: Vec<String>,
    pub args: Vec<String>,
    appname: String,
    appdesc: String,
    hashelp: bool,
}

impl Options {
    pub fn new(name: &str, desc: &str) -> Self {
        let mut opt = Options {
            short: HashMap::new(),
            long: HashMap::new(),
            positional: Vec::new(),
            posmap: HashMap::new(),
            groups: HashMap::new(),
            commands_map: HashMap::new(),
            group_order: Vec::new(),
            args: Vec::new(),
            appname: name.to_string(),
            appdesc: desc.to_string(),
            hashelp: false,
        };
        opt.add_group(GROUP_DEFAULT);
        opt
    }

    pub fn group_count(&self) -> usize {
        self.group_order.len()
    }

    pub fn add_group(&mut self, name: &str) -> &mut Group {
        if !self.groups.contains_key(name) {
            self.group_order.push(name.to_string());
        }
        self.groups
            .entry(name.to_string())
            .or_insert_with(|| Group {
                name: name.to_string(),
                options: Vec::new(),
                commands: Vec::new(),
            })
    }

    pub fn get_group(&self, name: &str) -> Option<&Group> {
        let key = if name.is_empty() { GROUP_DEFAULT } else { name };
        self.groups.get(key)
    }

    pub fn get_group_mut(&mut self, name: &str) -> Option<&mut Group> {
        let key = if name.is_empty() { GROUP_DEFAULT } else { name };
        self.groups.get_mut(key)
    }

    pub fn get_groups(&self) -> Vec<&Group> {
        self.group_order
            .iter()
            .filter_map(|g| self.groups.get(g))
            .collect()
    }

    pub fn remove_group(&mut self, name: &str) {
        self.groups.remove(name);
        self.group_order.retain(|g| g != name);
    }

    pub fn get_option(&self, name: &str) -> Option<&OptionDef> {
        if name.len() > 1 {
            self.long.get(name)
        } else {
            self.short.get(name)
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn set_option(
        &mut self,
        group: &str,
        short: &str,
        long: &str,
        help: &str,
        default: Option<VarValue>,
        required: bool,
        var_type: VarType,
        choices: Vec<VarValue>,
    ) -> Result<(), ArgError> {
        if short.len() > 1 {
            return Err(ArgError::LongShort(short.to_string()));
        }
        if long.len() == 1 {
            return Err(ArgError::ShortLong(long.to_string()));
        }

        let g = self.add_group(group);

        let opt = OptionDef {
            placeholder: String::new(),
            short_name: short.to_string(),
            long_name: long.to_string(),
            help: help.to_string(),
            value: None,
            default,
            choices,
            var_type,
            required,
        };

        g.options.push(opt.clone());
        if !short.is_empty() {
            self.short.insert(short.to_string(), opt.clone());
        }
        if !long.is_empty() {
            self.long.insert(long.to_string(), opt);
        }

        Ok(())
    }

    pub fn set_flag(
        &mut self,
        group: &str,
        short: &str,
        long: &str,
        help: &str,
    ) -> Result<(), ArgError> {
        self.set_option(
            group,
            short,
            long,
            help,
            Some(VarValue::Bool(false)),
            false,
            VarType::Bool,
            vec![],
        )
    }

    pub fn set_default_help(&mut self, full: bool) {
        let sh = if full { "h" } else { "" };
        let _ = self.set_option(
            "",
            sh,
            "help",
            "Print this help message.",
            Some(VarValue::Bool(false)),
            false,
            VarType::Bool,
            vec![],
        );
        self.hashelp = true;
    }

    // ── Command management ─────────────────────────────────────────────────

    pub fn get_command(&self, name: &str) -> Option<&Command> {
        self.commands_map.get(name)
    }

    pub fn get_command_mut(&mut self, name: &str) -> Option<&mut Command> {
        self.commands_map.get_mut(name)
    }

    pub fn set_command(
        &mut self,
        name: &str,
        help: &str,
        group: &str,
        func: Option<ToolCommand>,
        aliases: &[&str],
    ) -> &mut Command {
        let cmd_name = name.to_string();
        let cmd_options =
            Some(Box::new(Options::new(&format!("{} {}", self.appname, name), "")));

        let cmd = Command {
            name: cmd_name.clone(),
            help: help.to_string(),
            func,
            options: cmd_options,
            aliases: aliases.iter().map(|a| a.to_string()).collect(),
        };

        self.commands_map.insert(cmd_name.clone(), cmd);
        let g = self.add_group(group);
        g.commands.push(cmd_name.clone());

        // Insert aliases — collect data first to avoid borrow conflicts
        let alias_data: Vec<(String, String, String, Vec<String>)> = aliases
            .iter()
            .map(|a| {
                (
                    a.to_string(),
                    name.to_string(),
                    help.to_string(),
                    aliases.iter().map(|x| x.to_string()).collect(),
                )
            })
            .collect();

        for (alias, real_name, real_help, real_aliases) in alias_data {
            self.commands_map.entry(alias).or_insert(Command {
                name: real_name,
                help: real_help,
                func: None,
                options: None,
                aliases: real_aliases,
            });
        }

        self.commands_map.get_mut(name).unwrap()
    }

    // ── Positional arguments ───────────────────────────────────────────────

    pub fn set_positional(
        &mut self,
        placeholder: &str,
        help: &str,
        default: Option<VarValue>,
        required: bool,
        var_type: VarType,
    ) -> Result<(), ArgError> {
        if placeholder.is_empty() {
            return Err(ArgError::NoPlaceholder);
        }

        let o = OptionDef {
            placeholder: placeholder.to_string(),
            short_name: String::new(),
            long_name: String::new(),
            help: help.to_string(),
            value: None,
            default,
            choices: Vec::new(),
            var_type,
            required,
        };

        let idx = self.positional.len();
        self.positional.push(o);
        self.posmap.insert(placeholder.to_string(), idx);
        Ok(())
    }

    fn get_pos(&self, placeholder: &str) -> Option<&OptionDef> {
        self.posmap
            .get(placeholder)
            .and_then(|&idx| self.positional.get(idx))
    }

    pub fn get_pos_bool(&self, placeholder: &str) -> bool {
        self.get_pos(placeholder)
            .and_then(|o| o.value.as_ref().or(o.default.as_ref()))
            .and_then(|v| {
                if let VarValue::Bool(b) = v {
                    Some(*b)
                } else {
                    None
                }
            })
            .unwrap_or(false)
    }

    pub fn get_pos_string(&self, placeholder: &str) -> String {
        self.get_pos(placeholder)
            .and_then(|o| o.value.as_ref().or(o.default.as_ref()))
            .and_then(|v| {
                if let VarValue::String(s) = v {
                    Some(s.clone())
                } else {
                    None
                }
            })
            .unwrap_or_default()
    }

    pub fn get_pos_string_slice(&self, placeholder: &str) -> Vec<String> {
        self.get_pos(placeholder)
            .and_then(|o| o.value.as_ref().or(o.default.as_ref()))
            .and_then(|v| {
                if let VarValue::StringSlice(s) = v {
                    Some(s.clone())
                } else {
                    None
                }
            })
            .unwrap_or_default()
    }

    pub fn get_pos_int(&self, placeholder: &str) -> i64 {
        self.get_pos(placeholder)
            .and_then(|o| o.value.as_ref().or(o.default.as_ref()))
            .and_then(|v| {
                if let VarValue::Int(i) = v {
                    Some(*i)
                } else {
                    None
                }
            })
            .unwrap_or(0)
    }

    pub fn get_pos_int_slice(&self, placeholder: &str) -> Vec<i64> {
        self.get_pos(placeholder)
            .and_then(|o| o.value.as_ref().or(o.default.as_ref()))
            .and_then(|v| {
                if let VarValue::IntSlice(s) = v {
                    Some(s.clone())
                } else {
                    None
                }
            })
            .unwrap_or_default()
    }

    pub fn get_pos_float(&self, placeholder: &str) -> f64 {
        self.get_pos(placeholder)
            .and_then(|o| o.value.as_ref().or(o.default.as_ref()))
            .and_then(|v| {
                if let VarValue::Float(f) = v {
                    Some(*f)
                } else {
                    None
                }
            })
            .unwrap_or(0.0)
    }

    pub fn get_pos_float_slice(&self, placeholder: &str) -> Vec<f64> {
        self.get_pos(placeholder)
            .and_then(|o| o.value.as_ref().or(o.default.as_ref()))
            .and_then(|v| {
                if let VarValue::FloatSlice(s) = v {
                    Some(s.clone())
                } else {
                    None
                }
            })
            .unwrap_or_default()
    }

    // ── Option value getters ───────────────────────────────────────────────

    pub fn get_bool(&self, name: &str) -> bool {
        self.get_option(name)
            .and_then(|o| o.value.as_ref().or(o.default.as_ref()))
            .and_then(|v| {
                if let VarValue::Bool(b) = v {
                    Some(*b)
                } else {
                    None
                }
            })
            .unwrap_or(false)
    }

    pub fn get_string(&self, name: &str) -> String {
        self.get_option(name)
            .and_then(|o| o.value.as_ref().or(o.default.as_ref()))
            .and_then(|v| {
                if let VarValue::String(s) = v {
                    Some(s.clone())
                } else {
                    None
                }
            })
            .unwrap_or_default()
    }

    pub fn get_string_slice(&self, name: &str) -> Vec<String> {
        self.get_option(name)
            .and_then(|o| o.value.as_ref().or(o.default.as_ref()))
            .and_then(|v| {
                if let VarValue::StringSlice(s) = v {
                    Some(s.clone())
                } else {
                    None
                }
            })
            .unwrap_or_default()
    }

    pub fn get_int(&self, name: &str) -> i64 {
        self.get_option(name)
            .and_then(|o| o.value.as_ref().or(o.default.as_ref()))
            .and_then(|v| {
                if let VarValue::Int(i) = v {
                    Some(*i)
                } else {
                    None
                }
            })
            .unwrap_or(0)
    }

    pub fn get_float(&self, name: &str) -> f64 {
        self.get_option(name)
            .and_then(|o| o.value.as_ref().or(o.default.as_ref()))
            .and_then(|v| {
                if let VarValue::Float(f) = v {
                    Some(*f)
                } else {
                    None
                }
            })
            .unwrap_or(0.0)
    }

    // ── Parse ──────────────────────────────────────────────────────────────

    pub fn parse(&mut self, args: Vec<String>) -> Result<(), ArgError> {
        if args.is_empty() {
            return Err(ArgError::NonFatal);
        }

        self.parse_args(&args)?;

        if self.hashelp && self.get_bool("h") {
            self.print_help();
            return Err(ArgError::NoArgs);
        }

        Ok(())
    }

    pub fn parse_and_run(&mut self, args: Vec<String>) {
        match self.parse(args) {
            Ok(()) => {}
            Err(ArgError::Handled) => std::process::exit(1),
            Err(ArgError::CommandRun) => std::process::exit(0),
            Err(ArgError::NonFatal) => std::process::exit(0),
            Err(ArgError::NoArgs) => {
                if self.hashelp {
                    self.print_help();
                }
                std::process::exit(1);
            }
            Err(e) => {
                climate_loglines::err!("Error parsing arguments: {e}");
                std::process::exit(1);
            }
        }
    }

    fn parse_args(&mut self, args: &[String]) -> Result<(), ArgError> {
        let mut unknown: Vec<String> = Vec::new();
        let mut pos_iter = 0usize;
        let mut i = 0;

        while i < args.len() {
            let arg = &args[i];

            if arg.is_empty() {
                i += 1;
                continue;
            }

            // ── Commands ──────────────────────────────────────────────

            if self.commands_map.contains_key(arg.as_str()) {
                let cmd = self.commands_map.get(arg.as_str()).unwrap();
                // Resolve aliases to the real command for func and options
                let (func, cmd_opts) = if let Some(f) = cmd.func {
                    (f, cmd.options.clone().unwrap_or_else(|| {
                        Box::new(Options::new(cmd.name.as_str(), ""))
                    }))
                } else if let Some(real) = self.commands_map.get(&cmd.name) {
                    (real.func.ok_or_else(|| ArgError::MissingFunc(arg.clone()))?,
                     real.options.clone().unwrap_or_else(|| {
                        Box::new(Options::new(real.name.as_str(), ""))
                    }))
                } else {
                    return Err(ArgError::MissingFunc(arg.clone()));
                };
                let mut cmd_opts = cmd_opts;
                cmd_opts.args = args[i + 1..].to_vec();

                // Run with remaining args
                let result = (func)(&mut cmd_opts);
                match result {
                    Err(ArgError::NoArgs) => {
                        if cmd_opts.hashelp {
                            cmd_opts.print_help();
                            return Err(ArgError::CommandRun);
                        }
                        return Err(ArgError::NoArgs);
                    }
                    Err(_) => {
                        if cmd_opts.hashelp {
                            cmd_opts.print_help();
                        }
                        return Err(ArgError::Handled);
                    }
                    Ok(()) => return Err(ArgError::CommandRun),
                }
            }

            // ── Long options ──────────────────────────────────────────

            if let Some(opt_str) = arg.strip_prefix("--") {
                if opt_str.is_empty() {
                    return Err(ArgError::EmptyLong);
                }

                let (name, val) = split_option(opt_str);
                if let Some(o) = self.long.get(name.as_str()).cloned() {
                    self.set_option_value(o, name.clone(), val, args, &mut i)?;
                    i += 1;
                    continue;
                }

                unknown.push(arg.clone());
                i += 1;
                continue;
            }

            // ── Short options ──────────────────────────────────────────

            if arg.starts_with('-') && arg.len() >= 2 {
                let short_body = &arg[1..];

                // Check for -c=value pattern
                if let Some(eq_pos) = short_body.find('=') {
                    let flag = &short_body[..eq_pos];
                    let eq_val = short_body[eq_pos + 1..].to_string();
                    if let Some(o) = self.short.get(flag).cloned() {
                        self.set_option_value(o, flag.to_string(), Some(eq_val), args, &mut i)?;
                        i += 1;
                        continue;
                    }
                }

                // Process combined short flags
                for (ci, c) in short_body.chars().enumerate() {
                    let sname = c.to_string();
                    let is_last = ci == short_body.len() - 1;

                    if let Some(o) = self.short.get(&sname).cloned() {
                        if o.var_type == VarType::Bool && !is_last {
                            // Boolean in combined: just set it
                            let mut o2 = o.clone();
                            o2.value = Some(VarValue::Bool(true));
                            self.short.insert(sname.clone(), o2.clone());
                            if !o2.long_name.is_empty() {
                                self.long.insert(o2.long_name.clone(), o2);
                            }
                            continue;
                        }

                        if !is_last && o.var_type != VarType::Bool {
                            return Err(ArgError::MissingParam(format!("-{c}")));
                        }

                        self.set_option_value(o, sname, None, args, &mut i)?;
                    } else {
                        return Err(ArgError::UnknownOption(format!("-{c}")));
                    }
                }

                i += 1;
                continue;
            }

            // ── Positional arguments ──────────────────────────────────

            if pos_iter < self.positional.len() {
                let pos_type = self.positional[pos_iter].var_type;
                match pos_type {
                    VarType::StringSlice | VarType::IntSlice | VarType::FloatSlice => {
                        while i < args.len() {
                            self.set_positional_value(pos_iter, &args[i])?;
                            i += 1;
                        }
                        break;
                    }
                    _ => {
                        self.set_positional_value(pos_iter, arg)?;
                        pos_iter += 1;
                        i += 1;
                        continue;
                    }
                }
            }

            unknown.push(arg.clone());
            i += 1;
        }

        self.args = unknown;

        for o in self.short.values() {
            if o.required && o.value.is_none() {
                return Err(ArgError::MissingRequired(format!("-{}", o.short_name)));
            }
        }
        for o in self.long.values() {
            if o.required && o.value.is_none() {
                return Err(ArgError::MissingRequired(format!("--{}", o.long_name)));
            }
        }

        Ok(())
    }

    fn set_option_value(
        &mut self,
        mut o: OptionDef,
        name: String,
        eq_val: Option<String>,
        args: &[String],
        i: &mut usize,
    ) -> Result<(), ArgError> {
        let val = match (&eq_val, o.var_type) {
            (Some(v), _) => Some(parse_value(v, o.var_type)?),
            (None, VarType::Bool) => {
                if *i + 1 < args.len() {
                    let (recognised, v) = is_truthy(&args[*i + 1]);
                    if recognised {
                        *i += 1;
                        Some(VarValue::Bool(v))
                    } else {
                        Some(VarValue::Bool(true))
                    }
                } else {
                    Some(VarValue::Bool(true))
                }
            }
            (None, _) => {
                if *i + 1 < args.len() {
                    let v = parse_value(&args[*i + 1], o.var_type)?;
                    *i += 1;
                    Some(v)
                } else {
                    let name = if o.long_name.is_empty() {
                        format!("-{}", o.short_name)
                    } else {
                        format!("--{}", o.long_name)
                    };
                    return Err(ArgError::MissingParam(name));
                }
            }
        };

        if let Some(ref v) = val
            && !o.choices.is_empty()
            && !has_choice(v, &o.choices)
        {
            return Err(ArgError::IllegalChoice(format!("{name}={v:?}")));
        }

        o.value = val;
        if !o.short_name.is_empty() {
            self.short.insert(o.short_name.clone(), o.clone());
        }
        if !o.long_name.is_empty() {
            self.long.insert(o.long_name.clone(), o);
        }

        Ok(())
    }

    fn set_positional_value(&mut self, idx: usize, arg: &str) -> Result<(), ArgError> {
        let v = parse_value(arg, self.positional[idx].var_type)?;
        let pos = &mut self.positional[idx];

        match (&mut pos.value, v) {
            (Some(VarValue::StringSlice(vec)), VarValue::StringSlice(vals)) => {
                vec.extend(vals);
            }
            (Some(VarValue::IntSlice(vec)), VarValue::IntSlice(vals)) => {
                vec.extend(vals);
            }
            (Some(VarValue::FloatSlice(vec)), VarValue::FloatSlice(vals)) => {
                vec.extend(vals);
            }
            (existing, v) => {
                *existing = Some(v);
            }
        }
        Ok(())
    }

    // ── Environment parsing ────────────────────────────────────────────────

    pub fn parse_environment(&mut self, prefix: &str, delimiter: &str) -> Result<(), ArgError> {
        let delim = if delimiter.is_empty() { "," } else { delimiter };
        let long_opts: Vec<(String, OptionDef)> =
            self.long.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
        for (long_name, mut o) in long_opts {
            let env_key = if prefix.is_empty() {
                long_name.to_uppercase()
            } else {
                format!(
                    "{}_{}",
                    prefix.to_uppercase(),
                    long_name.to_uppercase()
                )
            };

            let env_val = match std::env::var(&env_key) {
                Ok(v) if !v.is_empty() => v,
                _ => continue,
            };

            let val = match o.var_type {
                VarType::Bool => {
                    let (_, v) = is_truthy(&env_val);
                    VarValue::Bool(v)
                }
                VarType::Int => match env_val.parse() {
                    Ok(v) => VarValue::Int(v),
                    Err(_) => continue,
                },
                VarType::IntSlice => {
                    let parsed: Vec<i64> = env_val.split(delim).filter_map(|s| s.parse().ok()).collect();
                    if parsed.is_empty() && env_val.contains(delim) {
                        continue;
                    }
                    VarValue::IntSlice(parsed)
                }
                VarType::Float => match env_val.parse() {
                    Ok(v) => VarValue::Float(v),
                    Err(_) => continue,
                },
                VarType::FloatSlice => {
                    let parsed: Vec<f64> = env_val.split(delim).filter_map(|s| s.parse().ok()).collect();
                    if parsed.is_empty() && env_val.contains(delim) {
                        continue;
                    }
                    VarValue::FloatSlice(parsed)
                }
                VarType::String => VarValue::String(env_val),
                VarType::StringSlice => {
                    VarValue::StringSlice(env_val.split(delim).map(|s| s.to_string()).collect())
                }
            };

            o.value = Some(val);
            if !o.short_name.is_empty() {
                self.short.insert(o.short_name.clone(), o.clone());
            }
            self.long.insert(long_name, o);
        }
        Ok(())
    }

    // ── Help ───────────────────────────────────────────────────────────────

    pub fn print_help(&self) {
        let count: usize = self.groups.values().map(|g| g.options.len()).sum();

        if !self.appdesc.is_empty() {
            println!("{}\n", self.appdesc);
        }

        print!("Usage:\n  {}", self.appname);
        if count > 0 {
            print!(" [OPTIONS]");
        }
        if !self.commands_map.is_empty() {
            print!(" [COMMAND]");
        }
        for p in &self.positional {
            let slice_suffix = if p.var_type == VarType::StringSlice {
                "..."
            } else {
                ""
            };
            print!(" [{}]{slice_suffix}", p.placeholder);
        }
        println!();

        for g_name in &self.group_order {
            if let Some(g) = self.groups.get(g_name) {
                if !g.options.is_empty() {
                    let header = if g_name == GROUP_DEFAULT {
                        "Main options:"
                    } else {
                        &format!("{g_name} options:")
                    };
                    println!("\n{header}");

                    for o in &g.options {
                        let line = match (o.short_name.as_str(), o.long_name.as_str()) {
                            (s, l) if !s.is_empty() && !l.is_empty() => {
                                format!("\t-{s}, --{l}\t{}", o.help)
                            }
                            (s, "") if !s.is_empty() => {
                                format!("\t-{s}\t{}", o.help)
                            }
                            ("", l) if !l.is_empty() => {
                                format!("\t--{l}\t{}", o.help)
                            }
                            _ => String::new(),
                        };

                        let choices: Vec<String> = if !o.choices.is_empty() {
                            o.choices.iter().map(|c| format!("{c:?}")).collect()
                        } else {
                            Vec::new()
                        };

                        let mut extra = String::new();
                        if !choices.is_empty() {
                            extra.push_str(&format!(" (choices: {})", choices.join(",")));
                        }
                        if o.required {
                            extra.push_str(" (required)");
                        }
                        if o.valid_default() && let Some(ref d) = o.default {
                            extra.push_str(&format!(" (default: {d:?})"));
                        }

                        println!("{line}{extra}");
                    }
                }

                if !g.commands.is_empty() {
                    let header = if g_name == GROUP_DEFAULT {
                        "Main commands:"
                    } else {
                        &format!("{g_name} commands:")
                    };
                    println!("\n{header}");

                    for cmd_name in &g.commands {
                        if let Some(cmd) = self.commands_map.get(cmd_name) {
                            let mut line = format!("\t{cmd_name}\t{}", cmd.help);
                            if !cmd.aliases.is_empty() {
                                line.push_str(&format!(
                                    " (aliases: {})",
                                    cmd.aliases.join(",")
                                ));
                            }
                            println!("{line}");
                        }
                    }
                }
            }
        }

        if !self.positional.is_empty() {
            println!("\nPositional arguments:");
            for p in &self.positional {
                println!("\t{}\t{}", p.placeholder, p.help);
            }
        }
    }

    pub fn help_or_fail(&mut self) {
        let args: Vec<String> = std::env::args().skip(1).collect();
        self.help_or_fail_args(args);
    }

    pub fn help_or_fail_args(&mut self, args: Vec<String>) {
        match self.parse(args) {
            Err(ArgError::NoArgs) => {
                self.print_help();
                std::process::exit(0);
            }
            Err(e) => {
                eprintln!("Error: {e}");
                std::process::exit(2);
            }
            Ok(()) => {}
        }
    }

    // ── Completions ────────────────────────────────────────────────────────

    pub fn completions(&self) -> Result<String, ArgError> {
        let mut buf = String::new();
        let appname = &self.appname;

        let options: Vec<String> = self
            .short
            .keys()
            .map(|k| format!("-{k}"))
            .chain(self.long.keys().map(|k| format!("--{k}")))
            .collect();

        struct CompCmd {
            name: String,
            opts: Vec<String>,
        }
        let commands: Vec<CompCmd> = {
            let mut seen = std::collections::HashSet::new();
            self.commands_map
                .values()
                .filter(|c| !seen.contains(&c.name) && {
                    seen.insert(c.name.clone());
                    true
                })
                .map(|c| {
                    let opts = c
                        .options
                        .as_ref()
                        .map(|o| {
                            o.short
                                .keys()
                                .map(|k| format!("-{k}"))
                                .chain(o.long.keys().map(|k| format!("--{k}")))
                                .collect()
                        })
                        .unwrap_or_default();
                    CompCmd {
                        name: c.name.clone(),
                        opts,
                    }
                })
                .collect()
        };

        let opt_list = options.join(" ");
        let cmd_names: Vec<&str> = commands.iter().map(|c| c.name.as_str()).collect();
        let cmd_list = cmd_names.join(" ");

        buf.push_str("#!/usr/bin/env bash\n");
        buf.push_str(&format!("_options=\"{opt_list}\"\n"));
        buf.push_str(&format!("_tools=\"{cmd_list}\"\n"));

        for cmd in &commands {
            let opts = cmd.opts.join(" ");
            buf.push_str(&format!("_{}_opt=\"{opts}\"\n", cmd.name));
        }

        buf.push_str(
            r#"
_hasword() {
    local word=$1; shift
    for w in "$@"; do [ "$word" = "$w" ] && return 0; done
    return 1
}

_complete_files() {
    COMPREPLY+=($(compgen -f -- "$cur") $(compgen -d -- "$cur"))
}

"#,
        );

        buf.push_str(&format!("_{appname}() {{\n"));
        buf.push_str("    COMPREPLY=()\n");
        buf.push_str("    local cur prev\n");
        buf.push_str("    _get_comp_words_by_ref cur prev\n\n");

        buf.push_str("    if [ ${COMP_CWORD} -eq 1 ]; then\n");
        buf.push_str("        if [[ ${cur} == -* ]]; then\n");
        buf.push_str("            COMPREPLY=($(compgen -W \"${_options}\" -- $cur))\n");
        buf.push_str("            return 0\n");
        buf.push_str("        fi\n");

        if commands.is_empty() {
            buf.push_str("        _complete_files\n");
            buf.push_str("        return 0\n");
        } else {
            buf.push_str(
                "        COMPREPLY=($(compgen -W \"${_tools}\" -- $cur))\n",
            );
            buf.push_str("        return 0\n");
        }

        buf.push_str("    fi\n\n");

        buf.push_str("    if [[ ${cur} == -* ]]; then\n");
        buf.push_str("        case ${prev} in\n");

        for cmd in &commands {
            buf.push_str(&format!("            \"{}\")\n", cmd.name));
            buf.push_str(&format!(
                "                COMPREPLY=($(compgen -W \"${{_{}_opt}}\" -- $cur))\n",
                cmd.name
            ));
            buf.push_str("                return 0\n");
            buf.push_str("                ;;\n");
        }

        buf.push_str("            *)\n");
        for cmd in &commands {
            buf.push_str(&format!(
                "                if _hasword ${{prev}} ${{_{}_opt}}; then\n",
                cmd.name
            ));
            buf.push_str(&format!(
                "                    COMPREPLY=($(compgen -W \"${{_{}_opt}}\" -- $cur))\n",
                cmd.name
            ));
            buf.push_str("                    return 0\n                fi\n");
        }
        buf.push_str("                ;;\n");
        buf.push_str("        esac\n");
        buf.push_str("    fi\n\n");

        buf.push_str(&format!("    complete -F _{appname} {appname}\n"));

        Ok(buf)
    }

    // ── Debug ──────────────────────────────────────────────────────────────

    pub fn show_options(&self) {
        for (k, o) in &self.short {
            println!("-{k}: {:?} ({:?})", o.value, o.default);
        }
        for (k, o) in &self.long {
            println!("--{k}: {:?} ({:?})", o.value, o.default);
        }
    }
}

// ── Helper functions ─────────────────────────────────────────────────────────

fn split_option(arg: &str) -> (String, Option<String>) {
    if let Some(eq_pos) = arg.find('=') {
        (
            arg[..eq_pos].to_string(),
            Some(arg[eq_pos + 1..].to_string()),
        )
    } else {
        (arg.to_string(), None)
    }
}

fn parse_value(s: &str, var_type: VarType) -> Result<VarValue, ArgError> {
    match var_type {
        VarType::Bool => {
            let (_, v) = is_truthy(s);
            Ok(VarValue::Bool(v))
        }
        VarType::Int => s
            .parse::<i64>()
            .map(VarValue::Int)
            .map_err(|_| ArgError::IllegalChoice(format!("not an int: {s}"))),
        VarType::IntSlice => Ok(VarValue::IntSlice(
            s.split(',').filter_map(|x| x.parse().ok()).collect(),
        )),
        VarType::Float => s
            .parse::<f64>()
            .map(VarValue::Float)
            .map_err(|_| ArgError::IllegalChoice(format!("not a float: {s}"))),
        VarType::FloatSlice => Ok(VarValue::FloatSlice(
            s.split(',').filter_map(|x| x.parse().ok()).collect(),
        )),
        VarType::String => Ok(VarValue::String(s.to_string())),
        VarType::StringSlice => Ok(VarValue::StringSlice(
            s.split(',').map(|x| x.to_string()).collect(),
        )),
    }
}

fn is_truthy(s: &str) -> (bool, bool) {
    match s.to_lowercase().as_str() {
        "true" | "yes" | "on" | "1" | "t" => (true, true),
        "false" | "no" | "off" | "0" | "f" => (true, false),
        _ => (false, false),
    }
}

fn has_choice(val: &VarValue, choices: &[VarValue]) -> bool {
    if choices.is_empty() {
        return true;
    }
    choices.iter().any(|c| match (c, val) {
        (VarValue::Bool(a), VarValue::Bool(b)) => a == b,
        (VarValue::Int(a), VarValue::Int(b)) => a == b,
        (VarValue::IntSlice(a), VarValue::IntSlice(b)) => a == b,
        (VarValue::Float(a), VarValue::Float(b)) => (a - b).abs() < f64::EPSILON,
        (VarValue::FloatSlice(a), VarValue::FloatSlice(b)) => {
            a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| (x - y).abs() < f64::EPSILON)
        }
        (VarValue::String(a), VarValue::String(b)) => a == b,
        (VarValue::StringSlice(a), VarValue::StringSlice(b)) => a == b,
        _ => false,
    })
}

// ── Tests ────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    // ── Basic option types ────────────────────────────────────────────────────

    #[test]
    fn test_bool_flag() {
        let mut opt = Options::new("test", "");
        opt.set_flag(GROUP_DEFAULT, "v", "verbose", "Verbose output")
            .unwrap();
        let args = vec!["-v".to_string()];
        opt.parse(args).unwrap();
        assert!(opt.get_bool("v"));
    }

    #[test]
    fn test_string_option() {
        let mut opt = Options::new("test", "");
        opt.set_option(
            GROUP_DEFAULT,
            "f",
            "file",
            "File path",
            None,
            false,
            VarType::String,
            vec![],
        )
        .unwrap();
        let args = vec!["-f".to_string(), "test.txt".to_string()];
        opt.parse(args).unwrap();
        assert_eq!(opt.get_string("f"), "test.txt");
    }

    #[test]
    fn test_int_option() {
        let mut opt = Options::new("test", "");
        opt.set_option(
            GROUP_DEFAULT,
            "p",
            "port",
            "Port number",
            None,
            false,
            VarType::Int,
            vec![],
        )
        .unwrap();
        let args = vec!["-p".to_string(), "4000".to_string()];
        opt.parse(args).unwrap();
        assert_eq!(opt.get_int("p"), 4000);
    }

    #[test]
    fn test_float_option() {
        let mut opt = Options::new("test", "");
        opt.set_option(
            GROUP_DEFAULT,
            "p",
            "pi",
            "Pi value",
            None,
            false,
            VarType::Float,
            vec![],
        )
        .unwrap();
        let args = vec!["-p".to_string(), "3.14159".to_string()];
        opt.parse(args).unwrap();
        assert!((opt.get_float("p") - 3.14159).abs() < 1e-10);
    }

    #[test]
    fn test_long_option() {
        let mut opt = Options::new("test", "");
        opt.set_option(
            GROUP_DEFAULT,
            "",
            "name",
            "A name",
            None,
            false,
            VarType::String,
            vec![],
        )
        .unwrap();
        let args = vec!["--name".to_string(), "alice".to_string()];
        opt.parse(args).unwrap();
        assert_eq!(opt.get_string("name"), "alice");
    }

    #[test]
    fn test_long_equals_option() {
        let mut opt = Options::new("test", "");
        opt.set_option(
            GROUP_DEFAULT,
            "",
            "name",
            "A name",
            None,
            false,
            VarType::String,
            vec![],
        )
        .unwrap();
        let args = vec!["--name=alice".to_string()];
        opt.parse(args).unwrap();
        assert_eq!(opt.get_string("name"), "alice");
    }

    #[test]
    fn test_get_by_long_name() {
        let mut opt = Options::new("test", "");
        opt.set_option(GROUP_DEFAULT, "v", "verbose", "", None, false, VarType::Bool, vec![])
            .unwrap();
        let args = vec!["-v".to_string()];
        opt.parse(args).unwrap();
        assert!(opt.get_bool("verbose"));
    }

    #[test]
    fn test_default_help() {
        let mut opt = Options::new("test", "");
        opt.set_default_help(true);
        assert!(opt.hashelp);
    }

    // ── Positionals ───────────────────────────────────────────────────────────

    #[test]
    fn test_positional() {
        let mut opt = Options::new("test", "");
        opt.set_positional("FILE", "A file", None, false, VarType::String)
            .unwrap();
        let args = vec!["test.txt".to_string()];
        opt.parse(args).unwrap();
        assert_eq!(opt.get_pos_string("FILE"), "test.txt");
    }

    #[test]
    fn test_positional_string_slice() {
        let mut opt = Options::new("test", "");
        opt.set_positional("FILES", "Files", None, false, VarType::StringSlice)
            .unwrap();
        let args = vec!["a.txt".to_string(), "b.txt".to_string()];
        opt.parse(args).unwrap();
        assert_eq!(
            opt.get_pos_string_slice("FILES"),
            vec!["a.txt", "b.txt"]
        );
    }

    #[test]
    fn test_positional_int_slice() {
        let mut opt = Options::new("test", "");
        opt.set_positional("PORTS", "Ports", None, false, VarType::IntSlice)
            .unwrap();
        let args = vec!["4000".to_string(), "5000".to_string()];
        opt.parse(args).unwrap();
        assert_eq!(opt.get_pos_int_slice("PORTS"), vec![4000, 5000]);
    }

    #[test]
    fn test_positional_float_slice() {
        let mut opt = Options::new("test", "");
        opt.set_positional("VALS", "Values", None, false, VarType::FloatSlice)
            .unwrap();
        let args = vec!["1.5".to_string(), "2.5".to_string()];
        opt.parse(args).unwrap();
        assert_eq!(opt.get_pos_float_slice("VALS"), vec![1.5, 2.5]);
    }

    #[test]
    fn test_positional_int() {
        let mut opt = Options::new("test", "");
        opt.set_positional("NUM", "A number", None, false, VarType::Int)
            .unwrap();
        let args = vec!["42".to_string()];
        opt.parse(args).unwrap();
        assert_eq!(opt.get_pos_int("NUM"), 42);
    }

    #[test]
    fn test_positional_float() {
        let mut opt = Options::new("test", "");
        opt.set_positional("NUM", "A float", None, false, VarType::Float)
            .unwrap();
        let args = vec!["3.14".to_string()];
        opt.parse(args).unwrap();
        assert!((opt.get_pos_float("NUM") - 3.14).abs() < 1e-10);
    }

    #[test]
    fn test_positional_bool() {
        let mut opt = Options::new("test", "");
        opt.set_positional("VAL", "A bool", None, false, VarType::Bool)
            .unwrap();
        let args = vec!["true".to_string()];
        opt.parse(args).unwrap();
        assert!(opt.get_pos_bool("VAL"));
    }

    // ── Choices ───────────────────────────────────────────────────────────────

    #[test]
    fn test_string_choices() {
        let mut opt = Options::new("test", "");
        opt.set_option(
            GROUP_DEFAULT,
            "m",
            "mode",
            "Mode",
            None,
            false,
            VarType::String,
            vec![
                VarValue::String("dev".to_string()),
                VarValue::String("prod".to_string()),
            ],
        )
        .unwrap();
        let args = vec!["--mode".to_string(), "dev".to_string()];
        opt.parse(args).unwrap();
        assert_eq!(opt.get_string("mode"), "dev");

        let args = vec!["--mode".to_string(), "invalid".to_string()];
        assert!(opt.parse(args).is_err());
    }

    #[test]
    fn test_int_choices() {
        let mut opt = Options::new("test", "");
        opt.set_option(
            GROUP_DEFAULT,
            "",
            "level",
            "Level",
            None,
            false,
            VarType::Int,
            vec![VarValue::Int(1), VarValue::Int(2)],
        )
        .unwrap();
        let args = vec!["--level".to_string(), "1".to_string()];
        opt.parse(args).unwrap();
        assert_eq!(opt.get_int("level"), 1);

        let args = vec!["--level".to_string(), "99".to_string()];
        assert!(opt.parse(args).is_err());
    }

    #[test]
    fn test_float_choices() {
        let mut opt = Options::new("test", "");
        opt.set_option(
            GROUP_DEFAULT,
            "",
            "prec",
            "Precision",
            None,
            false,
            VarType::Float,
            vec![VarValue::Float(0.5), VarValue::Float(1.0)],
        )
        .unwrap();
        let args = vec!["--prec".to_string(), "0.5".to_string()];
        opt.parse(args).unwrap();
        assert!((opt.get_float("prec") - 0.5).abs() < 1e-10);

        let args = vec!["--prec".to_string(), "9.9".to_string()];
        assert!(opt.parse(args).is_err());
    }

    // ── Combined short flags ──────────────────────────────────────────────────

    #[test]
    fn test_combined_short_bools() {
        let mut opt = Options::new("test", "");
        opt.set_flag(GROUP_DEFAULT, "a", "alpha", "Flag A").unwrap();
        opt.set_flag(GROUP_DEFAULT, "b", "beta", "Flag B").unwrap();
        let args = vec!["-ab".to_string()];
        opt.parse(args).unwrap();
        assert!(opt.get_bool("a"));
        assert!(opt.get_bool("b"));
    }

    #[test]
    fn test_combined_short_last_takes_value() {
        let mut opt = Options::new("test", "");
        opt.set_flag(GROUP_DEFAULT, "a", "alpha", "Flag A").unwrap();
        opt.set_option(GROUP_DEFAULT, "n", "num", "Number", None, false, VarType::Int, vec![])
            .unwrap();
        let args = vec!["-an".to_string(), "42".to_string()];
        opt.parse(args).unwrap();
        assert!(opt.get_bool("a"));
        assert_eq!(opt.get_int("n"), 42);
    }

    // ── Error paths ───────────────────────────────────────────────────────────

    #[test]
    fn test_no_args_returns_non_fatal() {
        let mut opt = Options::new("test", "");
        let result = opt.parse(vec![]);
        assert_eq!(result, Err(ArgError::NonFatal));
    }

    #[test]
    fn test_unknown_option_stored_in_args() {
        let mut opt = Options::new("test", "");
        opt.parse(vec!["--bogus".to_string()]).unwrap();
        assert_eq!(opt.args, vec!["--bogus"]);
    }

    #[test]
    fn test_missing_parameter() {
        let mut opt = Options::new("test", "");
        opt.set_option(GROUP_DEFAULT, "n", "num", "Num", None, false, VarType::Int, vec![])
            .unwrap();
        let result = opt.parse(vec!["-n".to_string()]);
        // When both short and long names are set, the long name is used
        assert_eq!(result, Err(ArgError::MissingParam("--num".to_string())));
    }

    #[test]
    fn test_missing_required() {
        let mut opt = Options::new("test", "");
        opt.set_option(GROUP_DEFAULT, "n", "num", "Num", None, true, VarType::Int, vec![])
            .unwrap();
        let result = opt.parse(vec![]);
        assert_eq!(result, Err(ArgError::NonFatal));
    }

    #[test]
    fn test_long_short_error() {
        let mut opt = Options::new("test", "");
        let r = opt.set_option(GROUP_DEFAULT, "ab", "", "", None, false, VarType::Bool, vec![]);
        assert!(r.is_err());
        assert_eq!(r.unwrap_err(), ArgError::LongShort("ab".to_string()));
    }

    #[test]
    fn test_short_long_error() {
        let mut opt = Options::new("test", "");
        let r = opt.set_option(GROUP_DEFAULT, "", "v", "", None, false, VarType::Bool, vec![]);
        assert!(r.is_err());
        assert_eq!(r.unwrap_err(), ArgError::ShortLong("v".to_string()));
    }

    // ── Default values ────────────────────────────────────────────────────────

    #[test]
    fn test_default_value_string() {
        let mut opt = Options::new("test", "");
        opt.set_option(
            GROUP_DEFAULT,
            "n",
            "name",
            "Name",
            Some(VarValue::String("default".to_string())),
            false,
            VarType::String,
            vec![],
        )
        .unwrap();
        let args = vec!["--name".to_string(), "alice".to_string()];
        opt.parse(args).unwrap();
        assert_eq!(opt.get_string("name"), "alice");
    }

    #[test]
    fn test_valid_default_bool() {
        let _opt = Options::new("test", "");
        let d = OptionDef {
            placeholder: String::new(),
            short_name: "v".to_string(),
            long_name: String::new(),
            help: String::new(),
            value: None,
            default: Some(VarValue::Bool(false)),
            choices: vec![],
            var_type: VarType::Bool,
            required: false,
        };
        assert!(d.valid_default());
    }

    // ── Groups ────────────────────────────────────────────────────────────────

    #[test]
    fn test_group_names() {
        let mut opt = Options::new("test", "");
        opt.set_option("General", "v", "verbose", "", None, false, VarType::Bool, vec![])
            .unwrap();
        let groups = opt.get_groups();
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[1].name, "General");
    }

    #[test]
    fn test_remove_group() {
        let mut opt = Options::new("test", "");
        opt.add_group("Two");
        opt.add_group("Three");
        opt.remove_group("Two");
        assert_eq!(opt.group_count(), 2);
        assert!(opt.get_group("Two").is_none());
    }

    #[test]
    fn test_sort_group() {
        let mut opt = Options::new("test", "");
        opt.set_flag(GROUP_DEFAULT, "z", "zflag", "Z").unwrap();
        opt.set_flag(GROUP_DEFAULT, "a", "aflag", "A").unwrap();
        let g = opt.get_group_mut("").unwrap();
        g.sort();
        let opts = g.get_options();
        assert_eq!(opts[0].short_name, "a");
        assert_eq!(opts[1].short_name, "z");
    }

    // ── Completions ───────────────────────────────────────────────────────────

    #[test]
    fn test_completions() {
        let mut opt = Options::new("testapp", "");
        opt.set_flag(GROUP_DEFAULT, "v", "verbose", "Verbose").unwrap();
        let comp = opt.completions().unwrap();
        assert!(comp.contains("testapp"));
        assert!(comp.contains("_options"));
    }

    // ── Commands ──────────────────────────────────────────────────────────────

    fn dummy_cmd(_opts: &mut Options) -> Result<(), ArgError> {
        Ok(())
    }

    #[test]
    fn test_set_command() {
        let mut opt = Options::new("test", "");
        let cmd = opt.set_command("serve", "Start server", GROUP_DEFAULT, Some(dummy_cmd), &[]);
        assert_eq!(cmd.name, "serve");

        let fetched = opt.get_command("serve");
        assert!(fetched.is_some());
        assert_eq!(fetched.unwrap().name, "serve");
    }

    #[test]
    fn test_command_with_aliases() {
        let mut opt = Options::new("test", "");
        opt.set_command("serve", "Start server", GROUP_DEFAULT, Some(dummy_cmd), &["srv", "s"]);
        assert!(opt.get_command("srv").is_some());
        assert!(opt.get_command("s").is_some());
    }

    #[test]
    fn test_command_parse_dispatches() {
        let mut opt = Options::new("test", "");
        opt.set_command("serve", "Start server", GROUP_DEFAULT, Some(dummy_cmd), &[]);
        let result = opt.parse(vec!["serve".to_string()]);
        assert_eq!(result, Err(ArgError::CommandRun));
    }

    // ── Options value getters ─────────────────────────────────────────────────

    #[test]
    fn test_get_string_slice_option() {
        let mut opt = Options::new("test", "");
        opt.set_option(
            GROUP_DEFAULT,
            "",
            "files",
            "Files",
            None,
            false,
            VarType::StringSlice,
            vec![],
        )
        .unwrap();
        let args = vec!["--files".to_string(), "a,b".to_string()];
        opt.parse(args).unwrap();
        assert_eq!(opt.get_string_slice("files"), vec!["a", "b"]);
    }

    #[test]
    fn test_get_option_nonexistent() {
        let opt = Options::new("test", "");
        assert_eq!(opt.get_string("nope"), "");
        assert_eq!(opt.get_int("nope"), 0);
        assert!((opt.get_float("nope") - 0.0).abs() < 1e-10);
        assert!(!opt.get_bool("nope"));
    }

    // ── Empty positional ──────────────────────────────────────────────────────

    #[test]
    fn test_no_placeholder_error() {
        let mut opt = Options::new("test", "");
        let r = opt.set_positional("", "No name", None, false, VarType::String);
        assert_eq!(r, Err(ArgError::NoPlaceholder));
    }
}
