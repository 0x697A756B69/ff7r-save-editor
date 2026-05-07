//! Test CLI for `ff7r-save`: `dump`, `validate`, `roundtrip`, `diff` and `set-gil`. Only `set-gil` writes, and never to its source.

mod commands;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut out = std::io::stdout().lock();
    let mut err = std::io::stderr().lock();
    let code = commands::run(&args, &mut out, &mut err);
    ExitCode::from(code)
}
