use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(name = "ftk")]
#[command(about = "File toolkit", long_about = None, version)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    #[command(about = "Count lines in a file")]
    CountLines {
        input: PathBuf,
    },
    #[command(about = "Split a file into N parts by lines")]
    Split {
        input: PathBuf,
        #[arg(long, short = 'n')]
        parts: usize,
        #[arg(long)]
        out_dir: Option<PathBuf>,
        #[arg(long)]
        prefix: Option<String>,
        #[arg(long)]
        pad: Option<usize>,
        #[arg(long)]
        force: bool,
        #[arg(long)]
        dry_run: bool,
    },
    #[command(about = "Show help")] 
    Helper,
}
