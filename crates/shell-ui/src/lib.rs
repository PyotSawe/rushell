use shell_common::{Error, Result};

pub mod modern;
pub mod advanced;
pub use modern::{ModernUI, ModernUIState, UITheme};
pub use advanced::{
    CommandPalette, CommandSuggestion, CommandCategory,
    InfoPanel, GitStatus, StatusBar, FloatingWindow,
    SyntaxHighlighter, HistoryTimeline,
};

pub trait ShellUI {
    fn read_line(&mut self, prompt: &str) -> Result<String>;
}

pub struct RustylineUI {
    rl: rustyline::DefaultEditor,
    history_path: std::path::PathBuf,
}

impl RustylineUI {
    pub fn new() -> Result<Self> {
        let mut rl = rustyline::DefaultEditor::new().map_err(|e| Error::Other(e.to_string()))?;
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        let hist = std::path::Path::new(&home).join(".rushell/rl_history");
        if let Some(parent) = hist.parent() { let _ = std::fs::create_dir_all(parent); }
        let _ = rl.load_history(&hist);
        Ok(Self { rl, history_path: hist })
    }
}

impl ShellUI for RustylineUI {
    fn read_line(&mut self, prompt: &str) -> Result<String> {
        match self.rl.readline(prompt) {
            Ok(line) => {
                let _ = self.rl.add_history_entry(line.as_str());
                let _ = self.rl.append_history(&self.history_path);
                Ok(line)
            }
            Err(e) => Err(Error::Other(e.to_string())),
        }
    }
}

impl ShellUI for ModernUI {
    fn read_line(&mut self, prompt: &str) -> Result<String> {
        ModernUI::read_line(self, prompt)
    }
}
