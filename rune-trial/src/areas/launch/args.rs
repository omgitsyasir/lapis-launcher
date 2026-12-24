//! Command lines and environment variables as one line of text, and back without loss.

use std::collections::BTreeMap;

/// Whitespace separates; quotes group. Inside `"` only `\"` and `\\` are escapes, so Windows
/// paths can be typed as they are.
pub fn split(line: &str) -> Result<Vec<String>, String> {
    let mut args = Vec::new();
    let mut current: Option<String> = None;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_whitespace() {
            args.extend(current.take());
            continue;
        }
        let word = current.get_or_insert_default();
        if c != '"' && c != '\'' {
            word.push(c);
            continue;
        }
        loop {
            match chars.next() {
                None => return Err(format!("A quote ({c}) is opened but never closed.")),
                Some(end) if end == c => break,
                Some('\\') if c == '"' && matches!(chars.peek(), Some('"' | '\\')) => {
                    word.extend(chars.next());
                }
                Some(other) => word.push(other),
            }
        }
    }
    args.extend(current);
    Ok(args)
}

/// The line that `split` turns back into `args`.
pub fn join(args: &[String]) -> String {
    let quoted = args.iter().map(|arg| {
        let plain = |c: char| !c.is_whitespace() && c != '"' && c != '\'';
        if !arg.is_empty() && arg.chars().all(plain) {
            arg.clone()
        } else {
            format!("\"{}\"", arg.replace('\\', "\\\\").replace('"', "\\\""))
        }
    });
    quoted.collect::<Vec<_>>().join(" ")
}

/// One `NAME=value` on each line.
pub fn split_env(text: &str) -> Result<BTreeMap<String, String>, String> {
    let mut env = BTreeMap::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        let pair = line
            .split_once('=')
            .map(|(name, value)| (name.trim(), value.trim()));
        match pair {
            Some((name, value)) if !name.is_empty() => env.insert(name.into(), value.into()),
            _ => return Err(format!("“{line}” is not in the form NAME=value.")),
        };
    }
    Ok(env)
}

pub fn join_env(env: &BTreeMap<String, String>) -> String {
    let lines = env.iter().map(|(name, value)| format!("{name}={value}"));
    lines.collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arguments_survive_the_text_field() {
        let args: Vec<String> = [
            "-w",
            "C:\\My Games\\",
            "say \"hi\"",
            "",
            "it's",
            "{x}",
            "a\\b",
        ]
        .map(String::from)
        .into();
        assert_eq!(split(&join(&args)).unwrap(), args);
    }

    #[test]
    fn typed_paths_keep_their_backslashes() {
        let args = split(r#"-dir "C:\Games\One Two" 'a "b"'"#).unwrap();
        assert_eq!(args, ["-dir", "C:\\Games\\One Two", "a \"b\""]);
        assert!(split("\"open").is_err());
    }

    #[test]
    fn a_broken_variable_is_told_not_dropped() {
        let env = split_env("PATH=a;b=c\n\nEMPTY=").unwrap();
        assert_eq!(env["PATH"], "a;b=c");
        assert_eq!(split_env(&join_env(&env)).unwrap(), env);
        assert!(split_env("NOVALUE").is_err());
    }
}
