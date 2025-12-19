use clap::Parser;
use lazy_static::lazy_static;
use prettytable::{Cell, Row, Table};
use rayon::prelude::*;
use regex::Regex;
use serde::Serialize;
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Instant;

/// A log analyzer that extracts insights from log files
#[derive(Parser, Debug)]
#[command(name = "loglyzer")]
#[command(version = "1.0")]
#[command(about = "Analyze log files and extract patterns", long_about = None)]
struct Cli {
    /// Path to the log file to analyze
    #[arg(value_name = "FILE")]
    input: PathBuf,

    /// Output format
    #[arg(short, long, value_enum, default_value = "text")]
    format: OutputFormat,

    /// Show only errors (ERROR level logs)
    #[arg(short, long)]
    errors_only: bool,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,

    /// Number of top results to show
    #[arg(short, long, default_value = "10")]
    top: usize,

    /// Filter logs containing specific text
    #[arg(short, long)]
    search: Option<String>,

    /// Write output to file instead of stdout
    #[arg(short, long)]
    output: Option<PathBuf>,

    /// Force parallel processing regardless of file size
    #[arg(short, long)]
    parallel: bool,
}

#[derive(Debug, Clone, clap::ValueEnum)]
enum OutputFormat {
    Text,
    Json,
    Csv,
}

#[derive(Debug, Clone)]
struct LogEntry {
    timestamp: String,
    level: LogLevel,
    message: String,
}

#[derive(Debug, Clone, PartialEq)]
enum LogLevel {
    Info,
    Warning,
    Error,
    Debug,
}

impl LogLevel {
    fn from_str(s: &str) -> Option<Self> {
        match s.to_uppercase().as_str() {
            "INFO" => Some(LogLevel::Info),
            "WARN" | "WARNING" => Some(LogLevel::Warning),
            "ERROR" => Some(LogLevel::Error),
            "DEBUG" => Some(LogLevel::Debug),
            _ => None,
        }
    }
}

lazy_static! {
    static ref LOG_REGEX: Regex = Regex::new(r"^(\d{4}-\d{2}-\d{2}\s+\d{2}:\d{2}:\d{2})\s+\[(\w+)\]\s+(.+)$")
        .unwrap();
}

fn parse_log_line(line: &str) -> Option<LogEntry> {
    LOG_REGEX.captures(line).and_then(|caps| {
        Some(LogEntry {
            timestamp: caps.get(1)?.as_str().to_string(),
            level: LogLevel::from_str(caps.get(2)?.as_str())?,
            message: caps.get(3)?.as_str().to_string(),
        })
    })
}

fn read_logs(path: &Path) -> Result<Vec<LogEntry>, std::io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut entries = Vec::new();

    for line in reader.lines() {
        let line = line?;
        if let Some(entry) = parse_log_line(&line) {
            entries.push(entry);
        }
    }

    Ok(entries)
}

fn read_logs_parallel(path: &Path) -> Result<Vec<LogEntry>, std::io::Error> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let lines: Vec<_> = reader.lines().collect::<Result<_, _>>()?;

    let entries: Vec<_> = lines
        .par_iter()
        .filter_map(|line| parse_log_line(line))
        .collect();

    Ok(entries)
}

#[derive(Debug, Serialize)]
struct LogStats {
    total_entries: usize,
    by_level: HashMap<String, usize>,
    top_errors: Vec<ErrorFrequency>,
    errors_by_hour: HashMap<String, usize>,
}

#[derive(Debug, Serialize)]
struct ErrorFrequency {
    message: String,
    count: usize,
}

fn analyze_logs(entries: &[LogEntry], top_n: usize) -> LogStats {
    let mut by_level = HashMap::new();
    let mut error_messages: HashMap<String, usize> = HashMap::new();
    let mut errors_by_hour: HashMap<String, usize> = HashMap::new();

    for entry in entries {
        let level_name = format!("{:?}", entry.level);
        *by_level.entry(level_name).or_insert(0) += 1;

        if entry.level == LogLevel::Error {
            *error_messages.entry(entry.message.clone()).or_insert(0) += 1;

            // Extract hour from timestamp "YYYY-MM-DD HH:MM:SS"
            // Split by space to get time part, then split by : to get hour
            if let Some(time_part) = entry.timestamp.split_whitespace().nth(1) {
                if let Some(hour) = time_part.split(':').next() {
                    *errors_by_hour.entry(format!("{}:00", hour)).or_insert(0) += 1;
                }
            }
        }
    }

    let mut top_errors: Vec<_> = error_messages
        .into_iter()
        .map(|(message, count)| ErrorFrequency { message, count })
        .collect();

    top_errors.sort_by(|a, b| b.count.cmp(&a.count));
    top_errors.truncate(top_n);

    LogStats {
        total_entries: entries.len(),
        by_level,
        top_errors,
        errors_by_hour,
    }
}

fn analyze_logs_parallel(entries: &[LogEntry], top_n: usize) -> LogStats {
    let by_level = Mutex::new(HashMap::new());
    let error_messages = Mutex::new(HashMap::new());
    let errors_by_hour = Mutex::new(HashMap::new());

    entries.par_iter().for_each(|entry| {
        let level_name = format!("{:?}", entry.level);
        *by_level.lock().unwrap()
            .entry(level_name)
            .or_insert(0) += 1;

        if entry.level == LogLevel::Error {
            *error_messages.lock().unwrap()
                .entry(entry.message.clone())
                .or_insert(0) += 1;

            // Extract hour from timestamp "YYYY-MM-DD HH:MM:SS"
            // Split by space to get time part, then split by : to get hour
            if let Some(time_part) = entry.timestamp.split_whitespace().nth(1) {
                if let Some(hour) = time_part.split(':').next() {
                    *errors_by_hour.lock().unwrap()
                        .entry(format!("{}:00", hour))
                        .or_insert(0) += 1;
                }
            }
        }
    });

    let by_level = by_level.into_inner().unwrap();
    let error_messages = error_messages.into_inner().unwrap();
    let errors_by_hour = errors_by_hour.into_inner().unwrap();

    let mut top_errors: Vec<_> = error_messages
        .into_iter()
        .map(|(message, count)| ErrorFrequency { message, count })
        .collect();

    top_errors.sort_by(|a, b| b.count.cmp(&a.count));
    top_errors.truncate(top_n);

    LogStats {
        total_entries: entries.len(),
        by_level,
        top_errors,
        errors_by_hour,
    }
}

fn output_text_to_writer<W: Write>(stats: &LogStats, writer: &mut W) -> std::io::Result<()> {
    writeln!(writer, "\n Log Analysis Results")?;
    writeln!(writer, "========================\n")?;

    writeln!(writer, "Total entries: {}\n", stats.total_entries)?;

    writeln!(writer, "Breakdown by level:")?;
    let mut table = Table::new();
    table.add_row(Row::new(vec![
        Cell::new("Level"),
        Cell::new("Count"),
        Cell::new("Percentage"),
    ]));

    for (level, count) in &stats.by_level {
        let percentage = (*count as f64 / stats.total_entries as f64) * 100.0;
        table.add_row(Row::new(vec![
            Cell::new(level),
            Cell::new(&count.to_string()),
            Cell::new(&format!("{:.1}%", percentage)),
        ]));
    }

    table.print(writer)?;

    if !stats.top_errors.is_empty() {
        writeln!(writer, "\nTop errors:")?;
        let mut error_table = Table::new();
        error_table.add_row(Row::new(vec![
            Cell::new("Error Message"),
            Cell::new("Occurrences"),
        ]));

        for error in &stats.top_errors {
            error_table.add_row(Row::new(vec![
                Cell::new(&error.message),
                Cell::new(&error.count.to_string()),
            ]));
        }

        error_table.print(writer)?;
    }

    if !stats.errors_by_hour.is_empty() {
        writeln!(writer, "\nErrors by hour:")?;
        let mut hour_table = Table::new();
        hour_table.add_row(Row::new(vec![
            Cell::new("Hour"),
            Cell::new("Error Count"),
        ]));

        let mut hours: Vec<_> = stats.errors_by_hour.iter().collect();
        hours.sort_by_key(|(hour, _)| hour.to_string());

        for (hour, count) in hours {
            hour_table.add_row(Row::new(vec![
                Cell::new(hour),
                Cell::new(&count.to_string()),
            ]));
        }

        hour_table.print(writer)?;
    }

    Ok(())
}

fn output_json(stats: &LogStats) -> String {
    serde_json::to_string_pretty(stats).unwrap()
}

fn output_csv(stats: &LogStats) -> String {
    let mut output = String::new();
    output.push_str("category,key,value\n");

    for (level, count) in &stats.by_level {
        output.push_str(&format!("level,{},{}\n", level, count));
    }

    for error in &stats.top_errors {
        output.push_str(&format!("top_error,\"{}\",{}\n", error.message, error.count));
    }

    for (hour, count) in &stats.errors_by_hour {
        output.push_str(&format!("errors_by_hour,{},{}\n", hour, count));
    }

    output
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    if cli.verbose {
        println!("Analyzing file: {:?}", cli.input);
        println!("Output format: {:?}", cli.format);
        println!("Showing top {} results", cli.top);
        if let Some(ref search_term) = cli.search {
            println!("Filtering for: {}", search_term);
        }
    }

    let start = Instant::now();

    let file_size = std::fs::metadata(&cli.input)?.len();
    let use_parallel = cli.parallel || file_size > 10_000_000;

    let entries = if use_parallel {
        if cli.verbose {
            println!("Using parallel processing for large file...");
        }
        read_logs_parallel(&cli.input)?
    } else {
        read_logs(&cli.input)?
    };

    let parse_time = start.elapsed();

    if cli.verbose {
        println!("Parsed {} log entries", entries.len());
    }

    let filtered_entries: Vec<_> = entries.into_iter()
        .filter(|e| !cli.errors_only || e.level == LogLevel::Error)
        .filter(|e| {
            if let Some(ref search_term) = cli.search {
                e.message.contains(search_term)
            } else {
                true
            }
        })
        .collect();

    let stats = if use_parallel {
        analyze_logs_parallel(&filtered_entries, cli.top)
    } else {
        analyze_logs(&filtered_entries, cli.top)
    };

    let total_time = start.elapsed();

    let output_string = match cli.format {
        OutputFormat::Text => {
            let mut buffer = Vec::new();
            output_text_to_writer(&stats, &mut buffer)?;
            String::from_utf8(buffer)?
        }
        OutputFormat::Json => output_json(&stats),
        OutputFormat::Csv => output_csv(&stats),
    };

    if let Some(output_path) = cli.output {
        let mut file = File::create(output_path)?;
        file.write_all(output_string.as_bytes())?;
        if cli.verbose {
            println!("Output written to file");
        }
    } else {
        print!("{}", output_string);
    }

    if cli.verbose {
        eprintln!("\nPerformance:");
        eprintln!("  Parse time: {:?}", parse_time);
        eprintln!("  Total time: {:?}", total_time);
    }

    Ok(())
}
