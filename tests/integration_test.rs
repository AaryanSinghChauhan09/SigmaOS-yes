// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for the SigmaOS `yes` port.

use pretty_assertions::assert_eq;
use sigmaos_yes::{lc_messages_is_en, line_for, write_forever};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::process::Command;

/// Run our yes with a bounded capture: spawn, read at most `limit`
/// bytes, then kill. Used because yes never terminates on its own.
fn our_yes_prefix(args: &[&[u8]], limit: usize) -> Vec<u8> {
    use std::io::Read;
    use std::process::Stdio;
    let mut c = Command::new(env!("CARGO_BIN_EXE_yes"));
    c.arg0("yes");
    c.env_clear();
    for a in args {
        c.arg(OsStr::from_bytes(a));
    }
    c.stdout(Stdio::piped());
    let mut child = c.spawn().unwrap();
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    let mut out = child.stdout.take().unwrap();
    while buf.len() < limit {
        match out.read(&mut tmp) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let take = n.min(limit - buf.len());
                buf.extend_from_slice(&tmp[..take]);
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    buf
}

fn gnu_yes_prefix(args: &[&[u8]], limit: usize) -> Vec<u8> {
    use std::io::Read;
    use std::process::Stdio;
    let mut c = Command::new("yes");
    c.arg0("yes");
    c.env_clear();
    for a in args {
        c.arg(OsStr::from_bytes(a));
    }
    c.stdout(Stdio::piped());
    let mut child = c.spawn().unwrap();
    let mut buf = Vec::new();
    let mut tmp = [0u8; 4096];
    let mut out = child.stdout.take().unwrap();
    while buf.len() < limit {
        match out.read(&mut tmp) {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let take = n.min(limit - buf.len());
                buf.extend_from_slice(&tmp[..take]);
            }
        }
    }
    let _ = child.kill();
    let _ = child.wait();
    buf
}

#[test]
fn line_for_defaults_and_joins() {
    assert_eq!(line_for(&[]), b"y\n");
    assert_eq!(line_for(&[b"hello".to_vec()]), b"hello\n");
    assert_eq!(
        line_for(&[b"hello".to_vec(), b"world".to_vec()]),
        b"hello world\n"
    );
    // Empty operands still produce a (space-containing) line.
    assert_eq!(line_for(&[b"".to_vec(), b"".to_vec()]), b" \n");
    assert_eq!(line_for(&[b"".to_vec()]), b"\n");
}

#[test]
fn write_forever_errors_on_closed_sink() {
    // A sink that always fails must surface the error immediately.
    struct Fail;
    impl std::io::Write for Fail {
        fn write(&mut self, _b: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("boom"))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut f = Fail;
    assert!(write_forever(b"y\n", &mut f).is_err());
}

#[test]
fn write_forever_tiles_whole_lines() {
    // Fill a sink that accepts exactly one chunk then errors.
    struct Once<'a> {
        buf: &'a mut Vec<u8>,
        done: bool,
    }
    impl<'a> std::io::Write for Once<'a> {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            if self.done {
                return Err(std::io::Error::other("stop"));
            }
            self.done = true;
            self.buf.extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut buf = Vec::new();
    {
        let mut w = Once {
            buf: &mut buf,
            done: false,
        };
        let _ = write_forever(b"ab\n", &mut w);
    }
    // Chunk must be a whole number of "ab\n" lines.
    assert_eq!(buf.len() % 3, 0);
    assert!(buf.starts_with(b"ab\nab\n"));
    assert!(buf.len() >= 8190);
}

#[test]
fn lc_messages_detection_runs() {
    let _ = lc_messages_is_en();
}

#[test]
fn gnu_parity_output_prefixes() {
    let cases: Vec<Vec<&[u8]>> = vec![
        vec![],
        vec![b"hello"],
        vec![b"a", b"b", b"c"],
        vec![b""],
        vec![b"", b""],
        vec![b"--", b"-x"],
        vec![b"foo", b"--", b"bar"],
        vec![b"\xff\xfe", b"ok"],
    ];
    for args in cases {
        let g = gnu_yes_prefix(&args, 300);
        let m = our_yes_prefix(&args, 300);
        assert_eq!(g, m, "args: {:?}", args);
    }
}

#[test]
fn gnu_parity_option_errors() {
    // These terminate immediately — capture full output.
    let cases: Vec<Vec<&[u8]>> = vec![
        vec![b"--help"],
        vec![b"--version"],
        vec![b"--he"],
        vec![b"--v"],
        vec![b"--=x"],
        vec![b"--bogus"],
        vec![b"--bogus=x"],
        vec![b"--help=x"],
        vec![b"-x"],
        vec![b"-h"],
        vec![b"foo", b"--version"],
        vec![b"foo", b"bar", b"--help"],
        vec![b"-", b"--help"],
    ];
    for args in cases {
        let g = Command::new("yes")
            .arg0("yes")
            .env_clear()
            .args(args.iter().map(|a| OsStr::from_bytes(a)))
            .output()
            .unwrap();
        let m = Command::new(env!("CARGO_BIN_EXE_yes"))
            .arg0("yes")
            .env_clear()
            .args(args.iter().map(|a| OsStr::from_bytes(a)))
            .output()
            .unwrap();
        assert_eq!(
            (g.status.code(), g.stdout.clone(), g.stderr.clone()),
            (m.status.code(), m.stdout.clone(), m.stderr.clone()),
            "args: {:?}",
            args.iter()
                .map(|a| String::from_utf8_lossy(a))
                .collect::<Vec<_>>()
        );
    }
}
