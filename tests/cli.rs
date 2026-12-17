// Tests for camel: every website example and flag, help, version and exit status, end to end.
//
// Copyright (c) 2026 S-Tech Solutions — https://stech-sol.com
// SPDX-License-Identifier: MIT

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};

const DESCRIPTION: &str = "Convert text between camelCase, snake_case, kebab-case, and PascalCase.";

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let n = COUNTER.fetch_add(1, Ordering::SeqCst);
        let path = std::env::temp_dir().join(format!("camel-test-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir(&path).unwrap();
        TempDir(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn camel(args: &[&str]) -> Output {
    camel_with_stdin(args, "")
}

fn camel_with_stdin(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_camel"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("run camel");
    // The process may exit without reading stdin.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().expect("wait for camel")
}

fn stdout(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).into_owned()
}

#[test]
fn website_examples() {
    let cases = [
        (["--to", "camel", "hello_world"], "helloWorld\n"),
        (["--to", "snake", "userName"], "user_name\n"),
        (["--to", "kebab", "PascalCase"], "pascal-case\n"),
        (["--to", "pascal", "kebab-case"], "KebabCase\n"),
    ];
    for (args, expected) in cases {
        let out = camel(&args);
        assert!(out.status.success(), "{args:?}");
        assert_eq!(stdout(&out), expected, "{args:?}");
    }
}

#[test]
fn input_flag() {
    // camel -t snake -i "helloWorld"
    assert_eq!(
        stdout(&camel(&["-t", "snake", "-i", "helloWorld"])),
        "hello_world\n"
    );
    assert_eq!(
        stdout(&camel(&["--to", "kebab", "--input", "helloWorld"])),
        "hello-world\n"
    );
}

#[test]
fn several_values_one_per_line() {
    let out = camel(&["-t", "snake", "firstName", "lastName"]);
    assert_eq!(stdout(&out), "first_name\nlast_name\n");
}

#[test]
fn file_flag_converts_each_line() {
    // camel -t kebab -f input.txt
    let dir = TempDir::new();
    let input = dir.0.join("input.txt");
    fs::write(&input, "userName\nHTTPServer\n\nmax_retry_count\n").unwrap();
    let path = input.to_str().unwrap();

    let out = camel(&["-t", "kebab", "-f", path]);
    assert!(out.status.success());
    assert_eq!(stdout(&out), "user-name\nhttp-server\n\nmax-retry-count\n");

    let out = camel(&["--to", "camel", "--file", path]);
    assert_eq!(stdout(&out), "userName\nhttpServer\n\nmaxRetryCount\n");
}

#[test]
fn stdin_is_used_when_no_text_is_given() {
    // echo "hello_world" | camel -t pascal
    let out = camel_with_stdin(&["-t", "pascal"], "hello_world\n");
    assert!(out.status.success());
    assert_eq!(stdout(&out), "HelloWorld\n");
}

#[test]
fn version_flag_prints_the_banner() {
    let expected = format!(
        "==> S-Tech Labs / camel v{} <==

  Description:  {DESCRIPTION}
  Repo:         https://github.com/s-tech-labs/camel
  License:      MIT
  Copyright:    (c) 2026 S-Tech Solutions — https://stech-sol.com

  Part of S-Tech Labs — https://labs.stech-sol.com
",
        env!("CARGO_PKG_VERSION")
    );
    for flag in ["--version", "-V"] {
        let out = camel(&[flag]);
        assert_eq!(out.status.code(), Some(0));
        assert_eq!(stdout(&out), expected);
        assert_eq!(stderr(&out), "");
    }
}

#[test]
fn help_flag_documents_every_option() {
    let out = camel(&["--help"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&camel(&["-h"])), stdout(&out));
    let text = stdout(&out);

    let title = format!("camel v{} — {DESCRIPTION}\n\n", env!("CARGO_PKG_VERSION"));
    assert!(text.starts_with(&title), "{text}");
    for option in [
        "-t, --to <CASE>",
        "-i, --input <TEXT>",
        "-f, --file <FILE>",
        "-h, --help",
        "-V, --version",
    ] {
        assert!(
            text.contains(&format!("\n  {option}  ")),
            "help is missing {option}"
        );
    }
    for example in [
        "camel --to camel 'hello_world'",
        "camel --to snake 'userName'",
        "camel --to kebab 'PascalCase'",
        "camel --to pascal 'kebab-case'",
    ] {
        assert!(
            text.contains(&format!("\n  {example}\n")),
            "help is missing {example}"
        );
    }

    // Sections appear once each, in the house order.
    let mut from = 0;
    for heading in [
        "\nUsage:\n",
        "\nOptions:\n",
        "\nExamples:\n",
        "\nExit status:\n",
    ] {
        assert_eq!(text.matches(heading).count(), 1, "{heading:?}");
        let at = text.find(heading).unwrap();
        assert!(at > from, "{heading:?} is out of order");
        from = at;
    }
    assert!(text.contains("\n  2  Usage error (bad option or argument)\n"));
    assert!(text.ends_with("\n\nManual: https://labs.stech-sol.com/tools/camel\n"));
    for line in text.lines().skip(1) {
        assert!(line.chars().count() <= 80, "line too long: {line}");
    }
}

#[test]
fn unknown_option_is_a_usage_error() {
    let out = camel(&["--to", "snake", "--bogus"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(stdout(&out), "");
    assert_eq!(
        stderr(&out),
        "camel: unknown option '--bogus'\nRun 'camel --help' for usage.\n"
    );
}

#[test]
fn usage_errors_exit_with_2() {
    for (args, message) in [
        (
            &["hello_world"][..],
            "camel: missing required option '--to <CASE>'",
        ),
        (&["--to", "upper", "x"][..], "camel: unknown case 'upper'"),
        (&["--to"][..], "camel: option '--to' requires a value"),
        (
            &["-t", "snake", "-f"][..],
            "camel: option '-f' requires a path",
        ),
    ] {
        let out = camel(args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        let err = stderr(&out);
        assert!(err.starts_with(message), "{args:?}: {err}");
        assert!(
            err.ends_with("\nRun 'camel --help' for usage.\n"),
            "{args:?}: {err}"
        );
    }
}

#[test]
fn input_errors_exit_with_1() {
    let dir = TempDir::new();
    let missing = dir.0.join("missing.txt");
    let out = camel(&["--to", "snake", "--file", missing.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).starts_with("camel: cannot read file"));

    // No TEXT, no --file and nothing on stdin.
    let out = camel(&["--to", "snake"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(stderr(&out).starts_with("camel: no input provided"));
}
