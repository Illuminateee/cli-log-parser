# CLI Log Parser

A comprehensive command-line log parser written in Rust that demonstrates advanced Rust concepts including ownership, borrowing, lifetimes, and best practices for systems programming.

## 🚀 Features

### Core Functionality
- **Multi-format Support**: Parse common log formats (JSON, Syslog, Apache access logs, custom application logs)
- **Advanced Filtering**: Filter by log level, date range, component, and text search
- **Multiple Output Formats**: Text, JSON, CSV, and formatted table output
- **Statistics**: Comprehensive log analysis and statistics
- **Performance**: Memory-efficient parsing with zero-copy operations where possible

### Rust Concepts Demonstrated

#### Ownership & Borrowing
- **Ownership Transfer**: Configuration and data structures take ownership when appropriate
- **Borrowing**: Extensive use of `&str` and `&[T]` for zero-copy operations
- **Mutable Borrowing**: Safe mutation of collections and data structures
- **Smart Pointers**: `Box`, `Rc`, and `Arc` usage patterns (in advanced scenarios)

#### Lifetimes
- **Explicit Lifetimes**: Complex lifetime annotations in iterator chains and filters
- **Lifetime Elision**: Understanding when lifetimes can be omitted
- **Borrowed Data Across Function Boundaries**: Safe handling of borrowed data in complex scenarios
- **Iterator Lifetimes**: Working with iterators that borrow from multiple sources

#### Memory Management
- **Zero-Copy Parsing**: String slices and views where possible
- **Efficient Collections**: Vec, HashMap, HashSet usage patterns
- **Memory-Safe Operations**: No unsafe code, all memory safety guaranteed by Rust

#### Error Handling
- **Custom Error Types**: Using `thiserror` for structured error handling
- **Error Propagation**: `?` operator and `Result` type usage
- **Error Context**: Adding context to errors while maintaining ownership
- **Graceful Degradation**: Handling partial failures in log parsing

#### Advanced Patterns
- **Builder Pattern**: Configuration builders with method chaining
- **Iterator Chains**: Complex data processing pipelines
- **Trait Objects**: Dynamic dispatch for output formatters
- **Generic Programming**: Generic functions with trait bounds

## 📋 Installation

### Prerequisites
- Rust 1.70+ (2021 edition)
- Cargo (comes with Rust)

### Build from Source
```bash
git clone https://github.com/your-username/cli-log-parser.git
cd cli-log-parser/cli-parser
cargo build --release
```

### Run Tests
```bash
cargo test
```

## 🖥️ Usage

### Basic Usage
```bash
# Parse a single log file
cargo run -- sample_logs/application.log

# Parse multiple files
cargo run -- sample_logs/*.log

# Get help
cargo run -- --help
```

### Filtering Options

#### By Log Level
```bash
# Show only errors and above
cargo run -- sample_logs/application.log --level error

# Show warnings and above
cargo run -- sample_logs/application.log --level warn
```

#### By Text Search
```bash
# Search for specific text (case-insensitive)
cargo run -- sample_logs/application.log --search "database"

# Search in component names
cargo run -- sample_logs/application.log --component "WebServer"
```

#### By Date Range
```bash
# Filter by date range
cargo run -- sample_logs/application.log --start "2023-09-18 08:45:00" --end "2023-09-18 09:00:00"

# From specific date onwards
cargo run -- sample_logs/application.log --start "2023-09-18"
```

#### Combined Filters
```bash
# Complex filtering
cargo run -- sample_logs/*.log \
  --level warn \
  --search "timeout" \
  --start "2023-09-18 08:00:00" \
  --limit 50
```

### Output Formats

#### Text Output (Default)
```bash
cargo run -- sample_logs/application.log
```

#### JSON Output
```bash
cargo run -- sample_logs/application.log --output json
```

#### CSV Output
```bash
cargo run -- sample_logs/application.log --output csv --file output.csv
```

#### Table Format
```bash
cargo run -- sample_logs/application.log --output table
```

### Advanced Features

#### Statistics and Analysis
```bash
# Show comprehensive statistics
cargo run -- sample_logs/*.log --stats

# Combine with filtering for targeted analysis
cargo run -- sample_logs/*.log --level error --stats
```

#### Sorting and Limiting
```bash
# Sort by different fields
cargo run -- sample_logs/application.log --sort level --reverse

# Limit output
cargo run -- sample_logs/application.log --limit 10

# Show unique messages only
cargo run -- sample_logs/application.log --unique
```

#### Context Lines
```bash
# Show context around matching entries
cargo run -- sample_logs/application.log --search "error" --context 3
```

## 📁 Project Structure

```
src/
├── main.rs          # Main application entry point and orchestration
├── types.rs         # Core data structures (LogEntry, LogLevel, LogCollection)
├── parser.rs        # Log parsing logic for different formats
├── filter.rs        # Filtering and search functionality
├── output.rs        # Output formatting (Text, JSON, CSV, Table)
├── cli.rs           # Command-line interface and argument parsing
└── error.rs         # Error types and handling

sample_logs/         # Example log files for testing
├── application.log  # Standard application logs
├── json_format.log  # JSON structured logs  
├── syslog_format.log # Traditional syslog format
└── apache_access.log # Apache access logs
```

## 🔧 Key Rust Concepts Demonstrated

### 1. Ownership and Move Semantics
```rust
// Taking ownership of configuration
impl LogConfig {
    pub fn with_search_text(mut self, text: String) -> Self {
        self.search_text = Some(text);  // Takes ownership of String
        self
    }
}

// Builder pattern with ownership transfer
let config = LogConfig::new()
    .with_min_level(LogLevel::Error)
    .with_search_text("database".to_string());
```

### 2. Borrowing and Lifetimes
```rust
// Complex lifetime annotations in filtering
pub fn filter_by_text<'a>(&'a self, needle: &'a str) -> impl Iterator<Item = &'a LogEntry> + 'a {
    self.entries.iter().filter(move |entry| entry.contains_text(needle))
}

// Borrowing slices for zero-copy operations
pub fn entries(&self) -> &[LogEntry] {
    &self.entries
}
```

### 3. Iterator Chains and Functional Programming
```rust
// Complex iterator chains with borrowing
let filtered_entries: Vec<_> = collection
    .entries()
    .iter()
    .filter(|entry| entry.level >= min_level)
    .filter(|entry| entry.contains_text(search_term))
    .take(limit)
    .collect();
```

### 4. Error Handling Patterns
```rust
// Custom error types with thiserror
#[derive(Error, Debug)]
pub enum LogParseError {
    #[error("IO error: {0}")]
    Io(#[from] io::Error),
    
    #[error("Invalid log format in line {line_number}: {line}")]
    InvalidFormat { line_number: usize, line: String },
}

// Error context and propagation
fn parse_file(&self, path: &Path) -> Result<LogCollection> {
    let file = File::open(path)?;  // ? operator for error propagation
    // ... parsing logic
}
```

### 5. Generic Programming and Trait Bounds
```rust
// Generic output formatter
impl<W: Write> OutputFormatter<W> {
    pub fn new(writer: W, format: OutputFormat) -> Self {
        Self { writer, format }
    }
}

// Trait bounds for flexible iteration
pub fn filter_by_level<I>(&self, entries: I) -> impl Iterator<Item = &'a LogEntry> + 'a
where
    I: Iterator<Item = &'a LogEntry> + 'a,
{
    // Implementation
}
```

## 📊 Performance Characteristics

- **Memory Efficient**: Uses string slices and borrows where possible
- **Zero-Copy Parsing**: Minimizes allocations during parsing
- **Streaming**: Processes logs line-by-line without loading entire files into memory
- **Lazy Evaluation**: Iterator chains are evaluated only when needed

## 🧪 Testing

The project includes comprehensive tests demonstrating:

```bash
# Run all tests
cargo test

# Run tests with output
cargo test -- --nocapture

# Run specific test module
cargo test types::tests

# Run tests with coverage (requires cargo-tarpaulin)
cargo tarpaulin --out Html
```

## 📚 Learning Objectives

This project is designed to teach:

1. **Ownership Model**: When to take ownership vs. when to borrow
2. **Lifetime Management**: Explicit lifetime annotations and lifetime elision rules
3. **Memory Safety**: Writing safe, efficient code without garbage collection
4. **Error Handling**: Rust's approach to error handling with `Result` and `Option`
5. **Functional Programming**: Iterator adapters and functional composition
6. **Type System**: Leveraging Rust's type system for correctness
7. **Performance**: Writing efficient code with zero-cost abstractions

## 🔍 Example Scenarios

### Scenario 1: Troubleshooting Application Errors
```bash
# Find all errors in the last hour
cargo run -- sample_logs/application.log \
  --level error \
  --start "2023-09-18 08:00:00" \
  --output table \
  --stats
```

### Scenario 2: Analyzing API Performance
```bash
# Look for slow database queries
cargo run -- sample_logs/json_format.log \
  --search "slow" \
  --component "Database" \
  --output json
```

### Scenario 3: Security Analysis
```bash
# Find suspicious login attempts
cargo run -- sample_logs/syslog_format.log \
  --search "failed login" \
  --context 2 \
  --output table
```

## 🤝 Contributing

This project is designed for learning Rust concepts. Contributions that demonstrate additional Rust patterns or improve the educational value are welcome!

## 📄 License

MIT License - see LICENSE file for details

## 🎯 Next Steps for Learning

After working through this project, consider exploring:

1. **Async Programming**: Converting file I/O to async operations
2. **Concurrency**: Parallel log processing with Rayon
3. **FFI**: Integrating with C libraries for high-performance parsing
4. **WebAssembly**: Compiling to WASM for browser usage
5. **Procedural Macros**: Creating custom derive macros for log parsing
6. **Unsafe Rust**: Optimizing hot paths with carefully controlled unsafe code

This CLI log parser serves as a comprehensive introduction to Rust's ownership model, memory safety guarantees, and systems programming capabilities. Each module demonstrates specific Rust concepts while building a practical, real-world application.