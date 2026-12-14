mod graph;
#[cfg(unix)]
mod platform;

use std::error::Error;
use std::io::{self, Read, Write};
use std::process::ExitCode;

const USAGE: &str = "Usage: hpath [--help | --version]";

fn main() -> ExitCode {
    #[cfg(unix)]
    if let Err(error) = platform::init() {
        return diagnostic(&format!("setting SIGPIPE disposition: {error}"));
    }

    match run() {
        Ok(status) => ExitCode::from(status),
        Err(error) => diagnostic(&error.to_string()),
    }
}

fn diagnostic(message: &str) -> ExitCode {
    let _ = writeln!(io::stderr().lock(), "hpath: {message}");
    ExitCode::from(2)
}

fn run() -> Result<u8, Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let mut output = io::stdout().lock();
    if let Some(option) = args.next() {
        if args.next().is_some() {
            return Err(USAGE.into());
        }

        if option == "--help" {
            writeln!(
                output,
                "{USAGE}\nEnumerate directed Hamiltonian paths from vertex pairs on standard input."
            )?;
        } else if option == "--version" {
            writeln!(output, "hpath {}", env!("CARGO_PKG_VERSION"))?;
        } else {
            return Err(USAGE.into());
        }
        output.flush()?;
        return Ok(0);
    }

    let mut input = Vec::new();
    io::stdin()
        .lock()
        .read_to_end(&mut input)
        .map_err(|error| format!("reading standard input: {error}"))?;
    let graph = graph::Graph::parse(&input)?;
    let found = graph
        .write_paths(&mut output)
        .map_err(|error| format!("writing standard output: {error}"))?;
    Ok(if found { 0 } else { 1 })
}
