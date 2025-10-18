use shell_common::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RedirKind { In, Out, Append }

#[derive(Debug, Clone)]
pub struct Redir { pub kind: RedirKind, pub file: String }

#[derive(Debug, Clone)]
pub struct CommandSpec {
    pub prog: String,
    pub args: Vec<String>,
    pub redirs: Vec<Redir>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SeqOp { Seq, And, Or }

#[derive(Debug, Clone)]
pub struct SequenceItem {
    pub pipeline: Vec<CommandSpec>,
    pub op_next: Option<SeqOp>,
    pub background: bool,
}

#[derive(Debug, Clone)]
pub struct CommandTree {
    pub raw: String,
    // For backward compatibility in executor
    pub pipeline: Vec<CommandSpec>,
    // Full sequence (e.g., a && b; c || d)
    pub sequence: Vec<SequenceItem>,
}

pub trait Parser {
    fn parse(&mut self, input: &str) -> Result<CommandTree>;
}

fn is_meta(c: char) -> bool { matches!(c, '|' | '<' | '>' | ';' | '&') }

pub fn tokenize(input: &str) -> Vec<String> {
    let mut toks = Vec::new();
    let mut cur = String::new();
    let mut in_s = false;
    let mut in_d = false;
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\'' if !in_d => { in_s = !in_s; }
            '"' if !in_s => { in_d = !in_d; }
            _ if is_meta(c) && !in_s && !in_d => {
                if !cur.is_empty() { toks.push(cur.clone()); cur.clear(); }
                match c {
                    '>' => {
                        if matches!(chars.peek(), Some('>')) { chars.next(); toks.push(">>".into()); }
                        else { toks.push(">".into()); }
                    }
                    '&' => {
                        if matches!(chars.peek(), Some('&')) { chars.next(); toks.push("&&".into()); }
                        else { toks.push("&".into()); }
                    }
                    '|' => {
                        if matches!(chars.peek(), Some('|')) { chars.next(); toks.push("||".into()); }
                        else { toks.push("|".into()); }
                    }
                    ';' => toks.push(";".into()),
                    '<' => toks.push("<".into()),
                    _ => {}
                }
            }
            c if c.is_whitespace() && !in_s && !in_d => {
                if !cur.is_empty() { toks.push(cur.clone()); cur.clear(); }
            }
            _ => cur.push(c),
        }
    }
    if !cur.is_empty() { toks.push(cur); }
    toks
}

fn parse_pipeline(tokens: &[String], start: usize, end: usize) -> Result<Vec<CommandSpec>> {
    let mut pipeline: Vec<CommandSpec> = Vec::new();
    let mut i = start;
    let mut cur = CommandSpec { prog: String::new(), args: vec![], redirs: vec![] };
    while i < end {
        let t = &tokens[i];
        match t.as_str() {
            "|" => {
                if !cur.prog.is_empty() {
                    expand_command(&mut cur);
                    pipeline.push(cur);
                    cur = CommandSpec { prog: String::new(), args: vec![], redirs: vec![] };
                }
                i += 1;
            }
            "<" | ">" | ">>" => {
                let kind = match t.as_str() { "<" => RedirKind::In, ">" => RedirKind::Out, ">>" => RedirKind::Append, _ => unreachable!() };
                i += 1;
                if i >= end { return Err(shell_common::Error::Other("missing redir target".into())); }
                let file = tokens[i].clone();
                cur.redirs.push(Redir { kind, file });
                i += 1;
            }
            _ => {
                if cur.prog.is_empty() { cur.prog = t.clone(); }
                else { cur.args.push(t.clone()); }
                i += 1;
            }
        }
    }
    if !cur.prog.is_empty() { expand_command(&mut cur); pipeline.push(cur); }
    Ok(pipeline)
}

fn expand_command(cmd: &mut CommandSpec) {
    // Expand args: command substitution and globs
    let mut new_args: Vec<String> = Vec::new();
    for a in std::mem::take(&mut cmd.args) {
        for e in expand_arg(&a) { new_args.push(e); }
    }
    cmd.args = new_args;
    // Expand redirection files (no globs producing multiple targets; take first)
    for r in &mut cmd.redirs {
        let ex = expand_arg(&r.file);
        if let Some(first) = ex.into_iter().next() { r.file = first; }
    }
}

fn expand_arg(a: &str) -> Vec<String> {
    let s = expand_command_subst(a);
    let s = expand_tilde(&s);
    expand_glob(&s)
}

fn expand_tilde(s: &str) -> String {
    if s.starts_with('~') {
        if let Ok(home) = std::env::var("HOME") { return s.replacen('~', &home, 1); }
    }
    s.to_string()
}

fn expand_command_subst(s: &str) -> String {
    // naive $(...) single-level support
    let mut out = String::new();
    let mut i = 0;
    let bytes = s.as_bytes();
    while i < bytes.len() {
        if i + 1 < bytes.len() && bytes[i] == b'$' && bytes[i+1] == b'(' {
            // find matching )
            let mut depth = 1; i += 2; let start = i;
            while i < bytes.len() && depth > 0 {
                if bytes[i] == b'(' { depth += 1; }
                else if bytes[i] == b')' { depth -= 1; }
                i += 1;
            }
            let end = i.saturating_sub(1);
            let inner = &s[start..end];
            match std::process::Command::new("sh").arg("-c").arg(inner).output() {
                Ok(o) => {
                    let mut val = String::from_utf8_lossy(&o.stdout).to_string();
                    if val.ends_with('\n') { val.truncate(val.trim_end_matches('\n').len()); }
                    out.push_str(&val);
                }
                Err(_) => {}
            }
        } else {
            out.push(bytes[i] as char); i += 1;
        }
    }
    out
}

fn expand_glob(s: &str) -> Vec<String> {
    if s.contains('*') || s.contains('?') || s.contains('[') {
        let mut out = Vec::new();
        if let Ok(paths) = glob::glob(s) {
            for p in paths.flatten() {
                out.push(p.display().to_string());
            }
        }
        if !out.is_empty() { return out; }
    }
    vec![s.to_string()]
}

pub fn parse_line(input: &str) -> Result<CommandTree> {
    let tokens = tokenize(input);
    // Build sequence
    let mut seq: Vec<SequenceItem> = Vec::new();
    let mut i = 0;
    let len = tokens.len();
    let mut last_pipeline: Vec<CommandSpec> = Vec::new();
    while i < len {
        let start = i;
        while i < len && !matches!(tokens[i].as_str(), ";" | "&&" | "||" | "&") { i += 1; }
        let pipeline = parse_pipeline(&tokens, start, i)?;
        let mut background = false;
        let op_next = if i < len {
            let t = tokens[i].as_str();
            let (op, bg) = match t { 
                ";" => (SeqOp::Seq, false),
                "&&" => (SeqOp::And, false),
                "||" => (SeqOp::Or, false),
                "&" => (SeqOp::Seq, true),
                _ => (SeqOp::Seq, false)
            };
            background = bg;
            i += 1;
            Some(op)
        } else { None };
        last_pipeline = pipeline.clone();
        seq.push(SequenceItem { pipeline, op_next, background });
    }
    Ok(CommandTree { raw: input.to_string(), pipeline: last_pipeline, sequence: seq })
}
