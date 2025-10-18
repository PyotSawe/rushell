use std::fs::OpenOptions;
use std::process::{Child, Command, Stdio};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum SysError {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SysRedirKind { In, Out, Append }

#[derive(Debug, Clone)]
pub struct SysRedir { pub kind: SysRedirKind, pub file: String }

#[derive(Debug, Clone)]
pub struct SysCommand {
    pub prog: String,
    pub args: Vec<String>,
    pub redirs: Vec<SysRedir>,
}

pub struct SysProcess {
    pub child: Child,
}

impl SysProcess {
    pub fn pid(&self) -> u32 { self.child.id() }
    pub fn take_stdout(&mut self) -> Option<std::process::ChildStdout> { self.child.stdout.take() }
    pub fn wait(&mut self) -> Result<i32, SysError> {
        let status = self.child.wait()?;
        Ok(status.code().unwrap_or(1))
    }
}

pub struct DefaultSys;

impl DefaultSys {
    fn apply_redirs(cmd: &mut Command, specs: &[SysRedir]) -> Result<(), SysError> {
        for r in specs {
            match r.kind {
                SysRedirKind::In => {
                    let f = OpenOptions::new().read(true).open(&r.file)?;
                    cmd.stdin(Stdio::from(f));
                }
                SysRedirKind::Out => {
                    let f = OpenOptions::new().create(true).truncate(true).write(true).open(&r.file)?;
                    cmd.stdout(Stdio::from(f));
                }
                SysRedirKind::Append => {
                    let f = OpenOptions::new().create(true).append(true).write(true).open(&r.file)?;
                    cmd.stdout(Stdio::from(f));
                }
            }
        }
        Ok(())
    }

    pub fn spawn(spec: &SysCommand, stdin: Option<Stdio>, pipe_out: bool) -> Result<SysProcess, SysError> {
        let mut cmd = Command::new(&spec.prog);
        cmd.args(&spec.args);
        if let Some(si) = stdin { cmd.stdin(si); }
        if pipe_out { cmd.stdout(Stdio::piped()); }
        Self::apply_redirs(&mut cmd, &spec.redirs)?;
        let child = cmd.spawn()?;
        Ok(SysProcess { child })
    }
}
