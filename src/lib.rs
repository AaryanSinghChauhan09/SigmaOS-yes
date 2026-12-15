// SPDX-License-Identifier: GPL-3.0-or-later
//! Faithful port of the yes(1) core: operand joining and the
//! locale-dependent --help ancillary block.
#![warn(missing_docs)]

/// Build the repeated output line: operands joined by single spaces
/// plus a trailing newline. With no operands GNU repeats "y".
pub fn line_for(operands: &[Vec<u8>]) -> Vec<u8> {
    let mut line = Vec::new();
    if operands.is_empty() {
        line.extend_from_slice(b"y\n");
        return line;
    }
    for (i, op) in operands.iter().enumerate() {
        if i > 0 {
            line.push(b' ');
        }
        line.extend_from_slice(op);
    }
    line.push(b'\n');
    line
}

/// Repeatedly write `line` to `out` until a write error. The line is
/// tiled into ~8 KiB chunks (like GNU's full_write buffer) so each
/// syscall carries many lines. Returns the failing io::Error; Ok(())
/// is unreachable in practice since the loop only ends on error.
pub fn write_forever<W: std::io::Write>(line: &[u8], out: &mut W) -> std::io::Result<()> {
    // Tile whole copies only — the chunk must stay a multiple of the
    // line length so output never splits a line.
    let reps = if line.len() <= 8192 {
        8192 / line.len()
    } else {
        1
    };
    let mut chunk = Vec::with_capacity(line.len() * reps);
    for _ in 0..reps {
        chunk.extend_from_slice(line);
    }
    loop {
        out.write_all(&chunk)?;
    }
}

/// Mirrors gnulib `emit_ancillary_info`: returns true when the
/// effective LC_MESSAGES locale name starts with "en_" (English
/// locales suppress the --help translation-bugs line). Applies
/// `setlocale(LC_ALL, "")` first, like `initialize_main`.
pub fn lc_messages_is_en() -> bool {
    // SAFETY: setlocale with valid category and ""/NULL pointers is
    // always safe; the returned pointer is a static C string.
    unsafe {
        libc::setlocale(libc::LC_ALL, b"\0".as_ptr().cast());
        let p = libc::setlocale(libc::LC_MESSAGES, std::ptr::null());
        if p.is_null() {
            return false;
        }
        std::ffi::CStr::from_ptr(p).to_bytes().starts_with(b"en_")
    }
}
