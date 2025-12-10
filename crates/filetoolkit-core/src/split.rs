use crate::{count_lines, Error};
use std::fs::{create_dir_all, File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

fn digits(n: usize) -> usize {
    if n < 10 {
        1
    } else if n < 100 {
        2
    } else if n < 1_000 {
        3
    } else if n < 10_000 {
        4
    } else if n < 100_000 {
        5
    } else if n < 1_000_000 {
        6
    } else if n < 10_000_000 {
        7
    } else if n < 100_000_000 {
        8
    } else if n < 1_000_000_000 {
        9
    } else {
        10
    }
}

pub fn split_file_by_parts(
    input: impl AsRef<Path>,
    out_dir: impl AsRef<Path>,
    prefix: &str,
    pad: Option<usize>,
    parts: usize,
    force: bool,
    dry_run: bool,
) -> Result<Vec<(PathBuf, u64)>, Error> {
    if parts == 0 {
        return Err(Error::InvalidParts("parts must be >= 1".to_string()));
    }
    let input_path = input.as_ref();
    let out_dir = out_dir.as_ref();
    let total_lines = count_lines(input_path)? as u64;
    let mut per_part: Vec<u64> = Vec::with_capacity(parts);
    let base = total_lines / parts as u64;
    let rem = total_lines % parts as u64;
    for i in 0..parts {
        let extra = if (i as u64) < rem { 1 } else { 0 };
        per_part.push(base + extra);
    }
    let pad = pad.unwrap_or(digits(parts));
    create_dir_all(out_dir)?;
    let mut paths: Vec<PathBuf> = Vec::with_capacity(parts);
    for i in 0..parts {
        let filename = format!("{}_{:0pad$}.txt", prefix, i + 1, pad = pad);
        let path = out_dir.join(filename);
        if path.exists() && !force {
            return Err(Error::OutputExists(path));
        }
        paths.push(path);
    }
    if dry_run {
        let res = paths
            .into_iter()
            .zip(per_part.into_iter())
            .collect::<Vec<_>>();
        return Ok(res);
    }
    for p in &paths {
        if p.exists() && force {
            let _ = std::fs::remove_file(p);
        }
    }
    let file = File::open(input_path)?;
    let mut reader = BufReader::new(file);
    let mut buf = Vec::with_capacity(64 * 1024);
    let mut part_idx = 0usize;
    let mut remaining_in_part = per_part.get(0).copied().unwrap_or(0);
    let mut writers: Vec<BufWriter<File>> = Vec::with_capacity(parts);
    for i in 0..parts {
        let f = OpenOptions::new().create(true).write(true).truncate(true).open(&paths[i])?;
        writers.push(BufWriter::new(f));
    }
    loop {
        buf.clear();
        let n = reader.read_until(b'\n', &mut buf)?;
        if n == 0 {
            break;
        }
        if parts == 1 {
            writers[0].write_all(&buf)?;
            continue;
        }
        while remaining_in_part == 0 && part_idx + 1 < parts {
            part_idx += 1;
            remaining_in_part = per_part[part_idx];
        }
        if remaining_in_part == 0 {
            continue;
        }
        writers[part_idx].write_all(&buf)?;
        if remaining_in_part > 0 {
            remaining_in_part -= 1;
        }
    }
    for mut w in writers { w.flush()?; }
    let res = paths
        .into_iter()
        .zip(per_part.into_iter())
        .collect::<Vec<_>>();
    Ok(res)
}
