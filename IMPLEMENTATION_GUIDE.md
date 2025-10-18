# RuShell Optimization Implementation Guide

This document summarizes the efficiency improvements for each module with code templates and implementation strategies.

## 📊 Executive Summary

| Phase | Module | Hot Path | Optimization | Gain |
|-------|--------|----------|--------------|------|
| 1 | Core | Event dispatch | Crossbeam MPSC | O(1) vs O(n) |
| 2 | Sys | Process lookup | Arc<Mutex<>> | 2-3x faster |
| 3 | Env | Variable access | FxHashMap | 20% faster |
| 4 | Parser | Tokenization | Logos DFA | 10x faster |
| 5 | Exec | Builtin dispatch | HashMap | O(1) vs O(n) |
| 6 | UI | History search | VecDeque | O(1) push/pop |
| 7 | Plugin | Cmd lookup | Perfect hash | O(1) guaranteed |

---

## Phase 1: Core Kernel Layer ⚡

**File**: `crates/shell-core/src/optimized_template.rs`

### Key Optimizations

1. **Lock-Free Event Queue**
   ```rust
   let (tx, rx) = crossbeam::channel::bounded(1024);
   ```
   - Bounded channel prevents DoS
   - O(1) send/receive
   - No mutex overhead

2. **Signal Handling**
   - Vec<Box<Fn>> for handlers
   - Typically 1-3 handlers per signal
   - O(1) registration, O(k) execution where k = handlers

### Implementation Steps

1. Replace std::sync::mpsc with crossbeam::channel
2. Use Arc<Mutex<>> from parking_lot (faster locks)
3. Add signal handler vector
4. Benchmark: Compare old vs new event throughput

### Benchmark Target
- Event throughput: >100k events/sec
- Latency: <1μs per event

---

## Phase 2: System Interface Layer 🔧

**Purpose**: Fast process and I/O management

### Key Optimizations

1. **Process Pool**
   ```rust
   type ProcessMap = Arc<Mutex<HashMap<u32, SysProcess>>>;
   ```
   - O(1) PID lookup
   - ParallelIterator for batch operations
   - Parking_lot mutex (2-3x faster)

2. **Pipe Management**
   ```rust
   use ringbuf::RingBuffer;
   let buffer = RingBuffer::<u8>::new(capacity);
   ```
   - O(1) read/write
   - No memory copies
   - Fixed memory footprint

3. **File Descriptor Tracking**
   ```rust
   use smallvec::SmallVec;
   let fds: SmallVec<[RawFd; 8]> = SmallVec::new();
   ```
   - Stack allocation for typical case
   - Heap fallback if needed
   - Avoids malloc in hot path

### Implementation Steps

1. Add to Cargo.toml:
   ```toml
   parking_lot = "0.12"
   ringbuf = "0.4"
   smallvec = "1.0"
   ```

2. Replace std::sync::Mutex with parking_lot::Mutex
3. Use SmallVec for fd collections
4. Implement RingBuffer for pipe data

### Benchmark Target
- Process spawn: <1ms
- Pipe throughput: >1GB/sec
- FD operations: <1μs

---

## Phase 3: Environment & State Layer 🗂️

**File**: `crates/shell-env/src/optimized.rs`

### Key Optimizations

1. **Variable Storage with FxHashMap**
   ```rust
   use rustc_hash::FxHashMap;
   
   pub struct Env {
       variables: FxHashMap<String, String>,
       exports: FxHashMap<String, ()>,
   }
   ```
   - FxHash: 20% faster than SipHash for strings
   - Separate exports map: O(1) export checking
   - Typical: 50-200 variables

2. **Directory Stack with VecDeque**
   ```rust
   use std::collections::VecDeque;
   
   dir_stack: VecDeque<PathBuf>,
   ```
   - O(1) push/pop both ends
   - Efficient for pushd/popd

3. **Variable Lookup Hot Path**
   ```rust
   #[inline]
   pub fn get_var(&self, key: &str) -> Option<&str> {
       self.variables.get(key).map(|s| s.as_str())
   }
   ```
   - #[inline] for hot path
   - O(1) lookup time

### Implementation Steps

1. Add to Cargo.toml:
   ```toml
   rustc-hash = "2.0"
   ```

2. Replace HashMap with FxHashMap in Env struct
3. Separate variables and exports
4. Add #[inline] to get_var/set_var

### Benchmark Target
- Variable lookup: <100ns
- Variable set: <200ns
- Export check: <100ns

---

## Phase 4: Command & AST Layer 📝

**File**: `crates/shell-parser/src/optimized.rs`

### Key Optimizations

1. **Tokenization with Logos**
   ```rust
   use logos::Logos;
   
   #[derive(Logos)]
   pub enum Token {
       #[token("|")]
       Pipe,
       #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*")]
       Identifier(String),
   }
   ```
   - Compile-time DFA generation
   - O(n) single-pass tokenization
   - 10x faster than regex

2. **Single-Pass Recursive Descent Parser**
   ```rust
   pub fn parse(&mut self) -> Result<AstNode> {
       self.parse_sequence()  // O(n) total
   }
   
   fn parse_sequence(&mut self) -> Result<AstNode> {
       // Parse sequence level
       // Parse pipeline level
       // Parse command level
   }
   ```
   - No backtracking: O(n) guaranteed
   - Precedence climbing for operators
   - Space: O(depth)

3. **Arena Allocation for AST**
   ```rust
   pub struct AstArena {
       nodes: Vec<AstNode>,
       next_offset: usize,
   }
   
   pub fn alloc(&mut self, node: AstNode) -> NodeRef {
       let offset = self.next_offset;
       self.nodes.push(node);
       self.next_offset += 1;
       NodeRef(offset)
   }
   ```
   - Bump-pointer allocation: O(1)
   - Better cache locality
   - Reduced fragmentation

### Implementation Steps

1. Add to Cargo.toml:
   ```toml
   logos = "0.13"
   ```

2. Implement Logos tokenizer
3. Implement recursive descent parser
4. Add arena allocation for AST nodes

### Benchmark Target
- Tokenization: >100k tokens/sec
- Parsing: >50k commands/sec
- Memory: <1KB per complex command

---

## Phase 5: Execution Layer ⚙️

**File**: `crates/shell-exec/src/optimized.rs`

### Key Optimizations

1. **Builtin Dispatcher with HashMap**
   ```rust
   pub struct BasicExecutor {
       builtins: HashMap<&'static str, fn(&mut ExecutorContext) -> i32>,
   }
   ```
   - O(1) command lookup
   - ~30 built-ins typical
   - Faster than if-else chains

2. **Pipeline Setup**
   ```rust
   pub fn new(commands: Vec<(String, Vec<String>)>) -> Result<Self> {
       let mut stages = Vec::with_capacity(commands.len());
       // O(n) setup where n = commands
       // Each pipe: O(1) syscalls
   }
   ```
   - O(n) setup for n commands
   - Pre-allocate Vec for efficiency
   - Sequential memory layout

3. **I/O Redirection Manager**
   ```rust
   pub struct RedirectionManager {
       redirections: Vec<(i32, String)>,
   }
   ```
   - O(m) apply where m = redirections
   - Typically 0-3 redirections
   - Each dup2: O(1) syscall

### Implementation Steps

1. Create HashMap of builtin functions
2. Register ~30 common built-ins
3. Implement pipeline creation
4. Add redirection manager

### Benchmark Target
- Builtin dispatch: <1μs
- Pipeline setup: <10ms
- Redirection: <1μs per fd

---

## Phase 6: Interactive UI Layer 🎨

**File**: `crates/shell-ui/src/` (already modern!)

### Key Optimizations

1. **Syntax Highlighting (Single-Pass DFA)**
   - O(n) scan through input
   - Minimal allocations
   - Real-time feedback

2. **Command History (VecDeque)**
   ```rust
   use std::collections::VecDeque;
   recent: VecDeque<String>,
   ```
   - O(1) push/pop
   - Efficient navigation

3. **Completion Engine (Trie-based)**
   ```rust
   pub struct CompletionTrie {
       root: TrieNode,
   }
   
   pub fn complete(&self, prefix: &str) -> Vec<String> {
       // O(|prefix| + k) where k = matches
   }
   ```
   - Optimal for prefix matching
   - ~1000 commands supported
   - Scales well

### Already Implemented ✅
- Modern Ratatui UI
- Syntax highlighting
- History management
- Status bar

### Future Enhancements
1. Trie-based command completion
2. Incremental rendering (damage tracking)
3. Fuzzy search with skim crate

---

## Phase 7: Plugin Layer 🧩

**Purpose**: Fast dynamic plugin loading

### Key Optimizations

1. **Lazy Loading Registry**
   ```rust
   pub struct PluginRegistry {
       cache: HashMap<String, Arc<LoadedPlugin>>,
       manifest_paths: Vec<PathBuf>,
   }
   ```
   - O(1) cache hit
   - Load only when needed
   - Arc for zero-copy sharing

2. **Perfect Hashing for Commands**
   ```rust
   pub struct PluginCommands {
       table: phf::Map<&'static str, fn(&mut Context) -> Result<()>>,
   }
   ```
   - Perfect hash: guaranteed O(1)
   - Pre-computed at plugin load
   - No hash collisions

### Implementation Steps

1. Add to Cargo.toml:
   ```toml
   libloading = "0.8"
   phf = "0.11"
   ```

2. Implement plugin trait
3. Create manifest system
4. Add registry with lazy loading

### Benchmark Target
- Plugin lookup: O(1)
- Plugin load: <100ms
- Memory overhead: <1MB per plugin

---

## 🔍 Profiling & Benchmarking

### Tools

```bash
# CPU profiling
cargo install flamegraph
cargo flamegraph -- run

# Memory profiling
cargo install valgrind
valgrind --tool=massif ./target/debug/rushell

# Benchmarking
cargo bench
```

### Key Metrics to Track

1. **Variable Lookup**: Target <100ns
2. **Builtin Dispatch**: Target <1μs
3. **Parser Throughput**: Target >50k commands/sec
4. **Tokenization**: Target >100k tokens/sec
5. **UI Redraw**: Target <16ms (60fps)
6. **Pipeline Setup**: Target <10ms

### Regression Testing

```bash
# Benchmark before optimization
cargo bench --bench shell_perf

# Implement optimization
# Benchmark after
cargo bench --bench shell_perf

# Check improvement percentage
```

---

## 📋 Implementation Checklist

### Phase 1 (Core)
- [ ] Replace mpsc with crossbeam
- [ ] Switch to parking_lot mutexes
- [ ] Add signal handler registry
- [ ] Benchmark event throughput

### Phase 2 (Sys)
- [ ] Add parking_lot, ringbuf, smallvec
- [ ] Implement process pool with HashMap
- [ ] Add pipe buffer management
- [ ] Optimize fd tracking

### Phase 3 (Env)
- [ ] Add rustc-hash dependency
- [ ] Replace HashMap with FxHashMap
- [ ] Separate exports tracking
- [ ] Add #[inline] hints
- [ ] Benchmark variable ops

### Phase 4 (Parser)
- [ ] Add logos dependency
- [ ] Implement Logos tokenizer
- [ ] Build recursive descent parser
- [ ] Add arena allocation
- [ ] Benchmark parsing speed

### Phase 5 (Exec)
- [ ] Implement builtin dispatcher
- [ ] Create pipeline builder
- [ ] Add redirection manager
- [ ] Test with complex pipelines

### Phase 6 (UI)
- [ ] Implement Trie completion
- [ ] Add incremental rendering
- [ ] Optimize syntax highlighting
- [ ] Profile UI latency

### Phase 7 (Plugin)
- [ ] Add phf dependency
- [ ] Implement plugin registry
- [ ] Add lazy loading
- [ ] Create plugin manifest

---

## 📚 References

### Data Structures
- FxHashMap: https://docs.rs/rustc-hash/
- parking_lot: https://docs.rs/parking_lot/
- ringbuf: https://docs.rs/ringbuf/
- SmallVec: https://docs.rs/smallvec/

### Algorithms
- Logos (DFA): https://docs.rs/logos/
- Recursive Descent Parser: https://en.wikipedia.org/wiki/Recursive_descent_parser
- Perfect Hashing: https://docs.rs/phf/

### Benchmarking
- Criterion: https://docs.rs/criterion/
- Flamegraph: https://www.brendangregg.com/flamegraphs.html

---

## 🎯 Performance Goals

### Overall Targets
- Startup: <100ms
- Command dispatch: O(1)
- Parser throughput: 50k commands/sec
- Memory: <50MB baseline

### Optimization Priorities
1. **Critical Path**: Variable lookup, builtin dispatch
2. **Hot Path**: Parser, tokenizer
3. **Warm Path**: UI, history management
4. **Cold Path**: Plugin loading, config loading

---

**Implementation Timeline**: Stagger optimizations across sprints
- Sprint 1: Phase 3 (Env) - highest ROI
- Sprint 2: Phase 4 (Parser)
- Sprint 3: Phase 5 (Exec)
- Sprint 4: Phase 1-2 (Core/Sys)
- Sprint 5: Phase 6-7 (UI/Plugin)

---

**Next Action**: Start with Phase 3 (Env) - replace HashMap with FxHashMap
