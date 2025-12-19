use std::fs::File;
use std::io::Write;
use rand::Rng;

fn main() -> std::io::Result<()> {
    let levels = ["INFO", "WARNING", "ERROR", "DEBUG"];
    let messages = [
        "Application started",
        "Loading configuration from config.yml",
        "Database connection established",
        "High memory usage detected: 85%",
        "Failed to connect to API: timeout",
        "Retrying API connection...",
        "API connection successful",
        "Database query failed: syntax error",
        "Cache miss for key: user_1234",
        "Processing completed successfully",
        "User authentication successful",
        "Invalid token provided",
        "Request rate limit exceeded",
        "File not found: data.csv",
        "Network connection lost",
        "Backup completed successfully",
    ];

    let num_entries = 100_000;
    let mut file = File::create("large.log")?;
    let mut rng = rand::thread_rng();

    let base_time = "2024-01-15 10:00:00";

    for i in 0..num_entries {
        let hours = i / 3600;
        let minutes = (i % 3600) / 60;
        let seconds = i % 60;

        let timestamp = format!("2024-01-15 {:02}:{:02}:{:02}",
                               10 + hours, minutes, seconds);
        let level = levels[rng.gen_range(0..levels.len())];
        let message = messages[rng.gen_range(0..messages.len())];

        writeln!(file, "{} [{}] {}", timestamp, level, message)?;

        if (i + 1) % 10000 == 0 {
            println!("Generated {} entries...", i + 1);
        }
    }

    println!("Generated {} log entries in large.log", num_entries);
    Ok(())
}
