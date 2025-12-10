use anyhow::Result;
use std::env;
use std::path::PathBuf;

pub struct SplitArgs {
    pub input: PathBuf,
    pub parts: usize,
    pub out_dir: Option<PathBuf>,
    pub prefix: Option<String>,
    pub pad: Option<usize>,
    pub force: bool,
    pub dry_run: bool,
}

pub fn run(args: SplitArgs) -> Result<()> {
    let input = args.input;
    let parts = args.parts;
    let out_dir = args
        .out_dir
        .unwrap_or_else(|| env::current_dir().unwrap());
    let prefix = match args.prefix {
        Some(p) => p,
        None => input
            .file_stem()
            .and_then(|s| s.to_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| String::from("part")),
    };
    let res = filetoolkit_core::split_file_by_parts(
        &input,
        &out_dir,
        &prefix,
        args.pad,
        parts,
        args.force,
        args.dry_run,
    )?;
    for (path, lines) in res {
        if args.dry_run {
            println!("{}\t{}", path.display(), lines);
        } else {
            println!("{}", path.display());
        }
    }
    Ok(())
}
