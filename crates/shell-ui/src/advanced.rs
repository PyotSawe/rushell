/// Advanced UI Components for Modern Shell
/// This module provides additional Astronvim-like features

use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
};

/// Command palette for searching and executing commands
pub struct CommandPalette {
    pub query: String,
    pub suggestions: Vec<CommandSuggestion>,
    pub selected_idx: usize,
}

#[derive(Clone, Debug)]
pub struct CommandSuggestion {
    pub name: String,
    pub description: String,
    pub category: CommandCategory,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CommandCategory {
    Builtin,
    Alias,
    External,
    History,
}

impl CommandPalette {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            suggestions: Vec::new(),
            selected_idx: 0,
        }
    }

    pub fn update_suggestions(&mut self, available_commands: Vec<CommandSuggestion>) {
        self.suggestions = if self.query.is_empty() {
            available_commands
        } else {
            available_commands
                .into_iter()
                .filter(|cmd| {
                    cmd.name.contains(&self.query.to_lowercase())
                        || cmd.description.to_lowercase().contains(&self.query.to_lowercase())
                })
                .collect()
        };
        self.selected_idx = self.selected_idx.min(self.suggestions.len().saturating_sub(1));
    }

    pub fn move_selection_up(&mut self) {
        if self.selected_idx > 0 {
            self.selected_idx -= 1;
        }
    }

    pub fn move_selection_down(&mut self) {
        if self.selected_idx < self.suggestions.len().saturating_sub(1) {
            self.selected_idx += 1;
        }
    }

    pub fn get_selected(&self) -> Option<&CommandSuggestion> {
        self.suggestions.get(self.selected_idx)
    }
}

/// Information panel showing recent commands, file stats, etc.
pub struct InfoPanel {
    pub recent_commands: Vec<String>,
    pub current_dir: String,
    pub git_status: Option<GitStatus>,
}

#[derive(Clone, Debug)]
pub struct GitStatus {
    pub branch: String,
    pub staged: usize,
    pub unstaged: usize,
}

impl InfoPanel {
    pub fn new(current_dir: String) -> Self {
        Self {
            recent_commands: Vec::new(),
            current_dir,
            git_status: None,
        }
    }
}

/// Enhanced status bar with multiple segments
pub struct StatusBar {
    pub left: String,   // Mode, context
    pub center: String, // Current command
    pub right: String,  // Time, git branch, exit code
}

impl StatusBar {
    pub fn new() -> Self {
        Self {
            left: "NORMAL".to_string(),
            center: String::new(),
            right: String::new(),
        }
    }

    pub fn render_line(&self, accent_color: Color) -> Line {
        vec![
            Span::styled(
                format!(" {} ", self.left),
                Style::default()
                    .fg(Color::Black)
                    .bg(accent_color)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw(" "),
            Span::raw(self.center.clone()),
            Span::raw(" ".repeat(10)), // Spacer
            Span::styled(
                self.right.clone(),
                Style::default()
                    .fg(accent_color)
                    .add_modifier(Modifier::DIM),
            ),
        ]
        .into()
    }
}

/// Floating window for help, settings, etc.
pub struct FloatingWindow {
    pub title: String,
    pub content: Vec<String>,
    pub width: u16,
    pub height: u16,
}

impl FloatingWindow {
    pub fn new(title: String, content: Vec<String>, width: u16, height: u16) -> Self {
        Self {
            title,
            content,
            width,
            height,
        }
    }

    pub fn center_in_rect(&self, area: Rect) -> Rect {
        let x = (area.width.saturating_sub(self.width)) / 2;
        let y = (area.height.saturating_sub(self.height)) / 2;
        Rect {
            x: area.x + x,
            y: area.y + y,
            width: self.width.min(area.width),
            height: self.height.min(area.height),
        }
    }
}

/// Syntax highlighting for various shell constructs
pub struct SyntaxHighlighter;

impl SyntaxHighlighter {
    /// Highlight shell syntax with colors
    pub fn highlight_command(input: &str) -> Line {
        let mut spans = Vec::new();
        let words: Vec<&str> = input.split_whitespace().collect();

        for (idx, word) in words.iter().enumerate() {
            let style = if word.starts_with('-') {
                // Flags
                Style::default().fg(Color::Magenta)
            } else if word.starts_with('$') {
                // Variables
                Style::default().fg(Color::Green)
            } else if word.contains('=') {
                // Variable assignments
                Style::default().fg(Color::Cyan)
            } else if is_shell_keyword(word) {
                // Keywords
                Style::default()
                    .fg(Color::Red)
                    .add_modifier(Modifier::BOLD)
            } else if idx == 0 {
                // Commands
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD)
            } else {
                // Arguments
                Style::default().fg(Color::White)
            };

            spans.push(Span::styled(word.to_string(), style));
            if idx < words.len() - 1 {
                spans.push(Span::raw(" "));
            }
        }

        Line::from(spans)
    }
}

fn is_shell_keyword(word: &str) -> bool {
    matches!(
        word,
        "if" | "then" | "else" | "elif" | "fi"
            | "for" | "while" | "do" | "done"
            | "case" | "esac" | "in"
            | "function" | "return" | "export"
            | "local" | "declare" | "unset"
    )
}

/// Mini map / timeline of command history
pub struct HistoryTimeline {
    pub commands: Vec<(String, f64)>, // (command, time_offset)
}

impl HistoryTimeline {
    pub fn new() -> Self {
        Self {
            commands: Vec::new(),
        }
    }

    pub fn add_command(&mut self, cmd: String) {
        let time = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);
        self.commands.push((cmd, time));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_command_palette_filter() {
        let mut palette = CommandPalette::new();
        palette.query = "ls".to_string();
        palette.update_suggestions(vec![
            CommandSuggestion {
                name: "ls".to_string(),
                description: "List files".to_string(),
                category: CommandCategory::External,
            },
            CommandSuggestion {
                name: "cat".to_string(),
                description: "Print file".to_string(),
                category: CommandCategory::External,
            },
        ]);
        assert_eq!(palette.suggestions.len(), 1);
        assert_eq!(palette.suggestions[0].name, "ls");
    }

    #[test]
    fn test_syntax_highlighting_command() {
        let line = SyntaxHighlighter::highlight_command("ls -la /tmp");
        assert!(!line.spans.is_empty());
    }

    #[test]
    fn test_status_bar_render() {
        let mut status = StatusBar::new();
        status.left = "INSERT".to_string();
        status.right = "main".to_string();
        let line = status.render_line(Color::Magenta);
        assert!(!line.spans.is_empty());
    }

    #[test]
    fn test_floating_window_center() {
        let window = FloatingWindow::new("Help".to_string(), vec![], 40, 20);
        let area = Rect {
            x: 0,
            y: 0,
            width: 80,
            height: 24,
        };
        let centered = window.center_in_rect(area);
        assert_eq!(centered.width, 40);
        assert_eq!(centered.height, 20);
    }
}
