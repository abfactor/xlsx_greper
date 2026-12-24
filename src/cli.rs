use std::path::PathBuf;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(author, version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: XlsxCommand,
}

#[derive(Subcommand)]
pub enum XlsxCommand {
    Convert {
        file_from: PathBuf,
        sheet_name: String,
        file_to: PathBuf,
    },

    Grep {
        target_file: PathBuf,
        sheet_name: String,
        pattern: String,
    },
}
