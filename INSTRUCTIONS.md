🧩 Project: Building a Modular Shell in Rust
🎯 High-Level Goal

Implement a modular and extensible command-line shell (like bash, zsh, or fish) in Rust, organized into well-defined layers.
It should support:

Parsing & execution of commands

Environment management

Built-ins + external program execution

Pipes, redirection, variables

Plugin interface for extensions

🧱 Layered Architecture Overview
┌──────────────────────────────────────────────────────┐
│                  7. Plugin / Extension Layer          │
├──────────────────────────────────────────────────────┤
│                  6. Interactive UI Layer              │
│ (readline, history, completion, prompt rendering)    │
├──────────────────────────────────────────────────────┤
│                  5. Execution Layer                   │
│ (command dispatch, pipelines, I/O redirection)       │
├──────────────────────────────────────────────────────┤
│                  4. Command / AST Layer               │
│ (parser, tokenizer, syntax tree, command expander)   │
├──────────────────────────────────────────────────────┤
│                  3. Environment & State Layer         │
│ (vars, exports, working dir, job control)            │
├──────────────────────────────────────────────────────┤
│                  2. System Interface Layer             │
│ (syscalls, process mgmt, filesystem, I/O streams)    │
├──────────────────────────────────────────────────────┤
│                  1. Core Kernel Layer                 │
│ (main event loop, init, configuration, signals)      │
└──────────────────────────────────────────────────────┘

🧠 Implementation Phases (for Coding Agent)

Each phase builds one layer.
Agent should modularize by creating one Rust crate/module per layer.
Use workspaces and traits/interfaces between layers.

Phase 1 – Core Kernel Layer

Goal: Build shell’s initialization, configuration, and event loop.

Tasks:

 Create crate shell-core

 Implement main.rs with async event loop (Tokio or async-std)

 Define ShellConfig struct: startup file, path, prompt config

 Implement signal handling (SIGINT, SIGTSTP)

 Provide global logging + error system (anyhow, tracing)

 Define ShellEvent enum (for input, signal, job updates)

Interfaces:

pub trait ShellCore {
    fn run(&mut self);
    fn handle_event(&mut self, event: ShellEvent);
}

Phase 2 – System Interface Layer

Goal: Abstract low-level system access (process, fs, io).

Tasks:

 Create crate shell-sys

 Wrap process spawning, pipe creation, file I/O (std::process, nix)

 Create SysProcess struct with async I/O handling

 Provide functions: spawn(), redirect_io(), wait_pid()

 Define error type: SysError

Example Interface:

pub trait SysOps {
    fn spawn_process(cmd: &CommandSpec) -> Result<SysProcess>;
    fn wait(&self, pid: u32) -> Result<ExitStatus>;
}

Phase 3 – Environment & State Layer

Goal: Manage variables, working directory, jobs, aliases.

Tasks:

 Create crate shell-env

 Implement Env struct: hashmap of variables + exports

 Add JobTable for background processes

 Provide APIs: set_var(), get_var(), cd()

 Implement persistence for history and session variables

Traits:

pub trait EnvManager {
    fn get_var(&self, key: &str) -> Option<String>;
    fn set_var(&mut self, key: &str, val: &str);
}

Phase 4 – Command & AST Layer

Goal: Parse user input → tokens → AST → executable commands.

Tasks:

 Create crate shell-parser

 Implement lexer (using logos or hand-written)

 Define AST nodes: Command, Pipeline, Sequence

 Implement parser using Pratt or recursive descent

 Add expansions (variables, globs, command substitution)

 Output: CommandTree

Interfaces:

pub trait Parser {
    fn parse(&mut self, input: &str) -> Result<CommandTree>;
}

Phase 5 – Execution Layer

Goal: Execute parsed AST via system interface and environment.

Tasks:

 Create crate shell-exec

 Implement Executor struct

 Dispatch built-ins or spawn external commands

 Support pipes, redirections, background jobs

 Integrate with async event loop (phase 1)

Interfaces:

pub trait Executor {
    fn execute(&mut self, cmd_tree: &CommandTree, env: &mut Env) -> Result<ExitStatus>;
}

Phase 6 – Interactive UI Layer

Goal: Build user interface (readline, prompt, history, completions).

Tasks:

 Create crate shell-ui

 Integrate reedline or rustyline for line editing

 Implement prompt renderer (colorized prompt via anstyle)

 Add history file + fuzzy search (using skim)

 Implement syntax highlighting plugin hook

Interfaces:

pub trait ShellUI {
    fn read_line(&mut self, prompt: &str) -> Result<String>;
}

Phase 7 – Plugin / Extension Layer

Goal: Add dynamic plugin system for extending shell.

Tasks:

 Create crate shell-plugin

 Implement plugin trait loaded via dynamic library (libloading)

 Define PluginContext for env + sys access

 Create manifest system (.rplugin metadata)

 Example plugin: new built-in timeit

Plugin Trait:

pub trait ShellPlugin {
    fn register(&self, ctx: &mut PluginContext);
}

🧩 Integration Plan

 Use Rust workspace (Cargo.toml at root)

 Common crate shell-common for shared types

 Unit tests for every module

 Integration tests (tests/cli_tests.rs) using assert_cmd

🧪 Bonus (Stretch Goals)

 Add async job control and scheduling

 Add scripting language (small embedded DSL)

 Support fish-like autosuggestions

 Remote shell (via TCP) mode

 Plugin sandboxing (WASM)
