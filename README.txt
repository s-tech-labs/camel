camel 0.1.1
Convert text between camelCase, snake_case, kebab-case, and PascalCase.

A text case converter that transforms strings between the four most common
programming naming conventions. Supports input from command line arguments or
files. Handles mixed-case input intelligently and preserves numbers. Essential
for code migrations between codebases with different naming conventions.

  Version:   0.1.1
  Language:  Rust
  Platform:  Linux x86-64 (static binary)
  Licence:   MIT
  Manual:    https://labs.stech-sol.com/tools/camel
  Source:    https://github.com/s-tech-labs/camel

FEATURES
  - Converts between camelCase, snake_case, kebab-case, PascalCase
  - Input from arguments, a file (one item per line) or stdin
  - Handles mixed-case and number-preserving conversion
  - Single binary, zero dependencies

INSTALL
  curl -LO https://labs.stech-sol.com/downloads/camel/0.1.1/camel_linux_amd64
  chmod +x camel_linux_amd64
  sudo mv camel_linux_amd64 /usr/local/bin/camel

  Check the download against the published SHA-256 checksums:
    curl -LO https://labs.stech-sol.com/downloads/camel/0.1.1/camel_0.1.1_checksums.txt
    sha256sum --check --ignore-missing camel_0.1.1_checksums.txt

USAGE
  camel v0.1.1 — Convert text between camelCase, snake_case, kebab-case, and PascalCase.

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

REQUIREMENTS
  - None for the binary. Building needs a stable Rust toolchain with Cargo.
  - Dependencies: Zero external dependencies — pure string manipulation

BUILD FROM SOURCE
  git clone https://github.com/s-tech-labs/camel.git
  cd camel
  cargo build --release --locked
  ./target/release/camel --version

TEST
  cargo test --locked

LICENCE
  MIT. Copyright (c) 2026 S-Tech Solutions. See LICENSE.

---
Part of S-Tech Labs (https://labs.stech-sol.com), the open source side of
S-Tech Solutions (https://stech-sol.com). For work bigger than a small tool,
Corporate IO (https://corporate-io.com) is S-Tech's custom software house.
