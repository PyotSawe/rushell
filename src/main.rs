use shell_common::Result;
use shell_core::{BasicCore, ShellCore, ShellConfig};
use shell_env::Env;
use shell_exec::BasicExecutor;
use shell_parser::{self, CommandTree, Parser};
use shell_ui::{ShellUI, RustylineUI, ModernUI};
use tracing_subscriber::{EnvFilter, fmt};
use std::io::{self, Write};

struct SimpleParser;
impl Parser for SimpleParser {
    fn parse(&mut self, input: &str) -> Result<CommandTree> {
        shell_parser::parse_line(input)
    }
}

struct StdioUI;
impl ShellUI for StdioUI {
    fn read_line(&mut self, prompt: &str) -> Result<String> {
        print!("{}", prompt);
        io::stdout().flush()?;
        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        Ok(input)
    }
}

fn main() {
    let _ = fmt().with_env_filter(EnvFilter::from_default_env()).try_init();
    if let Err(e) = run() { eprintln!("rushell error: {}", e); }
}

fn run() -> Result<()> {
    let parser = SimpleParser;
    let exec = BasicExecutor;
    let env = Env::new();
    let cfg = ShellConfig { prompt: "rushell> ".into(), startup_file: None };

    // Try modern UI first, fall back to rustyline, then stdio
    if let Ok(ui) = ModernUI::new() {
        let mut core = BasicCore::new(ui, parser, exec, env, cfg);
        core.run()
    } else if let Ok(ui) = RustylineUI::new() {
        let mut core = BasicCore::new(ui, parser, exec, env, cfg);
        core.run()
    } else {
        let mut core = BasicCore::new(StdioUI, parser, exec, env, cfg);
        core.run()
    }
}
