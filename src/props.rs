#[derive(Debug, Clone)]
enum Line {
    Entry {
        key: String,
        separator: String,
        value: String,
        ending: String,
    },
    Raw {
        text: String,
        ending: String,
    },
}

#[derive(Debug, Clone)]
pub struct PropsFile {
    lines: Vec<Line>,
    default_ending: String,
}

impl PropsFile {
    pub fn parse(input: &str) -> Self {
        let mut lines = Vec::new();
        let mut default_ending = "\n".to_string();
        let mut saw_ending = false;
        for (content, ending) in split_lines_with_endings(input) {
            if !saw_ending && !ending.is_empty() {
                default_ending = ending.to_string();
                saw_ending = true;
            }

            lines.push(parse_line(content, ending));
        }

        Self {
            lines,
            default_ending,
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.lines.iter().find_map(|line| match line {
            Line::Entry {
                key: entry_key,
                value,
                ..
            } if entry_key == key => Some(value.as_str()),
            _ => None,
        })
    }

    pub fn set(&mut self, key: &str, value: impl Into<String>) {
        let value = value.into();
        for line in &mut self.lines {
            if let Line::Entry {
                key: entry_key,
                value: entry_value,
                ..
            } = line
                && entry_key == key
            {
                *entry_value = value;
                return;
            }
        }

        if let Some(last) = self.lines.last_mut() {
            match last {
                Line::Entry { ending, .. } | Line::Raw { ending, .. } if ending.is_empty() => {
                    *ending = self.default_ending.clone();
                }
                _ => {}
            }
        }

        self.lines.push(Line::Entry {
            key: key.to_string(),
            separator: "=".to_string(),
            value,
            ending: self.default_ending.clone(),
        });
    }

    pub fn remove(&mut self, key: &str) -> bool {
        let before = self.lines.len();
        self.lines.retain(|line| match line {
            Line::Entry { key: entry_key, .. } => entry_key != key,
            Line::Raw { .. } => true,
        });
        self.lines.len() != before
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        for line in &self.lines {
            match line {
                Line::Entry {
                    key,
                    separator,
                    value,
                    ending,
                } => {
                    out.push_str(key);
                    out.push_str(separator);
                    out.push_str(value);
                    out.push_str(ending);
                }
                Line::Raw { text, ending } => {
                    out.push_str(text);
                    out.push_str(ending);
                }
            }
        }

        out
    }
}

pub fn split_lines_with_endings(input: &str) -> impl Iterator<Item = (&str, &str)> {
    let bytes = input.as_bytes();
    let mut start = 0;
    std::iter::from_fn(move || {
        if start >= bytes.len() {
            return None;
        }

        let mut end = start;
        while end < bytes.len() && bytes[end] != b'\n' && bytes[end] != b'\r' {
            end += 1;
        }

        let content = &input[start..end];
        let ending = if end < bytes.len() {
            if bytes[end] == b'\r' && end + 1 < bytes.len() && bytes[end + 1] == b'\n' {
                start = end + 2;
                "\r\n"
            } else {
                start = end + 1;
                if bytes[end] == b'\r' { "\r" } else { "\n" }
            }
        } else {
            start = end;
            ""
        };
        Some((content, ending))
    })
}

fn parse_line(content: &str, ending: &str) -> Line {
    let trimmed = content.trim_start();
    if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with('!') {
        return Line::Raw {
            text: content.to_string(),
            ending: ending.to_string(),
        };
    }

    let Some((idx, sep)) = find_separator_index(content) else {
        return Line::Raw {
            text: content.to_string(),
            ending: ending.to_string(),
        };
    };
    let key_raw = &content[..idx];
    let key = key_raw.trim_end().to_string();
    let ws_before = &key_raw[key.len()..];
    let rest = &content[idx + sep.len_utf8()..];
    let val_trimmed = rest.trim_start();
    let ws_after = &rest[..rest.len() - val_trimmed.len()];
    Line::Entry {
        key,
        separator: format!("{ws_before}{sep}{ws_after}"),
        value: val_trimmed.to_string(),
        ending: ending.to_string(),
    }
}

fn find_separator_index(content: &str) -> Option<(usize, char)> {
    let mut escaped = false;
    for (idx, ch) in content.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }

        if ch == '\\' {
            escaped = true;
            continue;
        }

        if ch == '=' || ch == ':' {
            return Some((idx, ch));
        }
    }

    None
}
