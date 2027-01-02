// SPDX-FileCopyrightText: 2027 Daniel Morris <daniel@honestempire.com>
// SPDX-License-Identifier: MIT

use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn execute(input: &str, variables: &[(&str, &str)]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_envpipe"))
        .env_clear()
        .envs(variables.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn run(input: &str, variables: &[(&str, &str)]) -> (String, String) {
    let output = execute(input, variables);
    assert!(output.status.success());
    (
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    )
}

#[test]
fn applies_filters_in_order_and_preserves_line_endings() {
    let (out, err) = run(
        "${NAME}\r\n${ NAME | trim() | uppercase }${NAME|trim|lowercase()}",
        &[("NAME", " Rust ")],
    );
    assert_eq!(out, " Rust \r\nRUSTrust");
    assert!(err.is_empty());
}

#[test]
fn defaults_only_when_missing_or_empty_at_that_point_in_the_chain() {
    let (out, err) = run(
        "${EMPTY|default(80)} ${BLANK|trim|default(80)} \
         ${MISSING|trim|default(80)} ${PORT|default(80)}",
        &[("EMPTY", ""), ("BLANK", "  "), ("PORT", "8080")],
    );
    assert_eq!(out, "80 80 80 8080");
    assert!(err.is_empty());
}

#[test]
fn warns_only_for_unresolved_variables() {
    let (out, err) = run("${EMPTY}:${PORT|trim}", &[("EMPTY", "")]);
    assert_eq!(out, ":${PORT|trim}");
    assert_eq!(err, "Warning: Environment variable PORT not found.\n");
}

#[test]
fn treats_delimiters_inside_defaults_as_data() {
    let (out, err) = run(
        r#"${CONFIG|default({"a":f()})} ${LABEL|default("a|b) }")|uppercase}"#,
        &[],
    );
    assert_eq!(out, r#"{"a":f()} A|B) }"#);
    assert!(err.is_empty());
}

#[test]
fn expands_only_unescaped_placeholders_in_the_original_input() {
    let (out, err) = run(
        "$${HOME} ${REF} ${HOME} $${MISSING|default(0)} $$ $HOME",
        &[("HOME", "/home"), ("REF", "${HOME}")],
    );
    assert_eq!(out, "${HOME} ${HOME} /home ${MISSING|default(0)} $$ $HOME");
    assert!(err.is_empty());
}

#[test]
fn leaves_malformed_placeholders_alone() {
    let input = "${} ${NAME\n$${NAME\n${NAME|default(x)foo}\n${NAME|default(x}";
    let (out, err) = run(input, &[("NAME", "ok")]);
    assert_eq!(out, input);
    assert!(err.is_empty());
}

#[test]
fn prints_version_without_waiting_for_input() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_envpipe"))
        .arg("--version")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let _stdin = child.stdin.take();
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success());
    assert_eq!(
        String::from_utf8(output.stdout).unwrap(),
        concat!("envpipe ", env!("CARGO_PKG_VERSION"), "\n"),
    );
}

#[test]
fn required_fails_when_missing_or_empty_at_that_point_in_the_chain() {
    for (input, expected) in [
        (
            "${MISSING|required}",
            "MISSING: required but missing or empty",
        ),
        (
            "${BLANK|trim|required()}",
            "BLANK: required but missing or empty",
        ),
        (
            r#"${MISSING|required("set this in CI")}"#,
            "MISSING: set this in CI",
        ),
        (
            "${MISSING|required|default(x)}",
            "MISSING: required but missing or empty",
        ),
    ] {
        let output = execute(input, &[("BLANK", "  ")]);
        assert_eq!(output.status.code(), Some(1), "{input}");
        assert!(output.stdout.is_empty(), "{input}");
        assert_eq!(
            String::from_utf8(output.stderr).unwrap(),
            format!("envpipe: {expected}\n"),
        );
    }
}

#[test]
fn prints_nothing_when_a_later_line_fails() {
    let output = execute("kind: Secret\ndata:\n  key: ${KEY|required}\n", &[]);
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
}

#[test]
fn required_passes_through_present_defaulted_and_escaped_values() {
    let (out, err) = run(
        "${NAME|required|uppercase} ${MISSING|default(x)|required} \
         $${MISSING|required}",
        &[("NAME", "ok")],
    );
    assert_eq!(out, "OK x ${MISSING|required}");
    assert!(err.is_empty());
}

#[test]
fn rejects_unknown_filters_unless_escaped() {
    for (input, expected) in [
        ("${NAME|upercase}", "NAME: unknown filter \"upercase\""),
        (
            "${MISSING| requird(x) }",
            "MISSING: unknown filter \"requird\"",
        ),
        ("${NAME|}", "NAME: unknown filter \"\""),
    ] {
        let output = execute(input, &[("NAME", "ok")]);
        assert_eq!(output.status.code(), Some(1), "{input}");
        assert!(output.stdout.is_empty(), "{input}");
        assert_eq!(
            String::from_utf8(output.stderr).unwrap(),
            format!("envpipe: {expected}\n"),
        );
    }

    let (out, err) = run("$${NAME|upercase}", &[("NAME", "ok")]);
    assert_eq!(out, "${NAME|upercase}");
    assert!(err.is_empty());
}

#[test]
fn base64_encodes_with_padding_and_the_standard_alphabet() {
    for (value, expected) in [
        ("", ""),
        ("f", "Zg=="),
        ("fo", "Zm8="),
        ("foo", "Zm9v"),
        ("??>???", "Pz8+Pz8/"),
        ("h\u{e9}\n", "aMOpCg=="),
    ] {
        let (out, err) = run("${VALUE|base64}", &[("VALUE", value)]);
        assert_eq!(out, expected, "{value:?}");
        assert!(err.is_empty());
    }
}

#[test]
fn base64_encodes_defaults_but_not_missing_variables() {
    let (out, err) = run("${A|default(foo)|base64} ${B|base64}", &[]);
    assert_eq!(out, "Zm9v ${B|base64}");
    assert_eq!(err, "Warning: Environment variable B not found.\n");
}
