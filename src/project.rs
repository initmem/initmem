use crate::invalid;
use std::{
    fs,
    io::{self, Write},
    path::Path,
};

const BEGIN: &str = "<!-- initmem:begin -->";
const END: &str = "<!-- initmem:end -->";
const ENTRY: &str = "Keep this managed block and its markers. This file is the initmem entry point and memory list.\n\nBefore reading the list, read the [memory protocol](INITMEM.md).";
const IMPORT: &str = "Read the initmem protocol and memory list below.\n\n@INITMEM.md\n@AGENTS.md";

#[derive(PartialEq)]
pub struct Change {
    name: &'static str,
    action: &'static str,
    old: Option<String>,
    new: Option<String>,
}
impl Change {
    pub fn label(&self) -> String {
        if self.needs_backup() {
            format!(
                "Back up AGENTS.md to .initmem/, then {} {}",
                self.action, self.name
            )
        } else {
            format!("{} {}", self.action, self.name)
        }
    }

    fn needs_backup(&self) -> bool {
        self.name == "AGENTS.md" && self.old.is_some()
    }
}

fn read(root: &Path, name: &str) -> io::Result<Option<String>> {
    let path = root.join(name);
    match fs::symlink_metadata(&path) {
        Ok(m) if m.is_file() => fs::read_to_string(path).map(Some),
        Ok(_) => Err(invalid(&format!("{name} must be a regular file"))),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

// Locate whole marker lines, preserving all bytes outside the managed region.
fn block(text: &str) -> io::Result<Option<(usize, usize)>> {
    let (mut begin, mut end, mut offset) = (None, None, 0);
    for line in text.split_inclusive('\n') {
        let value = line.trim_end_matches(['\r', '\n']);
        if value == BEGIN && begin.replace(offset).is_some()
            || value == END && end.replace(offset + END.len()).is_some()
        {
            return Err(invalid("Duplicate initmem block marker"));
        }
        offset += line.len();
    }
    match (begin, end) {
        (None, None) => Ok(None),
        (Some(a), Some(b)) if a < b => Ok(Some((a, b))),
        _ => Err(invalid("Incomplete or reversed initmem markers")),
    }
}

fn migrate(text: &str) -> (String, bool) {
    let mut out = String::new();
    let mut legacy = false;
    let mut lines = text.split_inclusive('\n').peekable();
    while let Some(line) = lines.next() {
        let value = line.trim_end_matches(['\r', '\n']);
        if matches!(
            value,
            "<!-- initmem:v1 -->" | "<!-- initmem:v2 -->" | "<!-- initmem:v3 -->"
        ) {
            legacy = true;
            continue;
        }
        if legacy {
            let mut removed = false;
            for template in [
                include_str!("legacy/v1.md"),
                include_str!("legacy/v2.md"),
                include_str!("legacy/v3.md"),
            ] {
                let mut expected = template.lines();
                if expected.next() != Some(value) {
                    continue;
                }
                let mut probe = lines.clone();
                if expected
                    .all(|s| probe.next().map(|l| l.trim_end_matches(['\r', '\n'])) == Some(s))
                {
                    lines = probe;
                    removed = true;
                    break;
                }
            }
            if removed {
                continue;
            }
        }
        out.push_str(line);
    }
    (out, legacy)
}

// YAML front matter must stay at the start of a Markdown document.
fn entry_offset(text: &str) -> usize {
    let mut lines = text.split_inclusive('\n');
    let Some(first) = lines.next() else { return 0 };
    if first.trim_end() != "---" {
        return 0;
    }
    let mut offset = first.len();
    for line in lines {
        offset += line.len();
        if matches!(line.trim_end(), "---" | "...") {
            return offset;
        }
    }
    0
}

fn prepend_entry(text: &str, managed: &str) -> String {
    let (header, body) = text.split_at(entry_offset(text));
    let separator = if !header.is_empty() && !header.ends_with('\n') {
        "\n"
    } else {
        ""
    };
    format!("{header}{separator}{managed}\n\n{body}")
}

pub fn inspect(root: &Path, kind: &str, goal: &str) -> io::Result<Vec<Change>> {
    let mut changes = Vec::new();
    for (name, body) in [
        ("INITMEM.md", include_str!("../docs/INITMEM.md").trim_end()),
        ("AGENTS.md", ENTRY),
        ("CLAUDE.md", IMPORT),
        ("GEMINI.md", IMPORT),
    ] {
        let old = read(root, name)?;
        if old.is_none() && matches!(name, "CLAUDE.md" | "GEMINI.md") {
            continue;
        }
        let original = old.as_deref().unwrap_or("");
        let content = original.trim_start_matches('\u{feff}');
        let bom = &original[..original.len() - content.len()];
        let managed = format!("{BEGIN}\n{body}\n{END}");
        let (result, action) = if let Some((a, b)) = block(content)? {
            if name == "AGENTS.md" && a != entry_offset(content) {
                let tail = &content[b..];
                let tail = tail
                    .strip_prefix("\r\n")
                    .or_else(|| tail.strip_prefix('\n'))
                    .unwrap_or(tail);
                let remaining = format!("{}{tail}", &content[..a]);
                (
                    format!("{bom}{}", prepend_entry(&remaining, &managed)),
                    "move and update entry point in",
                )
            } else {
                (
                    format!("{bom}{}{managed}{}", &content[..a], &content[b..]),
                    "update managed block in",
                )
            }
        } else {
            if name == "INITMEM.md" && old.is_some() {
                return Err(invalid(
                    "An unmanaged INITMEM.md exists. Rename it before initialization to preserve its contents.",
                ));
            }
            let (mut prefix, legacy) = if name == "AGENTS.md" {
                migrate(content)
            } else {
                (content.to_owned(), false)
            };
            if name == "AGENTS.md" && content.trim().is_empty() {
                prefix.push_str("# Memory list\n\n## Scope\n\n");
                if kind.is_empty() && goal.is_empty() {
                    prefix.push_str("<!-- Describe the scope of this list if needed. -->")
                } else {
                    if !kind.is_empty() {
                        prefix.push_str(&format!("Type: {kind}\n"))
                    }
                    if !goal.is_empty() {
                        prefix.push_str(&format!("Goal: {goal}\n"))
                    }
                }
                prefix.push_str("\n\n## Entries\n\n<!-- One fact per line, newest first. Put longer notes in memory/<topic>.md. -->\n")
            } else if name == "AGENTS.md"
                && old.is_some()
                && !legacy
                && (!kind.is_empty() || !goal.is_empty())
            {
                if !kind.is_empty() {
                    prefix.push_str(&format!("\nType: {kind}\n"))
                }
                if !goal.is_empty() {
                    prefix.push_str(&format!("\nGoal: {goal}\n"))
                }
            }
            let output = if name == "AGENTS.md" {
                format!("{bom}{}", prepend_entry(&prefix, &managed))
            } else {
                if !prefix.is_empty() {
                    prefix.push_str(if prefix.ends_with('\n') { "\n" } else { "\n\n" })
                }
                format!("{bom}{prefix}{managed}\n")
            };
            (
                output,
                if legacy {
                    "migrate legacy rules in"
                } else if old.is_some() {
                    "add entry point to"
                } else {
                    "create"
                },
            )
        };
        if result != original {
            changes.push(Change {
                name,
                action,
                old,
                new: Some(result),
            })
        }
    }
    match fs::symlink_metadata(root.join("memory")) {
        Ok(m) if m.is_dir() => (),
        Ok(_) => return Err(invalid("memory must be a directory")),
        Err(e) if e.kind() == io::ErrorKind::NotFound => changes.push(Change {
            name: "memory",
            action: "create directory",
            old: None,
            new: None,
        }),
        Err(e) => return Err(e),
    }
    Ok(changes)
}

// Publish a complete copy under a fresh name. Hard-link creation never
// replaces an existing snapshot, even when a backup number is already taken.
fn backup_agents(root: &Path, staging: &Path, expected: &str) -> io::Result<()> {
    let dir = root.join(".initmem");
    match fs::create_dir(&dir) {
        Ok(()) => (),
        Err(e)
            if e.kind() == io::ErrorKind::AlreadyExists && fs::symlink_metadata(&dir)?.is_dir() => {
        }
        Err(e) => return Err(e),
    }
    let copy = staging.join("agents-backup");
    fs::copy(root.join("AGENTS.md"), &copy)?;
    if fs::read(&copy)? != expected.as_bytes() {
        return Err(invalid("AGENTS.md changed during backup. Run again."));
    }
    fs::File::open(&copy)?.sync_all()?;
    for number in 1u64.. {
        let path = dir.join(format!("AGENTS.{number:06}.md"));
        match fs::hard_link(&copy, &path) {
            Ok(()) => {
                println!("Backup saved to {}", path.display());
                return Ok(());
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(invalid("Backup numbering exhausted"))
}

pub fn apply(root: &Path, plan: &[Change], kind: &str, goal: &str) -> io::Result<()> {
    // Serialize writers and recompute the preview after interactive confirmation.
    let lock = root.join(".initmem.lock");
    fs::create_dir(&lock).map_err(|e| {
        io::Error::new(
            e.kind(),
            format!("Cannot create temporary lock {}: {e}", lock.display()),
        )
    })?;
    let result = (|| {
        if inspect(root, kind, goal)? != plan {
            return Err(invalid("Directory changed during confirmation. Run again."));
        }
        if let Some(original) = plan
            .iter()
            .find(|c| c.needs_backup())
            .and_then(|c| c.old.as_deref())
        {
            backup_agents(root, &lock, original)
                .map_err(|e| io::Error::new(e.kind(), format!("Cannot back up AGENTS.md: {e}")))?;
        }
        for change in plan {
            let dest = root.join(change.name);
            if let Some(text) = &change.new {
                let staged = lock.join(change.name);
                let mut file = fs::File::create(&staged)?;
                if change.old.is_some() {
                    file.set_permissions(fs::metadata(&dest)?.permissions())?
                }
                file.write_all(text.as_bytes())?;
                file.sync_all()?;
                drop(file);
                fs::rename(staged, dest)?;
            } else {
                fs::create_dir(dest)?
            }
        }
        Ok(())
    })();
    let cleanup = fs::remove_dir_all(lock);
    result.and(cleanup)
}
