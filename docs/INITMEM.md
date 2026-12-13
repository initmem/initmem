---
name: initmem memory protocol
version: v0.1.10
release_date: '2026-12-13'
download_url: https://initmem.com/INITMEM.md
protocol_type: file-based agent memory protocol
license: MIT
maintainer: Herald Yu
repository: https://github.com/initmem/initmem
website: https://initmem.com/
modification_boundary: >-
  Do not modify the protocol during routine memory writing or maintenance. Revise it only when the user requests an update or rule change; preserve the complete original and local customizations.
---

# initmem memory protocol

## Entry point

Identify initmem in the persistent instructions the agent actually loads. Include this index with adjusted paths. All entry points for one collection share one list.

- **Retrieve and trace**: For existing preferences, agreements, facts, decisions or their basis, consult the [memory list](MEMORY.md) per [Retrieval](INITMEM.md#retrieval) first. Before introducing, installing, enabling, restoring, upgrading, migrating, replacing, cleaning up, removing or reviewing a specific item, trace its history even on a list hit. Also trace a named item the list misses.
- **Update**: Handle requests to remember or correct something and confirmed new, changed or obsolete reusable conclusions during this task under [Writing and revision](INITMEM.md#writing-and-revision). Keep formerly valid names traceable when retiring or merging entries, except for erasure.
- **Before and after writing**: Under [Versioning and recovery](INITMEM.md#versioning-and-recovery), acquire the lock, reread, and verify that the original can be recovered; check the diff and references after writing.

## Retrieval

Read the authoritative list directly at the path given by the actual entry point, even if the list is ignored. Do not substitute published templates for local files. Look for an entry matching the task and conditions. If the list lacks conditions, exceptions, or evidence needed to apply a conclusion, read the linked topic first. Do not generalize from a single case.

When tracing, use the list’s history link even if the file is ignored. Look up only related records by original names, aliases, replacements and affected resources; match scope, instance and period. No index or match does not prove prior absence. If a registered link is broken, report it and defer only decisions or actions that depend on the missing evidence. History neither overrides verified current facts nor authorizes action.

If no entry matches or gaps remain, search topics and original sources. Stop when required checks are complete and information is sufficient. Reuse unchanged content already read.

Limit retrieval to the active collection. In fallback searches, include ignored files only within its known topic directories. Exclude the history index registered in the list from both routine and fallback searches. When tracing is required, look up only relevant records separately at the registered path. Read `.initmem/backups/` and `.initmem/upstream/` only as needed for version checks, history, recovery, backup maintenance or protocol updates. Prefer available tools: `rg` for search, `cmp` for byte equality, `diff` for revisions, or equivalents.

## Writing and revision

Apply the entry-point update triggers before the task ends. Change only the conclusion at hand and related topics and references, following the process below.

1. Record supported, reusable conclusions within the scope and period of their evidence. Do not record one-time requests, intermediate task states, or transient states verifiable live. For conclusions likely to change, record the verification date and source.
2. Before writing, check for an existing entry with the same meaning. Put new entries first. When a conclusion changes materially, revise its existing entry and move it to the top. Keep its position for wording-only edits. List order indicates only the sequence of revisions.
3. For conflicting entries, check conditions and validity periods. State differing conditions explicitly; with matching conditions and insufficient evidence, preserve the disagreement until verified.
4. When a previously valid conclusion about a named item or decision ends, is superseded or loses part of its scope, record the transition in the history index before revising the list. Before recording it, check each applicable state separately against evidence within your authorized scope. Explicitly mark unverified states as unknown; never omit them or infer one state from another. Keep current limits in the list. Mark outdated claims where readers can land directly, with a reference to the transition. Annotate links to immutable sources instead of rewriting them.
5. Remove or qualify obsolete conclusions and update related topics and links. For revisions and merges, preserve previously valid identifiers, negations, exceptions and validity periods unless explicitly erased. When moving knowledge to a new record, verify from each affected entry point that the original names, questions and conditions reach the new records without relying on text to be removed. Only then remove obsolete text and recheck. Do not create history for errors, mere duplicates, transient observations or explicit erasure.

## Versioning and recovery

Before writing, moving or deleting an entry point, list, topic or protocol, follow the steps below. Explicit erasure takes precedence over traceability. Never copy information marked for erasure into history or new backups, or restore it from older versions. If recovery requirements conflict with erasure, pause before copying or changing anything and clarify the scope with the user.

1. **Lock and reread.** Next to the shared list, create `.initmem/` if needed, then atomically create the directory `.initmem/write.lock` to acquire the shared lock. Wait and retry if it exists. Reread affected files under the lock. Pause all writers before clearing an abandoned lock.
2. **Compare before backing up.** For each complete original, reuse a byte-identical version in Git or existing backups, recording its version identifier and file path. Do not duplicate it. Otherwise copy to a fresh version directory under `.initmem/backups/`, preserve the relative path, and verify byte equality. Verify recovery before changing the original.
3. **Write and check.** Merge into the reread original and write. Confirm only intended differences and check references before releasing the lock. On failure, repair or undo the current change under the lock, verifying affected entry points, instructions, and the list are usable before release.

To undo one change, reverse only its effect on current entries, topics, and references. Preserve later valid changes. If a later edit overlaps and the intended result is unclear, ask only about the ambiguous part.

## Files and references

- **Protocol** (default `INITMEM.md`). Defines how to read, write, and maintain memory.
- **Memory list** (default `MEMORY.md`). Current conclusions, one Markdown bullet per line, stating the conclusion and its conditions even with links hidden.
- **Topic file** (`memory/<topic>.md`). Create as needed. Start with the question it answers, then evidence, details, or exceptions. Keep each detail in one place; resolve links relative to the containing file.
- **History index**: A separate topic under the same write and recovery rules. Create it at the first transition (default `memory/archive.md`; choose a free path if taken). Link it from list navigation; never preload it. No backfill required.
  - With links hidden, each short record must identify the original name, known aliases, successor and affected resources, scope and instance, end date (or verification date if unknown), what changed, what remains and what cannot be inferred. Cite evidence or link to the sole detailed account. For example, check each service state separately: whether it is running, whether it is enabled, whether it is masked, whether it is installed, whether its definition is available, and whether its data remains. Not found is not proof of deletion. Bound earlier records by period when a name returns.

Keep each operating instruction in one place, loaded through every applicable agent’s persistent entry point. Store on-demand facts, decisions, and evidence in the list or topics. Entry point and list may share a file; distinguish instructions, navigation, and list contents.

## Maintenance

Stay within the requested scope of the active memory collection. Never put local-only names, content or links in shared files. A full review covers the collection’s actual entry points, list, and all topics, including unreferenced files. When listing topics, include ignored files only in known topic directories. Verify conclusions against sources and context, merge equivalents under the revision rules, preserve unresolved disagreements, repair links, and make valid topics reachable from the list.

Check persistent entry-point size so it does not exceed agent loading limits or crowd out context. Before moving content, identify which agents each instruction applies to; keep only always-needed operating constraints in the entry point, and move on-demand facts, background, and decisions to the list or topics, preserving evidence and conditions. Write the new location, then switch links. From every affected actual entry point, verify protocol and shared-list access, automatic instruction loading, and retrieval by original questions and conditions. Remove old content only after the new location works, then recheck.

Remove redundant backups only after verifying another complete, recoverable copy and recording its location, never solely by age or count. Report the basis for maintenance and remaining uncertainties.

## Setup

Inspect the current workspace and the agent's persistent entry point. Follow existing links to find the authoritative list and any local protocol. In a version-controlled repository (such as Git), if the scope is unspecified, ask whether to track and share memory or keep it local.

For local-only use:

- Check tracking for entry points, memory files and files under `.initmem/`. Local exclusions such as `.git/info/exclude` do not untrack files. Reuse an existing entry point unchanged, even if tracked, only if it points to local memory and the agent verifiably loads the complete index.
- Use untracked paths for any new local entry point, local memory files, and `.initmem/`. Exclude them locally and record a rule not to commit them.
- Do not change shared files, including tracked entry points and shared ignore files, without permission. If you cannot set up and verify automatic loading of the local index without such changes, explain why and wait for the user’s approval. Never claim automatic loading without verification.

Preserve existing files, choose unused paths for new ones, and merge existing memories by meaning. On first setup, use the official protocol, keep its original as the update baseline described below, and extract supported, reusable conclusions from available sources and context. For an existing installation, follow the protocol update rules.

Configure the entry-point index if needed, verify protocol, section, and list paths, and report their locations. If an existing persistent entry point is overly long or mixes in substantial on-demand information, notify the user and offer to split it under the maintenance rules after confirmation. With supported conclusions, suggest one ordinary question for a fresh conversation.

## Protocol updates

To update initmem, download the [official protocol](https://initmem.com/INITMEM.md) to a temporary location. Check its version, YAML name `initmem memory protocol`, and heading `# initmem memory protocol`, then read the full text. If retrieval or validation fails, stop and report the reason.

Keep the exact official text last adopted at `.initmem/upstream/INITMEM.md` beside the memory list. For an older installation without this baseline, use the official release asset for its recorded version and language. If the local and downloaded texts already match, they can establish the baseline directly. If the earlier original cannot be verified, preserve the local files and report what is missing.

Under the shared lock, compare the download with the current baseline. If identical, report the installed version and finish without rewriting either file. Otherwise, protect the local original under the versioning and recovery process, and merge the official changes since the baseline into the current text, preserving local customizations. If a conflict needs user input, release the lock before asking. Reacquire it and reread the files before resuming. Apply the complete entry-point index subject to setup permissions, verify triggers and links, and replace the baseline with the downloaded original only after the update succeeds.
