// Copyright © 2019 Daniel Morris
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at:
//
// https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use std::{
    env,
    io::{self, BufRead, Write},
    process::ExitCode,
};

fn main() -> ExitCode {
    match run(io::stdin().lock(), io::stdout().lock()) {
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
    while input.read_line(&mut line)? != 0 {
        expand(&line, &mut output)?;
        line.clear();
    }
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
            None => (prefix, placeholder.resolve()),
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

    fn resolve(self) -> Option<String> {
        if self.name.is_empty() {
            return None;
        }
        let mut value = env::var(self.name).ok();
        for filter in self.filters {
            value = match (filter, value.as_deref()) {
                (Filter::Trim, Some(s)) => Some(s.trim().to_owned()),
                (Filter::Uppercase, Some(s)) => Some(s.to_uppercase()),
                (Filter::Lowercase, Some(s)) => Some(s.to_lowercase()),
                (Filter::Default(arg), None | Some("")) => Some(arg.to_owned()),
                _ => value,
            };
        }
        if value.is_none() {
            eprintln!("Warning: Environment variable {} not found.", self.name);
        }
        value
    }
}

enum Filter<'a> {
    Trim,
    Uppercase,
    Lowercase,
    Default(&'a str),
    Unknown,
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
            "default" => Self::Default(arg),
            _ => Self::Unknown,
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
