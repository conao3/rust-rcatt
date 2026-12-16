use std::env;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, Write};
use std::process::ExitCode;

const HELP: &str = "\
Usage: rcatt [--] [FILE ...]
       rcatt -h | --help
       rcatt -V | --version

Copy files to standard output in the given order.
With no files, or when FILE is -, copy standard input.
Use -- before a file name that starts with a dash.
";

const VERSION: &str = concat!(env!("CARGO_PKG_NAME"), " ", env!("CARGO_PKG_VERSION"), "\n");

enum Command {
    Copy(Vec<OsString>),
    Print(&'static str),
}

fn parse_args(args: impl IntoIterator<Item = OsString>) -> Result<Command, String> {
    let mut operands_only = false;
    let mut inputs = Vec::new();

    for arg in args {
        if !operands_only {
            if arg == "--" {
                operands_only = true;
                continue;
            }
            if arg == "-h" || arg == "--help" {
                return Ok(Command::Print(HELP));
            }
            if arg == "-V" || arg == "--version" {
                return Ok(Command::Print(VERSION));
            }
            if arg != "-" && arg.as_encoded_bytes().starts_with(b"-") {
                return Err(format!("unknown option {arg:?}; see --help"));
            }
        }
        inputs.push(arg);
    }

    if inputs.is_empty() {
        inputs.push(OsString::from("-"));
    }
    Ok(Command::Copy(inputs))
}

fn run(command: Command, stdout: &mut impl Write) -> Result<(), String> {
    let result = match command {
        Command::Copy(inputs) => {
            for input in inputs {
                let result = if input == "-" {
                    io::copy(&mut io::stdin().lock(), stdout)
                } else {
                    let mut file = File::open(&input)
                        .map_err(|err| format!("cannot open {input:?}: {err}"))?;
                    io::copy(&mut file, stdout)
                };

                match result {
                    Ok(_) => {}
                    Err(err) if err.kind() == io::ErrorKind::BrokenPipe => return Ok(()),
                    Err(err) if input == "-" => {
                        return Err(format!(
                            "cannot copy standard input to standard output: {err}"
                        ));
                    }
                    Err(err) => {
                        return Err(format!("cannot copy {input:?} to standard output: {err}"))
                    }
                }
            }
            stdout.flush()
        }
        Command::Print(text) => stdout
            .write_all(text.as_bytes())
            .and_then(|()| stdout.flush()),
    };

    match result {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(err) => Err(format!("cannot write standard output: {err}")),
    }
}

fn fail(message: &str, status: ExitCode) -> ExitCode {
    let _ = writeln!(io::stderr().lock(), "rcatt: {message}");
    status
}

fn main() -> ExitCode {
    let command = match parse_args(env::args_os().skip(1)) {
        Ok(command) => command,
        Err(err) => return fail(&err, ExitCode::from(2)),
    };
    match run(command, &mut io::stdout().lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => fail(&err, ExitCode::FAILURE),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FailingWriter {
        write_error: Option<io::ErrorKind>,
        flush_error: Option<io::ErrorKind>,
    }

    impl Write for FailingWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            match self.write_error {
                Some(kind) => Err(kind.into()),
                None => Ok(buf.len()),
            }
        }

        fn flush(&mut self) -> io::Result<()> {
            match self.flush_error {
                Some(kind) => Err(kind.into()),
                None => Ok(()),
            }
        }
    }

    #[test]
    fn reports_a_stdout_write_error() {
        let mut writer = FailingWriter {
            write_error: Some(io::ErrorKind::PermissionDenied),
            flush_error: None,
        };
        assert!(run(Command::Print(HELP), &mut writer)
            .unwrap_err()
            .starts_with("cannot write standard output:"));
    }

    #[test]
    fn reports_a_stdout_flush_error() {
        let mut writer = FailingWriter {
            write_error: None,
            flush_error: Some(io::ErrorKind::PermissionDenied),
        };
        assert!(run(Command::Copy(Vec::new()), &mut writer)
            .unwrap_err()
            .starts_with("cannot write standard output:"));
    }

    #[test]
    fn a_broken_pipe_during_flush_is_not_an_error() {
        let mut writer = FailingWriter {
            write_error: None,
            flush_error: Some(io::ErrorKind::BrokenPipe),
        };
        assert!(run(Command::Copy(Vec::new()), &mut writer).is_ok());
    }
}
