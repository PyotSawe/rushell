use shell_common::{Result, ShellEvent};
use shell_env::Env;
use shell_exec::{Executor};
use shell_parser::{Parser};
use shell_ui::ShellUI;
use tokio::sync::mpsc;
use tracing::info;

#[derive(Clone, Debug)]
pub struct ShellConfig {
    pub prompt: String,
    pub startup_file: Option<String>,
}

pub trait ShellCore {
    fn run(&mut self) -> Result<()>;
    fn handle_event(&mut self, event: ShellEvent);
}

pub struct BasicCore<U: ShellUI + Send + 'static, P: Parser + Send + 'static, E: Executor + Send + 'static> {
    pub ui: Option<U>,
    pub parser: P,
    pub exec: E,
    pub env: Env,
    pub cfg: ShellConfig,
}

impl<U: ShellUI + Send + 'static, P: Parser + Send + 'static, E: Executor + Send + 'static> BasicCore<U, P, E> {
    pub fn new(ui: U, parser: P, exec: E, env: Env, cfg: ShellConfig) -> Self {
        Self { ui: Some(ui), parser, exec, env, cfg }
    }

    async fn run_async(&mut self) -> Result<()> {
        let (tx, mut rx) = mpsc::unbounded_channel::<ShellEvent>();

        // Signals
        #[cfg(unix)]
        {
            use tokio::signal::unix::{signal, SignalKind};
            let tx_sig = tx.clone();
            tokio::spawn(async move {
                if let Ok(mut s) = signal(SignalKind::interrupt()) {
                    while s.recv().await.is_some() {
                        let _ = tx_sig.send(ShellEvent::Signal("SIGINT".into()));
                    }
                }
            });
            let tx_tstp = tx.clone();
            tokio::spawn(async move {
                if let Ok(mut s) = signal(SignalKind::from_raw(libc::SIGTSTP)) {
                    while s.recv().await.is_some() {
                        let _ = tx_tstp.send(ShellEvent::Signal("SIGTSTP".into()));
                    }
                }
            });
        }

        // Input producer (blocking read on dedicated thread)
        let prompt = self.cfg.prompt.clone();
        let tx_in = tx.clone();
        let mut ui = self.ui.take().expect("UI already taken");
        tokio::task::spawn_blocking(move || {
            loop {
                match ui.read_line(&prompt) {
                    Ok(line) => {
                        if tx_in.send(ShellEvent::Input(line)).is_err() { break; }
                    }
                    Err(_) => { let _ = tx_in.send(ShellEvent::Signal("EOF".into())); break; }
                }
            }
        });

        // Event loop
        while let Some(ev) = rx.recv().await {
            match ev {
                ShellEvent::Input(line) => {
                    let line = line.trim_end().to_string();
                    if line.trim().is_empty() { continue; }
                    // exit handling here
                    if line.trim_start().starts_with("exit") {
                        let code = line.split_whitespace().nth(1).and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                        std::process::exit(code);
                    }
                    let tree = self.parser.parse(&line)?;
                    let _ = self.exec.execute(&tree, &mut self.env)?;
                }
                ShellEvent::Signal(sig) => {
                    self.handle_event(ShellEvent::Signal(sig));
                }
            }
        }
        Ok(())
    }
}

impl<U: ShellUI + Send + 'static, P: Parser + Send + 'static, E: Executor + Send + 'static> ShellCore for BasicCore<U, P, E> {
    fn run(&mut self) -> Result<()> {
        let rt = tokio::runtime::Builder::new_multi_thread().enable_all().build().unwrap();
        rt.block_on(self.run_async())
    }

    fn handle_event(&mut self, event: ShellEvent) {
        info!(?event, "shell event");
    }
}
