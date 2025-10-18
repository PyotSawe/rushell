# RuShell - Efficient Data Structures & Algorithms per Module

This document outlines optimal data structures and algorithms for each layer of the shell, focusing on performance, memory efficiency, and correctness.

---

## Phase 1: Core Kernel Layer (shell-core)

**Purpose**: Main event loop, configuration, signal handling

### Optimizations

#### 1.1 Event Queue (Lock-Free MPSC)
```rust
// Use crossbeam's mpsc for efficient event handling
use crossbeam::channel::{bounded, Sender, Receiver};

pub struct ShellCore {
    event_rx: Receiver<ShellEvent>,
    event_tx: Sender<ShellEvent>,
    // ...
}

// Lock-free, wait-free for single consumer
// O(1) enqueue/dequeue operations
```

**Why**: 
- Lock-free operations reduce contention
- Single consumer = no synchronization overhead
- Bounded channel prevents memory explosion

#### 1.2 Signal Handler Registration (HashMap)
```rust
use std::collections::HashMap;
use std::sync::Arc;

pub struct SignalManager {
    // O(1) lookup for signal handlers
    handlers: HashMap<libc::c_int, Vec<SignalHandler>>,
}

// Signals are sparse and bounded (<64)
// HashMap beats BTreeMap for this use case
```

**Algorithm**: 
- Register O(1), Execute O(n) where n = handlers per signal (typically 1-3)

#### 1.3 Configuration Lazy Loading
```rust
use lazy_static::lazy_static;

lazy_static! {
    pub static ref SHELL_CONFIG: ShellConfig = {
        load_config().unwrap_or_default()
    };
}

// Load once, reuse forever - O(n) load, O(1) access
```

**Why**:
- Single allocation and initialization
- No repeated disk I/O
- Thread-safe access

---

## Phase 2: System Interface Layer (shell-sys)

**Purpose**: Process spawning, I/O handling, filesystem operations

### Optimizations

#### 2.1 Process Pool with Arc<Mutex<>>
```rust
use std::sync::Arc;
use parking_lot::Mutex;

pub struct ProcessPool {
    // Use parking_lot for faster locks than std
    processes: Arc<Mutex<Vec<SysProcess>>>,
    max_processes: usize,
}

// O(1) add/remove, O(1) lookup by pid using HashMap
pub type ProcessMap = Arc<Mutex<HashMap<u32, SysProcess>>>;
```

**Why**:
- parking_lot::Mutex is 2-3x faster than std::sync::Mutex
- Arc enables thread-safe sharing
- HashMap for O(1) PID lookup instead of Vec scanning

#### 2.2 Pipe Management (Ring Buffer)
```rust
use ringbuf::RingBuffer;

pub struct PipeBuffer {
    // Efficient circular buffer for pipe data
    buffer: RingBuffer<u8>,
    capacity: usize,
}

// O(1) read/write operations
// No allocations after initialization
// Memory-efficient for streaming data
```

**Why**:
- No malloc/free in hot path
- Circular nature prevents data copying
- Fixed memory footprint regardless of pipe size

#### 2.3 File Descriptor Tracking (SmallVec)
```rust
use smallvec::SmallVec;

pub struct FileDescriptors {
    // Stack-allocated for typical case (<8 fds)
    // Heap-allocated if exceed capacity
    fds: SmallVec<[RawFd; 8]>,
}

// Most processes use only 3-5 fds
// SmallVec avoids heap allocation in common case
```

**Algorithm**:
- Add: O(1) amortized
- Close: O(n) where n = total fds (typically < 8)

#### 2.4 Process State Machine
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessState {
    Running,
    Stopped,
    Exited(i32),
    Zombie,
}

impl ProcessState {
    pub fn transition(&self, event: StateEvent) -> Option<Self> {
        // O(1) state lookup and transition
        match (self, event) {
            (Running, Stopped) => Some(Stopped),
            (Stopped, Resumed) => Some(Running),
            // ...
        }
    }
}
```

**Why**:
- Enum matching is compile-time optimized
- No allocations, no indirection
- Clear state semantics prevent bugs

---

## Phase 3: Environment & State Layer (shell-env)

**Purpose**: Variable management, job tracking, working directory

### Optimizations

#### 3.1 Variable Storage (FxHashMap)
```rust
use rustc_hash::FxHashMap;

pub struct Env {
    // FxHashMap is faster than std HashMap for strings
    // ~20% faster due to simpler hash function
    variables: FxHashMap<String, String>,
    exports: FxHashMap<String, String>,
    
    // Separate tracking for exported variables
    // Allows O(1) export checking
}

// Typical case: 50-200 variables
// FxHashMap wins over other map types
```

**Why**:
- FxHash is faster for small strings
- Variable lookups are hot path (every substitution)
- Separate exports map for O(1) export checking

#### 3.2 Job Table (BTreeMap)
```rust
use std::collections::BTreeMap;

pub struct JobTable {
    // Sorted by job ID enables efficient iteration
    jobs: BTreeMap<u32, Job>,
    next_id: u32,
}

impl JobTable {
    pub fn run_in_background(&mut self, job: Job) -> u32 {
        // O(log n) insertion, but allows:
        // - Sorted iteration: O(n)
        // - Binary search: O(log n)
        self.next_id += 1;
        self.jobs.insert(self.next_id, job);
        self.next_id
    }
}
```

**Why**:
- Job IDs are monotonic: BTreeMap ideal
- Sorted nature useful for `jobs` command
- O(log n) insertion/deletion vs HashMap O(1)
- Preferable for small collections (<1000 jobs)

#### 3.3 Working Directory Stack (VecDeque)
```rust
use std::collections::VecDeque;
use std::path::PathBuf;

pub struct Env {
    current_dir: PathBuf,
    dir_stack: VecDeque<PathBuf>,
    
    // Efficient push/pop from both ends for `pushd`/`popd`
}

impl Env {
    pub fn pushd(&mut self, path: PathBuf) {
        // O(1) amortized push
        self.dir_stack.push_back(self.current_dir.clone());
        self.current_dir = path;
    }
    
    pub fn popd(&mut self) -> Option<()> {
        // O(1) pop
        self.current_dir = self.dir_stack.pop_back()?;
        Some(())
    }
}
```

**Why**:
- VecDeque = optimal for stack ops
- O(1) push/pop both ends
- Push/pop are common shell operations

#### 3.4 History Storage (Memory-Mapped File)
```rust
pub struct HistoryManager {
    // In-memory: VecDeque for recent commands
    recent: VecDeque<String>,
    
    // File: append-only for persistence
    file_path: PathBuf,
    
    // Optional: LRU cache for disk access
    cache: lru::LruCache<usize, String>,
}

impl HistoryManager {
    pub fn add_command(&mut self, cmd: String) {
        // O(1) add to memory
        self.recent.push_back(cmd.clone());
        
        // O(1) append to file (single write)
        self.append_to_file(&cmd);
    }
}
```

**Algorithm**:
- Recent commands: VecDeque O(1) access
- Historical commands: File O(1) append, O(1) LRU cache hits
- Search: O(n) linear, or O(log n) with indexed file

---

## Phase 4: Command & AST Layer (shell-parser)

**Purpose**: Tokenization, parsing, AST generation

### Optimizations

#### 4.1 Tokenizer (logos crate)
```rust
use logos::Logos;

#[derive(Logos, Clone)]
#[logos(skip r"[ \t\n\f]")]
pub enum Token {
    #[token("|")]
    Pipe,
    
    #[token(">")]
    Redirect,
    
    #[token("&")]
    Background,
    
    #[regex(r#""[^"]*""#)]
    String(String),
    
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*")]
    Identifier(String),
}

// logos = compile-time DFA generation
// O(n) tokenization with minimal allocations
```

**Why**:
- Logos generates optimal DFA at compile time
- Single-pass tokenization
- Minimal heap allocations
- ~10x faster than regex-based tokenizers

#### 4.2 Parser (Recursive Descent with Precedence Climbing)
```rust
pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn parse(&mut self) -> Result<CommandTree> {
        // Precedence levels: 
        // 1. `;` (sequence) - lowest
        // 2. `|` (pipeline)
        // 3. `&&`, `||` (conditionals)
        // 4. `&` (background) - highest
        
        self.parse_sequence()
    }
    
    fn parse_sequence(&mut self) -> Result<CommandTree> {
        // O(n) where n = number of tokens
        // Single pass left-to-right
        let mut commands = vec![self.parse_pipeline()?];
        
        while self.match_token(Token::Semicolon) {
            commands.push(self.parse_pipeline()?);
        }
        
        Ok(CommandTree::Sequence(commands))
    }
}

// No backtracking needed (LL(1) with lookahead)
// O(n) total complexity
```

**Why**:
- Recursive descent: simple, predictable performance
- Precedence climbing: natural for operator precedence
- Single-pass: O(n) time, O(depth) space
- No backtracking = no exponential blowup

#### 4.3 AST Node Storage (Arena Allocation)
```rust
pub struct AstArena {
    // Pre-allocated arena for all AST nodes
    // Single allocation, then bump-pointer allocation
    nodes: Vec<AstNode>,
    next_offset: usize,
}

impl AstArena {
    pub fn alloc(&mut self, node: AstNode) -> NodeRef {
        // O(1) allocation via bump pointer
        // Better cache locality than per-node allocation
        let offset = self.next_offset;
        self.nodes.push(node);
        self.next_offset += 1;
        NodeRef(offset)
    }
}
```

**Why**:
- Bump-pointer allocation: O(1) vs malloc O(log n)
- Improves cache locality
- Reduces fragmentation
- Great for parse trees (temporary objects)

#### 4.4 Variable/Glob Expansion (String Builder Pattern)
```rust
pub struct ExpandedString {
    // Build expanded string efficiently
    result: String,
    start: usize,
}

impl ExpandedString {
    pub fn expand(input: &str, env: &Env) -> Result<String> {
        let mut result = String::with_capacity(input.len());
        
        for part in Self::parse_parts(input) {
            match part {
                Part::Literal(s) => result.push_str(s),
                Part::Variable(v) => {
                    // O(1) lookup
                    if let Some(val) = env.get_var(&v) {
                        result.push_str(&val);
                    }
                }
                Part::Glob(pattern) => {
                    // O(n*m) where n = files, m = pattern complexity
                    for path in glob::glob(&pattern)? {
                        result.push_str(&path);
                    }
                }
            }
        }
        
        Ok(result)
    }
}

// Pre-capacity allocation reduces reallocations
// Single pass through input
```

**Algorithm**:
- Literal: O(n) copy
- Variable substitution: O(1) lookup + O(m) copy
- Glob expansion: O(n*m) where n = matches, m = pattern
- Total: O(input + substitutions + glob_matches)

---

## Phase 5: Execution Layer (shell-exec)

**Purpose**: Command dispatch, pipelines, I/O redirection

### Optimizations

#### 5.1 Command Dispatcher (Type-based Lookup)
```rust
use std::collections::HashMap;

pub struct Executor {
    // O(1) dispatch to built-in commands
    builtins: HashMap<&'static str, fn(&mut Env, &[&str]) -> Result<()>>,
    
    // Typical shells have 20-50 built-ins
    // HashMap beats if-else chains
}

impl Executor {
    pub fn execute_builtin(&self, name: &str, args: &[&str]) -> Result<()> {
        // O(1) lookup
        if let Some(func) = self.builtins.get(name) {
            return func(self.env, args);
        }
        
        // Fall back to external command
        self.spawn_external(name, args)
    }
}
```

**Why**:
- HashMap lookup: O(1) vs if-else O(n)
- Scales well with more built-ins
- Dynamic registration possible

#### 5.2 Pipeline Construction (Linked Process List)
```rust
pub struct Pipeline {
    // Linked list of processes for efficient pipelining
    // Each process: input from previous, output to next
    processes: Vec<PipelineStage>,
    pipe_pairs: Vec<(RawFd, RawFd)>,
}

pub struct PipelineStage {
    process: SysProcess,
    input_fd: Option<RawFd>,
    output_fd: Option<RawFd>,
}

impl Pipeline {
    pub fn new(commands: Vec<CommandTree>) -> Result<Self> {
        // O(n) pipeline setup where n = number of commands
        // Each pipe: 2 fds (O(1) syscalls)
        let mut stages = Vec::with_capacity(commands.len());
        let mut pipes = Vec::with_capacity(commands.len() - 1);
        
        for i in 0..commands.len() {
            let (read_fd, write_fd) = create_pipe()?;
            pipes.push((read_fd, write_fd));
            
            stages.push(PipelineStage {
                // stdin from previous pipe
                input_fd: if i > 0 { Some(pipes[i-1].0) } else { None },
                // stdout to next pipe
                output_fd: if i < commands.len() - 1 { Some(write_fd) } else { None },
                process: spawn_command(&commands[i])?,
            });
        }
        
        Ok(Pipeline { processes: stages, pipe_pairs: pipes })
    }
}

// O(n) setup, O(1) per-process ops
```

**Why**:
- Vec for sequential access
- No dynamic allocation during pipeline
- Cache-friendly memory layout

#### 5.3 I/O Redirection (Token-based Configuration)
```rust
pub enum Redirection {
    Stdin(PathBuf),
    Stdout(PathBuf),
    Append(PathBuf),
    Stderr(PathBuf),
}

pub struct CommandExecution {
    // Pre-computed redirections
    redirections: Vec<Redirection>,
}

impl CommandExecution {
    pub fn apply_redirections(&self) -> Result<()> {
        // O(n) where n = redirections (typically 0-3)
        for redir in &self.redirections {
            match redir {
                Redirection::Stdin(path) => {
                    // O(1) syscall: dup2
                    dup2(open(path, O_RDONLY)?, STDIN_FILENO)?;
                }
                // ...
            }
        }
        Ok(())
    }
}
```

**Algorithm**:
- Parse redirections: O(n) where n = tokens
- Apply redirections: O(m) where m = redirections
- Each dup2: O(1)

#### 5.4 Job Control (State Machine)
```rust
pub enum JobState {
    Running,
    Stopped,
    Done(i32),
}

pub struct Job {
    id: u32,
    pids: Vec<u32>,  // All pids in job
    state: JobState,
    background: bool,
}

impl Job {
    pub fn check_status(&mut self) -> Result<()> {
        // O(m) where m = processes in job (typically 1)
        for pid in &self.pids {
            if let Some(status) = waitpid(*pid, WNOHANG)? {
                self.state = JobState::Done(status);
            }
        }
        Ok(())
    }
}
```

**Why**:
- Small process counts: Vec beats HashMap
- Efficient status checking with WNOHANG
- Proper job semantics

---

## Phase 6: Interactive UI Layer (shell-ui)

**Purpose**: Line editing, history, syntax highlighting

### Optimizations

#### 6.1 History Search (Suffix Array + BM Algorithm)
```rust
pub struct HistorySearch {
    // For reverse search (Ctrl+R)
    // Could use suffix array for O(log n + k) search
    // For now: simple VecDeque is sufficient
    
    history: VecDeque<String>,
    search_index: BTreeMap<String, Vec<usize>>,
}

impl HistorySearch {
    pub fn search(&self, pattern: &str) -> Vec<&String> {
        // Boyer-Moore search: O(n + m) where n = pattern, m = text
        // Better than naive for long patterns
        
        self.history
            .iter()
            .rev()
            .filter(|h| Self::bm_search(h, pattern))
            .collect()
    }
}

// Most searches are short, so optimization matters less
// Simple linear search works fine in practice
```

**Why**:
- History searches are interactive (user blocking)
- Linear search acceptable for <1000 entries
- Can optimize if needed (rare bottleneck)

#### 6.2 Syntax Highlighting (Single-Pass DFA)
```rust
pub enum TokenKind {
    Command,
    Flag,
    Variable,
    Argument,
    String,
}

pub struct Highlighter {
    // Simple state machine for highlighting
    state: HighlightState,
}

impl Highlighter {
    pub fn highlight_line(input: &str) -> Vec<(TokenKind, usize, usize)> {
        // O(n) single pass through input
        // No allocations, just indices and enums
        
        let mut tokens = Vec::new();
        let mut pos = 0;
        
        for word in input.split_whitespace() {
            let kind = Self::classify_token(word, pos == 0);
            tokens.push((kind, pos, pos + word.len()));
            pos += word.len() + 1;
        }
        
        tokens
    }
}

// O(n) linear scan, minimal allocations
```

**Why**:
- Syntax highlighting is hot path
- Single-pass = O(n)
- Minimal allocations
- Real-time feedback

#### 6.3 Completion Engine (Trie-based)
```rust
pub struct CompletionTrie {
    // Efficient prefix matching for completions
    // Insert: O(m) where m = command length
    // Search: O(m + k) where k = matches
    
    root: TrieNode,
}

pub struct TrieNode {
    children: HashMap<char, Box<TrieNode>>,
    is_command: bool,
    command: Option<String>,
}

impl CompletionTrie {
    pub fn complete(&self, prefix: &str) -> Vec<String> {
        // Traverse trie for prefix: O(|prefix|)
        // Collect matches: O(k) where k = matches
        
        let mut node = &self.root;
        for ch in prefix.chars() {
            node = node.children.get(&ch)?;
        }
        
        Self::collect_completions(node)
    }
}

// Trie: optimal for prefix matching
// Better than HashMap for this use case
```

**Why**:
- Tab completion is interactive
- Trie ideal for prefix searching
- O(m + k) performance
- Scales well to thousands of commands

#### 6.4 Incremental Rendering (Damage Tracking)
```rust
pub struct RenderState {
    // Only redraw changed regions
    last_frame: FrameBuffer,
    current_frame: FrameBuffer,
    dirty_regions: Vec<Rect>,
}

impl RenderState {
    pub fn render(&mut self, terminal: &mut Terminal) -> Result<()> {
        // Compute diff: O(width * height / block_size)
        self.compute_dirty_regions();
        
        // Only redraw dirty regions
        for rect in &self.dirty_regions {
            terminal.render_region(*rect)?;
        }
        
        Ok(())
    }
}

// Reduces rendering from O(screen_size) to O(changed_size)
```

**Why**:
- Terminal output is slow
- Incremental rendering reduces latency
- Typical: 90% fewer draws
- Noticeable improvement on slow terminals

---

## Phase 7: Plugin Layer (shell-plugin)

**Purpose**: Dynamic plugin loading and execution

### Optimizations

#### 7.1 Plugin Registry (Lazy Loading)
```rust
pub struct PluginRegistry {
    // Load plugins on-demand
    cache: HashMap<String, Arc<LoadedPlugin>>,
    manifest_paths: Vec<PathBuf>,
}

impl PluginRegistry {
    pub fn get_plugin(&mut self, name: &str) -> Result<Arc<LoadedPlugin>> {
        // O(1) cache hit
        if let Some(plugin) = self.cache.get(name) {
            return Ok(Arc::clone(plugin));
        }
        
        // O(n) linear search and load
        let plugin = self.load_and_cache(name)?;
        Ok(Arc::clone(&plugin))
    }
}

// Lazy loading: plugins loaded only when needed
// Arc for zero-copy sharing
```

**Why**:
- Many plugins may never be used
- Lazy loading reduces startup time
- Arc for efficient multi-threading

#### 7.2 Plugin Command Table (Perfect Hash)
```rust
pub struct PluginCommands {
    // Perfect hash for plugin commands
    // Computed at plugin load time
    table: phf::Map<&'static str, fn(&mut Context) -> Result<()>>,
}

// phf = perfect hash function
// O(1) lookup with minimal overhead
// Pre-computed at compile-time
```

**Why**:
- Plugin command lookup is frequent
- Perfect hash: guaranteed O(1)
- No collisions
- Very fast in practice

---

## Summary Table

| Phase | Module | Key DS | Algorithm | Complexity |
|-------|--------|--------|-----------|------------|
| 1 | Core | Crossbeam MPSC | Event loop | O(1) dispatch |
| 2 | Sys | Arc<Mutex<>> | Process pool | O(1) lookup |
| 3 | Env | FxHashMap | Variable lookup | O(1) |
| 3 | Env | VecDeque | Dir stack | O(1) push/pop |
| 4 | Parser | Logos | Tokenizer DFA | O(n) |
| 4 | Parser | Recursive Descent | Parser | O(n) |
| 5 | Exec | HashMap | Builtin dispatch | O(1) |
| 5 | Exec | Vec | Pipeline stages | O(n) setup |
| 6 | UI | VecDeque | History | O(1) push/pop |
| 6 | UI | Trie | Completion | O(m + k) search |
| 7 | Plugin | Perfect Hash | Command lookup | O(1) |

---

## Implementation Priority

1. **Phase 3 (Env)**: FxHashMap for variables (hottest path)
2. **Phase 4 (Parser)**: Logos tokenizer (correctness critical)
3. **Phase 5 (Exec)**: HashMap dispatcher (frequently used)
4. **Phase 6 (UI)**: Trie completion (user-facing)
5. **Phase 2 (Sys)**: Process pool optimization (background ops)
6. **Phase 1 (Core)**: Event loop optimization (less critical)
7. **Phase 7 (Plugin)**: Perfect hash (optional feature)

---

**Next Steps**: Implement these optimizations incrementally, benchmarking at each step.
