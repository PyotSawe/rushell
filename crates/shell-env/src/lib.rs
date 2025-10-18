use shell_common::Result;
use std::collections::{HashMap, HashSet};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct Job { pub id: usize, pub pid: u32, pub cmd: String, pub running: bool }

#[derive(Default)]
pub struct JobTable { jobs: Vec<Job>, next_id: usize }

impl JobTable {
    pub fn add(&mut self, pid: u32, cmd: String) -> usize {
        let id = { self.next_id += 1; self.next_id };
        self.jobs.push(Job { id, pid, cmd, running: true });
        id
    }
    pub fn remove_by_pid(&mut self, pid: u32) { self.jobs.retain(|j| j.pid != pid); }
    pub fn list(&self) -> &[Job] { &self.jobs }
}

pub struct Env {
    vars: HashMap<String, String>,
    exports: HashSet<String>,
    jobs: JobTable,
    history: Vec<String>,
    history_path: PathBuf,
    vars_path: PathBuf,
}

impl Env {
    pub fn new() -> Self {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let config_dir = Path::new(&home).join(".rushell");
        let history_path = config_dir.join("history");
        let vars_path = config_dir.join("vars");
        let mut env = Self {
            vars: HashMap::new(),
            exports: HashSet::new(),
            jobs: JobTable::default(),
            history: Vec::new(),
            history_path,
            vars_path,
        };
        let _ = env.load_history();
        let _ = env.load_vars();
        env
    }

    pub fn cd(&mut self, dir: &str) -> Result<()> {
        std::env::set_current_dir(dir)?;
        if let Ok(p) = std::env::current_dir() { self.set_var("PWD", p.display().to_string().as_str()); }
        Ok(())
    }

    pub fn export_var(&mut self, key: &str) {
        self.exports.insert(key.to_string());
        if let Some(val) = self.vars.get(key) { std::env::set_var(key, val); }
    }

    pub fn append_history(&mut self, line: &str) -> Result<()> {
        if line.trim().is_empty() { return Ok(()); }
        self.history.push(line.to_string());
        if let Some(parent) = self.history_path.parent() { let _ = fs::create_dir_all(parent); }
        let mut f = OpenOptions::new().create(true).append(true).open(&self.history_path)?;
        writeln!(f, "{}", line)?;
        Ok(())
    }

    pub fn load_history(&mut self) -> Result<()> {
        if let Ok(data) = fs::read_to_string(&self.history_path) {
            self.history = data.lines().map(|s| s.to_string()).collect();
        }
        Ok(())
    }

    pub fn load_vars(&mut self) -> Result<()> {
        if let Ok(data) = fs::read_to_string(&self.vars_path) {
            for line in data.lines() {
                if let Some((k,v)) = line.split_once('=') { self.vars.insert(k.to_string(), v.to_string()); }
            }
        }
        Ok(())
    }

    pub fn save_vars(&self) -> Result<()> {
        if let Some(parent) = self.vars_path.parent() { let _ = fs::create_dir_all(parent); }
        let mut f = OpenOptions::new().create(true).truncate(true).write(true).open(&self.vars_path)?;
        for k in &self.exports {
            if let Some(v) = self.vars.get(k) { writeln!(f, "{}={}", k, v)?; }
        }
        Ok(())
    }

    pub fn jobs(&self) -> &JobTable { &self.jobs }
    pub fn jobs_mut(&mut self) -> &mut JobTable { &mut self.jobs }
}

pub trait EnvManager {
    fn get_var(&self, key: &str) -> Option<String>;
    fn set_var(&mut self, key: &str, val: &str);
}

impl EnvManager for Env {
    fn get_var(&self, key: &str) -> Option<String> { self.vars.get(key).cloned() }
    fn set_var(&mut self, key: &str, val: &str) { self.vars.insert(key.to_string(), val.to_string()); }
}
