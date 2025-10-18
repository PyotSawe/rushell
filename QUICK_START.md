# RuShell Modern TUI - Quick Start Guide

## 🚀 Getting Started

### Build & Run

```bash
# Navigate to project directory
cd rushell

# Build release version (optimized)
cargo build --release

# Run the shell
./target/release/rushell

# Or run directly
cargo run --release
```

### First Use

When you launch RuShell, you'll see:

```
┌────────────────────────────────────────────┐
│ Output                                     │
│ ┌──────────────────────────────────────┐ │
│ │ Welcome to RuShell with Modern TUI   │ │
│ └──────────────────────────────────────┘ │
├────────────────────────────────────────────┤
│                                            │
│ rushell> _                                │
│          └─ Cursor blinking here          │
├────────────────────────────────────────────┤
│ Ready ✓                                    │
└────────────────────────────────────────────┘
```

## ⌨️ Interactive Tutorial

### Try Basic Commands

```bash
# List current directory (watch syntax highlighting)
rushell> ls -la /tmp

# Check current directory with color
rushell> pwd

# Simple echo
rushell> echo "Hello from RuShell"

# View a file
rushell> cat /etc/hostname
```

### Explore History Navigation

```bash
# Type a command
rushell> ls

# Press Enter to execute
rushell> ls

# Press ↑ to go back to previous command
rushell> ls    # ← Reappears after pressing ↑

# Press ↓ to go forward in history
rushell> _     # ← Back to empty line

# Press ↑ and ↓ multiple times to browse history
```

### Master Cursor Control

```bash
# Type a command with a typo
rushell> lss -la

# Press Home to jump to the start
rushell> _ss -la

# Press End to jump to the end
rushell> lss -la_

# Use ← and → to position cursor
rushell> ls_ -la

# Press Backspace to delete before cursor
rushell> lss -la  (delete one 's')

# Press Delete to remove at cursor
rushell> ls -la   (delete space and dash)
```

### Edit Commands Inline

```bash
# Start typing
rushell> tar -cf archive.tar fi

# Mistake near end - press Home, then move to end
rushell> tar -cf archive.tar fi
                               ↑ Move cursor here
rushell> tar -czf archive.tar.gz fi
                                   ↑ Add 'z' and '.gz'

# Clear everything and start over with Esc
rushell> (press Esc to clear all input)
rushell> _
```

## 🎨 Visual Features You'll Notice

### 1. Syntax Highlighting

Watch how each element gets its own color:

```bash
# Type this command character by character
rushell> g
rushell> gr
rushell> gre
rushell> grep   ← Command turns CYAN + BOLD

rushell> grep -
rushell> grep -r  ← Flag turns MAGENTA

rushell> grep -r /
rushell> grep -r $HOME  ← Variable turns GREEN

rushell> grep -r $HOME /etc
```

### 2. Status Bar Feedback

The bottom line shows current state:

- `Ready ✓` - Shell ready for input
- `Typing...` - You're entering a command
- `Command executed ✓` - Last command completed
- `Error: [message]` - Error in red text

### 3. Output Display

Command output appears in the upper box:

```
┌─ Output ─────────────────────────────┐
│ total 48                              │
│ drwxr-xr-x 12 user group  4096 Oct18│
│ drwxr-xr-x  2 user group  4096 Oct18│
│ -rw-r--r--  1 user group  2048 Oct18│
└──────────────────────────────────────┘
```

## 🎯 Pro Tips

### 1. Command History Management

```bash
# Last 5 commands are always accessible
rushell> ls
rushell> pwd
rushell> cd ~
rushell> ls -la
rushell> grep pattern *

# Press ↑ multiple times to find an old command
# Once you find it, you can edit it on the fly
# This is faster than retyping or copy-paste!
```

### 2. Multi-step Tasks

```bash
# Without clearing, you can see what you just did
rushell> mkdir my_project
rushell> cd my_project  ← See previous output above
rushell> ls            ← See all history of steps
rushell> touch file.sh
```

### 3. Flags and Options Visibility

All flags are highlighted in magenta, making it easy to spot:

```bash
rushell> find /etc -type f -name "*.conf" | head -10
          ├─ Command (cyan)   ├─ All flags (magenta)
          └─ Arguments (white)
```

### 4. Variable Substitution

Variables show in green so you can verify they're correct:

```bash
rushell> cp $HOME/myfile /tmp/$USER/backup
         └─ Both in green
```

## 🔥 Common Workflows

### Workflow 1: File Navigation

```bash
rushell> pwd              # See current location
rushell> ls              # List contents
rushell> ls -la          # More details
rushell> cd Documents    # Change directory
rushell> pwd             # Confirm new location
rushell> ls -la          # See new directory
```

### Workflow 2: Search and Find

```bash
rushell> find . -name "*.rs" -type f
rushell> grep -r "error" .
rushell> grep -r "TODO" . --include="*.rs"
```

### Workflow 3: System Information

```bash
rushell> uname -a
rushell> whoami
rushell> pwd
rushell> du -sh ~
rushell> free -h
```

### Workflow 4: File Operations

```bash
rushell> cp source.txt backup.txt
rushell> mv old_name.sh new_name.sh
rushell> rm temp_file.log
rushell> ls -la          # Verify changes
```

## ⚠️ Notes for New Users

### These Work the Same as Bash/Zsh

- `cd` - Change directory
- `ls` - List files
- `pwd` - Print working directory
- `cat` - Show file contents
- Command history with ↑/↓
- Tab character input (will have completion later)

### Differences from Standard Shell

- Uses **Ratatui** for visual UI (modern TUI framework)
- More visual with **syntax highlighting**
- **Status bar** shows shell state
- **Bordered layout** with output pane
- Falls back gracefully if terminal doesn't support TUI

### Keyboard Shortcuts

| Key | What it does |
|-----|--------------|
| `↑` | Previous command |
| `↓` | Next command |
| `Home` | Start of line |
| `End` | End of line |
| `Backspace` | Delete left |
| `Delete` | Delete right |
| `Esc` | Clear input |
| `Enter` | Run command |
| `←` / `→` | Move cursor |

## 🧪 Try These Experiments

### Experiment 1: Watch Highlighting Change

```bash
# Type slowly and watch colors appear
rushell> l        (gray)
rushell> ls       (cyan - it's recognized as command!)
rushell> ls -     (magenta appears)
rushell> ls -la   (magenta continues)
rushell> ls -la / (white slash appears)
```

### Experiment 2: History Navigation

```bash
rushell> echo one
rushell> echo two
rushell> echo three
# Now press ↑ three times - you'll see "echo three", "echo two", "echo one"
# Press ↓ three times - you'll go forward through history
```

### Experiment 3: Inline Editing

```bash
rushell> this is a ling line with a typo
         Move cursor to "ling" using arrow keys
         Delete letters with backspace
         Type "long"
         Press Enter to execute
```

### Experiment 4: Variable Substitution

```bash
rushell> echo $HOME  ← Should display in green
rushell> echo $PATH  ← All $VARS in green
rushell> echo $USER  ← Easy to spot variable usage
```

## 🐛 If Something Goes Wrong

### Issue: Weird Characters Displayed

**Solution**: Your terminal doesn't support Unicode well
```bash
# Check your terminal encoding
echo $LANG

# Should show something like: en_US.UTF-8
# If not, RuShell will fall back to basic mode
```

### Issue: Colors Look Wrong

**Solution**: Terminal might not support 24-bit color
```bash
# Check terminal type
echo $TERM

# Common good values: xterm-256color, tmux-256color, screen-256color
# Less common: xterm, linux, dumb (old systems)
```

### Issue: Keybindings Don't Work

**Solution**: Some terminal emulators intercept keys
- Try a different terminal emulator (GNOME Terminal, Konsole, iTerm2, etc.)
- Or use standard shell mode (Rustyline fallback)

## 📚 Next Steps

1. **Explore Commands**: Try various shell commands you know
2. **Test Syntax Highlighting**: Notice which parts get which colors
3. **Master History**: Practice navigating and editing commands
4. **Read Full Guide**: Check `UI_IMPLEMENTATION.md` for advanced features
5. **Customize**: Edit `UITheme` to change colors to your preference

## 🎓 Learning Resources

- **Full Implementation Guide**: See `UI_IMPLEMENTATION.md`
- **Modern TUI Features**: See `MODERN_TUI.md`
- **Architecture**: See `INSTRUCTIONS.md` for layer overview
- **Code Documentation**: Inline comments in `crates/shell-ui/src/`

## 💡 Remember

RuShell is a **learning project**! It's meant to:
- Show how to build a modular shell in Rust
- Demonstrate modern TUI techniques
- Provide a foundation for extensions
- Be fun to use while learning

Enjoy exploring! 🚀

---

**Happy Shelling!** 🐚✨

Next: Try `cargo run --release` and type a command!
