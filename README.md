filetoolkit-rs

Rust file toolkit with line-based operations. This project is a Cargo workspace with a reusable library and a thin CLI (`ftk`).

Requirements
- Rust 1.85+ (edition 2024)
- Cargo

Installation
Build locally:

```
cargo build --release
```

Install the CLI binary:

```
cargo install --path crates/filetoolkit-cli
```

This makes the `ftk` executable available on your PATH.

Quick start
```
# General help
ftk --help

# Count lines
ftk count-lines ./data.txt

# Split into 3 parts to the out folder, with prefix and pad 3
ftk split ./data.txt -n 3 --out-dir ./out --prefix part --pad 3

# Split dry-run (shows destination and planned lines per file, does not write)
ftk split ./data.txt -n 3 --dry-run
```

You can also run without installing, via Cargo:
```
cargo run -p filetoolkit-cli -- --help
cargo run -p filetoolkit-cli -- count-lines ./data.txt
```

CLI commands
- `count-lines <input>`
  - Prints only the number of lines in the file.
  - Counts the last line even if it does not end with `\n`.

- `split <input> --parts <N> [--out-dir <dir>] [--prefix <p>] [--pad <n>] [--force] [--dry-run]`
  - Splits the input file into N parts, distributing lines as evenly as possible.
  - Output files: `<prefix>_001.txt`, `<prefix>_002.txt`, ... (padding configurable via `--pad`).
  - Defaults:
    - `out_dir`: current directory
    - `prefix`: derived from the input file stem
    - `pad`: computed from `parts`
  - `--dry-run`: does not write files; only prints the path and the number of lines per part.
  - `--force`: overwrite existing outputs.

- `helper`
  - Shows the CLI help (equivalent to `--help`).

Examples
```
# File with 10 lines
ftk count-lines ./sample.txt

# Split into 4 parts in the current directory, using prefix derived from the file
ftk split ./sample.txt -n 4

# Split into 2 parts with a custom prefix and padding 4
ftk split ./sample.txt -n 2 --prefix chunk --pad 4

# Simulate output (no files written)
ftk split ./sample.txt -n 5 --dry-run
```
