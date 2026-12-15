// SPDX-License-Identifier: GPL-3.0-or-later
//! CLI for the SigmaOS `yes` port — faithful to GNU coreutils yes:
//! permuting getopt_long with an empty optstring (only --help and
//! --version exist), operands joined by spaces, infinite output.
#![forbid(unsafe_code)]

use sigmaos_yes::{lc_messages_is_en, line_for, write_forever};
use std::env;
use std::ffi::OsString;
use std::io::{self, Write};
use std::os::unix::ffi::OsStrExt;
use std::process::ExitCode;

fn prog() -> Vec<u8> {
    env::args_os()
        .next()
        .map(|s| s.as_bytes().to_vec())
        .unwrap_or_else(|| b"yes".to_vec())
}

fn usage_full(p: &[u8], en_locale: bool) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"Usage: ");
    v.extend_from_slice(p);
    v.extend_from_slice(b" [STRING]...\n  or:  ");
    v.extend_from_slice(p);
    v.extend_from_slice(
        b" OPTION\nRepeatedly output a line with all specified STRING(s), or 'y'.\n\n      --help        display this help and exit\n      --version     output version information and exit\n\nGNU coreutils online help: <https://www.gnu.org/software/coreutils/>\n",
    );
    if !en_locale {
        v.extend_from_slice(
            b"Report any translation bugs to <https://translationproject.org/team/>\n",
        );
    }
    v.extend_from_slice(
        b"Full documentation <https://www.gnu.org/software/coreutils/yes>\nor available locally via: info '(coreutils) yes invocation'\n",
    );
    v
}

fn version() -> &'static str {
    "yes (GNU coreutils) 9.4\n\
Copyright (C) 2023 Free Software Foundation, Inc.\n\
License GPLv3+: GNU GPL version 3 or later <https://gnu.org/licenses/gpl.html>.\n\
This is free software: you are free to change and redistribute it.\n\
There is NO WARRANTY, to the extent permitted by law.\n\
\n\
Written by David MacKenzie.\n"
}

fn try_help(p: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(b"Try '");
    out.extend_from_slice(p);
    out.extend_from_slice(b" --help' for more information.\n");
    out
}

/// getopt_long error → diagnostic + Try line, exit 1 (usage(FAILURE)).
fn opt_error(p: &[u8], msg: &[u8]) -> ExitCode {
    let mut err = io::stderr().lock();
    let _ = err.write_all(p);
    let _ = err.write_all(b": ");
    let _ = err.write_all(msg);
    let _ = err.write_all(b"\n");
    let _ = err.write_all(&try_help(p));
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let p = prog();
    let args: Vec<OsString> = env::args_os().skip(1).collect();
    let args: Vec<Vec<u8>> = args.iter().map(|a| a.as_bytes().to_vec()).collect();

    // parse_gnu_standard_options_only: permuting getopt_long, empty
    // optstring, longopts {help, version}. Non-options are collected
    // as operands in order; options are processed wherever they
    // appear. Processing stops at "--".
    let mut operands: Vec<Vec<u8>> = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if a == b"--" {
            operands.extend(args[i + 1..].iter().cloned());
            break;
        }
        if a.len() >= 2 && a[0] == b'-' && a[1] == b'-' {
            // long option
            let rest = &a[2..];
            let eqpos = rest.iter().position(|&b| b == b'=');
            let name = match eqpos {
                Some(pos) => &rest[..pos],
                None => rest,
            };
            const NAMES: [&str; 2] = ["help", "version"];
            // exact match wins; otherwise unique-prefix match
            let chosen = if let Some(k) = NAMES.iter().position(|n| n.as_bytes() == name) {
                Some(k)
            } else {
                let m: Vec<usize> = NAMES
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| n.as_bytes().starts_with(name))
                    .map(|(i, _)| i)
                    .collect();
                if m.len() == 1 {
                    Some(m[0])
                } else if m.is_empty() {
                    None
                } else {
                    // ambiguous — glibc lists every candidate whose val
                    // differs; help/version have distinct vals.
                    let mut msg = Vec::new();
                    msg.extend_from_slice(b"option '--");
                    msg.extend_from_slice(rest);
                    msg.extend_from_slice(b"' is ambiguous; possibilities: ");
                    for (k, idx) in m.iter().enumerate() {
                        if k > 0 {
                            msg.push(b' ');
                        }
                        msg.extend_from_slice(b"'--");
                        msg.extend_from_slice(NAMES[*idx].as_bytes());
                        msg.push(b'\'');
                    }
                    return opt_error(&p, &msg);
                }
            };
            let k = match chosen {
                Some(k) => k,
                None => {
                    let mut msg = Vec::new();
                    msg.extend_from_slice(b"unrecognized option '--");
                    msg.extend_from_slice(rest);
                    msg.push(b'\'');
                    return opt_error(&p, &msg);
                }
            };
            if eqpos.is_some() {
                let mut msg = Vec::new();
                msg.extend_from_slice(b"option '--");
                msg.extend_from_slice(NAMES[k].as_bytes());
                msg.extend_from_slice(b"' doesn't allow an argument");
                return opt_error(&p, &msg);
            }
            if k == 0 {
                let mut out = io::stdout().lock();
                let _ = out.write_all(&usage_full(&p, lc_messages_is_en()));
                return ExitCode::SUCCESS;
            }
            let mut out = io::stdout().lock();
            let _ = out.write_all(version().as_bytes());
            return ExitCode::SUCCESS;
        }
        if a.len() >= 2 && a[0] == b'-' {
            // short-option cluster: empty optstring → first char invalid
            let mut msg = Vec::new();
            msg.extend_from_slice(b"invalid option -- '");
            msg.push(a[1]);
            msg.push(b'\'');
            return opt_error(&p, &msg);
        }
        // non-option operand (permuted to the end by getopt)
        operands.push(a.clone());
        i += 1;
    }

    let line = line_for(&operands);
    let stdout = io::stdout();
    let mut out = stdout.lock();
    match write_forever(&line, &mut out) {
        Ok(()) => ExitCode::SUCCESS, // unreachable
        Err(e) => {
            if e.kind() == io::ErrorKind::BrokenPipe {
                // SIGPIPE death in C; terminate quietly.
                std::process::exit(1);
            }
            let msg = e.to_string();
            let msg = msg.split(" (os error").next().unwrap_or(&msg);
            let mut err = io::stderr().lock();
            let _ = err.write_all(&p);
            let _ = err.write_all(b": standard output: ");
            let _ = err.write_all(msg.as_bytes());
            let _ = err.write_all(b"\n");
            ExitCode::FAILURE
        }
    }
}
