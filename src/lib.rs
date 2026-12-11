//! yes — print STRING (default "y") followed by newline, forever.
#![forbid(unsafe_code)]

use std::io::{self, Write};

/// The line `yes` emits for the given arguments.
pub fn line(args: &[String]) -> String {
    if args.is_empty() {
        "y".to_string()
    } else {
        args.join(" ")
    }
}

/// Write `count` copies of `text\n` to `out` (bounded; for tests and reuse).
pub fn emit(text: &str, out: &mut dyn Write, count: u64) -> io::Result<u64> {
    let mut buf = Vec::with_capacity(text.len() + 1);
    buf.extend_from_slice(text.as_bytes());
    buf.push(b'\n');
    for _ in 0..count {
        out.write_all(&buf)?;
    }
    out.flush()?;
    Ok(count)
}

/// Write `line` repeatedly until a write fails. Returns lines written.
/// Broken pipe is treated as clean termination.
pub fn run(args: &[String], out: &mut dyn Write) -> io::Result<u64> {
    let text = line(args);
    let mut buf = Vec::with_capacity(text.len() + 1);
    buf.extend_from_slice(text.as_bytes());
    buf.push(b'\n');
    let mut count = 0u64;
    loop {
        match out.write_all(&buf).and_then(|_| out.flush()) {
            Ok(()) => count += 1,
            Err(e) if e.kind() == io::ErrorKind::BrokenPipe => return Ok(count),
            Err(e) => return Err(e),
        }
    }
}
