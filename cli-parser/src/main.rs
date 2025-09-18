mod types;
mod error;
mod parser;
mod cli;
mod filter;
mod output;

use crate::cli::{CliArgs, CliHelper, LogStats};
use crate::error::{LogParseError, Result};
use crate::filter::FilterChain;
use crate::output::{EntrySorter, OutputFormatter, StatsFormatter};
use crate::parser::LogParser;
use crate::types::LogCollection;
use clap::Parser;
use std::fs::File;
use std::io::{self, BufWriter};

/// Main function demonstrating comprehensive Rust patterns
/// Shows ownership, borrowing, error handling, and resource management
fn main() -> Result<()> {
    // Parse command line arguments - demonstrates ownership transfer
    let args = CliArgs::parse();

    // Validate arguments early - demonstrates error handling
    args.validate()?;

    // Print verbose information if requested
    CliHelper::print_verbose(&args, "Starting log parsing...");

    // Create parser - demonstrates Result handling and ownership
    let parser = LogParser::new()?;
    CliHelper::print_verbose(&args, "Parser initialized successfully");

    // Parse input files - demonstrates borrowing and error propagation
    let collection = parse_files(&parser, &args)?;
    CliHelper::print_verbose(&args, &format!("Parsed {} entries", collection.len()));

    // Apply filters - demonstrates borrowing and configuration
    let config = args.to_log_config()?;
    let filtered_entries = apply_filters(&collection, &config, &args)?;
    CliHelper::print_verbose(&args, &format!("Filtered to {} entries", filtered_entries.len()));

    // Sort entries - demonstrates mutable borrowing
    let mut sorted_entries = filtered_entries;
    EntrySorter::sort_entries(&mut sorted_entries, args.sort_by.clone(), args.reverse);
    CliHelper::print_verbose(&args, "Entries sorted");

    // Remove duplicates if requested - demonstrates Vec operations
    let final_entries = if args.unique {
        remove_duplicates(sorted_entries)
    } else {
        sorted_entries
    };

    // Generate and display statistics if requested
    if args.show_stats {
        let stats = generate_statistics(&final_entries);
        CliHelper::print_stats(&args, &stats);
    }

    // Output results - demonstrates different I/O patterns
    output_results(&args, &final_entries)?;

    CliHelper::print_verbose(&args, "Log parsing completed successfully");
    Ok(())
}

/// Parse all input files into a single collection
/// Demonstrates error handling and ownership transfer
fn parse_files(parser: &LogParser, args: &CliArgs) -> Result<LogCollection> {
    let files = args.input_files();
    
    if files.len() == 1 {
        // Single file - direct parsing
        parser.parse_file(&files[0])
    } else {
        // Multiple files - merge collections
        parser.parse_files(files)
    }
}

/// Apply all configured filters to the collection
/// Demonstrates complex borrowing with lifetimes and iterator usage
fn apply_filters<'a>(
    collection: &'a LogCollection,
    config: &'a crate::types::LogConfig,
    args: &CliArgs,
) -> Result<Vec<&'a crate::types::LogEntry>> {
    // Method 1: Using FilterChain (demonstrates builder pattern)
    let filtered = FilterChain::new(collection, config)
        .level_filter()
        .text_filter()
        .date_range_filter()
        .component_filter()
        .limit_filter()
        .collect();

    // Add context lines if requested
    if let Some(context_lines) = args.context {
        add_context_lines(collection, &filtered, context_lines)
    } else {
        Ok(filtered)
    }
}

/// Add context lines around matching entries
/// Demonstrates advanced slice operations and borrowing
fn add_context_lines<'a>(
    collection: &'a LogCollection,
    matching_entries: &[&'a crate::types::LogEntry],
    context_lines: usize,
) -> Result<Vec<&'a crate::types::LogEntry>> {
    let all_entries = collection.entries();
    let mut result_entries = Vec::new();
    let mut added_indices = std::collections::HashSet::new();

    for matching_entry in matching_entries {
        // Find the index of this entry in the full collection
        if let Some(match_index) = all_entries.iter().position(|e| std::ptr::eq(e as *const _, *matching_entry as *const _)) {
            // Add context before
            let start_index = match_index.saturating_sub(context_lines);
            for i in start_index..match_index {
                if added_indices.insert(i) {
                    result_entries.push(&all_entries[i]);
                }
            }

            // Add the matching entry itself
            if added_indices.insert(match_index) {
                result_entries.push(&all_entries[match_index]);
            }

            // Add context after
            let end_index = (match_index + context_lines + 1).min(all_entries.len());
            for i in (match_index + 1)..end_index {
                if added_indices.insert(i) {
                    result_entries.push(&all_entries[i]);
                }
            }
        }
    }

    // Sort by original order (timestamp)
    result_entries.sort_by(|a, b| a.timestamp.cmp(&b.timestamp));
    Ok(result_entries)
}

/// Remove duplicate entries based on message content
/// Demonstrates HashSet usage for deduplication with borrowed data
fn remove_duplicates<'a>(entries: Vec<&'a crate::types::LogEntry>) -> Vec<&'a crate::types::LogEntry> {
    let mut seen_messages = std::collections::HashSet::new();
    let mut unique_entries = Vec::new();

    for entry in entries {
        // Use message as deduplication key
        let key = entry.message();
        if seen_messages.insert(key) {
            unique_entries.push(entry);
        }
    }

    unique_entries
}

/// Generate comprehensive statistics for the entries
/// Demonstrates aggregate data collection and ownership
fn generate_statistics(entries: &[&crate::types::LogEntry]) -> LogStats {
    let mut stats = LogStats::new();
    
    for entry in entries {
        stats.add_entry(entry);
    }
    
    stats
}

/// Output results in the specified format
/// Demonstrates different I/O patterns and resource management
fn output_results(args: &CliArgs, entries: &[&crate::types::LogEntry]) -> Result<()> {
    match &args.output_file {
        Some(output_path) => {
            // Write to file - demonstrates File I/O and buffering
            let file = File::create(output_path).map_err(|e| LogParseError::Io(e))?;
            let writer = BufWriter::new(file);
            let mut formatter = OutputFormatter::new(writer, args.output_format.clone());
            formatter.write_entries(entries)?;
            formatter.flush()?;
            
            if args.verbose {
                eprintln!("Output written to: {}", output_path.display());
            }
        }
        None => {
            // Write to stdout - demonstrates stdout usage
            let stdout = io::stdout();
            let writer = stdout.lock();
            let mut formatter = OutputFormatter::new(writer, args.output_format.clone());
            formatter.write_entries(entries)?;
            formatter.flush()?;
        }
    }

    // Show additional statistics to stderr if requested
    if args.show_stats {
        let stderr = io::stderr();
        let writer = stderr.lock();
        let mut stats_formatter = StatsFormatter::new(writer);
        stats_formatter.write_stats(entries)?;
        stats_formatter.flush()?;
    }

    Ok(())
}

/// Handle follow mode (like tail -f)
/// Demonstrates continuous monitoring and async-like patterns
#[allow(dead_code)]
fn handle_follow_mode(_args: &CliArgs) -> Result<()> {
    // This would implement file monitoring for continuous log reading
    // Simplified implementation for demonstration
    println!("Follow mode would monitor files for new entries...");
    println!("This is a placeholder for real-time log monitoring functionality.");
    Ok(())
}

/// Example of advanced error handling with context
/// Demonstrates error transformation and context addition
fn handle_parsing_error(error: LogParseError, file_path: &std::path::Path) -> LogParseError {
    match error {
        LogParseError::InvalidFormat { line_number, line } => {
            LogParseError::InvalidFormat {
                line_number,
                line: format!("{}:{} - {}", file_path.display(), line_number, line),
            }
        }
        LogParseError::Io(_) => LogParseError::FileNotFound {
            path: file_path.display().to_string(),
        },
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{LogEntry, LogLevel};
    use chrono::Utc;

    #[test]
    fn test_remove_duplicates() {
        let entry1 = LogEntry::new(
            Utc::now(),
            LogLevel::Info,
            "Duplicate message".to_string(),
            "raw1".to_string(),
        );
        let entry2 = LogEntry::new(
            Utc::now(),
            LogLevel::Info,
            "Duplicate message".to_string(),
            "raw2".to_string(),
        );
        let entry3 = LogEntry::new(
            Utc::now(),
            LogLevel::Info,
            "Unique message".to_string(),
            "raw3".to_string(),
        );

        let entries = vec![&entry1, &entry2, &entry3];
        let unique = remove_duplicates(entries);
        
        assert_eq!(unique.len(), 2);
    }

    #[test]
    fn test_statistics_generation() {
        let entries = vec![
            LogEntry::new(
                Utc::now(),
                LogLevel::Info,
                "Info message".to_string(),
                "raw".to_string(),
            ),
            LogEntry::new(
                Utc::now(),
                LogLevel::Error,
                "Error message".to_string(),
                "raw".to_string(),
            ),
        ];
        
        let entry_refs: Vec<_> = entries.iter().collect();
        let stats = generate_statistics(&entry_refs);
        
        assert_eq!(stats.total_entries, 2);
        assert_eq!(stats.level_counts.len(), 2);
    }
}
