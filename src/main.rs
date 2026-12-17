// camel — Convert text between camelCase, snake_case, kebab-case, and PascalCase.
//
// Copyright (c) 2026 S-Tech Solutions — https://stech-sol.com
// SPDX-License-Identifier: MIT
// https://github.com/s-tech-labs/camel · https://labs.stech-sol.com/tools/camel

use std::env;
use std::fs;
use std::io::{self, IsTerminal, Read, Write};

const VERSION: &str = "0.1.1";
const DESCRIPTION: &str = "Convert text between camelCase, snake_case, kebab-case, and PascalCase.";

const HELP: &str = "\
Usage:
  camel --to <CASE> [<TEXT>...]
  camel --to <CASE> --file <FILE>
  <command> | camel --to <CASE>

Options:
  -t, --to <CASE>      Target case: camel, snake, kebab, pascal (required)
  -i, --input <TEXT>   Text to convert (same as a TEXT argument)
  -f, --file <FILE>    Input file, one item per line
  -h, --help           Show this help and exit
  -V, --version        Show version and licence and exit

Examples:
  camel --to camel 'hello_world'
  camel --to snake 'userName'
  camel --to kebab 'PascalCase'
  camel --to pascal 'kebab-case'
  camel -t snake -i 'helloWorld'
  camel -t kebab -f input.txt
  echo 'hello_world' | camel -t pascal

Notes:
  Each TEXT is converted and printed on its own line. With --file or stdin,
  every line of the input is converted separately. Put -- before text that
  starts with a dash.

Exit status:
  0  The text was converted
  1  An input file could not be read, or no input was given
  2  Usage error (bad option or argument)

Manual: https://labs.stech-sol.com/tools/camel
";

/// The --version banner, built from VERSION and DESCRIPTION so it cannot drift.
fn version_text() -> String {
    format!(
        "==> S-Tech Labs / camel v{VERSION} <==

  Description:  {DESCRIPTION}
  Repo:         https://github.com/s-tech-labs/camel
  License:      MIT
  Copyright:    (c) 2026 S-Tech Solutions — https://stech-sol.com

  Part of S-Tech Labs — https://labs.stech-sol.com
"
    )
}

fn help_text() -> String {
    format!("camel v{VERSION} — {DESCRIPTION}\n\n{HELP}")
}

/// Prints help or version text. A closed pipe (`camel --help | head`) is not an error.
fn print_stdout(text: &str) {
    let mut out = io::stdout().lock();
    let _ = out.write_all(text.as_bytes()).and_then(|_| out.flush());
}

/// Reports a usage error and exits with status 2.
fn usage_error(msg: &str) -> ! {
    eprintln!("camel: {msg}");
    eprintln!("Run 'camel --help' for usage.");
    std::process::exit(2);
}

#[derive(Debug, Clone, PartialEq)]
enum CaseType {
    Camel,
    Snake,
    Kebab,
    Pascal,
}

fn parse_case(s: &str) -> Result<CaseType, String> {
    match s.to_lowercase().as_str() {
        "camel" => Ok(CaseType::Camel),
        "snake" => Ok(CaseType::Snake),
        "kebab" => Ok(CaseType::Kebab),
        "pascal" => Ok(CaseType::Pascal),
        _ => Err(format!(
            "unknown case '{s}' (valid: camel, snake, kebab, pascal)"
        )),
    }
}

/// Where the text to convert comes from.
#[derive(Debug, PartialEq)]
enum Source {
    Text(String),
    File(String),
}

#[derive(Debug, PartialEq)]
enum Command {
    Help,
    Version,
    Convert {
        target: CaseType,
        sources: Vec<Source>,
    },
}

/// Parses the arguments that follow the program name.
fn parse_args(args: &[String]) -> Result<Command, String> {
    let mut target: Option<CaseType> = None;
    let mut sources = Vec::new();
    let mut only_positional = false;

    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        if only_positional || !arg.starts_with('-') || arg == "-" {
            sources.push(Source::Text(arg.to_string()));
            i += 1;
            continue;
        }
        let mut value = |what: &str| {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("option '{arg}' requires {what}"))
        };
        match arg {
            "-V" | "--version" => return Ok(Command::Version),
            "-h" | "--help" => return Ok(Command::Help),
            "-t" | "--to" => {
                target = Some(parse_case(&value(
                    "a value (camel, snake, kebab, pascal)",
                )?)?)
            }
            "-i" | "--input" => sources.push(Source::Text(value("a value")?)),
            "-f" | "--file" => sources.push(Source::File(value("a path")?)),
            "--" => only_positional = true,
            _ => return Err(format!("unknown option '{arg}'")),
        }
        i += 1;
    }

    let target = target.ok_or_else(|| {
        "missing required option '--to <CASE>' (camel, snake, kebab, pascal)".to_string()
    })?;
    Ok(Command::Convert { target, sources })
}

/// Splits an identifier or phrase into lowercase words.
///
/// Any character that is not a letter or digit separates words
/// (`_`, `-`, spaces, dots, ...). Case changes also start a new word:
/// `userName` -> user, name; `HTTPServer` -> http, server;
/// `version2Update` -> version2, update. Digits stay attached to the
/// word they follow, so `html5Parser` -> html5, parser.
fn to_words(input: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = input.chars().collect();

    for (idx, &c) in chars.iter().enumerate() {
        if !c.is_alphanumeric() {
            if !current.is_empty() {
                words.push(std::mem::take(&mut current));
            }
            continue;
        }
        if c.is_uppercase() && !current.is_empty() {
            let prev = chars[idx - 1];
            let next_is_lower = chars.get(idx + 1).is_some_and(|n| n.is_lowercase());
            // aB, 2B: a new word starts. ABc: the last capital starts a new word.
            let boundary =
                prev.is_lowercase() || prev.is_numeric() || (prev.is_uppercase() && next_is_lower);
            if boundary {
                words.push(std::mem::take(&mut current));
            }
        }
        current.extend(c.to_lowercase());
    }

    if !current.is_empty() {
        words.push(current);
    }
    words
}

fn capitalize(word: &str) -> String {
    let mut chars = word.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

fn to_camel(input: &str) -> String {
    let words = to_words(input);
    let mut result = String::new();
    for (i, word) in words.iter().enumerate() {
        if i == 0 {
            result.push_str(word);
        } else {
            result.push_str(&capitalize(word));
        }
    }
    result
}

fn to_snake(input: &str) -> String {
    to_words(input).join("_")
}

fn to_kebab(input: &str) -> String {
    to_words(input).join("-")
}

fn to_pascal(input: &str) -> String {
    to_words(input).iter().map(|w| capitalize(w)).collect()
}

fn convert(input: &str, target: &CaseType) -> String {
    match target {
        CaseType::Camel => to_camel(input),
        CaseType::Snake => to_snake(input),
        CaseType::Kebab => to_kebab(input),
        CaseType::Pascal => to_pascal(input),
    }
}

/// Converts every line of `text`; blank lines stay blank.
fn convert_lines(text: &str, target: &CaseType) -> Vec<String> {
    text.lines().map(|line| convert(line, target)).collect()
}

/// Reports a runtime error (unreadable or missing input) and exits with status 1.
fn fail(msg: &str) -> ! {
    eprintln!("camel: {msg}");
    std::process::exit(1);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let (target, sources) = match parse_args(&args) {
        Ok(Command::Help) => {
            print_stdout(&help_text());
            return;
        }
        Ok(Command::Version) => {
            print_stdout(&version_text());
            return;
        }
        Ok(Command::Convert { target, sources }) => (target, sources),
        Err(e) => usage_error(&e),
    };

    let mut output: Vec<String> = Vec::new();
    for source in &sources {
        match source {
            Source::Text(text) => output.extend(convert_lines(text, &target)),
            Source::File(path) => match fs::read_to_string(path) {
                Ok(content) => output.extend(convert_lines(&content, &target)),
                Err(e) => fail(&format!("cannot read file '{path}': {e}")),
            },
        }
    }

    if sources.is_empty() {
        let stdin = io::stdin();
        if stdin.is_terminal() {
            fail("no input provided. Pass TEXT, use --input or --file, or pipe text via stdin.");
        }
        let mut buf = String::new();
        if let Err(e) = stdin.lock().read_to_string(&mut buf) {
            fail(&format!("cannot read stdin: {e}"));
        }
        if buf.trim().is_empty() {
            fail("no input provided. Pass TEXT, use --input or --file, or pipe text via stdin.");
        }
        output.extend(convert_lines(&buf, &target));
    }

    let mut stdout = io::stdout().lock();
    for line in output {
        if writeln!(stdout, "{line}").is_err() {
            // Output closed early (e.g. piped into `head`).
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn version_constant_matches_manifest() {
        assert_eq!(VERSION, env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn website_examples() {
        assert_eq!(convert("hello_world", &CaseType::Camel), "helloWorld");
        assert_eq!(convert("userName", &CaseType::Snake), "user_name");
        assert_eq!(convert("PascalCase", &CaseType::Kebab), "pascal-case");
        assert_eq!(convert("kebab-case", &CaseType::Pascal), "KebabCase");
    }

    #[test]
    fn to_snake_and_kebab() {
        assert_eq!(to_snake("helloWorld"), "hello_world");
        assert_eq!(to_snake("hello-world"), "hello_world");
        assert_eq!(to_kebab("helloWorld"), "hello-world");
        assert_eq!(to_kebab("HelloWorld"), "hello-world");
    }

    #[test]
    fn to_camel_and_pascal() {
        assert_eq!(to_camel("hello_world"), "helloWorld");
        assert_eq!(to_camel("HelloWorld"), "helloWorld");
        assert_eq!(to_pascal("hello_world"), "HelloWorld");
        assert_eq!(to_pascal("hello_world_test"), "HelloWorldTest");
    }

    #[test]
    fn acronyms_split_sensibly() {
        assert_eq!(to_snake("HTTPServer"), "http_server");
        assert_eq!(to_snake("userID"), "user_id");
        assert_eq!(to_snake("XMLHttpRequest"), "xml_http_request");
        assert_eq!(to_camel("API_KEY"), "apiKey");
        assert_eq!(to_pascal("HTML"), "Html");
    }

    #[test]
    fn numbers_are_preserved() {
        assert_eq!(to_snake("version2Update"), "version2_update");
        assert_eq!(to_snake("html5Parser"), "html5_parser");
        assert_eq!(to_camel("utf_8_string"), "utf8String");
        assert_eq!(to_kebab("level42"), "level42");
    }

    #[test]
    fn spaces_and_punctuation_separate_words() {
        assert_eq!(to_snake("hello world"), "hello_world");
        assert_eq!(to_camel("  Some.config/value  "), "someConfigValue");
        assert_eq!(to_kebab("__private__name"), "private-name");
    }

    #[test]
    fn non_ascii_letters() {
        assert_eq!(to_snake("ÉcoleNormale"), "école_normale");
        assert_eq!(to_pascal("über_cool"), "ÜberCool");
    }

    #[test]
    fn empty_and_single_word_input() {
        for case in [
            CaseType::Camel,
            CaseType::Snake,
            CaseType::Kebab,
            CaseType::Pascal,
        ] {
            assert_eq!(convert("", &case), "");
            assert_eq!(convert("--__--", &case), "");
        }
        assert_eq!(to_camel("hello"), "hello");
        assert_eq!(to_pascal("hello"), "Hello");
    }

    #[test]
    fn mixed_separators() {
        assert_eq!(to_camel("hello_world-test_case"), "helloWorldTestCase");
        assert_eq!(to_snake("helloWorld-test"), "hello_world_test");
        assert_eq!(to_pascal("hello-world_test"), "HelloWorldTest");
    }

    #[test]
    fn already_in_target_case() {
        assert_eq!(to_snake("already_snake"), "already_snake");
        assert_eq!(to_kebab("already-kebab"), "already-kebab");
        assert_eq!(to_camel("alreadyCamel"), "alreadyCamel");
        assert_eq!(to_pascal("AlreadyPascal"), "AlreadyPascal");
    }

    #[test]
    fn multi_line_input_is_converted_per_line() {
        assert_eq!(
            convert_lines("first_name\nlastName\n\nzip-code\n", &CaseType::Pascal),
            vec!["FirstName", "LastName", "", "ZipCode"]
        );
    }

    #[test]
    fn parse_case_names() {
        assert_eq!(parse_case("camel").unwrap(), CaseType::Camel);
        assert_eq!(parse_case("snake").unwrap(), CaseType::Snake);
        assert_eq!(parse_case("KEBAB").unwrap(), CaseType::Kebab);
        assert_eq!(parse_case("Pascal").unwrap(), CaseType::Pascal);
        assert!(parse_case("invalid").is_err());
    }

    #[test]
    fn parse_every_flag() {
        assert_eq!(parse_args(&args(&["-V"])), Ok(Command::Version));
        assert_eq!(parse_args(&args(&["--version"])), Ok(Command::Version));
        assert_eq!(parse_args(&args(&["-h"])), Ok(Command::Help));
        assert_eq!(parse_args(&args(&["--help"])), Ok(Command::Help));
        assert_eq!(
            parse_args(&args(&[
                "--to", "snake", "--input", "aB", "--file", "in.txt", "cD"
            ])),
            Ok(Command::Convert {
                target: CaseType::Snake,
                sources: vec![
                    Source::Text("aB".into()),
                    Source::File("in.txt".into()),
                    Source::Text("cD".into()),
                ],
            })
        );
        assert_eq!(
            parse_args(&args(&["-t", "kebab", "-i", "x", "-f", "y"])),
            Ok(Command::Convert {
                target: CaseType::Kebab,
                sources: vec![Source::Text("x".into()), Source::File("y".into())],
            })
        );
        assert_eq!(
            parse_args(&args(&["-t", "snake", "--", "-leadingDash"])),
            Ok(Command::Convert {
                target: CaseType::Snake,
                sources: vec![Source::Text("-leadingDash".into())],
            })
        );
    }

    #[test]
    fn parse_errors() {
        for bad in [
            &["helloWorld"][..],
            &["--to"],
            &["--to", "upper", "x"],
            &["-t", "snake", "-i"],
            &["-t", "snake", "-f"],
            &["-t", "snake", "--bogus"],
        ] {
            assert!(parse_args(&args(bad)).is_err(), "{bad:?} should fail");
        }
    }
}
