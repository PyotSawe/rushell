use shell_common::{Error, Result};
use ratatui::{
    backend::CrosstermBackend,
    crossterm::{
        event::{self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode},
        execute,
        terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
    },
    layout::{Constraint, Direction, Layout, Alignment},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Paragraph},
    Terminal,
};
use std::io::{self, Stdout};
use std::time::Duration;

/// Modern TUI state
pub struct ModernUIState {
    pub input: String,
    pub cursor_pos: usize,
    pub history: Vec<String>,
    pub history_idx: Option<usize>,
    pub command_output: String,
    pub status_message: String,
    pub is_command_mode: bool,
}

impl ModernUIState {
    pub fn new() -> Self {
        Self {
            input: String::new(),
            cursor_pos: 0,
            history: Vec::new(),
            history_idx: None,
            command_output: String::new(),
            status_message: "Ready".to_string(),
            is_command_mode: false,
        }
    }

    pub fn insert_char(&mut self, c: char) {
        if self.cursor_pos <= self.input.len() {
            self.input.insert(self.cursor_pos, c);
            self.cursor_pos += 1;
        }
    }

    pub fn backspace(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
            self.input.remove(self.cursor_pos);
        }
    }

    pub fn delete(&mut self) {
        if self.cursor_pos < self.input.len() {
            self.input.remove(self.cursor_pos);
        }
    }

    pub fn move_cursor_left(&mut self) {
        if self.cursor_pos > 0 {
            self.cursor_pos -= 1;
        }
    }

    pub fn move_cursor_right(&mut self) {
        if self.cursor_pos < self.input.len() {
            self.cursor_pos += 1;
        }
    }

    pub fn move_cursor_home(&mut self) {
        self.cursor_pos = 0;
    }

    pub fn move_cursor_end(&mut self) {
        self.cursor_pos = self.input.len();
    }

    pub fn clear_input(&mut self) {
        self.input.clear();
        self.cursor_pos = 0;
    }

    pub fn prev_history(&mut self) {
        let hist_len = self.history.len();
        if hist_len == 0 {
            return;
        }
        
        let new_idx = match self.history_idx {
            None => hist_len - 1,
            Some(idx) if idx > 0 => idx - 1,
            Some(idx) => idx,
        };
        
        self.history_idx = Some(new_idx);
        self.input = self.history[new_idx].clone();
        self.cursor_pos = self.input.len();
    }

    pub fn next_history(&mut self) {
        match self.history_idx {
            Some(idx) if idx < self.history.len() - 1 => {
                self.history_idx = Some(idx + 1);
                self.input = self.history[idx + 1].clone();
                self.cursor_pos = self.input.len();
            }
            Some(_) => {
                self.history_idx = None;
                self.clear_input();
            }
            None => {}
        }
    }

    pub fn add_to_history(&mut self, cmd: String) {
        self.history.push(cmd);
        self.history_idx = None;
    }
}

/// Modern UI implementation using Ratatui
pub struct ModernUI {
    terminal: Terminal<CrosstermBackend<Stdout>>,
    state: ModernUIState,
    theme: UITheme,
}

#[derive(Clone)]
pub struct UITheme {
    pub primary: Color,
    pub secondary: Color,
    pub accent: Color,
    pub error: Color,
    pub success: Color,
}

impl Default for UITheme {
    fn default() -> Self {
        Self {
            primary: Color::Cyan,
            secondary: Color::Gray,
            accent: Color::Magenta,
            error: Color::Red,
            success: Color::Green,
        }
    }
}

impl ModernUI {
    pub fn new() -> Result<Self> {
        enable_raw_mode().map_err(|e| Error::Other(format!("Failed to enable raw mode: {}", e)))?;
        
        let mut stdout = io::stdout();
        execute!(stdout, EnterAlternateScreen, EnableMouseCapture)
            .map_err(|e| Error::Other(format!("Failed to setup terminal: {}", e)))?;
        
        let backend = CrosstermBackend::new(stdout);
        let terminal = Terminal::new(backend)
            .map_err(|e| Error::Other(format!("Failed to create terminal: {}", e)))?;
        
        Ok(Self {
            terminal,
            state: ModernUIState::new(),
            theme: UITheme::default(),
        })
    }

    pub fn draw_ui(&mut self, prompt: &str) -> Result<()> {
        let theme = self.theme.clone();
        let state = &self.state;
        
        self.terminal
            .draw(|f| {
                let size = f.area();
                
                // Create main layout: output area + input area + status bar
                let chunks = Layout::default()
                    .direction(Direction::Vertical)
                    .margin(0)
                    .constraints([
                        Constraint::Min(5),
                        Constraint::Length(3),
                        Constraint::Length(1),
                    ])
                    .split(size);
                
                // Output area
                let output_block = Block::default()
                    .title(" Output ")
                    .borders(Borders::ALL)
                    .border_style(Style::default().fg(theme.secondary));
                let output = Paragraph::new(state.command_output.as_str())
                    .block(output_block)
                    .style(Style::default().fg(Color::White));
                f.render_widget(output, chunks[0]);
                
                // Input area
                let input_chunks = Layout::default()
                    .direction(Direction::Horizontal)
                    .constraints([Constraint::Length(10), Constraint::Min(0)])
                    .split(chunks[1]);
                
                // Prompt
                let prompt_widget = Paragraph::new(prompt)
                    .style(Style::default().fg(theme.primary).add_modifier(Modifier::BOLD))
                    .alignment(Alignment::Left);
                f.render_widget(prompt_widget, input_chunks[0]);
                
                // Input field with syntax highlighting
                let input_line = create_highlighted_input(&state.input, theme.accent);
                let input_block = Block::default()
                    .borders(Borders::BOTTOM)
                    .border_style(Style::default().fg(theme.primary));
                let input_widget = Paragraph::new(input_line)
                    .block(input_block)
                    .style(Style::default().fg(Color::White));
                f.render_widget(input_widget, input_chunks[1]);
                
                // Draw cursor
                if (state.cursor_pos + 10) < input_chunks[1].right() as usize {
                    f.set_cursor_position((
                        input_chunks[1].x + (state.cursor_pos as u16),
                        input_chunks[1].y + 1,
                    ));
                }
                
                // Status bar
                let status_style = if state.status_message.contains("error") || state.status_message.contains("Error") {
                    Style::default().fg(theme.error)
                } else if state.status_message.contains("success") || state.status_message.contains("✓") {
                    Style::default().fg(theme.success)
                } else {
                    Style::default().fg(theme.secondary)
                };
                
                let status = Paragraph::new(state.status_message.as_str())
                    .style(status_style);
                f.render_widget(status, chunks[2]);
            })
            .map_err(|e| Error::Other(format!("Failed to draw UI: {}", e)))?;
        
        Ok(())
    }

    pub fn read_line(&mut self, prompt: &str) -> Result<String> {
        loop {
            self.draw_ui(prompt)?;
            
            // Poll for events with timeout
            if event::poll(Duration::from_millis(500))
                .map_err(|e| Error::Other(format!("Event poll failed: {}", e)))?
            {
                if let Event::Key(key) = event::read()
                    .map_err(|e| Error::Other(format!("Failed to read event: {}", e)))?
                {
                    match key.code {
                        KeyCode::Enter => {
                            let input = self.state.input.clone();
                            if !input.is_empty() {
                                self.state.add_to_history(input.clone());
                            }
                            self.state.clear_input();
                            self.state.status_message = "Command executed ✓".to_string();
                            return Ok(input);
                        }
                        KeyCode::Char(c) => {
                            self.state.insert_char(c);
                            self.state.status_message = "Typing...".to_string();
                        }
                        KeyCode::Backspace => {
                            self.state.backspace();
                        }
                        KeyCode::Delete => {
                            self.state.delete();
                        }
                        KeyCode::Left => {
                            self.state.move_cursor_left();
                        }
                        KeyCode::Right => {
                            self.state.move_cursor_right();
                        }
                        KeyCode::Home => {
                            self.state.move_cursor_home();
                        }
                        KeyCode::End => {
                            self.state.move_cursor_end();
                        }
                        KeyCode::Up => {
                            self.state.prev_history();
                        }
                        KeyCode::Down => {
                            self.state.next_history();
                        }
                        KeyCode::Esc => {
                            self.state.clear_input();
                            self.state.status_message = "Input cleared".to_string();
                        }
                        KeyCode::Tab => {
                            // TODO: Implement command completion
                            self.state.insert_char('\t');
                        }
                        _ => {}
                    }
                } else if let Event::Resize(_, _) = event::read()
                    .map_err(|e| Error::Other(format!("Failed to read event: {}", e)))?
                {
                    // Terminal resized, will redraw next iteration
                }
            }
        }
    }

    pub fn cleanup(&mut self) -> Result<()> {
        disable_raw_mode().map_err(|e| Error::Other(format!("Failed to disable raw mode: {}", e)))?;
        
        let mut stdout = io::stdout();
        execute!(stdout, LeaveAlternateScreen, DisableMouseCapture)
            .map_err(|e| Error::Other(format!("Failed to cleanup terminal: {}", e)))?;
        
        Ok(())
    }

    pub fn set_status(&mut self, message: String) {
        self.state.status_message = message;
    }

    pub fn set_output(&mut self, output: String) {
        self.state.command_output = output;
    }

    pub fn append_output(&mut self, output: String) {
        self.state.command_output.push_str(&output);
    }
}

impl Drop for ModernUI {
    fn drop(&mut self) {
        let _ = self.cleanup();
    }
}

/// Helper function for syntax highlighting of input
fn create_highlighted_input(input: &str, accent: Color) -> Line {
    let parts: Vec<&str> = input.split_whitespace().collect();
    let mut spans = Vec::new();
    
    for (idx, part) in parts.iter().enumerate() {
        if idx == 0 {
            // Command in primary color
            spans.push(Span::styled(
                part.to_string(),
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD),
            ));
        } else if part.starts_with('-') {
            // Flags in accent color
            spans.push(Span::styled(
                part.to_string(),
                Style::default().fg(accent),
            ));
        } else if part.starts_with('$') {
            // Variables in green
            spans.push(Span::styled(
                part.to_string(),
                Style::default().fg(Color::Green),
            ));
        } else {
            // Arguments in default color
            spans.push(Span::raw(part.to_string()));
        }
        
        if idx < parts.len() - 1 {
            spans.push(Span::raw(" "));
        }
    }
    
    Line::from(spans)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_state_insert_char() {
        let mut state = ModernUIState::new();
        state.insert_char('a');
        assert_eq!(state.input, "a");
        assert_eq!(state.cursor_pos, 1);
    }

    #[test]
    fn test_state_backspace() {
        let mut state = ModernUIState::new();
        state.input = "abc".to_string();
        state.cursor_pos = 3;
        state.backspace();
        assert_eq!(state.input, "ab");
    }
}
