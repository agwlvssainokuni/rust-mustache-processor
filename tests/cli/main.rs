// Copyright 2026 agwlvssainokuni
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

//! `mustache`バイナリを実際に起動し、標準出力・標準エラー出力・終了コードを検証する。

#![cfg(feature = "cli")]

use std::process::{Command, Output};

fn mustache(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mustache"))
        .args(args)
        .output()
        .expect("failed to run mustache")
}

#[test]
fn version_prints_to_stdout_and_succeeds() {
    for option in ["-V", "--version"] {
        let output = mustache(&[option]);
        assert_eq!(output.status.code(), Some(0), "{option}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("mustache {}\n", env!("CARGO_PKG_VERSION")),
            "{option}"
        );
        assert!(output.stderr.is_empty(), "{option}");
    }
}

#[test]
fn help_prints_to_stdout_and_succeeds() {
    for option in ["-h", "--help"] {
        let output = mustache(&[option]);
        assert_eq!(output.status.code(), Some(0), "{option}");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            stdout.starts_with("A Mustache template renderer\n"),
            "{option}: {stdout}"
        );
        assert!(stdout.contains("Usage: mustache"), "{option}: {stdout}");
        assert!(output.stderr.is_empty(), "{option}");
    }
}

#[test]
fn argument_error_prints_to_stderr_and_fails() {
    let output = mustache(&["--unknown"]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.starts_with("mustache: error: "), "{stderr}");
}
