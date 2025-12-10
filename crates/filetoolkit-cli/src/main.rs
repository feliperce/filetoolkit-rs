mod cli;
mod commands;

use anyhow::Result;
use clap::{Parser, CommandFactory};
use cli::{Cli, Commands};
use commands::count_lines as count_cmd;
use commands::split as split_cmd;

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::CountLines { input } => count_cmd::run(input)?,
        Commands::Split { input, parts, out_dir, prefix, pad, force, dry_run } => {
            let args = split_cmd::SplitArgs { input, parts, out_dir, prefix, pad, force, dry_run };
            split_cmd::run(args)?
        }
        Commands::Helper => {
            let mut cmd = Cli::command();
            let _ = cmd.print_help();
            println!();
        }
    }
    Ok(())
}
