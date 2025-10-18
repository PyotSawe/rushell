# RuShell Modern TUI - Implementation Guide

## 📊 Overview

Your RuShell has been upgraded with a **modern, Astronvim-like Terminal User Interface (TUI)** featuring:

- ✨ **Ratatui-powered UI** - Modern layout engine with beautiful borders and colors
- 🎨 **Syntax Highlighting** - Commands, flags, and variables are color-coded
- ⌨️ **Advanced Keybindings** - Full cursor control and command history navigation
- 📈 **Status Bar** - Real-time feedback on shell state
- 🎯 **Command Palette** - Ready for command search and completion (extensible)
- 🛡️ **Fallback System** - Graceful degradation to Rustyline or Stdio

## 🎯 Key Features

### 1. Visual Layout
```
┌────────────────────────────────────────────────────────┐
│  Output Area                                            │
│  ┌─────────────────────────────────────────────────┐  │
│  │ Previous command output displayed here          │  │
│  │ Can scroll through history                       │  │
│  └─────────────────────────────────────────────────┘  │
├────────────────────────────────────────────────────────┤
│  Input Area                                             │
│  rushell> ls -la /home/user                            │
│           └─── Syntax highlighted input               │
├────────────────────────────────────────────────────────┤
│  Ready ✓                                               │ ← Status bar
└────────────────────────────────────────────────────────┘
```

### 2. Color Scheme (Astronvim-inspired)

| Element | Color | Modifier |
|---------|-------|----------|
| Command | Cyan | Bold |
| Flags | Magenta | Normal |
| Variables | Green | Normal |
| Keywords | Red | Bold |
| Arguments | White | Normal |
| Prompt | Cyan | Bold |
| Borders | Gray | Normal |
| Error Status | Red | Normal |
| Success Status | Green | Normal |

### 3. Keybindings

#### Navigation
- `↑` - Previous command in history
- `↓` - Next command in history
- `Home` / `Ctrl+A` - Start of line
- `End` / `Ctrl+E` - End of line
- `←` / `→` - Move cursor

#### Editing
- `Backspace` - Delete character before cursor
- `Delete` - Delete character at cursor
- `Esc` - Clear input line
- `Tab` - Tab completion (future)

#### Execution
- `Enter` - Execute command

## 🏗️ Architecture

### Module Structure
```
shell-ui/
├── lib.rs              # Main trait definitions and exports
├── modern.rs           # Ratatui-based modern UI implementation
└── advanced.rs         # Advanced components (palette, highlighting, etc.)
```

### Core Components

#### ModernUIState
Manages interactive state:
```rust
pub struct ModernUIState {
    pub input: String,              // Current input buffer
    pub cursor_pos: usize,          // Cursor position in input
    pub history: Vec<String>,       // Command history
    pub history_idx: Option<usize>, // Current position in history
    pub command_output: String,     // Output to display
    pub status_message: String,     // Status bar message
    pub is_command_mode: bool,      // UI mode flag for future use
}
```

#### ModernUI
Main UI handler:
```rust
pub struct ModernUI {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    state: ModernUIState,
    theme: UITheme,
}
```

**Key Methods:**
- `new()` - Initialize the TUI (enables raw mode, alternate screen)
- `read_line(prompt)` - Read and return a line from user input
- `draw_ui(prompt)` - Render the current UI state
- `cleanup()` - Restore terminal (called on drop)
- `set_status(msg)` - Update status bar
- `set_output(text)` - Update output area
- `append_output(text)` - Append to output area

#### UITheme
Customizable color configuration:
```rust
pub struct UITheme {
    pub primary: Color,     // Main UI color (Cyan)
    pub secondary: Color,   // Secondary color (Gray)
    pub accent: Color,      // Highlight color (Magenta)
    pub error: Color,       // Error color (Red)
    pub success: Color,     // Success color (Green)
}
```

### Advanced Components

#### CommandPalette
For command searching and suggestions:
```rust
pub struct CommandPalette {
    pub query: String,
    pub suggestions: Vec<CommandSuggestion>,
    pub selected_idx: usize,
}
```

#### SyntaxHighlighter
Intelligent syntax coloring:
```rust
impl SyntaxHighlighter {
    pub fn highlight_command(input: &str) -> Line {
        // Analyzes and highlights shell syntax
    }
}
```

#### StatusBar
Multi-segment status display:
```rust
pub struct StatusBar {
    pub left: String,   // Mode indicator
    pub center: String, // Current context
    pub right: String,  // Info (git, time, etc.)
}
```

#### FloatingWindow
For dialogs and popups (future use):
```rust
pub struct FloatingWindow {
    pub title: String,
    pub content: Vec<String>,
    pub width: u16,
    pub height: u16,
}
```

## 🚀 Usage

### Automatic Initialization

The shell automatically tries multiple UI backends in order:

```rust
if let Ok(ui) = ModernUI::new() {
    // Modern UI (Ratatui) - Full-featured
    core.run()
} else if let Ok(ui) = RustylineUI::new() {
    // Rustyline - Traditional readline
    core.run()
} else {
    // Stdio - Basic POSIX fallback
    core.run()
}
```

### Customizing the UI

#### Change Theme Colors

Edit `UITheme::default()` in `crates/shell-ui/src/modern.rs`:

```rust
impl Default for UITheme {
    fn default() -> Self {
        Self {
            primary: Color::Blue,      // Change from Cyan
            secondary: Color::White,   // Change from Gray
            accent: Color::Yellow,     // Change from Magenta
            error: Color::Red,
            success: Color::Green,
        }
    }
}
```

#### Extend with New Features

Add new status information:
```rust
// In ModernUI::draw_ui()
let status = format!(
    "{} | Git: main | 2 unstaged",
    self.state.status_message
);
```

Add new keybindings:
```rust
// In ModernUI::read_line()
match key.code {
    KeyCode::Char('?') => {
        self.state.status_message = "Help: Arrow keys navigate history".to_string();
    }
    _ => {}
}
```

## 🔧 Dependencies

### Core Dependencies
```toml
ratatui = "0.28"      # Modern TUI framework
crossterm = "0.28"    # Cross-platform terminal control
tokio = "1"           # Async runtime
```

### Utilities
```toml
unicode-width = "0.1" # Character width handling
serde = "1.0"         # Serialization
serde_json = "1.0"    # JSON support
```

## 📝 Implementation Details

### Terminal Initialization

```rust
enable_raw_mode()              // Character-by-character input
execute!(stdout, 
    EnterAlternateScreen,      // Use alternate buffer
    EnableMouseCapture         // Ready for mouse events
)
```

### Event Loop

```rust
loop {
    self.draw_ui(prompt)?;     // Render UI
    
    if event::poll(Duration::from_millis(500))? {
        match event::read()? {
            Event::Key(key) => {
                // Handle keyboard input
            }
            Event::Resize(_, _) => {
                // UI redraws automatically
            }
        }
    }
}
```

### History Management

Commands are stored in memory:
```rust
pub fn add_to_history(&mut self, cmd: String) {
    self.history.push(cmd);
    self.history_idx = None;  // Reset to "current" position
}
```

Navigate with `↑` and `↓` keys while editing.

## 🎨 Syntax Highlighting Examples

The system automatically highlights:

```bash
# Command in Cyan (bold)
$ ls

# Flags in Magenta
$ ls -la

# Variables in Green
$ ls -la $HOME

# Keywords in Red (bold)
$ if [ -d /tmp ]; then echo "ok"; fi

# Complete example
rushell> tar -czf $HOME/backup.tar.gz /etc
         ┬── ────────────┬─ ──┬─ ────────────
         │               │    │  Arguments (White)
         │               │    └─ Variable (Green)
         │               └────── Flags (Magenta)
         └──────────────────── Command (Cyan Bold)
```

## 🛠️ Future Enhancement Ideas

### Short-term
1. **Tab Completion** - Command and file completion
2. **Search History** - Ctrl+R reverse search
3. **Command Palette** - Ctrl+P to search commands
4. **Floating Windows** - Help, settings dialogs

### Medium-term
5. **Multi-pane Layout** - Side-by-side input/output
6. **Plugin UI** - Extensible component system
7. **Themes** - Dark, Light, Custom themes
8. **Auto-suggestions** - Like Fish shell

### Long-term
9. **File Browser** - Navigate with sidebar
10. **Integrated Editor** - Multi-line command editing
11. **Command Chaining Visualizer** - Show pipeline flow
12. **Performance Monitor** - System stats display

## 🐛 Troubleshooting

### Modern UI doesn't appear
1. Check terminal supports 24-bit color: `echo $TERM`
2. Minimum terminal size: 80x24
3. Check no other app has terminal control
4. Falls back to Rustyline automatically

### Strange characters displayed
- Terminal encoding: `echo $LANG` (should be UTF-8)
- Update terminal emulator
- Switch to fallback: `rustyline` or `stdio`

### Keybindings don't work
- Some terminals override keybindings
- Try different terminal emulator
- Check for conflicting shell keybindings

## 📚 Code Examples

### Create Custom Status Message
```rust
let mut ui = ModernUI::new()?;
ui.set_status("Executing command...".to_string());
// ... execute command ...
ui.set_status("Command completed ✓".to_string());
```

### Update Output Display
```rust
let output = execute_command("ls -la")?;
ui.set_output(output);
```

### Append to Output
```rust
ui.append_output("\nNew output line\n".to_string());
```

### Customize Highlighting
```rust
use shell_ui::SyntaxHighlighter;

let highlighted = SyntaxHighlighter::highlight_command("ls -la /tmp");
// Returns a ratatui::text::Line with colored spans
```

## 🔗 Related Files

- **Main entry**: `src/main.rs` - Uses ModernUI as primary UI
- **UI module**: `crates/shell-ui/src/modern.rs` - Full implementation
- **Advanced**: `crates/shell-ui/src/advanced.rs` - Extended features
- **Exports**: `crates/shell-ui/src/lib.rs` - Public API

## ✅ Testing

Run tests:
```bash
cargo test shell_ui
```

All UI components include unit tests for:
- State management (insert, delete, history)
- Syntax highlighting
- Status bar rendering
- Floating window positioning

## 📄 License

Same as RuShell project.

---

**Last Updated**: October 18, 2025  
**Version**: Modern TUI 1.0
