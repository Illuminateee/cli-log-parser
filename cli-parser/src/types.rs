use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Represents different log levels with proper ordering
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LogLevel {
    Trace = 0,
    Debug = 1,
    Info = 2,
    Warn = 3,
    Error = 4,
    Fatal = 5,
}

impl fmt::Display for LogLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LogLevel::Trace => write!(f, "TRACE"),
            LogLevel::Debug => write!(f, "DEBUG"),
            LogLevel::Info => write!(f, "INFO"),
            LogLevel::Warn => write!(f, "WARN"),
            LogLevel::Error => write!(f, "ERROR"),
            LogLevel::Fatal => write!(f, "FATAL"),
        }
    }
}

impl LogLevel {
    /// Parse log level from string slice - demonstrates borrowing
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "TRACE" | "T" => Some(LogLevel::Trace),
            "DEBUG" | "D" => Some(LogLevel::Debug),
            "INFO" | "I" => Some(LogLevel::Info),
            "WARN" | "WARNING" | "W" => Some(LogLevel::Warn),
            "ERROR" | "ERR" | "E" => Some(LogLevel::Error),
            "FATAL" | "F" => Some(LogLevel::Fatal),
            _ => None,
        }
    }
}

/// Core log entry structure - demonstrates ownership principles
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LogEntry {
    /// Timestamp - owned DateTime
    pub timestamp: DateTime<Utc>,
    /// Log level - Copy type, no ownership concerns
    pub level: LogLevel,
    /// Message - owned String for flexibility
    pub message: String,
    /// Optional component/module name - owned String
    pub component: Option<String>,
    /// Optional thread ID - owned String
    pub thread_id: Option<String>,
    /// Original raw line for reference - owned String
    pub raw_line: String,
}

impl LogEntry {
    /// Create a new log entry - demonstrates taking ownership of parameters
    pub fn new(
        timestamp: DateTime<Utc>,
        level: LogLevel,
        message: String,
        raw_line: String,
    ) -> Self {
        Self {
            timestamp,
            level,
            message,
            component: None,
            thread_id: None,
            raw_line,
        }
    }

    /// Builder pattern methods - demonstrate method chaining with ownership
    pub fn with_component(mut self, component: String) -> Self {
        self.component = Some(component);
        self
    }

    pub fn with_thread_id(mut self, thread_id: String) -> Self {
        self.thread_id = Some(thread_id);
        self
    }

    /// Get message as string slice - demonstrates borrowing
    pub fn message(&self) -> &str {
        &self.message
    }

    /// Get component as optional string slice - demonstrates borrowing Option contents
    pub fn component(&self) -> Option<&str> {
        self.component.as_deref()
    }

    /// Get thread ID as optional string slice - demonstrates borrowing Option contents
    pub fn thread_id(&self) -> Option<&str> {
        self.thread_id.as_deref()
    }

    /// Check if entry matches level filter - demonstrates borrowing self
    pub fn matches_level(&self, min_level: LogLevel) -> bool {
        self.level >= min_level
    }

    /// Check if entry contains text - demonstrates borrowing and case-insensitive search
    pub fn contains_text(&self, needle: &str) -> bool {
        let needle_lower = needle.to_lowercase();
        self.message.to_lowercase().contains(&needle_lower)
            || self
                .component
                .as_ref()
                .map_or(false, |c| c.to_lowercase().contains(&needle_lower))
    }
}

impl fmt::Display for LogEntry {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} [{}] {}{}{}",
            self.timestamp.format("%Y-%m-%d %H:%M:%S%.3f"),
            self.level,
            self.component
                .as_ref()
                .map(|c| format!("[{}] ", c))
                .unwrap_or_default(),
            self.thread_id
                .as_ref()
                .map(|t| format!("({}) ", t))
                .unwrap_or_default(),
            self.message
        )
    }
}

/// Collection of log entries with filtering capabilities
/// Demonstrates ownership of a collection and borrowing for operations
#[derive(Debug, Default)]
pub struct LogCollection {
    entries: Vec<LogEntry>,
}

impl LogCollection {
    /// Create new empty collection
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Create from existing entries - takes ownership
    pub fn from_entries(entries: Vec<LogEntry>) -> Self {
        Self { entries }
    }

    /// Add a single entry - takes ownership
    pub fn add_entry(&mut self, entry: LogEntry) {
        self.entries.push(entry);
    }

    /// Add multiple entries - takes ownership of the vector
    pub fn add_entries(&mut self, mut entries: Vec<LogEntry>) {
        self.entries.append(&mut entries);
    }

    /// Get entries as slice - demonstrates borrowing
    pub fn entries(&self) -> &[LogEntry] {
        &self.entries
    }

    /// Get mutable entries - demonstrates mutable borrowing
    pub fn entries_mut(&mut self) -> &mut Vec<LogEntry> {
        &mut self.entries
    }

    /// Get number of entries
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Check if collection is empty
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Sort entries by timestamp - demonstrates mutable borrowing
    pub fn sort_by_timestamp(&mut self) {
        self.entries.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
    }

    /// Filter entries by level - demonstrates borrowing and iterator chains
    pub fn filter_by_level(&self, min_level: LogLevel) -> impl Iterator<Item = &LogEntry> {
        self.entries.iter().filter(move |entry| entry.matches_level(min_level))
    }

    /// Filter entries by text content - demonstrates borrowing with lifetime parameters
    pub fn filter_by_text<'a>(&'a self, needle: &'a str) -> impl Iterator<Item = &'a LogEntry> + 'a {
        self.entries.iter().filter(move |entry| entry.contains_text(needle))
    }

    /// Filter entries by date range - demonstrates complex borrowing with DateTime
    pub fn filter_by_date_range(
        &self,
        start: Option<DateTime<Utc>>,
        end: Option<DateTime<Utc>>,
    ) -> impl Iterator<Item = &LogEntry> {
        self.entries.iter().filter(move |entry| {
            let after_start = start.map_or(true, |s| entry.timestamp >= s);
            let before_end = end.map_or(true, |e| entry.timestamp <= e);
            after_start && before_end
        })
    }
}

/// Configuration for log parsing and filtering
/// Demonstrates owned configuration with optional parameters
#[derive(Debug, Clone)]
pub struct LogConfig {
    pub min_level: Option<LogLevel>,
    pub search_text: Option<String>,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub component_filter: Option<String>,
    pub max_entries: Option<usize>,
}

impl Default for LogConfig {
    fn default() -> Self {
        Self {
            min_level: None,
            search_text: None,
            start_date: None,
            end_date: None,
            component_filter: None,
            max_entries: None,
        }
    }
}

impl LogConfig {
    pub fn new() -> Self {
        Self::default()
    }

    /// Builder methods for configuration - demonstrate method chaining with ownership
    pub fn with_min_level(mut self, level: LogLevel) -> Self {
        self.min_level = Some(level);
        self
    }

    pub fn with_search_text(mut self, text: String) -> Self {
        self.search_text = Some(text);
        self
    }

    pub fn with_date_range(mut self, start: Option<DateTime<Utc>>, end: Option<DateTime<Utc>>) -> Self {
        self.start_date = start;
        self.end_date = end;
        self
    }

    pub fn with_component_filter(mut self, component: String) -> Self {
        self.component_filter = Some(component);
        self
    }

    pub fn with_max_entries(mut self, max: usize) -> Self {
        self.max_entries = Some(max);
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    #[test]
    fn test_log_level_parsing() {
        assert_eq!(LogLevel::from_str("INFO"), Some(LogLevel::Info));
        assert_eq!(LogLevel::from_str("info"), Some(LogLevel::Info));
        assert_eq!(LogLevel::from_str("I"), Some(LogLevel::Info));
        assert_eq!(LogLevel::from_str("INVALID"), None);
    }

    #[test]
    fn test_log_entry_creation() {
        let entry = LogEntry::new(
            Utc::now(),
            LogLevel::Info,
            "Test message".to_string(),
            "Raw line".to_string(),
        )
        .with_component("test_component".to_string())
        .with_thread_id("main".to_string());

        assert_eq!(entry.level, LogLevel::Info);
        assert_eq!(entry.message(), "Test message");
        assert_eq!(entry.component(), Some("test_component"));
        assert_eq!(entry.thread_id(), Some("main"));
    }

    #[test]
    fn test_log_collection_filtering() {
        let mut collection = LogCollection::new();
        
        collection.add_entry(LogEntry::new(
            Utc::now(),
            LogLevel::Info,
            "Info message".to_string(),
            "Raw".to_string(),
        ));
        
        collection.add_entry(LogEntry::new(
            Utc::now(),
            LogLevel::Error,
            "Error message".to_string(),
            "Raw".to_string(),
        ));

        let error_entries: Vec<_> = collection.filter_by_level(LogLevel::Error).collect();
        assert_eq!(error_entries.len(), 1);
        assert_eq!(error_entries[0].level, LogLevel::Error);
    }
}