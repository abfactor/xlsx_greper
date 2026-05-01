use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(author, version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: XslxCommand,
}

#[derive(Subcommand)]
pub enum XslxCommand {
    Convert {
        file_from: String,
        sheet_name: String,
        file_to: String,
    },

    Grep {
        target_file: String,
        sheet_name: String,
        pattern: String,
    },
}
