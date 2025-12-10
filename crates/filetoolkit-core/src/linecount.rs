use crate::Error;
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

pub fn count_lines<P: AsRef<Path>>(path: P) -> Result<u64, Error> {
    let file = File::open(path)?;
    let mut reader = BufReader::new(file);
    let mut buf = [0u8; 64 * 1024];
    let mut lines: u64 = 0;
    let mut saw_any = false;
    let mut last_byte = 0u8;
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        saw_any = true;
        for &b in &buf[..n] {
            if b == b'\n' {
                lines += 1;
            }
            last_byte = b;
        }
    }
    if saw_any && last_byte != b'\n' {
        lines += 1;
    }
    Ok(lines)
}
