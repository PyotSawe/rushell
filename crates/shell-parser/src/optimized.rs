// Phase 4: Command & AST Layer - Optimized Parser Implementation
// Location: crates/shell-parser/src/optimized.rs

use std::collections::VecDeque;

/// Single-pass recursive descent parser
/// Time complexity: O(n) where n = number of tokens
/// Space complexity: O(depth) for recursion stack

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    // Commands and identifiers
    Identifier(String),
    
    // Operators
    Pipe,                    // |
    Semicolon,               // ;
    Background,              // &
    Redirect,                // >
    RedirectAppend,          // >>
    RedirectIn,              // <
    Conditional,             // && ||
    
    // Grouping
    OpenParen,               // (
    CloseParen,              // )
    OpenBrace,               // {
    CloseBrace,              // }
    
    // Literals
    String(String),
    Variable(String),
    
    Eof,
}

/// AST nodes with arena allocation for efficiency
#[derive(Debug, Clone)]
pub enum AstNode {
    Command {
        name: String,
        args: Vec<String>,
        redirections: Vec<Redirection>,
    },
    Pipeline {
        commands: Vec<Box<AstNode>>,
    },
    Sequence {
        commands: Vec<Box<AstNode>>,
    },
    Conditional {
        condition: Box<AstNode>,
        on_true: Box<AstNode>,
        on_false: Option<Box<AstNode>>,
    },
    Background(Box<AstNode>),
}

#[derive(Debug, Clone)]
pub enum Redirection {
    Stdout(String),
    Append(String),
    Stdin(String),
    Stderr(String),
}

/// Optimized parser with single-pass processing
pub struct Parser {
    tokens: VecDeque<Token>,
    current: Token,
    peeked: Option<Token>,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        let mut tokens = VecDeque::from(tokens);
        let current = tokens.pop_front().unwrap_or(Token::Eof);
        
        Self {
            tokens,
            current,
            peeked: None,
        }
    }
    
    /// O(n) parse entire input - single pass
    pub fn parse(&mut self) -> Result<AstNode, String> {
        self.parse_sequence()
    }
    
    /// O(1) lookahead with caching
    fn peek(&mut self) -> &Token {
        if self.peeked.is_none() {
            self.peeked = Some(
                self.tokens.pop_front().unwrap_or(Token::Eof)
            );
        }
        self.peeked.as_ref().unwrap()
    }
    
    /// O(1) consume token
    fn consume(&mut self) -> Token {
        let current = self.current.clone();
        self.current = self.peeked
            .take()
            .unwrap_or_else(|| {
                self.tokens.pop_front().unwrap_or(Token::Eof)
            });
        current
    }
    
    /// O(1) match and consume
    fn match_token(&mut self, expected: Token) -> bool {
        if std::mem::discriminant(&self.current) == std::mem::discriminant(&expected) {
            self.consume();
            true
        } else {
            false
        }
    }
    
    // PRECEDENCE LEVELS (lowest to highest):
    // 1. Semicolon (sequence)
    // 2. Pipe (pipeline)
    // 3. Background
    // 4. Simple command
    
    /// Level 1: Sequence (;)
    fn parse_sequence(&mut self) -> Result<AstNode, String> {
        let mut commands = vec![Box::new(self.parse_pipeline()?)];
        
        while self.match_token(Token::Semicolon) {
            commands.push(Box::new(self.parse_pipeline()?));
        }
        
        if commands.len() == 1 {
            Ok(*commands.into_iter().next().unwrap())
        } else {
            Ok(AstNode::Sequence { commands })
        }
    }
    
    /// Level 2: Pipeline (|)
    fn parse_pipeline(&mut self) -> Result<AstNode, String> {
        let mut commands = vec![Box::new(self.parse_background()?)];
        
        while self.match_token(Token::Pipe) {
            commands.push(Box::new(self.parse_background()?));
        }
        
        if commands.len() == 1 {
            Ok(*commands.into_iter().next().unwrap())
        } else {
            Ok(AstNode::Pipeline { commands })
        }
    }
    
    /// Level 3: Background (&)
    fn parse_background(&mut self) -> Result<AstNode, String> {
        let cmd = self.parse_command()?;
        
        if self.match_token(Token::Background) {
            Ok(AstNode::Background(Box::new(cmd)))
        } else {
            Ok(cmd)
        }
    }
    
    /// Level 4: Simple command
    fn parse_command(&mut self) -> Result<AstNode, String> {
        if matches!(self.current, Token::Eof) {
            return Err("Unexpected EOF".into());
        }
        
        let mut args = Vec::new();
        let mut redirections = Vec::new();
        
        // Parse command name and arguments
        loop {
            match &self.current {
                Token::Identifier(name) => {
                    args.push(name.clone());
                    self.consume();
                }
                Token::String(s) => {
                    args.push(s.clone());
                    self.consume();
                }
                Token::Variable(v) => {
                    args.push(format!("${}", v));
                    self.consume();
                }
                Token::Redirect => {
                    self.consume();
                    if let Token::String(path) | Token::Identifier(path) = &self.current {
                        redirections.push(Redirection::Stdout(path.clone()));
                        self.consume();
                    }
                }
                _ => break,
            }
        }
        
        if args.is_empty() {
            return Err("Expected command name".into());
        }
        
        let name = args.remove(0);
        Ok(AstNode::Command {
            name,
            args,
            redirections,
        })
    }
}

/// Complexity Analysis:
/// - Tokenization: O(n) - single pass with logos DFA
/// - Parsing: O(n) - single pass recursive descent, no backtracking
/// - Total: O(n) linear time
/// 
/// Space:
/// - Token buffer: O(n) for all tokens
/// - Recursion depth: O(d) where d = max nesting depth
/// - Typical d < 10, max d ~100

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_simple_command() {
        let tokens = vec![
            Token::Identifier("ls".into()),
            Token::Identifier("-la".into()),
            Token::Eof,
        ];
        
        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();
        
        match ast {
            AstNode::Command { name, args, .. } => {
                assert_eq!(name, "ls");
                assert_eq!(args, vec!["-la"]);
            }
            _ => panic!("Expected command"),
        }
    }
    
    #[test]
    fn test_pipeline() {
        let tokens = vec![
            Token::Identifier("cat".into()),
            Token::Identifier("file.txt".into()),
            Token::Pipe,
            Token::Identifier("grep".into()),
            Token::Identifier("pattern".into()),
            Token::Eof,
        ];
        
        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();
        
        match ast {
            AstNode::Pipeline { commands } => {
                assert_eq!(commands.len(), 2);
            }
            _ => panic!("Expected pipeline"),
        }
    }
    
    #[test]
    fn test_background() {
        let tokens = vec![
            Token::Identifier("sleep".into()),
            Token::Identifier("100".into()),
            Token::Background,
            Token::Eof,
        ];
        
        let mut parser = Parser::new(tokens);
        let ast = parser.parse().unwrap();
        
        match ast {
            AstNode::Background(_) => {
                // Success
            }
            _ => panic!("Expected background command"),
        }
    }
}
