use crate::invalid;
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

const BEGIN: &str = "<!-- initmem:begin -->";
const END: &str = "<!-- initmem:end -->";
const ENTRY: &str = "Keep this managed block and its markers. This file is the initmem entry point and memory list.\n\nBefore reading the list, read the [memory protocol](INITMEM.md).";
const IMPORT: &str = "Read the initmem protocol and memory list below.\n\n@INITMEM.md\n@AGENTS.md";

#[derive(Debug, PartialEq)]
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
                "Back up {} to .initmem/backups/, then {} {}",
                self.name, self.action, self.name
            )
        } else {
            format!("{} {}", self.action, self.name)
        }
    }

    fn needs_backup(&self) -> bool {
        self.old.is_some()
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

fn match_legacy<'a>(
    mut lines: std::iter::Peekable<std::str::SplitInclusive<'a, char>>,
) -> Option<std::iter::Peekable<std::str::SplitInclusive<'a, char>>> {
    while lines
        .peek()
        .is_some_and(|l| l.trim_end_matches(['\r', '\n']).is_empty())
    {
        lines.next();
    }
    for template in [
        include_str!("legacy/v1.md"),
        include_str!("legacy/v2.md"),
        include_str!("legacy/v3.md"),
    ] {
        let mut probe = lines.clone();
        let mut expected = template.lines();
        if expected.all(|s| probe.next().map(|l| l.trim_end_matches(['\r', '\n'])) == Some(s)) {
            return Some(probe);
        }
    }
    None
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
            if let Some(mut after) = match_legacy(lines.clone()) {
                if out.is_empty() || out.ends_with("\n\n") || out.ends_with("\r\n\r\n") {
                    while after
                        .peek()
                        .is_some_and(|l| l.trim_end_matches(['\r', '\n']).is_empty())
                    {
                        after.next();
                    }
                }
                legacy = true;
                lines = after;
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
    let protocol = include_str!("../docs/INITMEM.md").replace("\r\n", "\n");
    let protocol = protocol.trim_end();
    let mut changes = Vec::new();
    for (name, body) in [
        ("INITMEM.md", protocol),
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
            if name == "AGENTS.md" && (!kind.is_empty() || !goal.is_empty()) {
                return Err(invalid(
                    "--type and --goal can only be used before AGENTS.md has a managed block",
                ));
            }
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
                prefix.clear();
                prefix.push_str("# Memory list\n\n## Scope\n\n");
                if kind.is_empty() && goal.is_empty() {
                    prefix.push_str("<!-- Describe the scope of this list if needed. -->\n");
                } else {
                    if !kind.is_empty() {
                        prefix.push_str(&format!("Type: {kind}\n"));
                    }
                    if !goal.is_empty() {
                        prefix.push_str(&format!("Goal: {goal}\n"));
                    }
                }
                prefix.push_str("\n## Entries\n\n<!-- One conclusion per line, newest first. State its scope and link to a topic when needed. -->\n");
            } else if name == "AGENTS.md"
                && old.is_some()
                && !legacy
                && (!kind.is_empty() || !goal.is_empty())
            {
                if !prefix.is_empty() {
                    if !prefix.ends_with('\n') {
                        prefix.push('\n');
                    }
                    if !prefix.ends_with("\n\n") && !prefix.ends_with("\r\n\r\n") {
                        prefix.push('\n');
                    }
                }
                if !kind.is_empty() {
                    prefix.push_str(&format!("Type: {kind}\n"));
                }
                if !goal.is_empty() {
                    prefix.push_str(&format!("Goal: {goal}\n"));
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

fn ensure_dir(path: &Path) -> io::Result<()> {
    match fs::create_dir(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {
            if fs::symlink_metadata(path)?.is_dir() {
                Ok(())
            } else {
                Err(invalid(&format!("{} must be a directory", path.display())))
            }
        }
        Err(e) => Err(e),
    }
}

fn allocate_backup_dir(backups_dir: &Path) -> io::Result<PathBuf> {
    for number in 1u64.. {
        let dir = backups_dir.join(format!("{number:06}"));
        match fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    Err(invalid("Backup numbering exhausted"))
}

// Copy every existing file being modified into a fresh .initmem/backups/<version>/
// directory and verify it byte for byte before any destination is overwritten.
fn backup_files(root: &Path, plan: &[Change]) -> io::Result<Option<PathBuf>> {
    let to_backup: Vec<&Change> = plan.iter().filter(|c| c.needs_backup()).collect();
    if to_backup.is_empty() {
        return Ok(None);
    }
    let initmem_dir = root.join(".initmem");
    ensure_dir(&initmem_dir)?;
    let backups_dir = initmem_dir.join("backups");
    ensure_dir(&backups_dir)?;
    let version_dir = allocate_backup_dir(&backups_dir)?;

    let copy_result: io::Result<()> = (|| {
        for change in to_backup {
            let expected = change.old.as_deref().unwrap_or("");
            let actual = fs::read(root.join(change.name))?;
            if actual != expected.as_bytes() {
                return Err(invalid(&format!(
                    "{} changed during backup. Run again.",
                    change.name
                )));
            }
            let dest = version_dir.join(change.name);
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&dest)?;
            file.write_all(&actual)?;
            file.sync_all()?;
            drop(file);
            if fs::read(&dest)? != actual {
                return Err(invalid(&format!(
                    "Backup verification failed for {}",
                    change.name
                )));
            }
        }
        Ok(())
    })();

    if let Err(err) = copy_result {
        let _ = fs::remove_dir_all(&version_dir);
        return Err(err);
    }

    println!("Backup saved to {}", version_dir.display());
    Ok(Some(version_dir))
}

fn write_staged_and_rename(
    lock: &Path,
    name: &str,
    bytes: &[u8],
    preserve_permissions_from: Option<&Path>,
    dest: &Path,
) -> io::Result<()> {
    let staged = lock.join(name);
    let mut file = fs::File::create(&staged)?;
    if let Some(perm_source) = preserve_permissions_from {
        file.set_permissions(fs::metadata(perm_source)?.permissions())?;
    }
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(staged, dest)
}

fn rollback_applied(root: &Path, lock: &Path, applied: &[&Change]) {
    for change in applied.iter().rev() {
        let dest = root.join(change.name);
        if change.new.is_some() {
            if let Some(old_text) = &change.old {
                let _ = write_staged_and_rename(
                    lock,
                    change.name,
                    old_text.as_bytes(),
                    Some(&dest),
                    &dest,
                );
            } else {
                let _ = fs::remove_file(&dest);
            }
        } else {
            let _ = fs::remove_dir(&dest);
        }
    }
}

pub fn apply(root: &Path, plan: &[Change], kind: &str, goal: &str) -> io::Result<()> {
    // Serialize writers and recompute the preview after interactive confirmation.
    let lock = root.join(".initmem.lock");
    fs::create_dir(&lock).map_err(|e| {
        if e.kind() == io::ErrorKind::AlreadyExists {
            io::Error::new(
                e.kind(),
                format!(
                    "Lock {} already exists. Another initmem process may be running, or a previous run was interrupted; remove it and try again: {e}",
                    lock.display()
                ),
            )
        } else {
            io::Error::new(
                e.kind(),
                format!("Cannot create temporary lock {}: {e}", lock.display()),
            )
        }
    })?;
    let result = (|| {
        if inspect(root, kind, goal)? != plan {
            return Err(invalid("Directory changed during confirmation. Run again."));
        }
        backup_files(root, plan)
            .map_err(|e| io::Error::new(e.kind(), format!("Cannot back up files: {e}")))?;

        let mut applied = Vec::new();
        for change in plan {
            let dest = root.join(change.name);
            let step = if let Some(text) = &change.new {
                let perm_source = change.old.is_some().then_some(dest.as_path());
                write_staged_and_rename(&lock, change.name, text.as_bytes(), perm_source, &dest)
            } else {
                fs::create_dir(&dest)
            };
            if let Err(err) = step {
                rollback_applied(root, &lock, &applied);
                return Err(err);
            }
            applied.push(change);
        }
        Ok(())
    })();
    let cleanup = fs::remove_dir_all(lock);
    result.and(cleanup)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new(label: &str) -> Self {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let id = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir()
                .join(format!("initmem-test-{label}-{}-{id}", std::process::id()));
            fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn block_handles_valid_and_invalid_markers() {
        assert_eq!(block("plain text\n").unwrap(), None);

        let sample = format!("head\n{BEGIN}\nbody\n{END}\ntail\n");
        let (a, b) = block(&sample).unwrap().unwrap();
        assert_eq!(&sample[a..b], format!("{BEGIN}\nbody\n{END}"));

        let crlf = format!("head\r\n{BEGIN}\r\nbody\r\n{END}\r\ntail\r\n");
        let (ca, cb) = block(&crlf).unwrap().unwrap();
        assert_eq!(&crlf[ca..cb], format!("{BEGIN}\r\nbody\r\n{END}"));

        let dup_begin = format!("{BEGIN}\n{BEGIN}\n{END}\n");
        assert!(block(&dup_begin).is_err());

        let dup_end = format!("{BEGIN}\n{END}\n{END}\n");
        assert!(block(&dup_end).is_err());

        let only_begin = format!("{BEGIN}\nbody\n");
        assert!(block(&only_begin).is_err());

        let reversed = format!("{END}\n{BEGIN}\n");
        assert!(block(&reversed).is_err());
    }

    #[test]
    fn entry_offset_respects_yaml_front_matter() {
        assert_eq!(entry_offset("# Title\n"), 0);

        let fm_dash = "---\ntitle: demo\n---\n# Title\n";
        assert_eq!(&fm_dash[entry_offset(fm_dash)..], "# Title\n");

        let fm_dots = "---\ntitle: demo\n...\n# Title\n";
        assert_eq!(&fm_dots[entry_offset(fm_dots)..], "# Title\n");

        let fm_crlf = "---\r\ntitle: demo\r\n---\r\n# Title\r\n";
        assert_eq!(&fm_crlf[entry_offset(fm_crlf)..], "# Title\r\n");

        let unclosed = "---\ntitle: demo\n# Title\n";
        assert_eq!(entry_offset(unclosed), 0);
    }

    #[test]
    fn migrate_strips_exact_legacy_templates_and_keeps_edited_ones() {
        for (marker, body) in [
            ("<!-- initmem:v1 -->", include_str!("legacy/v1.md")),
            ("<!-- initmem:v2 -->", include_str!("legacy/v2.md")),
            ("<!-- initmem:v3 -->", include_str!("legacy/v3.md")),
        ] {
            let input = format!("{marker}\n{body}\n# Custom\n");
            let (out, migrated) = migrate(&input);
            assert!(migrated, "expected {marker} to migrate");
            assert_eq!(out, "# Custom\n");
        }

        let edited = "<!-- initmem:v1 -->\n## 记忆维护\n\n- 用户修改过的规则\n";
        let (out, migrated) = migrate(edited);
        assert!(!migrated);
        assert_eq!(out, edited);
    }

    #[test]
    fn fresh_directory_initializes_and_is_idempotent() {
        let dir = TempDir::new("fresh");
        let plan = inspect(dir.path(), "", "").unwrap();
        assert_eq!(plan.len(), 3);
        assert!(plan.iter().all(|c| !c.needs_backup()));
        apply(dir.path(), &plan, "", "").unwrap();

        assert!(dir.path().join("INITMEM.md").is_file());
        assert!(dir.path().join("AGENTS.md").is_file());
        assert!(dir.path().join("memory").is_dir());
        assert!(!dir.path().join("CLAUDE.md").exists());
        assert!(!dir.path().join("GEMINI.md").exists());
        assert!(!dir.path().join(".initmem").exists());

        let second = inspect(dir.path(), "", "").unwrap();
        assert!(second.is_empty());
    }

    #[test]
    fn type_and_goal_formatting_and_whitespace_agents() {
        let dir = TempDir::new("type-goal");
        fs::write(dir.path().join("AGENTS.md"), "   \n\t\n").unwrap();
        let plan = inspect(dir.path(), "CLI", "Remember decisions").unwrap();
        apply(dir.path(), &plan, "CLI", "Remember decisions").unwrap();

        let agents = fs::read_to_string(dir.path().join("AGENTS.md")).unwrap();
        assert!(agents.starts_with(BEGIN));
        assert!(agents.contains("Type: CLI\nGoal: Remember decisions\n\n## Entries\n"));
        assert!(!agents.contains("\n\n\n## Entries"));

        // Existing managed block rejects --type / --goal rather than silently ignoring them.
        let err = inspect(dir.path(), "Other", "").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::InvalidInput);
    }

    #[test]
    fn preserves_bom_and_front_matter_and_creates_numbered_backups() {
        let dir = TempDir::new("bom-fm-backup");
        let original = "\u{feff}---\ntitle: Demo\n---\n# Existing notes\n";
        fs::write(dir.path().join("AGENTS.md"), original).unwrap();

        let plan = inspect(dir.path(), "", "").unwrap();
        assert!(plan
            .iter()
            .any(|c| c.name == "AGENTS.md" && c.needs_backup()));
        apply(dir.path(), &plan, "", "").unwrap();

        let updated = fs::read_to_string(dir.path().join("AGENTS.md")).unwrap();
        assert!(updated.starts_with("\u{feff}---\ntitle: Demo\n---\n<!-- initmem:begin -->"));
        assert!(updated.ends_with("# Existing notes\n"));

        let backup1 = dir.path().join(".initmem/backups/000001/AGENTS.md");
        assert_eq!(fs::read_to_string(&backup1).unwrap(), original);

        // Mutate managed block and re-apply to confirm backup number increments to 000002.
        let stale = updated.replace("Before reading the list", "Outdated wording");
        fs::write(dir.path().join("AGENTS.md"), &stale).unwrap();
        let plan2 = inspect(dir.path(), "", "").unwrap();
        apply(dir.path(), &plan2, "", "").unwrap();

        let backup2 = dir.path().join(".initmem/backups/000002/AGENTS.md");
        assert_eq!(fs::read_to_string(&backup2).unwrap(), stale);
    }

    #[test]
    fn relocates_managed_block_to_entry_offset() {
        let dir = TempDir::new("relocate");
        let initial = format!("# Custom Header\n\n{BEGIN}\nold\n{END}\n\n# Footer\n");
        fs::write(dir.path().join("AGENTS.md"), initial).unwrap();

        let plan = inspect(dir.path(), "", "").unwrap();
        apply(dir.path(), &plan, "", "").unwrap();

        let agents = fs::read_to_string(dir.path().join("AGENTS.md")).unwrap();
        assert!(agents.starts_with(BEGIN));
        assert!(
            agents.contains("# Custom Header\n\n\n# Footer\n")
                || agents.contains("# Custom Header\n\n# Footer\n")
        );
        assert!(agents.contains("# Custom Header"));
        assert!(agents.contains("# Footer"));
    }

    #[test]
    fn updates_and_backs_up_claude_and_gemini_when_present() {
        let dir = TempDir::new("claude-gemini");
        fs::write(dir.path().join("CLAUDE.md"), "# Claude\n").unwrap();
        fs::write(dir.path().join("GEMINI.md"), "# Gemini").unwrap();

        let plan = inspect(dir.path(), "", "").unwrap();
        apply(dir.path(), &plan, "", "").unwrap();

        let claude = fs::read_to_string(dir.path().join("CLAUDE.md")).unwrap();
        let gemini = fs::read_to_string(dir.path().join("GEMINI.md")).unwrap();
        assert!(claude.starts_with("# Claude\n\n<!-- initmem:begin -->"));
        assert!(gemini.starts_with("# Gemini\n\n<!-- initmem:begin -->"));

        let backup_dir = dir.path().join(".initmem/backups/000001");
        assert_eq!(
            fs::read_to_string(backup_dir.join("CLAUDE.md")).unwrap(),
            "# Claude\n"
        );
        assert_eq!(
            fs::read_to_string(backup_dir.join("GEMINI.md")).unwrap(),
            "# Gemini"
        );
    }

    #[test]
    fn rejects_unmanaged_initmem_and_file_named_memory_and_stale_lock() {
        let dir = TempDir::new("errors");
        fs::write(dir.path().join("INITMEM.md"), "# Custom protocol\n").unwrap();
        assert!(inspect(dir.path(), "", "").is_err());
        fs::remove_file(dir.path().join("INITMEM.md")).unwrap();

        fs::write(dir.path().join("memory"), "not a dir").unwrap();
        assert!(inspect(dir.path(), "", "").is_err());
        fs::remove_file(dir.path().join("memory")).unwrap();

        let plan = inspect(dir.path(), "", "").unwrap();
        fs::create_dir(dir.path().join(".initmem.lock")).unwrap();
        let err = apply(dir.path(), &plan, "", "").unwrap_err();
        assert_eq!(err.kind(), io::ErrorKind::AlreadyExists);
        assert!(err.to_string().contains(".initmem.lock"));
    }
}
