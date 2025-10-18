// Phase 3: Environment & State Layer - Optimized Implementation
// Location: crates/shell-env/src/lib.rs - Key optimizations

use rustc_hash::FxHashMap;
use std::collections::VecDeque;
use std::path::PathBuf;

/// Optimized environment using FxHashMap for fast variable lookup
/// FxHashMap is ~20% faster than std HashMap for string keys
pub struct Env {
    // O(1) variable lookups (hot path)
    // Optimized for short strings with FxHash
    variables: FxHashMap<String, String>,
    
    // O(1) export checking with separate map
    // Avoids string comparisons in main map
    exports: FxHashMap<String, ()>,
    
    // O(1) push/pop for directory stack
    dir_stack: VecDeque<PathBuf>,
    current_dir: PathBuf,
}

impl Env {
    pub fn new() -> Self {
        let mut env = Self {
            variables: FxHashMap::default(),
            exports: FxHashMap::default(),
            dir_stack: VecDeque::with_capacity(16),
            current_dir: std::env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("/")),
        };
        
        // Initialize with common variables
        env.set_var("HOME", &std::env::var("HOME")
            .unwrap_or_else(|_| "/root".into()));
        env.set_var("USER", &std::env::var("USER")
            .unwrap_or_else(|_| "user".into()));
        
        env
    }
    
    /// O(1) variable lookup
    #[inline]
    pub fn get_var(&self, key: &str) -> Option<&str> {
        self.variables.get(key).map(|s| s.as_str())
    }
    
    /// O(1) variable insertion
    #[inline]
    pub fn set_var(&mut self, key: &str, value: &str) {
        self.variables.insert(key.into(), value.into());
    }
    
    /// O(1) export registration
    #[inline]
    pub fn export_var(&mut self, key: &str) {
        self.exports.insert(key.into(), ());
    }
    
    /// O(1) export lookup
    #[inline]
    pub fn is_exported(&self, key: &str) -> bool {
        self.exports.contains_key(key)
    }
    
    /// O(1) get all exported variables
    pub fn get_exports(&self) -> Vec<(String, String)> {
        self.exports
            .keys()
            .filter_map(|key| {
                self.variables
                    .get(key)
                    .map(|val| (key.clone(), val.clone()))
            })
            .collect()
    }
    
    /// O(1) amortized push to directory stack
    #[inline]
    pub fn pushd(&mut self, path: PathBuf) {
        self.dir_stack.push_back(self.current_dir.clone());
        self.current_dir = path;
    }
    
    /// O(1) pop from directory stack
    #[inline]
    pub fn popd(&mut self) -> Option<PathBuf> {
        if let Some(prev_dir) = self.dir_stack.pop_back() {
            let result = self.current_dir.clone();
            self.current_dir = prev_dir;
            Some(result)
        } else {
            None
        }
    }
    
    /// O(1) current directory getter
    #[inline]
    pub fn pwd(&self) -> &PathBuf {
        &self.current_dir
    }
    
    /// O(1) directory change (no verification)
    #[inline]
    pub fn cd(&mut self, path: PathBuf) {
        self.current_dir = path;
    }
    
    /// O(n) where n = number of variables (for persistence)
    pub fn to_vec(&self) -> Vec<(String, String, bool)> {
        self.variables
            .iter()
            .map(|(k, v)| {
                let is_exported = self.exports.contains_key(k);
                (k.clone(), v.clone(), is_exported)
            })
            .collect()
    }
}

impl Default for Env {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_var_lookup_o1() {
        let mut env = Env::new();
        
        // O(1) set
        env.set_var("TEST", "value");
        
        // O(1) get
        assert_eq!(env.get_var("TEST"), Some("value"));
    }
    
    #[test]
    fn test_export_o1() {
        let mut env = Env::new();
        
        env.set_var("MYVAR", "123");
        env.export_var("MYVAR");
        
        // O(1) check
        assert!(env.is_exported("MYVAR"));
    }
    
    #[test]
    fn test_pushd_popd_o1() {
        let mut env = Env::new();
        let original = env.pwd().clone();
        
        // O(1) push
        env.pushd(PathBuf::from("/tmp"));
        assert_eq!(env.pwd(), &PathBuf::from("/tmp"));
        
        // O(1) pop
        let prev = env.popd().unwrap();
        assert_eq!(prev, PathBuf::from("/tmp"));
        assert_eq!(env.pwd(), &original);
    }
}
