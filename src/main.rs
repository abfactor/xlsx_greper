mod cli;
mod converter;
mod greper;

use std::env;

use clap::Parser;
use log::{debug};
use simplelog::*;

use cli::{Cli, XslxCommand};
use converter::CsvConverter;
use greper::Greper;

// TODO: get rid of unwarp()

fn main() {

    let log_level = match env::var("xlsx_debug").as_deref() {
        Ok("error") => LevelFilter::Error,
        Ok("warn") => LevelFilter::Warn,
        Ok("info") => LevelFilter::Info,
        Ok("debug") => LevelFilter::Debug,
        _ => LevelFilter::Off,
    };

    let _ = SimpleLogger::init(log_level, Config::default());
    let cli = Cli::parse();

    match cli.command {
        XslxCommand::Convert {
            file_from,
            sheet_name,
            file_to,
        } => {
            debug!("Convert {} {} {}", file_from, sheet_name, file_to);
            let conv = CsvConverter::new(file_from, sheet_name, file_to);
            conv.convert();
        }
        XslxCommand::Grep {
            target_file,
            sheet_name,
            pattern,
        } => {
            debug!("Grep: {} {}", target_file, pattern);
            let greper = Greper::new(target_file, sheet_name, pattern);
            greper.act();
        }
    }
}
