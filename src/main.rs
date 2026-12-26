use std::env;
use std::fs;
use std::process::ExitCode;

use darkmatter::v02;
use darkmatter::{Diagnostic, RuntimeError, Span, compile_diagnostics, interpret};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LanguageVersion {
    V01,
    V02,
}

struct Invocation {
    command: String,
    path: String,
    version: LanguageVersion,
}

fn parse_invocation(args: &[String]) -> Result<Invocation, String> {
    let Some(command) = args.first() else {
        return Err("missing command".to_owned());
    };
    if !matches!(command.as_str(), "check" | "run") {
        return Err(format!("unknown command '{command}'"));
    }

    let (version, path_index) = if args.get(1).map(String::as_str) == Some("--language-version") {
        let version = args
            .get(2)
            .ok_or_else(|| "missing value after --language-version".to_owned())?;
        let version = match version.as_str() {
            "0.1" => LanguageVersion::V01,
            "0.2" => LanguageVersion::V02,
            _ => return Err(format!("unsupported language version '{version}'")),
        };
        (version, 3)
    } else {
        (LanguageVersion::V01, 1)
    };

    if args.len() != path_index + 1 {
        return Err("expected exactly one source file path after command/options".to_owned());
    }
    let path = args[path_index].clone();
    if path.starts_with("--") {
        return Err(format!("unexpected option '{path}'"));
    }

    Ok(Invocation {
        command: command.clone(),
        path,
        version,
    })
}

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

fn print_v02_runtime_error(path: &str, source: &str, error: &v02::RuntimeError) {
    let (line, column) = location(source, error.span.start);
    eprintln!(
        "{path}:{line}:{column}: runtime error[{}]: {}",
        error.code, error.message
    );
}

fn usage() {
    eprintln!("Darkmatter");
    eprintln!("Usage:");
    eprintln!("  dm check <file.dm>                         (defaults to language v0.1)");
    eprintln!("  dm run <file.dm>                           (defaults to language v0.1)");
    eprintln!("  dm check --language-version 0.1 <file.dm>");
    eprintln!("  dm run --language-version 0.1 <file.dm>");
    eprintln!("  dm check --language-version 0.2 <file.dm>");
    eprintln!("  dm run --language-version 0.2 <file.dm>");
}

fn run_v01(command: &str, path: &str, source: &str) -> ExitCode {
    let program = match compile_diagnostics(source) {
        Ok(program) => program,
        Err(diagnostics) => {
            for diagnostic in &diagnostics {
                print_diagnostic(path, source, diagnostic);
            }
            return ExitCode::FAILURE;
        }
    };

    match command {
        "check" => {
            println!("{path}: valid Darkmatter v0.1 program");
            ExitCode::SUCCESS
        }
        "run" => match interpret(&program) {
            Ok(value) => {
                println!("{value}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                print_runtime_error(path, source, &error);
                ExitCode::FAILURE
            }
        },
        _ => ExitCode::from(2),
    }
}

fn run_v02(command: &str, path: &str, source: &str) -> ExitCode {
    let program = match v02::compile(source) {
        Ok(program) => program,
        Err(diagnostics) => {
            for diagnostic in &diagnostics {
                print_diagnostic(path, source, diagnostic);
            }
            return ExitCode::FAILURE;
        }
    };

    match command {
        "check" => {
            println!("{path}: valid Darkmatter v0.2 program");
            ExitCode::SUCCESS
        }
        "run" => match v02::interpret(&program) {
            Ok(value) => {
                println!("{value}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                print_v02_runtime_error(path, source, &error);
                ExitCode::FAILURE
            }
        },
        _ => ExitCode::from(2),
    }
}

fn main() -> ExitCode {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let invocation = match parse_invocation(&args) {
        Ok(invocation) => invocation,
        Err(error) => {
            eprintln!("{error}");
            usage();
            return ExitCode::from(2);
        }
    };

    let source = match fs::read_to_string(&invocation.path) {
        Ok(source) => source,
        Err(error) => {
            eprintln!("could not read {}: {error}", invocation.path);
            return ExitCode::from(2);
        }
    };

    match invocation.version {
        LanguageVersion::V01 => run_v01(&invocation.command, &invocation.path, &source),
        LanguageVersion::V02 => run_v02(&invocation.command, &invocation.path, &source),
    }
}

#[cfg(test)]
mod tests {
    use super::{LanguageVersion, location, parse_invocation};

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| (*value).to_owned()).collect()
    }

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

    #[test]
    fn defaults_to_v01_without_changing_existing_invocations() {
        let invocation = parse_invocation(&args(&["run", "examples/hello.dm"])).unwrap();
        assert_eq!(invocation.version, LanguageVersion::V01);
        assert_eq!(invocation.path, "examples/hello.dm");
    }

    #[test]
    fn accepts_explicit_v01_and_v02_selection() {
        let v01 = parse_invocation(&args(&[
            "check",
            "--language-version",
            "0.1",
            "program.dm",
        ]))
        .unwrap();
        let v02 = parse_invocation(&args(&[
            "run",
            "--language-version",
            "0.2",
            "program.dm",
        ]))
        .unwrap();
        assert_eq!(v01.version, LanguageVersion::V01);
        assert_eq!(v02.version, LanguageVersion::V02);
    }

    #[test]
    fn rejects_missing_unknown_or_misplaced_version_options() {
        assert!(parse_invocation(&args(&["check", "--language-version"])).is_err());
        assert!(parse_invocation(&args(&["check", "--language-version", "0.3", "x.dm"])).is_err());
        assert!(parse_invocation(&args(&["check", "x.dm", "--language-version", "0.2"])).is_err());
        assert!(parse_invocation(&args(&["check", "--unknown", "x.dm"])).is_err());
    }

    #[test]
    fn rejects_unknown_commands_and_extra_paths() {
        assert!(parse_invocation(&args(&["build", "x.dm"])).is_err());
        assert!(parse_invocation(&args(&["run", "x.dm", "other.dm"])).is_err());
    }
}
