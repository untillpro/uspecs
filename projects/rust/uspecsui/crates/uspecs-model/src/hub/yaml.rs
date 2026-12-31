//! The YAML of `.specshub/`, the subset that its files use: a scalar, a list `[a, b]`, or a block list of scalars or of mappings of scalars.

use super::*;

pattern!(KEY, r"^([A-Za-z_][\w-]*):(?:\s+(.*))?$");
pattern!(COMMENT, r"\s+#.*$");

pub(crate) enum Item {
    Text(String),
    Map(Vec<(String, String)>),
}

pub(crate) enum Value {
    Text(String),
    List(Vec<Item>),
}

pub(crate) struct Entry {
    pub(crate) value: Value,
    pub(crate) line: usize,
}

impl Entry {
    /// The path of a folder under the root that it names.
    pub(crate) fn folder(&self) -> Option<&str> {
        match &self.value {
            Value::Text(path) if !path.is_empty() && !path.starts_with('/') && !path.starts_with("..") => Some(path),
            _ => None,
        }
    }
}

/// The keys of a file, in their order.
#[derive(Default)]
pub(crate) struct Config(Vec<(String, Entry)>);

impl Config {
    pub(crate) fn get(&self, key: &str) -> Option<&Entry> {
        self.0.iter().find(|(name, _)| name == key).map(|(_, entry)| entry)
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (&str, &Entry)> {
        self.0.iter().map(|(key, entry)| (key.as_str(), entry))
    }
}

pub(crate) fn scalar(text: &str) -> String {
    let text = text.trim();
    for quote in ['"', '\''] {
        if text.len() >= 2 && text.starts_with(quote) && text.ends_with(quote) {
            return text[1..text.len() - 1].to_string();
        }
    }
    COMMENT.replace(text, "").into_owned()
}

fn pair(line: &str) -> Option<(String, String)> {
    KEY.captures(line).map(|caps| (caps[1].to_string(), scalar(caps.get(2).map_or("", |value| value.as_str()))))
}

/// The keys of a file, or the line and the words of what is wrong.
pub(crate) fn parse(text: &str) -> Result<Config, (usize, String)> {
    let mut config = Config::default();
    // Whether a block list is open, that of the last key, and whether its last entry is a mapping
    let (mut open, mut mapping) = (false, false);
    for (at, raw) in text.lines().enumerate() {
        let (number, line) = (at + 1, raw.trim());
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if !raw.starts_with(char::is_whitespace) {
            let Some((key, value)) = pair(line) else { return Err((number, format!("`key: value` expected: {line}"))) };
            if config.get(&key).is_some() {
                return Err((number, format!("`{key}` twice")));
            }
            open = value.is_empty();
            mapping = false;
            let value = match value.strip_prefix('[') {
                None if value.is_empty() => Value::List(Vec::new()),
                None => Value::Text(value),
                Some(rest) => {
                    let Some(inner) = rest.strip_suffix(']') else { return Err((number, format!("a list on one line ends with `]`: {line}"))) };
                    let inner = inner.trim();
                    Value::List(if inner.is_empty() { Vec::new() } else { inner.split(',').map(|part| Item::Text(scalar(part))).collect() })
                }
            };
            config.0.push((key, Entry { value, line: number }));
            continue;
        }
        let Some(Value::List(items)) = config.0.last_mut().map(|(_, entry)| &mut entry.value).filter(|_| open) else {
            return Err((number, format!("an indented line under a key with a value: {line}")));
        };
        if line.starts_with("- ") || line == "-" {
            let item = line[1..].trim();
            mapping = KEY.is_match(item);
            items.push(pair(item).map_or_else(|| Item::Text(scalar(item)), |pair| Item::Map(vec![pair])));
            continue;
        }
        match (pair(line), items.last_mut()) {
            (Some((key, value)), Some(Item::Map(entry))) if mapping => {
                if entry.iter().any(|(name, _)| *name == key) {
                    return Err((number, format!("`{key}` twice")));
                }
                entry.push((key, value));
            }
            _ => return Err((number, format!("a line of a list starts with `- `: {line}"))),
        }
    }
    Ok(config)
}
