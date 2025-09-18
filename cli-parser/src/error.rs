use std::io;
use thiserror::Error;

/// Custom error types for the log parser
/// Demonstrates proper error handling in Rust with thiserror
#[derive(Error, Debug)]
pub enum LogParseError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),

    #[error("Invalid log format in line {line_number}: {line}")]
    InvalidFormat { line_number: usize, line: String },

    #[error("Invalid date format: {0}")]
    InvalidDate(String),

    #[error("Invalid log level: {0}")]
    InvalidLevel(String),

    #[error("Regex compilation error: {0}")]
    RegexError(#[from] regex::Error),

    #[error("JSON serialization error: {0}")]
    JsonError(#[from] serde_json::Error),

    #[error("CSV error: {0}")]
    CsvError(#[from] csv::Error),

    #[error("Empty file or no valid log entries found")]
    EmptyFile,

    #[error("File not found: {path}")]
    FileNotFound { path: String },
}

/// Result type alias for convenience
pub type Result<T> = std::result::Result<T, LogParseError>;

/// Error context extension trait
/// Demonstrates how to add context to errors while maintaining ownership
pub trait ErrorContext<T> {
    fn with_context(self, context: &str) -> Result<T>;
    fn with_line_context(self, line_number: usize, line: &str) -> Result<T>;
}

impl<T> ErrorContext<T> for Result<T> {
    fn with_context(self, context: &str) -> Result<T> {
        self.map_err(|_e| {
            LogParseError::InvalidFormat {
                line_number: 0,
                line: context.to_string(),
            }
        })
    }

    fn with_line_context(self, line_number: usize, line: &str) -> Result<T> {
        self.map_err(|_| LogParseError::InvalidFormat {
            line_number,
            line: line.to_string(),
        })
    }
}