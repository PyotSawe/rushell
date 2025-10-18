use shell_common::{ExitStatus, Result};

use shell_env::{Env, EnvManager};
use shell_parser::{CommandTree, CommandSpec, RedirKind};
use std::fs::OpenOptions;
use std::io;
use std::process::{Child, Command, Stdio};

pub trait Executor {
    fn execute(&mut self, cmd_tree: &CommandTree, env: &mut Env) -> Result<ExitStatus>;
}

pub struct BasicExecutor;

impl BasicExecutor {
    fn is_builtin(cmd: &str) -> bool {
        matches!(cmd, "cd" | "pwd" | "set" | "export" | "echo" | "jobs")
    }

    fn run_builtin(cmd: &str, args: &[String], env: &mut Env) -> Result<ExitStatus> {
        match cmd {
            "cd" => {
                let target = args.get(0).cloned().unwrap_or_else(|| std::env::var("HOME").unwrap_or_else(|_| ".".into()));
                env.cd(&target)?;
                Ok(ExitStatus(0))
            }
            "pwd" => {
                let p = std::env::current_dir()?;
                println!("{}", p.display());
                Ok(ExitStatus(0))
            }
            "set" | "export" => {
                if let Some(kv) = args.get(0) {
                    if let Some((k,v)) = kv.split_once('=') {
                        env.set_var(k, v);
                        return Ok(ExitStatus(0));
                    }
                }
                if args.len() >= 2 { env.set_var(&args[0], &args[1]); }
                Ok(ExitStatus(0))
            }
            "echo" => { println!("{}", args.join(" ")); Ok(ExitStatus(0)) }
            "jobs" => {
                for j in env.jobs().list() { println!("[{}] {} {}", j.id, if j.running {"Running"} else {"Stopped"}, j.cmd); }
                Ok(ExitStatus(0))
            }
            _ => Ok(ExitStatus(0)),
        }
    }

    fn expand_vars(s: &str, env: &Env) -> String {
        let mut out = String::new();
        let mut chars = s.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '$' {
                let mut name = String::new();
                while let Some(nc) = chars.peek() {
                    if nc.is_alphanumeric() || *nc == '_' { name.push(*nc); chars.next(); } else { break; }
                }
                if !name.is_empty() {
                    if let Some(val) = env.get_var(&name) { out.push_str(&val); } else { out.push_str(""); }
                } else { out.push('$'); }
            } else { out.push(c); }
        }
        out
    }

    fn apply_redirs(cmd: &mut Command, specs: &[shell_parser::Redir], env: &Env) -> io::Result<()> {
        for r in specs {
            match r.kind {
                RedirKind::In => {
                    let path = Self::expand_vars(&r.file, env);
                    let f = OpenOptions::new().read(true).open(path)?;
                    cmd.stdin(Stdio::from(f));
                }
                RedirKind::Out => {
                    let path = Self::expand_vars(&r.file, env);
                    let f = OpenOptions::new().create(true).truncate(true).write(true).open(path)?;
                    cmd.stdout(Stdio::from(f));
                }
                RedirKind::Append => {
                    let path = Self::expand_vars(&r.file, env);
                    let f = OpenOptions::new().create(true).append(true).write(true).open(path)?;
                    cmd.stdout(Stdio::from(f));
                }
            }
        }
        Ok(())
    }

    fn spawn_external(spec: &CommandSpec, stdin: Option<Stdio>, pipe_out: bool, env: &Env) -> io::Result<Child> {
        let prog = &spec.prog;
        let mut cmd = Command::new(prog);
        let args: Vec<String> = spec.args.iter().map(|a| Self::expand_vars(a, env)).collect();
        cmd.args(args);
        if let Some(si) = stdin { cmd.stdin(si); }
        if pipe_out { cmd.stdout(Stdio::piped()); }
        Self::apply_redirs(&mut cmd, &spec.redirs, env)?;
        cmd.spawn()
    }
}

impl Executor for BasicExecutor {
    fn execute(&mut self, cmd_tree: &CommandTree, env: &mut Env) -> Result<ExitStatus> {
        let line = cmd_tree.raw.trim();
        if line.is_empty() { return Ok(ExitStatus(0)); }

        // Single builtin fast-path (no pipes) to keep UX simple
        if cmd_tree.pipeline.len() == 1 {
            let spec = &cmd_tree.pipeline[0];
            if Self::is_builtin(&spec.prog) {
                let args: Vec<String> = spec.args.iter().map(|a| Self::expand_vars(a, env)).collect();
                return Self::run_builtin(&spec.prog, &args, env);
            }
        }

        // Execute sequence with && and || semantics
        let mut last_status = 0;
        let mut prev_op: Option<shell_parser::SeqOp> = None;
        for item in &cmd_tree.sequence {
            let should_run = match prev_op {
                Some(shell_parser::SeqOp::And) => last_status == 0,
                Some(shell_parser::SeqOp::Or) => last_status != 0,
                _ => true,
            };
            if should_run {
                last_status = self.exec_pipeline(&item.pipeline, env, item.background)?;
            }
            prev_op = item.op_next;
        }
        Ok(ExitStatus(last_status))
    }
}

impl BasicExecutor {
    fn exec_pipeline(&mut self, pipeline: &Vec<CommandSpec>, env: &mut Env, background: bool) -> Result<i32> {
        if pipeline.is_empty() { return Ok(0); }
        if pipeline.len() == 1 {
            let spec = &pipeline[0];
            if Self::is_builtin(&spec.prog) {
                let args: Vec<String> = spec.args.iter().map(|a| Self::expand_vars(a, env)).collect();
                return Ok(Self::run_builtin(&spec.prog, &args, env)?.0);
            }
        }
        let mut prev_out: Option<std::process::ChildStdout> = None;
        let mut children: Vec<Child> = Vec::new();
        for (idx, spec) in pipeline.iter().enumerate() {
            let is_last = idx + 1 == pipeline.len();
            let stdin = match prev_out.take() {
                Some(out) => Some(Stdio::from(out)),
                None => None,
            };
            let mut child = Self::spawn_external(spec, stdin, !is_last, env)?;
            if !is_last {
                prev_out = child.stdout.take();
            }
            children.push(child);
        }

        // Background: don't wait, record job
        if background {
            if let Some(last) = children.last_mut() {
                let pid = last.id();
                let cmd_line = pipeline.iter().map(|s| std::iter::once(s.prog.clone()).chain(s.args.clone()).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(" | ");
                env.jobs_mut().add(pid, cmd_line);
            }
            return Ok(0);
        }
        // Foreground: wait in order, return last status
        let mut code = 0;
        for mut ch in children.into_iter() {
            let status = ch.wait()?;
            if status.code().is_some() { code = status.code().unwrap(); }
        }
        Ok(code)
    }
}
