use blood_core::{BloodError, Interpreter};
use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    if let Err(error) = execute() {
        println!("Error: {error}");
    }
    ExitCode::SUCCESS
}

fn execute() -> Result<(), BloodError> {
    let mut interpreter = Interpreter::new();
    if let Some(path) = env::args().nth(1) {
        let source = fs::read_to_string(path)?;
        interpreter.execute_source(&source, &mut io::stdout().lock())
    } else {
        repl(&mut interpreter)
    }
}

fn repl(interpreter: &mut Interpreter) -> Result<(), BloodError> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    writeln!(stdout, "Raktic 1.0")?;
    writeln!(
        stdout,
        "Type # comments to keep notes; Ctrl+C or Ctrl+D to exit."
    )?;
    let mut buffer = String::new();

    loop {
        write!(stdout, "raktic> ")?;
        stdout.flush()?;
        let mut line = String::new();
        if stdin.lock().read_line(&mut line)? == 0 {
            writeln!(stdout)?;
            break;
        }
        buffer.push_str(&line);
        match interpreter.execute_source(&buffer, &mut stdout) {
            Ok(()) => buffer.clear(),
            Err(error) if error.is_incomplete() => continue,
            Err(error) => {
                writeln!(stdout, "Error: {error}")?;
                buffer.clear();
            }
        }
    }
    Ok(())
}
