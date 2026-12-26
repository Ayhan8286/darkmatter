use std::env;
use std::fs;
use std::process::ExitCode;

use darkmatter::{Diagnostic, RuntimeError, Span, compile_diagnostics, interpret};

fn location(source: &str, offset: usize) -> (usize, usize) {
    let mut line = 1;
    let mut column = 1;
    let mut chars = source.char_indices().peekable();

    while let Some((index, ch)) = chars.next() {
        if index >= offset {
            break;
        }
        match ch {
            '\n' => {
                line += 1;
                column = 1;
            }
            '\r' if matches!(chars.peek(), Some((_, '\n'))) => {}
            _ => column += 1,
        }
    }
    (line, column)
}

fn print_diagnostic(path: &str, source: &str, diagnostic: &Diagnostic) {
    if let Some(Span { start, .. }) = diagnostic.span {
        let (line, column) = location(source, start);
        eprintln!(
            "{path}:{line}:{column}: error[{}]: {}",
            diagnostic.code, diagnostic.message
        );
    } else {
        eprintln!("{path}: error[{}]: {}", diagnostic.code, diagnostic.message);
    }
}

fn print_runtime_error(path: &str, source: &str, error: &RuntimeError) {
    let (line, column) = location(source, error.span.start);
    eprintln!(
        "{path}:{line}:{column}: runtime error[{}]: {}",
        error.code, error.message
    );
}

fn usage() {
    eprintln!("Darkmatter v0.1");
    eprintln!("Usage:");
    eprintln!("  dm check <file.dm>");
    eprintln!("  dm run <file.dm>");
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        usage();
        return ExitCode::from(2);
    };
    let Some(path) = args.next() else {
        usage();
        return ExitCode::from(2);
    };
    if args.next().is_some() || !matches!(command.as_str(), "check" | "run") {
        usage();
        return ExitCode::from(2);
    }

    let source = match fs::read_to_string(&path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("could not read {path}: {error}");
            return ExitCode::from(2);
        }
    };

    let program = match compile_diagnostics(&source) {
        Ok(program) => program,
        Err(diagnostics) => {
            for diagnostic in &diagnostics {
                print_diagnostic(&path, &source, diagnostic);
            }
            return ExitCode::FAILURE;
        }
    };

    match command.as_str() {
        "check" => {
            println!("{}: valid Darkmatter v0.1 program", path);
            ExitCode::SUCCESS
        }
        "run" => match interpret(&program) {
            Ok(value) => {
                println!("{value}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                print_runtime_error(&path, &source, &error);
                ExitCode::FAILURE
            }
        },
        _ => ExitCode::from(2),
    }
}

#[cfg(test)]
mod tests {
    use super::location;

    #[test]
    fn location_uses_one_based_line_and_column_numbers() {
        let source = "fn main() {\nreturn 42;\n}";
        let offset = source.find("return").unwrap();
        assert_eq!(location(source, offset), (2, 1));
    }

    #[test]
    fn location_counts_unicode_scalar_values_not_utf8_bytes() {
        let source = "fn main() {\n    évalue\n}";
        let offset = source.find("value").unwrap();
        assert_eq!(location(source, offset), (2, 6));
    }

    #[test]
    fn location_handles_crlf_and_counts_tab_as_one_column() {
        let source = "first\r\n\tsecond";
        let offset = source.find("second").unwrap();
        assert_eq!(location(source, offset), (2, 2));
    }
}
