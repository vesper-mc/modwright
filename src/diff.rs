use std::fmt::Write;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Edit<'a> {
    Equal(&'a str),
    Delete(&'a str),
    Insert(&'a str),
}

pub fn unified_diff(path: &str, old: &str, new: &str, context: usize) -> Option<String> {
    let old_norm = normalize_newlines(old);
    let new_norm = normalize_newlines(new);
    if old_norm == new_norm {
        return None;
    }

    let old_lines = split_lines(&old_norm);
    let new_lines = split_lines(&new_norm);
    let edits = compute_edits(&old_lines, &new_lines);
    let hunks = collect_hunk_ranges(&edits, context);
    if hunks.is_empty() {
        return None;
    }

    let mut output = String::new();
    let _ = writeln!(output, "--- a/{path}");
    let _ = writeln!(output, "+++ b/{path}");
    for (start, end) in hunks {
        write_hunk(&mut output, &edits, start, end);
    }

    Some(output)
}

fn normalize_newlines(input: &str) -> String {
    input.replace("\r\n", "\n")
}

fn split_lines(input: &str) -> Vec<&str> {
    if input.is_empty() {
        Vec::new()
    } else {
        input.lines().collect()
    }
}

fn compute_edits<'a>(old_lines: &[&'a str], new_lines: &[&'a str]) -> Vec<Edit<'a>> {
    let old_len = old_lines.len();
    let new_len = new_lines.len();
    let cols = new_len + 1;
    let mut table = vec![0usize; (old_len + 1) * cols];
    for i in (0..old_len).rev() {
        for j in (0..new_len).rev() {
            table[i * cols + j] = if old_lines[i] == new_lines[j] {
                table[(i + 1) * cols + (j + 1)] + 1
            } else {
                table[(i + 1) * cols + j].max(table[i * cols + (j + 1)])
            };
        }
    }

    let mut edits = Vec::with_capacity(old_len + new_len);
    let mut i = 0;
    let mut j = 0;
    while i < old_len && j < new_len {
        if old_lines[i] == new_lines[j] {
            edits.push(Edit::Equal(old_lines[i]));
            i += 1;
            j += 1;
        } else if table[(i + 1) * cols + j] >= table[i * cols + (j + 1)] {
            edits.push(Edit::Delete(old_lines[i]));
            i += 1;
        } else {
            edits.push(Edit::Insert(new_lines[j]));
            j += 1;
        }
    }

    while i < old_len {
        edits.push(Edit::Delete(old_lines[i]));
        i += 1;
    }

    while j < new_len {
        edits.push(Edit::Insert(new_lines[j]));
        j += 1;
    }

    edits
}

fn collect_hunk_ranges(edits: &[Edit<'_>], context: usize) -> Vec<(usize, usize)> {
    let mut ranges: Vec<(usize, usize)> = Vec::new();
    for (idx, edit) in edits.iter().enumerate() {
        if matches!(edit, Edit::Equal(_)) {
            continue;
        }

        let start = idx.saturating_sub(context);
        let end = (idx + context + 1).min(edits.len());
        if let Some(last) = ranges.last_mut()
            && start <= last.1
        {
            last.1 = last.1.max(end);
        } else {
            ranges.push((start, end));
        }
    }

    ranges
}

fn write_hunk(output: &mut String, edits: &[Edit<'_>], start: usize, end: usize) {
    let mut old_before = 0usize;
    let mut new_before = 0usize;
    for edit in &edits[..start] {
        match edit {
            Edit::Equal(_) => {
                old_before += 1;
                new_before += 1;
            }
            Edit::Delete(_) => old_before += 1,
            Edit::Insert(_) => new_before += 1,
        }
    }

    let mut old_count = 0usize;
    let mut new_count = 0usize;
    for edit in &edits[start..end] {
        match edit {
            Edit::Equal(_) => {
                old_count += 1;
                new_count += 1;
            }
            Edit::Delete(_) => old_count += 1,
            Edit::Insert(_) => new_count += 1,
        }
    }

    let old_start = if old_count == 0 {
        old_before
    } else {
        old_before + 1
    };
    let new_start = if new_count == 0 {
        new_before
    } else {
        new_before + 1
    };
    let _ = writeln!(
        output,
        "@@ -{old_start},{old_count} +{new_start},{new_count} @@"
    );
    for edit in &edits[start..end] {
        match edit {
            Edit::Equal(line) => {
                let _ = writeln!(output, " {line}");
            }
            Edit::Delete(line) => {
                let _ = writeln!(output, "-{line}");
            }
            Edit::Insert(line) => {
                let _ = writeln!(output, "+{line}");
            }
        }
    }
}
