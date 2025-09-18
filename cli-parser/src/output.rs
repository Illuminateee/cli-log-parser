use crate::cli::{OutputFormat, SortField};
use crate::error::{LogParseError, Result};
use crate::types::{LogEntry, LogLevel};
use serde_json;
use std::io::Write;
use std::collections::HashMap;

/// Output formatter that handles different output formats
/// Demonstrates trait objects, formatting, and I/O operations
pub struct OutputFormatter<W: Write> {
    writer: W,
    format: OutputFormat,
}

impl<W: Write> OutputFormatter<W> {
    /// Create new formatter with specific writer and format
    /// Demonstrates generic parameters and ownership transfer
    pub fn new(writer: W, format: OutputFormat) -> Self {
        Self { writer, format }
    }

    /// Format and write log entries
    /// Demonstrates borrowing slice and error propagation
    pub fn write_entries(&mut self, entries: &[&LogEntry]) -> Result<()> {
        match self.format {
            OutputFormat::Text => self.write_text_format(entries),
            OutputFormat::Json => self.write_json_format(entries),
            OutputFormat::Csv => self.write_csv_format(entries),
            OutputFormat::Table => self.write_table_format(entries),
        }
    }

    /// Write entries in plain text format
    /// Demonstrates iterator usage and formatted writing
    fn write_text_format(&mut self, entries: &[&LogEntry]) -> Result<()> {
        for entry in entries {
            writeln!(self.writer, "{}", entry)?;
        }
        Ok(())
    }

    /// Write entries in JSON format
    /// Demonstrates JSON serialization and error handling
    fn write_json_format(&mut self, entries: &[&LogEntry]) -> Result<()> {
        // Create a JSON array of all entries
        let json_entries: Vec<_> = entries.iter().collect();
        let json_string = serde_json::to_string_pretty(&json_entries)?;
        writeln!(self.writer, "{}", json_string)?;
        Ok(())
    }

    /// Write entries in CSV format
    /// Demonstrates CSV writing with headers and proper escaping
    fn write_csv_format(&mut self, entries: &[&LogEntry]) -> Result<()> {
        // Write CSV header
        writeln!(
            self.writer,
            "timestamp,level,component,thread_id,message"
        )?;

        // Write each entry as CSV row
        for entry in entries {
            let timestamp = entry.timestamp.format("%Y-%m-%d %H:%M:%S%.3f UTC");
            let component = entry.component().unwrap_or("");
            let thread_id = entry.thread_id().unwrap_or("");
            
            // Escape CSV fields that contain commas or quotes
            let message = Self::escape_csv_field(entry.message());
            let component_escaped = Self::escape_csv_field(component);
            let thread_escaped = Self::escape_csv_field(thread_id);

            writeln!(
                self.writer,
                "{},{},{},{},{}",
                timestamp,
                entry.level,
                component_escaped,
                thread_escaped,
                message
            )?;
        }
        Ok(())
    }

    /// Write entries in table format
    /// Demonstrates complex formatting and alignment
    fn write_table_format(&mut self, entries: &[&LogEntry]) -> Result<()> {
        if entries.is_empty() {
            return Ok(());
        }

        // Calculate column widths for proper alignment
        let widths = self.calculate_column_widths(entries);

        // Write table header
        self.write_table_header(&widths)?;
        self.write_table_separator(&widths)?;

        // Write each entry as table row
        for entry in entries {
            self.write_table_row(entry, &widths)?;
        }

        Ok(())
    }

    /// Calculate optimal column widths for table format
    /// Demonstrates borrowing and mathematical operations on strings
    fn calculate_column_widths(&self, entries: &[&LogEntry]) -> TableWidths {
        let mut widths = TableWidths {
            timestamp: 23, // Fixed width for timestamp
            level: 5,      // Fixed width for level
            component: 9,  // Minimum width for "Component"
            thread: 6,     // Minimum width for "Thread"
            message: 20,   // Minimum width
        };

        for entry in entries {
            if let Some(component) = entry.component() {
                widths.component = widths.component.max(component.len());
            }
            if let Some(thread) = entry.thread_id() {
                widths.thread = widths.thread.max(thread.len());
            }
            widths.message = widths.message.max(entry.message().len().min(80)); // Cap message width
        }

        widths
    }

    /// Write table header
    fn write_table_header(&mut self, widths: &TableWidths) -> Result<()> {
        writeln!(
            self.writer,
            "| {:<ts_width$} | {:<lvl_width$} | {:<comp_width$} | {:<th_width$} | {:<msg_width$} |",
            "Timestamp",
            "Level",
            "Component",
            "Thread",
            "Message",
            ts_width = widths.timestamp,
            lvl_width = widths.level,
            comp_width = widths.component,
            th_width = widths.thread,
            msg_width = widths.message,
        )?;
        Ok(())
    }

    /// Write table separator line
    fn write_table_separator(&mut self, widths: &TableWidths) -> Result<()> {
        writeln!(
            self.writer,
            "|{:-<ts_width$}|{:-<lvl_width$}|{:-<comp_width$}|{:-<th_width$}|{:-<msg_width$}|",
            "",
            "",
            "",
            "",
            "",
            ts_width = widths.timestamp + 2,
            lvl_width = widths.level + 2,
            comp_width = widths.component + 2,
            th_width = widths.thread + 2,
            msg_width = widths.message + 2,
        )?;
        Ok(())
    }

    /// Write single table row
    fn write_table_row(&mut self, entry: &LogEntry, widths: &TableWidths) -> Result<()> {
        let timestamp = entry.timestamp.format("%Y-%m-%d %H:%M:%S%.3f");
        let component = entry.component().unwrap_or("");
        let thread = entry.thread_id().unwrap_or("");
        
        // Truncate message if too long
        let message = if entry.message().len() > widths.message {
            format!("{}...", &entry.message()[..widths.message - 3])
        } else {
            entry.message().to_string()
        };

        writeln!(
            self.writer,
            "| {:<ts_width$} | {:<lvl_width$} | {:<comp_width$} | {:<th_width$} | {:<msg_width$} |",
            timestamp,
            entry.level,
            component,
            thread,
            message,
            ts_width = widths.timestamp,
            lvl_width = widths.level,
            comp_width = widths.component,
            th_width = widths.thread,
            msg_width = widths.message,
        )?;
        Ok(())
    }

    /// Escape CSV field by adding quotes if needed
    /// Demonstrates string processing and conditional logic
    fn escape_csv_field(field: &str) -> String {
        if field.contains(',') || field.contains('"') || field.contains('\n') {
            format!("\"{}\"", field.replace('"', "\"\""))
        } else {
            field.to_string()
        }
    }

    /// Flush the writer to ensure output is written
    pub fn flush(&mut self) -> Result<()> {
        self.writer.flush().map_err(|e| LogParseError::Io(e))
    }
}

/// Table column widths for formatting
#[derive(Debug)]
struct TableWidths {
    timestamp: usize,
    level: usize,
    component: usize,
    thread: usize,
    message: usize,
}

/// Entry sorter that handles different sort criteria
/// Demonstrates sorting with borrowed data and comparison functions
pub struct EntrySorter;

impl EntrySorter {
    /// Sort entries by specified field and order
    /// Demonstrates mutable borrowing and complex sorting logic
    pub fn sort_entries(entries: &mut [&LogEntry], sort_by: SortField, reverse: bool) {
        match sort_by {
            SortField::Timestamp => {
                entries.sort_by(|a, b| {
                    let cmp = a.timestamp.cmp(&b.timestamp);
                    if reverse { cmp.reverse() } else { cmp }
                });
            }
            SortField::Level => {
                entries.sort_by(|a, b| {
                    let cmp = a.level.cmp(&b.level);
                    if reverse { cmp.reverse() } else { cmp }
                });
            }
            SortField::Component => {
                entries.sort_by(|a, b| {
                    let cmp = a.component().cmp(&b.component());
                    if reverse { cmp.reverse() } else { cmp }
                });
            }
            SortField::Message => {
                entries.sort_by(|a, b| {
                    let cmp = a.message().cmp(b.message());
                    if reverse { cmp.reverse() } else { cmp }
                });
            }
        }
    }

    /// Sort entries by multiple criteria (timestamp as secondary sort)
    /// Demonstrates complex multi-field sorting
    pub fn sort_entries_multi(
        entries: &mut [&LogEntry],
        primary: SortField,
        reverse: bool,
    ) {
        entries.sort_by(|a, b| {
            let primary_cmp = match primary {
                SortField::Level => a.level.cmp(&b.level),
                SortField::Component => a.component().cmp(&b.component()),
                SortField::Message => a.message().cmp(b.message()),
                SortField::Timestamp => a.timestamp.cmp(&b.timestamp),
            };

            // Use timestamp as secondary sort for consistency
            let secondary_cmp = if primary_cmp == std::cmp::Ordering::Equal {
                a.timestamp.cmp(&b.timestamp)
            } else {
                primary_cmp
            };

            if reverse { secondary_cmp.reverse() } else { secondary_cmp }
        });
    }
}

/// Statistics formatter for summary output
/// Demonstrates aggregate data formatting and presentation
pub struct StatsFormatter<W: Write> {
    writer: W,
}

impl<W: Write> StatsFormatter<W> {
    pub fn new(writer: W) -> Self {
        Self { writer }
    }

    /// Write summary statistics for log entries
    /// Demonstrates statistical calculations and formatted output
    pub fn write_stats(&mut self, entries: &[&LogEntry]) -> Result<()> {
        if entries.is_empty() {
            writeln!(self.writer, "No entries to analyze.")?;
            return Ok(());
        }

        writeln!(self.writer, "\n=== Log Analysis Summary ===")?;
        writeln!(self.writer, "Total entries: {}", entries.len())?;

        // Level distribution
        let level_counts = self.calculate_level_distribution(entries);
        writeln!(self.writer, "\nEntries by level:")?;
        for (level, count) in &level_counts {
            let percentage = (*count as f64 / entries.len() as f64) * 100.0;
            writeln!(self.writer, "  {}: {} ({:.1}%)", level, count, percentage)?;
        }

        // Time range
        if let Some((earliest, latest)) = self.find_time_range(entries) {
            writeln!(self.writer, "\nTime range:")?;
            writeln!(self.writer, "  Earliest: {}", earliest.format("%Y-%m-%d %H:%M:%S UTC"))?;
            writeln!(self.writer, "  Latest:   {}", latest.format("%Y-%m-%d %H:%M:%S UTC"))?;
            
            let duration = latest - earliest;
            writeln!(self.writer, "  Duration: {} seconds", duration.num_seconds())?;
        }

        // Component analysis
        let component_stats = self.analyze_components(entries);
        if !component_stats.is_empty() {
            writeln!(self.writer, "\nTop components:")?;
            for (component, count) in component_stats.iter().take(10) {
                let percentage = (*count as f64 / entries.len() as f64) * 100.0;
                writeln!(self.writer, "  {}: {} ({:.1}%)", component, count, percentage)?;
            }
        }

        // Message analysis
        let avg_message_length = self.calculate_average_message_length(entries);
        writeln!(self.writer, "\nMessage statistics:")?;
        writeln!(self.writer, "  Average message length: {:.1} characters", avg_message_length)?;

        // Error analysis
        let error_count = entries.iter()
            .filter(|e| matches!(e.level, LogLevel::Error | LogLevel::Fatal))
            .count();
        if error_count > 0 {
            let error_percentage = (error_count as f64 / entries.len() as f64) * 100.0;
            writeln!(self.writer, "  Errors/Fatal: {} ({:.1}%)", error_count, error_percentage)?;
        }

        writeln!(self.writer, "===============================\n")?;
        Ok(())
    }

    /// Calculate distribution of log levels
    /// Demonstrates HashMap usage for counting
    fn calculate_level_distribution(&self, entries: &[&LogEntry]) -> Vec<(LogLevel, usize)> {
        let mut counts: HashMap<LogLevel, usize> = HashMap::new();
        
        for entry in entries {
            *counts.entry(entry.level).or_insert(0) += 1;
        }

        let mut sorted_counts: Vec<_> = counts.into_iter().collect();
        sorted_counts.sort_by_key(|(level, _)| *level);
        sorted_counts
    }

    /// Find earliest and latest timestamps
    /// Demonstrates Option handling and DateTime operations
    fn find_time_range(&self, entries: &[&LogEntry]) -> Option<(chrono::DateTime<chrono::Utc>, chrono::DateTime<chrono::Utc>)> {
        if entries.is_empty() {
            return None;
        }

        let mut earliest = entries[0].timestamp;
        let mut latest = entries[0].timestamp;

        for entry in entries {
            if entry.timestamp < earliest {
                earliest = entry.timestamp;
            }
            if entry.timestamp > latest {
                latest = entry.timestamp;
            }
        }

        Some((earliest, latest))
    }

    /// Analyze component distribution
    /// Demonstrates complex data analysis with owned and borrowed data
    fn analyze_components(&self, entries: &[&LogEntry]) -> Vec<(String, usize)> {
        let mut counts: HashMap<String, usize> = HashMap::new();
        
        for entry in entries {
            if let Some(component) = entry.component() {
                *counts.entry(component.to_string()).or_insert(0) += 1;
            }
        }

        let mut sorted_counts: Vec<_> = counts.into_iter().collect();
        sorted_counts.sort_by(|a, b| b.1.cmp(&a.1)); // Sort by count descending
        sorted_counts
    }

    /// Calculate average message length
    fn calculate_average_message_length(&self, entries: &[&LogEntry]) -> f64 {
        if entries.is_empty() {
            return 0.0;
        }

        let total_length: usize = entries.iter()
            .map(|entry| entry.message().len())
            .sum();

        total_length as f64 / entries.len() as f64
    }

    /// Flush the writer
    pub fn flush(&mut self) -> Result<()> {
        self.writer.flush().map_err(|e| LogParseError::Io(e))
    }
}

/// Utility functions for output formatting
/// Demonstrates static utility functions
pub struct FormatUtils;

impl FormatUtils {
    /// Format duration in human-readable form
    /// Demonstrates time formatting and string building
    pub fn format_duration(seconds: i64) -> String {
        if seconds < 60 {
            format!("{}s", seconds)
        } else if seconds < 3600 {
            format!("{}m {}s", seconds / 60, seconds % 60)
        } else if seconds < 86400 {
            let hours = seconds / 3600;
            let minutes = (seconds % 3600) / 60;
            format!("{}h {}m", hours, minutes)
        } else {
            let days = seconds / 86400;
            let hours = (seconds % 86400) / 3600;
            format!("{}d {}h", days, hours)
        }
    }

    /// Format file size in human-readable form
    pub fn format_size(bytes: u64) -> String {
        const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
        let mut size = bytes as f64;
        let mut unit_index = 0;

        while size >= 1024.0 && unit_index < UNITS.len() - 1 {
            size /= 1024.0;
            unit_index += 1;
        }

        if unit_index == 0 {
            format!("{} {}", bytes, UNITS[unit_index])
        } else {
            format!("{:.1} {}", size, UNITS[unit_index])
        }
    }

    /// Truncate string to specified length with ellipsis
    /// Demonstrates string slicing and conditional formatting
    pub fn truncate_string(s: &str, max_len: usize) -> String {
        if s.len() <= max_len {
            s.to_string()
        } else if max_len <= 3 {
            "...".to_string()
        } else {
            format!("{}...", &s[..max_len - 3])
        }
    }

    /// Colorize log level for terminal output (ANSI colors)
    /// Demonstrates conditional string formatting
    pub fn colorize_level(level: LogLevel) -> String {
        match level {
            LogLevel::Trace => format!("\x1b[90m{}\x1b[0m", level), // Gray
            LogLevel::Debug => format!("\x1b[36m{}\x1b[0m", level), // Cyan
            LogLevel::Info => format!("\x1b[32m{}\x1b[0m", level),  // Green
            LogLevel::Warn => format!("\x1b[33m{}\x1b[0m", level),  // Yellow
            LogLevel::Error => format!("\x1b[31m{}\x1b[0m", level), // Red
            LogLevel::Fatal => format!("\x1b[35m{}\x1b[0m", level), // Magenta
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::LogEntry;
    use chrono::Utc;


    #[test]
    fn test_text_format() {
        let entry = LogEntry::new(
            Utc::now(),
            LogLevel::Info,
            "Test message".to_string(),
            "raw".to_string(),
        );
        let entries = vec![&entry];
        
        let mut buffer = Vec::new();
        let mut formatter = OutputFormatter::new(&mut buffer, OutputFormat::Text);
        
        let result = formatter.write_entries(&entries);
        assert!(result.is_ok());
        
        let output = String::from_utf8(buffer).unwrap();
        assert!(output.contains("Test message"));
    }

    #[test]
    fn test_json_format() {
        let entry = LogEntry::new(
            Utc::now(),
            LogLevel::Info,
            "Test message".to_string(),
            "raw".to_string(),
        );
        let entries = vec![&entry];
        
        let mut buffer = Vec::new();
        let mut formatter = OutputFormatter::new(&mut buffer, OutputFormat::Json);
        
        let result = formatter.write_entries(&entries);
        assert!(result.is_ok());
        
        let output = String::from_utf8(buffer).unwrap();
        assert!(output.contains("Test message"));
        assert!(output.starts_with('['));
    }

    #[test]
    fn test_csv_escaping() {
        let escaped = OutputFormatter::<Vec<u8>>::escape_csv_field("test, with comma");
        assert_eq!(escaped, "\"test, with comma\"");
        
        let normal = OutputFormatter::<Vec<u8>>::escape_csv_field("normal");
        assert_eq!(normal, "normal");
    }

    #[test]
    fn test_format_duration() {
        assert_eq!(FormatUtils::format_duration(30), "30s");
        assert_eq!(FormatUtils::format_duration(90), "1m 30s");
        assert_eq!(FormatUtils::format_duration(3661), "1h 1m");
        assert_eq!(FormatUtils::format_duration(90061), "1d 1h");
    }

    #[test]
    fn test_format_size() {
        assert_eq!(FormatUtils::format_size(1024), "1.0 KB");
        assert_eq!(FormatUtils::format_size(1536), "1.5 KB");
        assert_eq!(FormatUtils::format_size(1048576), "1.0 MB");
    }

    #[test]
    fn test_truncate_string() {
        assert_eq!(FormatUtils::truncate_string("short", 10), "short");
        assert_eq!(FormatUtils::truncate_string("this is a long string", 10), "this is...");
        assert_eq!(FormatUtils::truncate_string("abc", 2), "...");
    }

    #[test]
    fn test_entry_sorting() {
        let entry1 = LogEntry::new(
            Utc::now(),
            LogLevel::Info,
            "A message".to_string(),
            "raw".to_string(),
        );
        let entry2 = LogEntry::new(
            Utc::now(),
            LogLevel::Error,
            "B message".to_string(),
            "raw".to_string(),
        );
        
        let mut entries = vec![&entry1, &entry2];
        EntrySorter::sort_entries(&mut entries, SortField::Level, false);
        
        assert_eq!(entries[0].level, LogLevel::Info);
        assert_eq!(entries[1].level, LogLevel::Error);
    }
}