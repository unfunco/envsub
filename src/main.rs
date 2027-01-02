// SPDX-FileCopyrightText: 2019 Daniel Morris <daniel@honestempire.com>
// SPDX-License-Identifier: MIT

use std::{
    env,
    io::{self, BufRead, Write},
    process::ExitCode,
};

fn main() -> ExitCode {
    let mut stdout = io::stdout().lock();
    let result = if env::args_os().skip(1).any(|arg| arg == "--version") {
        writeln!(stdout, "envpipe {}", env!("CARGO_PKG_VERSION"))
    } else {
        run(io::stdin().lock(), stdout)
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => {
            ExitCode::SUCCESS
        },
        Err(err) => {
            eprintln!("envpipe: {err}");
            ExitCode::FAILURE
        },
    }
}

fn run(mut input: impl BufRead, mut output: impl Write) -> io::Result<()> {
    let mut line = String::new();
    // Hold the output so that a failure never prints a partial result.
    let mut expanded = Vec::new();
    while input.read_line(&mut line)? != 0 {
        expand(&line, &mut expanded)?;
        line.clear();
    }
    output.write_all(&expanded)?;
    output.flush()
}

fn expand(mut line: &str, out: &mut impl Write) -> io::Result<()> {
    while let Some((prefix, body)) = line.split_once("${") {
        let Some((placeholder, rest)) = Placeholder::parse(body) else {
            break;
        };
        let source = &line[prefix.len()..line.len() - rest.len()];
        let (text, value) = match prefix.strip_suffix('$') {
            Some(text) => (text, None),
            None => (prefix, placeholder.resolve()?),
        };
        out.write_all(text.as_bytes())?;
        out.write_all(value.as_deref().unwrap_or(source).as_bytes())?;
        line = rest;
    }
    out.write_all(line.as_bytes())
}

struct Placeholder<'a> {
    name: &'a str,
    filters: Vec<Filter<'a>>,
}

impl<'a> Placeholder<'a> {
    fn parse(body: &'a str) -> Option<(Self, &'a str)> {
        let (name, mut rest) = body.split_at(body.find(['|', '}'])?);
        let mut filters = Vec::new();
        while let Some(input) = rest.strip_prefix('|') {
            let (filter, tail) = Filter::parse(input)?;
            filters.push(filter);
            rest = tail;
        }
        let name = name.trim();
        Some((Self { name, filters }, rest.strip_prefix('}')?))
    }

    fn resolve(self) -> io::Result<Option<String>> {
        if self.name.is_empty() {
            return Ok(None);
        }
        let mut value = env::var(self.name).ok();
        for filter in self.filters {
            value = match (filter, value.as_deref()) {
                (Filter::Trim, Some(s)) => Some(s.trim().to_owned()),
                (Filter::Uppercase, Some(s)) => Some(s.to_uppercase()),
                (Filter::Lowercase, Some(s)) => Some(s.to_lowercase()),
                (Filter::Base64, Some(s)) => Some(base64(s.as_bytes())),
                (Filter::Default(arg), None | Some("")) => Some(arg.to_owned()),
                (Filter::Required(arg), None | Some("")) => {
                    let reason = if arg.is_empty() {
                        "required but missing or empty"
                    } else {
                        arg
                    };
                    return Err(io::Error::other(format!(
                        "{}: {reason}",
                        self.name
                    )));
                },
                (Filter::Unknown(filter), _) => {
                    return Err(io::Error::other(format!(
                        "{}: unknown filter \"{filter}\"",
                        self.name
                    )));
                },
                _ => value,
            };
        }
        if value.is_none() {
            eprintln!("Warning: Environment variable {} not found.", self.name);
        }
        Ok(value)
    }
}

enum Filter<'a> {
    Trim,
    Uppercase,
    Lowercase,
    Base64,
    Default(&'a str),
    Required(&'a str),
    Unknown(&'a str),
}

impl<'a> Filter<'a> {
    fn parse(input: &'a str) -> Option<(Self, &'a str)> {
        let (name, rest) = input.split_at(input.find(['(', '|', '}'])?);
        let (arg, rest) = match rest.strip_prefix('(') {
            Some(input) => argument(input)?,
            None => ("", rest),
        };
        let filter = match name.trim() {
            "trim" => Self::Trim,
            "uppercase" => Self::Uppercase,
            "lowercase" => Self::Lowercase,
            "base64" => Self::Base64,
            "default" => Self::Default(arg),
            "required" => Self::Required(arg),
            name => Self::Unknown(name),
        };
        Some((filter, rest))
    }
}

fn argument(input: &str) -> Option<(&str, &str)> {
    let mut depth = 0usize;
    let mut quoted = false;
    let mut chars = input.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' if quoted => {
                chars.next()?;
            },
            '"' => quoted = !quoted,
            _ if quoted => {},
            '(' => depth += 1,
            ')' if depth == 0 => {
                let arg = input[..i].trim();
                let unquoted =
                    arg.strip_prefix('"').and_then(|s| s.strip_suffix('"'));
                return Some((
                    unquoted.unwrap_or(arg),
                    chars.as_str().trim_start(),
                ));
            },
            ')' => depth -= 1,
            _ => {},
        }
    }
    None
}

fn base64(input: &[u8]) -> String {
    const ALPHABET: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(input.len().div_ceil(3) * 4);
    for chunk in input.chunks(3) {
        let mut bytes = [0; 4];
        bytes[1..=chunk.len()].copy_from_slice(chunk);
        let bits = u32::from_be_bytes(bytes);
        for i in 0..4 {
            out.push(if i <= chunk.len() {
                char::from(ALPHABET[(bits >> (18 - 6 * i)) as usize & 63])
            } else {
                '='
            });
        }
    }
    out
}
