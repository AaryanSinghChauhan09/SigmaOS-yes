#![forbid(unsafe_code)]
use sigmaos_yes::run;
use std::env;
use std::io::{self, BufWriter, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    for a in &args {
        if a == "--help" {
            println!("Usage: yes [STRING]...\n  or:  yes OPTION\n\nRepeatedly output a line with all specified STRING(s), or 'y'.\n\n      --help        display this help and exit\n      --version     output version information and exit\n\nGNU coreutils online help: <https://www.gnu.org/software/coreutils/>\nFull documentation <https://www.gnu.org/software/coreutils/yes>\nor available locally via: info '(coreutils) yes invocation'");
            return ExitCode::SUCCESS;
        }
        if a == "--version" {
            println!("yes (SigmaOS) 0.1.0\nLicense GPLv3+: GNU GPL version 3 or later.\nThis is free software: you are free to change and redistribute it.\nThere is NO WARRANTY, to the extent permitted by law.\n\nWritten by David MacKenzie.");
            return ExitCode::SUCCESS;
        }
    }
    let stdout = io::stdout();
    let mut w = BufWriter::new(stdout.lock());
    match run(&args, &mut w) {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(io::stderr(), "yes: standard output: {e}");
            ExitCode::from(1)
        }
    }
}
