use std::{fs, io, path::PathBuf, process::ExitCode};

use clap::Parser;
use rust_sample_app::TextStats;

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Read from FILE, or from standard input if omitted or set to '-'.
    file: Option<PathBuf>,
}

fn main() -> ExitCode {
    let args = Args::parse();
    let (source, input) = match args.file {
        Some(file) if file.as_os_str() != "-" => {
            (file.display().to_string(), fs::read_to_string(file))
        }
        _ => (
            "standard input".to_owned(),
            io::read_to_string(io::stdin().lock()),
        ),
    };

    match input {
        Ok(text) => {
            let stats = TextStats::count(&text);
            println!("Lines: {}", stats.lines);
            println!("Words: {}", stats.words);
            println!("Characters: {}", stats.characters);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("Could not read {source}: {error}");
            ExitCode::FAILURE
        }
    }
}
