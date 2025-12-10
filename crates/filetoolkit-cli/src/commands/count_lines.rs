use anyhow::Result;
use std::path::PathBuf;

pub fn run(input: PathBuf) -> Result<()> {
    let lines = filetoolkit_core::count_lines(input)?;
    println!("{}", lines);
    Ok(())
}
