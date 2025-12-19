# Loglyzer - Production-Ready Log Analyzer

A high-performance CLI tool for analyzing log files, built with Rust. This project implements all features from the Rust CLI Workshop (3 hours).

## Features

- **Professional CLI Interface** with comprehensive argument parsing
- **Multiple Output Formats**: Text (with tables), JSON, and CSV
- **Advanced Filtering**: Filter by log level, search text, and more
- **Statistical Analysis**: Log level breakdown, top errors, time-based analysis
- **Performance Optimization**: Parallel processing for large files using Rayon
- **Production-Ready**: Error handling, exit codes, verbose mode with timing metrics

## Prerequisites

- Rust 1.70 or later
- Cargo (comes with Rust)

## Installation

1. Clone the repository:
```bash
git clone <your-repository-url>
cd rust-td3/loglyzer
```

2. Build the project:
```bash
cargo build --release
```

## Usage

### Basic Usage

```bash
# Analyze a log file with default settings
cargo run -- sample.log

# Show help
cargo run -- --help
```

### Command-Line Options

```
Usage: loglyzer [OPTIONS] <FILE>

Arguments:
  <FILE>  Path to the log file to analyze

Options:
  -f, --format <FORMAT>    Output format [default: text] [possible values: text, json, csv]
  -e, --errors-only        Show only errors (ERROR level logs)
  -v, --verbose            Verbose output
  -t, --top <TOP>          Number of top results to show [default: 10]
  -s, --search <SEARCH>    Filter logs containing specific text
  -o, --output <OUTPUT>    Write output to file instead of stdout
  -p, --parallel           Force parallel processing regardless of file size
  -h, --help               Print help
  -V, --version            Print version
```

### Examples

```bash
# Basic analysis with verbose output
cargo run -- sample.log --verbose

# Show only errors in JSON format
cargo run -- sample.log --errors-only --format json

# Get top 5 most common errors
cargo run -- sample.log --top 5 --errors-only

# Search for specific text
cargo run -- sample.log --search "database"

# Save results to a file
cargo run -- sample.log --output results.txt

# Analyze large file with parallel processing
cargo run -- large.log --verbose --parallel

# Combine multiple options
cargo run -- sample.log --errors-only --top 3 --format json --output errors.json
```

## Log Format

The tool expects log files in the following format:

```
YYYY-MM-DD HH:MM:SS [LEVEL] Message
```

Example:
```
2024-01-15 10:30:45 [INFO] Application started
2024-01-15 10:31:15 [ERROR] Failed to connect to API: timeout
2024-01-15 10:31:16 [WARNING] High memory usage detected: 85%
```

Supported log levels: `INFO`, `WARNING`, `ERROR`, `DEBUG`

## Testing

### Using the Sample Log File

A sample log file is provided for testing:

```bash
cargo run -- sample.log --verbose
```

### Generating a Large Test File

To test parallel processing and performance optimization:

```bash
# Generate a 100k entry log file
cargo run --example generate_large_log

# Analyze the large file (will auto-use parallel processing)
cargo run -- large.log --verbose
```

## Project Structure

```
loglyzer/
├── Cargo.toml              # Project dependencies
├── src/
│   └── main.rs            # Main application code
├── examples/
│   └── generate_large_log.rs  # Large log file generator
├── sample.log             # Sample log file for testing
└── README.md             # This file
```

## Implementation Details

### Part 1: CLI Basics & Argument Parsing
- Uses `clap` crate with derive API for argument parsing
- Comprehensive help text and error messages
- Input validation with user-friendly errors

### Part 2: File I/O & Log Parsing
- Efficient file reading with `BufReader`
- Regex-based log parsing
- Filtering by log level and search text
- Count and display totals for each log level

### Part 3: Structured Output & Data Analysis
- Three output formats: Text (prettytable), JSON (serde), CSV
- Statistical analysis: breakdown by level, top errors, errors by hour
- File output support

### Part 4: Performance Optimization
- Parallel processing with Rayon for files > 10MB
- Regex optimization with lazy_static (compiled once, reused)
- Performance timing metrics in verbose mode
- Benchmark-ready with large file generator

## Dependencies

```toml
clap = { version = "4.5.51", features = ["derive"] }
regex = "1.12.2"
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
prettytable-rs = "0.10"
rayon = "1.10"
lazy_static = "1.5"
rand = "0.8"
```

## Performance

- **Sequential Processing**: Used for files < 10MB
- **Parallel Processing**: Automatically enabled for files > 10MB
- **Regex Optimization**: Compiled once using lazy_static
- **Benchmarking**: Use `--verbose` flag to see timing metrics

Example output:
```
Performance:
  Parse time: 45ms
  Total time: 52ms
```

## Output Examples

### Text Format (Default)
```
 Log Analysis Results
========================

Total entries: 10

Breakdown by level:
+----------+-------+------------+
| Level    | Count | Percentage |
+----------+-------+------------+
| Info     | 6     | 60.0%      |
| Error    | 2     | 20.0%      |
| Warning  | 2     | 20.0%      |
+----------+-------+------------+

Top errors:
+--------------------------------------+-------------+
| Error Message                        | Occurrences |
+--------------------------------------+-------------+
| Failed to connect to API: timeout    | 1           |
| Database query failed: syntax error  | 1           |
+--------------------------------------+-------------+

Errors by hour:
+-------+-------------+
| Hour  | Error Count |
+-------+-------------+
| 10:00 | 1           |
| 10:00 | 1           |
+-------+-------------+
```

### JSON Format
```json
{
  "total_entries": 10,
  "by_level": {
    "Info": 6,
    "Error": 2,
    "Warning": 2
  },
  "top_errors": [
    {
      "message": "Failed to connect to API: timeout",
      "count": 1
    }
  ],
  "errors_by_hour": {
    "10:00": 2
  }
}
```

### CSV Format
```csv
category,key,value
level,Info,6
level,Error,2
level,Warning,2
top_error,"Failed to connect to API: timeout",1
errors_by_hour,10:00,2
```

## Author

Built as part of the Rust CLI Workshop - ESILV 2025-26

## License

Educational project - ESILV
