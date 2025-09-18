use crate::error::{LogParseError, Result};
use crate::types::{LogEntry, LogLevel, LogCollection};
use chrono::{DateTime, Utc, NaiveDateTime, Datelike};
use regex::Regex;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;

/// Log parser with different format support
/// Log parser with different format support
/// Demonstrates various Rust concepts: lifetimes, borrowing, ownership
pub struct LogParser {
    // Compiled regexes are owned by the parser
    common_format: Regex,
    apache_format: Regex,
    json_format_detector: Regex,
    syslog_format: Regex,
}

impl LogParser {
    /// Create a new parser with compiled regex patterns
    /// Demonstrates error handling during initialization
    pub fn new() -> Result<Self> {
        let common_format = Regex::new(
            r"^(?P<timestamp>\d{4}-\d{2}-\d{2}[T\s]\d{2}:\d{2}:\d{2}(?:\.\d{3})?(?:Z|[+-]\d{2}:\d{2})?)\s*\[?(?P<level>\w+)\]?\s*(?:\[(?P<component>[^\]]+)\])?\s*(?:\((?P<thread>[^)]+)\))?\s*(?:-\s*)?(?P<message>.*)"
        )?;

        let apache_format = Regex::new(
            r#"^(?P<ip>\S+)\s+\S+\s+\S+\s+\[(?P<timestamp>[^\]]+)\]\s+"(?P<method>\S+)\s+(?P<path>\S+)\s+\S+"\s+(?P<status>\d+)\s+(?P<size>\S+)"#
        )?;

        let json_format_detector = Regex::new(r"^\s*\{.*\}\s*$")?;

        let syslog_format = Regex::new(
            r"^(?P<timestamp>\w{3}\s+\d{1,2}\s+\d{2}:\d{2}:\d{2})\s+(?P<host>\S+)\s+(?P<process>\S+?)(?:\[(?P<pid>\d+)\])?\s*:\s*(?P<message>.*)"
        )?;

        Ok(Self {
            common_format,
            apache_format,
            json_format_detector,
            syslog_format,
        })
    }

    /// Parse a log file and return a collection of entries
    /// Demonstrates file I/O, error handling, and ownership transfer
    pub fn parse_file<P: AsRef<Path>>(&self, path: P) -> Result<LogCollection> {
        let path = path.as_ref();
        let file = File::open(path).map_err(|_| LogParseError::FileNotFound {
            path: path.display().to_string(),
        })?;

        let reader = BufReader::new(file);
        let mut collection = LogCollection::new();
        let mut line_number = 0;

        for line_result in reader.lines() {
            line_number += 1;
            let line = line_result?;

            // Skip empty lines and comments
            if line.trim().is_empty() || line.trim().starts_with('#') {
                continue;
            }

            match self.parse_line(&line, line_number) {
                Ok(entry) => collection.add_entry(entry),
                Err(LogParseError::InvalidFormat { .. }) => {
                    // Continue parsing, just skip invalid lines
                    eprintln!("Warning: Skipping invalid line {}: {}", line_number, line);
                    continue;
                }
                Err(e) => return Err(e),
            }
        }

        if collection.is_empty() {
            return Err(LogParseError::EmptyFile);
        }

        Ok(collection)
    }

    /// Parse multiple files and merge into one collection
    /// Demonstrates iterating over multiple owned values
    pub fn parse_files<P: AsRef<Path>>(&self, paths: &[P]) -> Result<LogCollection> {
        let mut merged_collection = LogCollection::new();

        for path in paths {
            let collection = self.parse_file(path)?;
            merged_collection.add_entries(collection.entries().to_vec());
        }

        // Sort by timestamp for chronological order
        merged_collection.entries_mut().sort_by(|a, b| a.timestamp.cmp(&b.timestamp));

        Ok(merged_collection)
    }

    /// Parse a single line into a log entry
    /// Demonstrates borrowing, pattern matching, and error handling
    pub fn parse_line(&self, line: &str, line_number: usize) -> Result<LogEntry> {
        // Try different formats in order of likelihood
        
        // 1. Try common application log format
        if let Some(entry) = self.try_parse_common_format(line)? {
            return Ok(entry);
        }

        // 2. Try JSON format
        if let Some(entry) = self.try_parse_json_format(line)? {
            return Ok(entry);
        }

        // 3. Try syslog format
        if let Some(entry) = self.try_parse_syslog_format(line)? {
            return Ok(entry);
        }

        // 4. Try Apache access log format
        if let Some(entry) = self.try_parse_apache_format(line)? {
            return Ok(entry);
        }

        // If no format matches, return error
        Err(LogParseError::InvalidFormat {
            line_number,
            line: line.to_string(),
        })
    }

    /// Try parsing with common application log format
    /// Demonstrates Option usage and string borrowing
    fn try_parse_common_format(&self, line: &str) -> Result<Option<LogEntry>> {
        if let Some(captures) = self.common_format.captures(line) {
            let timestamp_str = captures.name("timestamp").unwrap().as_str();
            let level_str = captures.name("level").unwrap().as_str();
            let message = captures.name("message").unwrap().as_str();

            let timestamp = self.parse_timestamp(timestamp_str)?;
            let level = LogLevel::from_str(level_str)
                .ok_or_else(|| LogParseError::InvalidLevel(level_str.to_string()))?;

            let mut entry = LogEntry::new(
                timestamp,
                level,
                message.to_string(),
                line.to_string(),
            );

            // Add optional fields if present
            if let Some(component) = captures.name("component") {
                entry = entry.with_component(component.as_str().to_string());
            }

            if let Some(thread) = captures.name("thread") {
                entry = entry.with_thread_id(thread.as_str().to_string());
            }

            Ok(Some(entry))
        } else {
            Ok(None)
        }
    }

    /// Try parsing JSON format logs
    /// Demonstrates JSON parsing and error handling
    fn try_parse_json_format(&self, line: &str) -> Result<Option<LogEntry>> {
        if !self.json_format_detector.is_match(line) {
            return Ok(None);
        }

        let json_value: serde_json::Value = serde_json::from_str(line)?;

        // Extract common JSON log fields
        let timestamp = if let Some(ts) = json_value.get("timestamp").or_else(|| json_value.get("@timestamp")) {
            self.parse_timestamp(ts.as_str().unwrap_or(""))?
        } else {
            Utc::now() // Fallback to current time
        };

        let level_str = json_value
            .get("level")
            .or_else(|| json_value.get("severity"))
            .and_then(|v| v.as_str())
            .unwrap_or("INFO");

        let level = LogLevel::from_str(level_str)
            .unwrap_or(LogLevel::Info);

        let message = json_value
            .get("message")
            .or_else(|| json_value.get("msg"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        let mut entry = LogEntry::new(timestamp, level, message, line.to_string());

        // Add optional fields
        if let Some(component) = json_value.get("component").or_else(|| json_value.get("logger")) {
            if let Some(comp_str) = component.as_str() {
                entry = entry.with_component(comp_str.to_string());
            }
        }

        if let Some(thread) = json_value.get("thread").or_else(|| json_value.get("thread_id")) {
            if let Some(thread_str) = thread.as_str() {
                entry = entry.with_thread_id(thread_str.to_string());
            }
        }

        Ok(Some(entry))
    }

    /// Try parsing syslog format
    /// Demonstrates working with different date formats
    fn try_parse_syslog_format(&self, line: &str) -> Result<Option<LogEntry>> {
        if let Some(captures) = self.syslog_format.captures(line) {
            let timestamp_str = captures.name("timestamp").unwrap().as_str();
            let host = captures.name("host").unwrap().as_str();
            let process = captures.name("process").unwrap().as_str();
            let message = captures.name("message").unwrap().as_str();

            // Syslog timestamp doesn't include year, so we assume current year
            let current_year = Utc::now().year();
            let full_timestamp_str = format!("{} {}", current_year, timestamp_str);
            
            let timestamp = self.parse_syslog_timestamp(&full_timestamp_str)?;
            
            // Default level for syslog (could be extracted from facility if needed)
            let level = LogLevel::Info;

            let mut entry = LogEntry::new(
                timestamp,
                level,
                message.to_string(),
                line.to_string(),
            );

            // Use process as component
            entry = entry.with_component(format!("{}@{}", process, host));

            if let Some(pid) = captures.name("pid") {
                entry = entry.with_thread_id(pid.as_str().to_string());
            }

            Ok(Some(entry))
        } else {
            Ok(None)
        }
    }

    /// Try parsing Apache access log format
    /// Demonstrates transforming different log types into our common format
    fn try_parse_apache_format(&self, line: &str) -> Result<Option<LogEntry>> {
        if let Some(captures) = self.apache_format.captures(line) {
            let timestamp_str = captures.name("timestamp").unwrap().as_str();
            let method = captures.name("method").unwrap().as_str();
            let path = captures.name("path").unwrap().as_str();
            let status = captures.name("status").unwrap().as_str();

            let timestamp = self.parse_apache_timestamp(timestamp_str)?;
            
            // Determine log level based on HTTP status
            let level = match status.chars().next().unwrap_or('2') {
                '2' | '3' => LogLevel::Info,
                '4' => LogLevel::Warn,
                '5' => LogLevel::Error,
                _ => LogLevel::Info,
            };

            let message = format!("{} {} - Status: {}", method, path, status);

            let entry = LogEntry::new(
                timestamp,
                level,
                message,
                line.to_string(),
            ).with_component("apache".to_string());

            Ok(Some(entry))
        } else {
            Ok(None)
        }
    }

    /// Parse various timestamp formats
    /// Demonstrates string parsing and error handling with lifetimes
    fn parse_timestamp(&self, timestamp_str: &str) -> Result<DateTime<Utc>> {
        // Try different timestamp formats
        let formats = [
            "%Y-%m-%d %H:%M:%S%.3f",
            "%Y-%m-%dT%H:%M:%S%.3fZ",
            "%Y-%m-%dT%H:%M:%S%.3f%z",
            "%Y-%m-%d %H:%M:%S",
            "%Y-%m-%dT%H:%M:%SZ",
            "%Y-%m-%dT%H:%M:%S%z",
            "%d/%b/%Y:%H:%M:%S %z",
            "%Y-%m-%dT%H:%M:%S%.fZ",
            "%Y-%m-%dT%H:%M:%S%Z",
        ];

        // Try RFC3339 first (most common for JSON logs)
        if let Ok(dt) = DateTime::parse_from_rfc3339(timestamp_str) {
            return Ok(dt.with_timezone(&Utc));
        }

        for format in &formats {
            if let Ok(dt) = DateTime::parse_from_str(timestamp_str, format) {
                return Ok(dt.with_timezone(&Utc));
            }
        }

        // Try parsing as naive datetime and assume UTC
        let naive_formats = [
            "%Y-%m-%d %H:%M:%S%.3f",
            "%Y-%m-%d %H:%M:%S",
            "%m/%d/%Y %H:%M:%S",
        ];

        for format in &naive_formats {
            if let Ok(naive_dt) = NaiveDateTime::parse_from_str(timestamp_str, format) {
                return Ok(DateTime::from_naive_utc_and_offset(naive_dt, Utc));
            }
        }

        Err(LogParseError::InvalidDate(timestamp_str.to_string()))
    }

    /// Parse syslog timestamp (different format)
    fn parse_syslog_timestamp(&self, timestamp_str: &str) -> Result<DateTime<Utc>> {
        if let Ok(naive_dt) = NaiveDateTime::parse_from_str(timestamp_str, "%Y %b %d %H:%M:%S") {
            Ok(DateTime::from_naive_utc_and_offset(naive_dt, Utc))
        } else {
            Err(LogParseError::InvalidDate(timestamp_str.to_string()))
        }
    }

    /// Parse Apache timestamp format
    fn parse_apache_timestamp(&self, timestamp_str: &str) -> Result<DateTime<Utc>> {
        if let Ok(dt) = DateTime::parse_from_str(timestamp_str, "%d/%b/%Y:%H:%M:%S %z") {
            Ok(dt.with_timezone(&Utc))
        } else {
            Err(LogParseError::InvalidDate(timestamp_str.to_string()))
        }
    }
}

/// Utility functions for parsing from strings
/// Demonstrates static functions and string parsing
pub struct ParseUtils;

impl ParseUtils {
    /// Parse a date string in various formats
    /// Demonstrates lifetime parameters and borrowing
    pub fn parse_date_flexible(date_str: &str) -> Result<DateTime<Utc>> {
        let formats = [
            "%Y-%m-%d",
            "%Y-%m-%d %H:%M:%S",
            "%Y-%m-%dT%H:%M:%S",
            "%Y-%m-%dT%H:%M:%SZ",
            "%m/%d/%Y",
            "%d/%m/%Y",
        ];

        for format in &formats {
            if let Ok(naive_dt) = NaiveDateTime::parse_from_str(date_str, format) {
                return Ok(DateTime::from_naive_utc_and_offset(naive_dt, Utc));
            }
            if let Ok(date) = chrono::NaiveDate::parse_from_str(date_str, format) {
                let naive_dt = date.and_hms_opt(0, 0, 0).unwrap();
                return Ok(DateTime::from_naive_utc_and_offset(naive_dt, Utc));
            }
        }

        Err(LogParseError::InvalidDate(date_str.to_string()))
    }

    /// Extract quoted strings from command-line style arguments
    /// Demonstrates string manipulation and ownership
    pub fn extract_quoted_string(input: &str) -> String {
        if (input.starts_with('"') && input.ends_with('"')) ||
           (input.starts_with('\'') && input.ends_with('\'')) {
            input[1..input.len()-1].to_string()
        } else {
            input.to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parser_creation() {
        let parser = LogParser::new();
        assert!(parser.is_ok());
    }

    #[test]
    fn test_common_format_parsing() {
        let parser = LogParser::new().unwrap();
        let line = "2023-09-18 10:30:45.123 [INFO] [WebServer] (main) Processing request";
        
        let result = parser.parse_line(line, 1);
        assert!(result.is_ok());
        
        let entry = result.unwrap();
        assert_eq!(entry.level, LogLevel::Info);
        assert_eq!(entry.message(), "Processing request");
        assert_eq!(entry.component(), Some("WebServer"));
        assert_eq!(entry.thread_id(), Some("main"));
    }

    #[test]
    fn test_json_format_parsing() {
        let parser = LogParser::new().unwrap();
        let line = r#"{"timestamp": "2023-09-18T10:30:45.123Z", "level": "ERROR", "message": "Database connection failed", "component": "DatabaseService"}"#;
        
        let result = parser.parse_line(line, 1);
        assert!(result.is_ok());
        
        let entry = result.unwrap();
        assert_eq!(entry.level, LogLevel::Error);
        assert_eq!(entry.message(), "Database connection failed");
        assert_eq!(entry.component(), Some("DatabaseService"));
    }

    #[test]
    fn test_timestamp_parsing() {
        let parser = LogParser::new().unwrap();
        
        let timestamp1 = parser.parse_timestamp("2023-09-18 10:30:45.123");
        assert!(timestamp1.is_ok());
        
        let timestamp2 = parser.parse_timestamp("2023-09-18T10:30:45.123Z");
        assert!(timestamp2.is_ok());
    }

    #[test]
    fn test_parse_utils() {
        let date = ParseUtils::parse_date_flexible("2023-09-18");
        assert!(date.is_ok());

        let quoted = ParseUtils::extract_quoted_string("\"hello world\"");
        assert_eq!(quoted, "hello world");
    }
}