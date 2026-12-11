use std::{fs::File, io, path::PathBuf, process::ExitCode};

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
    let (source, result) = match args.file {
        Some(file) if file.as_os_str() != "-" => (
            file.display().to_string(),
            File::open(file).and_then(TextStats::read),
        ),
        _ => (
            "standard input".to_owned(),
            TextStats::read(io::stdin().lock()),
        ),
    };

    match result {
        Ok(stats) => {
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
