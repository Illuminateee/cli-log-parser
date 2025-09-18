use crate::error::{LogParseError, Result};
use crate::parser::ParseUtils;
use crate::types::{LogLevel, LogConfig};
use chrono::{DateTime, Utc};
use clap::{Parser, ValueEnum};
use std::path::PathBuf;

/// Command-line arguments structure
/// Demonstrates clap integration and proper argument handling
#[derive(Parser, Debug)]
#[command(
    name = "cli-log-parser",
    version = "1.0.0",
    about = "A comprehensive log parser demonstrating Rust ownership, borrowing, and lifetimes",
    long_about = "Parse and analyze log files with filtering, searching, and multiple output formats.
Supports common log formats including JSON, syslog, Apache access logs, and custom application logs."
)]
pub struct CliArgs {
    /// Input log files to parse
    #[arg(
        help = "Log files to parse",
        required = true,
        value_name = "FILES"
    )]
    pub files: Vec<PathBuf>,

    /// Minimum log level to display
    #[arg(
        short = 'l',
        long = "level",
        help = "Minimum log level to display",
        value_name = "LEVEL"
    )]
    pub level: Option<CliLogLevel>,

    /// Search for specific text in log messages
    #[arg(
        short = 's',
        long = "search",
        help = "Search for text in log messages (case-insensitive)",
        value_name = "TEXT"
    )]
    pub search: Option<String>,

    /// Filter by component/module name
    #[arg(
        short = 'c',
        long = "component",
        help = "Filter by component or module name",
        value_name = "COMPONENT"
    )]
    pub component: Option<String>,

    /// Start date for filtering (various formats supported)
    #[arg(
        long = "start",
        help = "Start date for filtering (YYYY-MM-DD, YYYY-MM-DD HH:MM:SS, etc.)",
        value_name = "DATE"
    )]
    pub start_date: Option<String>,

    /// End date for filtering (various formats supported)
    #[arg(
        long = "end",
        help = "End date for filtering (YYYY-MM-DD, YYYY-MM-DD HH:MM:SS, etc.)",
        value_name = "DATE"
    )]
    pub end_date: Option<String>,

    /// Maximum number of entries to display
    #[arg(
        short = 'n',
        long = "limit",
        help = "Maximum number of entries to display",
        value_name = "NUMBER"
    )]
    pub limit: Option<usize>,

    /// Output format
    #[arg(
        short = 'o',
        long = "output",
        help = "Output format",
        default_value = "text",
        value_name = "FORMAT"
    )]
    pub output_format: OutputFormat,

    /// Output file (stdout if not specified)
    #[arg(
        short = 'f',
        long = "file",
        help = "Output file (stdout if not specified)",
        value_name = "FILE"
    )]
    pub output_file: Option<PathBuf>,

    /// Sort order for output
    #[arg(
        long = "sort",
        help = "Sort order for output",
        default_value = "timestamp",
        value_name = "FIELD"
    )]
    pub sort_by: SortField,

    /// Reverse sort order
    #[arg(
        short = 'r',
        long = "reverse",
        help = "Reverse sort order"
    )]
    pub reverse: bool,

    /// Show statistics summary
    #[arg(
        long = "stats",
        help = "Show statistics summary"
    )]
    pub show_stats: bool,

    /// Follow mode (like tail -f)
    #[arg(
        long = "follow",
        help = "Follow mode - continuously read new entries (like tail -f)"
    )]
    pub follow: bool,

    /// Verbose output
    #[arg(
        short = 'v',
        long = "verbose",
        help = "Verbose output"
    )]
    pub verbose: bool,

    /// Show only unique messages
    #[arg(
        short = 'u',
        long = "unique",
        help = "Show only unique messages"
    )]
    pub unique: bool,

    /// Context lines around matching entries
    #[arg(
        long = "context",
        help = "Show N lines of context around matching entries",
        value_name = "N"
    )]
    pub context: Option<usize>,
}

/// Log level enum for CLI
/// Demonstrates ValueEnum derive and conversion to internal types
#[derive(Debug, Clone, ValueEnum)]
pub enum CliLogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
    Fatal,
}

impl From<CliLogLevel> for LogLevel {
    fn from(cli_level: CliLogLevel) -> Self {
        match cli_level {
            CliLogLevel::Trace => LogLevel::Trace,
            CliLogLevel::Debug => LogLevel::Debug,
            CliLogLevel::Info => LogLevel::Info,
            CliLogLevel::Warn => LogLevel::Warn,
            CliLogLevel::Error => LogLevel::Error,
            CliLogLevel::Fatal => LogLevel::Fatal,
        }
    }
}

/// Output format options
#[derive(Debug, Clone, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
    Csv,
    Table,
}

/// Sort field options
#[derive(Debug, Clone, ValueEnum)]
pub enum SortField {
    Timestamp,
    Level,
    Component,
    Message,
}

impl CliArgs {
    /// Validate the arguments
    /// Demonstrates validation with borrowing and Result types
    pub fn validate(&self) -> Result<()> {
        // Validate files exist
        for file in &self.files {
            if !file.exists() {
                return Err(LogParseError::FileNotFound {
                    path: file.display().to_string(),
                });
            }
        }

        // Validate date formats if provided
        if let Some(ref start_str) = self.start_date {
            ParseUtils::parse_date_flexible(start_str)?;
        }

        if let Some(ref end_str) = self.end_date {
            ParseUtils::parse_date_flexible(end_str)?;
        }

        // Validate limit is reasonable
        if let Some(limit) = self.limit {
            if limit == 0 {
                return Err(LogParseError::InvalidFormat {
                    line_number: 0,
                    line: "Limit must be greater than 0".to_string(),
                });
            }
        }

        Ok(())
    }

    /// Convert CLI args to LogConfig
    /// Demonstrates ownership transfer and error handling
    pub fn to_log_config(&self) -> Result<LogConfig> {
        let mut config = LogConfig::new();

        // Set minimum level if specified
        if let Some(ref cli_level) = self.level {
            config = config.with_min_level(cli_level.clone().into());
        }

        // Set search text if specified
        if let Some(ref search_text) = self.search {
            config = config.with_search_text(search_text.clone());
        }

        // Set component filter if specified
        if let Some(ref component) = self.component {
            config = config.with_component_filter(component.clone());
        }

        // Parse and set date range
        let start_date = if let Some(ref start_str) = self.start_date {
            Some(ParseUtils::parse_date_flexible(start_str)?)
        } else {
            None
        };

        let end_date = if let Some(ref end_str) = self.end_date {
            Some(ParseUtils::parse_date_flexible(end_str)?)
        } else {
            None
        };

        config = config.with_date_range(start_date, end_date);

        // Set max entries if specified
        if let Some(limit) = self.limit {
            config = config.with_max_entries(limit);
        }

        Ok(config)
    }

    /// Get input files as references
    /// Demonstrates borrowing Vec contents
    pub fn input_files(&self) -> &[PathBuf] {
        &self.files
    }

    /// Check if any filtering is applied
    /// Demonstrates borrowing for read-only operations
    pub fn has_filters(&self) -> bool {
        self.level.is_some()
            || self.search.is_some()
            || self.component.is_some()
            || self.start_date.is_some()
            || self.end_date.is_some()
    }

    /// Get search term as optional string slice
    /// Demonstrates Option borrowing
    pub fn search_term(&self) -> Option<&str> {
        self.search.as_deref()
    }

    /// Get component filter as optional string slice
    pub fn component_filter(&self) -> Option<&str> {
        self.component.as_deref()
    }
}

/// Configuration builder for advanced scenarios
/// Demonstrates builder pattern with ownership
pub struct ConfigBuilder {
    config: LogConfig,
}

impl ConfigBuilder {
    pub fn new() -> Self {
        Self {
            config: LogConfig::new(),
        }
    }

    /// Build from CLI arguments - takes ownership of CliArgs
    pub fn from_cli_args(args: CliArgs) -> Result<Self> {
        let config = args.to_log_config()?;
        Ok(Self { config })
    }

    /// Add additional filters - demonstrates method chaining
    pub fn with_additional_filter<F>(mut self, filter_fn: F) -> Self
    where
        F: Fn(&LogConfig) -> LogConfig,
    {
        self.config = filter_fn(&self.config);
        self
    }

    /// Build the final configuration
    pub fn build(self) -> LogConfig {
        self.config
    }
}

impl Default for ConfigBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// Helper functions for CLI operations
pub struct CliHelper;

impl CliHelper {
    /// Print verbose information if verbose mode is enabled
    /// Demonstrates conditional output with borrowing
    pub fn print_verbose(args: &CliArgs, message: &str) {
        if args.verbose {
            eprintln!("[VERBOSE] {}", message);
        }
    }

    /// Print statistics about the log collection
    /// Demonstrates borrowing for read-only operations
    pub fn print_stats(args: &CliArgs, stats: &LogStats) {
        if args.show_stats {
            println!("\n=== Log Statistics ===");
            println!("Total entries: {}", stats.total_entries);
            println!("Entries by level:");
            for (level, count) in &stats.level_counts {
                println!("  {}: {}", level, count);
            }
            if let Some(earliest) = stats.earliest_timestamp {
                println!("Earliest: {}", earliest.format("%Y-%m-%d %H:%M:%S UTC"));
            }
            if let Some(latest) = stats.latest_timestamp {
                println!("Latest: {}", latest.format("%Y-%m-%d %H:%M:%S UTC"));
            }
            println!("======================\n");
        }
    }

    /// Generate example command line usage
    /// Demonstrates string formatting and ownership
    pub fn generate_examples() -> Vec<String> {
        vec![
            "cli-log-parser app.log --level info --search \"error\"".to_string(),
            "cli-log-parser *.log --start \"2023-09-01\" --end \"2023-09-30\" --output json".to_string(),
            "cli-log-parser access.log --component apache --limit 100 --sort level".to_string(),
            "cli-log-parser app.log --follow --level warn".to_string(),
            "cli-log-parser multiple.log files.log --stats --unique".to_string(),
        ]
    }
}

/// Statistics collection structure
/// Demonstrates aggregate data handling with ownership
#[derive(Debug, Default)]
pub struct LogStats {
    pub total_entries: usize,
    pub level_counts: std::collections::HashMap<LogLevel, usize>,
    pub earliest_timestamp: Option<DateTime<Utc>>,
    pub latest_timestamp: Option<DateTime<Utc>>,
    pub unique_components: std::collections::HashSet<String>,
    pub unique_messages: std::collections::HashSet<String>,
}

impl LogStats {
    pub fn new() -> Self {
        Self::default()
    }

    /// Add entry to statistics - demonstrates mutable borrowing
    pub fn add_entry(&mut self, entry: &crate::types::LogEntry) {
        self.total_entries += 1;
        
        // Update level counts
        *self.level_counts.entry(entry.level).or_insert(0) += 1;
        
        // Update timestamp range
        if self.earliest_timestamp.is_none() || Some(entry.timestamp) < self.earliest_timestamp {
            self.earliest_timestamp = Some(entry.timestamp);
        }
        if self.latest_timestamp.is_none() || Some(entry.timestamp) > self.latest_timestamp {
            self.latest_timestamp = Some(entry.timestamp);
        }
        
        // Track unique components
        if let Some(component) = entry.component() {
            self.unique_components.insert(component.to_string());
        }
        
        // Track unique messages (first 100 chars to avoid memory issues)
        let message_key = if entry.message().len() > 100 {
            entry.message()[..100].to_string()
        } else {
            entry.message().to_string()
        };
        self.unique_messages.insert(message_key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn test_cli_args_parsing() {
        let args = CliArgs::try_parse_from(&[
            "cli-log-parser",
            "test.log",
            "--level",
            "info",
            "--search",
            "error",
            "--limit",
            "100"
        ]);
        
        assert!(args.is_ok());
        let args = args.unwrap();
        assert_eq!(args.files.len(), 1);
        assert!(args.level.is_some());
        assert_eq!(args.search.as_deref(), Some("error"));
        assert_eq!(args.limit, Some(100));
    }

    #[test]
    fn test_config_conversion() {
        let args = CliArgs {
            files: vec![PathBuf::from("test.log")],
            level: Some(CliLogLevel::Info),
            search: Some("test".to_string()),
            component: None,
            start_date: None,
            end_date: None,
            limit: Some(50),
            output_format: OutputFormat::Text,
            output_file: None,
            sort_by: SortField::Timestamp,
            reverse: false,
            show_stats: false,
            follow: false,
            verbose: false,
            unique: false,
            context: None,
        };

        let config = args.to_log_config();
        assert!(config.is_ok());
        let config = config.unwrap();
        assert_eq!(config.min_level, Some(LogLevel::Info));
        assert_eq!(config.search_text.as_deref(), Some("test"));
        assert_eq!(config.max_entries, Some(50));
    }

    #[test]
    fn test_log_level_conversion() {
        assert_eq!(LogLevel::from(CliLogLevel::Info), LogLevel::Info);
        assert_eq!(LogLevel::from(CliLogLevel::Error), LogLevel::Error);
    }
}