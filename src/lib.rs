//! ParyantaOS Shell
//!
//! The interactive shell for ParyantaOS.
//! Compiles to WebAssembly and runs inside the Wasm runtime.
//!
//! Features:
//! - Command parsing
//! - Object Store interaction
//! - Prana AI integration (@prana prefix)

#![no_std]

extern crate alloc;

use alloc::string::String;
use alloc::vec::Vec;

/// Shell state.
pub struct Shell {
    /// Command history.
    history: Vec<String>,
    /// Current working "directory" (object tag context).
    context: String,
}

impl Shell {
    /// Create a new shell instance.
    pub fn new() -> Self {
        Self {
            history: Vec::new(),
            context: String::from("root"),
        }
    }
    
    /// Parse and execute a command.
    pub fn execute(&mut self, input: &str) -> ShellResult {
        // Add to history
        self.history.push(String::from(input));
        
        let trimmed = input.trim();
        
        // Check for Prana prefix
        if trimmed.starts_with("@prana") || trimmed.starts_with("@p") {
            let query = trimmed.trim_start_matches("@prana").trim_start_matches("@p").trim();
            return ShellResult::PranaQuery(String::from(query));
        }
        
        // Parse regular commands
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.is_empty() {
            return ShellResult::Empty;
        }
        
        match parts[0] {
            "help" => ShellResult::Output(HELP_TEXT.into()),
            "list" | "ls" => ShellResult::ListObjects,
            "read" | "cat" => {
                if parts.len() > 1 {
                    ShellResult::ReadObject(String::from(parts[1]))
                } else {
                    ShellResult::Error("Usage: read <object-id>".into())
                }
            }
            "write" => ShellResult::Output("Interactive write not yet supported".into()),
            "exit" | "quit" => ShellResult::Exit,
            _ => ShellResult::Error(alloc::format!("Unknown command: {}", parts[0])),
        }
    }
    
    /// Get the prompt string.
    pub fn prompt(&self) -> String {
        alloc::format!("paryanta:{}>", self.context)
    }
}

/// Result of shell command execution.
#[derive(Debug)]
pub enum ShellResult {
    /// Empty input.
    Empty,
    /// Output text to display.
    Output(String),
    /// Error message.
    Error(String),
    /// Query Prana AI.
    PranaQuery(String),
    /// List objects in current context.
    ListObjects,
    /// Read an object.
    ReadObject(String),
    /// Exit the shell.
    Exit,
}

const HELP_TEXT: &str = r#"
ParyantaOS Shell Commands:

  help              Show this help
  list, ls          List objects
  read <id>         Read an object
  @prana <query>    Ask Prana AI
  exit, quit        Exit shell

Examples:
  ls
  read welcome.txt
  @prana what time is it?
"#;

// Entry point when running as Wasm
#[no_mangle]
pub extern "C" fn _start() {
    // TODO: Initialize and run REPL
}
