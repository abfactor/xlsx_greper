use std::{env, process};

use anyhow::Result;
use clap::Parser;
use log::{LevelFilter, debug};
use simplelog::{Config, SimpleLogger};
use xlsx_greper::{
    cli::{Cli, XlsxCommand},
    converter, grep,
};

fn main() {
    initialize_logging();

    if let Err(error) = run() {
        eprintln!("error: {error:#}");
        process::exit(1);
    }
}

fn run() -> Result<()> {
    match Cli::parse().command {
        XlsxCommand::Convert {
            file_from,
            sheet_name,
            file_to,
        } => {
            debug!(
                "Convert {} {} {}",
                file_from.display(),
                sheet_name,
                file_to.display()
            );
            converter::convert(&file_from, &sheet_name, &file_to)
        }
        XlsxCommand::Grep {
            target_file,
            sheet_name,
            pattern,
        } => {
            debug!("Grep: {} {}", target_file.display(), pattern);
            for row in grep::find_rows(&target_file, &sheet_name, &pattern)? {
                for cell in row {
                    println!("{cell}");
                }
                println!();
            }
            Ok(())
        }
    }
}

fn initialize_logging() {
    let log_level = match env::var("xlsx_debug").as_deref() {
        Ok("error") => LevelFilter::Error,
        Ok("warn") => LevelFilter::Warn,
        Ok("info") => LevelFilter::Info,
        Ok("debug") => LevelFilter::Debug,
        _ => LevelFilter::Off,
    };

    let _ = SimpleLogger::init(log_level, Config::default());
}
