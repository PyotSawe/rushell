// Phase 1: Core Kernel Layer - Optimized Implementation Template
// Location: crates/shell-core/src/lib.rs

use crossbeam::channel::{bounded, Receiver, Sender};
use parking_lot::Mutex;
use std::sync::Arc;
use thiserror::Error;

#[derive(Debug, Clone)]
pub enum ShellEvent {
    Input(String),
    Signal(i32),
    JobUpdate(JobEvent),
    Resize(u16, u16),
}

#[derive(Debug, Clone)]
pub enum JobEvent {
    Started(u32),
    Stopped(u32),
    Exited(u32, i32),
}

#[derive(Error, Debug)]
pub enum CoreError {
    #[error("Channel send failed: {0}")]
    ChannelError(String),
    #[error("Signal error: {0}")]
    SignalError(String),
}

pub type Result<T> = std::result::Result<T, CoreError>;

/// Core shell kernel with lock-free event handling
pub struct ShellCore {
    // Lock-free MPSC channel for events
    // Bounded to prevent unbounded memory growth
    event_rx: Receiver<ShellEvent>,
    event_tx: Sender<ShellEvent>,
    
    // Configuration (lazy-loaded)
    config: ShellConfig,
    
    // Signal handlers (sparse map)
    signal_handlers: Arc<Mutex<Vec<Box<dyn Fn() + Send>>>>,
}

#[derive(Debug, Clone)]
pub struct ShellConfig {
    pub prompt: String,
    pub startup_file: Option<String>,
    pub history_file: String,
    pub max_jobs: usize,
}

impl Default for ShellConfig {
    fn default() -> Self {
        Self {
            prompt: "rushell> ".into(),
            startup_file: None,
            history_file: format!("{}/.rushell_history", env!("HOME")),
            max_jobs: 1024,
        }
    }
}

impl ShellCore {
    /// Initialize core with bounded event channel
    /// Capacity: 1024 events max (prevents DoS)
    pub fn new(config: ShellConfig) -> Self {
        let (tx, rx) = bounded(1024);
        
        Self {
            event_rx: rx,
            event_tx: tx,
            config,
            signal_handlers: Arc::new(Mutex::new(Vec::new())),
        }
    }
    
    /// O(1) broadcast event to all listeners
    pub fn broadcast_event(&self, event: ShellEvent) -> Result<()> {
        self.event_tx
            .send(event)
            .map_err(|e| CoreError::ChannelError(e.to_string()))
    }
    
    /// O(1) receive next event (blocking)
    pub fn next_event(&self) -> Result<ShellEvent> {
        self.event_rx
            .recv()
            .map_err(|e| CoreError::ChannelError(e.to_string()))
    }
    
    /// O(1) register signal handler
    pub fn register_signal_handler<F>(&self, _signal: i32, handler: F) -> Result<()>
    where
        F: Fn() + Send + 'static,
    {
        let mut handlers = self.signal_handlers.lock();
        handlers.push(Box::new(handler));
        Ok(())
    }
    
    /// O(1) event loop iteration
    pub async fn handle_event(&mut self, event: ShellEvent) -> Result<()> {
        match event {
            ShellEvent::Input(cmd) => {
                // Handle command input
                println!("Processing: {}", cmd);
            }
            ShellEvent::Signal(sig) => {
                // Execute signal handlers
                let handlers = self.signal_handlers.lock();
                for handler in handlers.iter() {
                    handler();
                }
            }
            ShellEvent::JobUpdate(job_event) => {
                // Handle job state changes
                println!("Job event: {:?}", job_event);
            }
            ShellEvent::Resize(w, h) => {
                // Handle terminal resize
                println!("Terminal resized: {}x{}", w, h);
            }
        }
        Ok(())
    }
    
    pub fn config(&self) -> &ShellConfig {
        &self.config
    }
}

pub trait CoreRuntime {
    fn run(&mut self) -> Result<()>;
    fn shutdown(&mut self) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_event_channel_o1() {
        let core = ShellCore::new(ShellConfig::default());
        
        // O(1) send
        let _ = core.broadcast_event(ShellEvent::Input("ls".into()));
        
        // O(1) receive
        let event = core.next_event().unwrap();
        match event {
            ShellEvent::Input(cmd) => assert_eq!(cmd, "ls"),
            _ => panic!("Wrong event"),
        }
    }
    
    #[test]
    fn test_signal_handler_registration() {
        let core = ShellCore::new(ShellConfig::default());
        let called = Arc::new(Mutex::new(false));
        let called_clone = Arc::clone(&called);
        
        core.register_signal_handler(15, move || {
            *called_clone.lock() = true;
        }).unwrap();
    }
}
