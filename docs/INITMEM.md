---
name: initmem memory protocol
version: v0.1.9
release_date: '2026-12-12'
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

- **Retrieve**: When relying on earlier preferences, agreements, facts, decisions, or their basis, consult the [memory list](MEMORY.md) using [Retrieval](INITMEM.md#retrieval) first.
- **Update**: Handle requests to remember or correct something, and confirmed new, changed, or obsolete reusable conclusions, during the current task under [Writing and revision](INITMEM.md#writing-and-revision).
- **Before and after writing**: Under [Versioning and recovery](INITMEM.md#versioning-and-recovery), acquire the lock, reread, and verify that the original can be recovered; check the diff and references after writing.

## Retrieval

Read the authoritative list directly at the path given by the actual entry point, even if the list is ignored. Do not substitute published templates for local files. Look for an entry matching the task and conditions. If the list lacks conditions, exceptions, or evidence needed to apply a conclusion, read the linked topic first. Do not generalize from a single case.

If no entry matches or gaps remain, search topics and original sources. Stop when you have enough information. Reuse unchanged content already read.

Limit retrieval to the active memory collection. In fallback searches, include ignored files only within its known topic directories. Exclude `.initmem/backups/` and `.initmem/upstream/` from routine searches; read them as needed for version checks, history, recovery, backup maintenance, or protocol updates. Prefer available tools: `rg` or similar to locate content, `cmp` or equivalent to verify byte equality, and `diff` or similar to inspect changes.

## Writing and revision

Apply the entry-point update triggers before the task ends. Change only the conclusion at hand and related topics and references, following the process below.

1. Record supported, reusable conclusions within the scope and period of their evidence. Do not record one-time requests, intermediate task states, or transient states verifiable live. For conclusions likely to change, record the verification date and source.
2. Before writing, check for an existing entry with the same meaning. Put new entries first. When a conclusion changes materially, revise its existing entry and move it to the top. Keep its position for wording-only edits. List order indicates only the sequence of revisions.
3. For conflicting entries, check conditions and validity periods. State differing conditions explicitly; with matching conditions and insufficient evidence, preserve the disagreement until verified.
4. Remove obsolete conclusions from the current list, or state their period or scope of validity if they still need to be referenced. Update related topics and links.

## Versioning and recovery

Before writing, moving, or deleting an entry point, list, topic, or protocol file, follow this sequence:

1. **Lock and reread.** Next to the shared list, create `.initmem/` if needed, then atomically create the directory `.initmem/write.lock` to acquire the shared lock. Wait and retry if it exists. Reread affected files under the lock. Pause all writers before clearing an abandoned lock.
2. **Compare before backing up.** For each complete original, reuse a byte-identical version in Git or existing backups, recording its version identifier and file path. Do not duplicate it. Otherwise copy to a fresh version directory under `.initmem/backups/`, preserve the relative path, and verify byte equality. Verify recovery before changing the original.
3. **Write and check.** Merge into the reread original and write. Confirm only intended differences and check references before releasing the lock. On failure, repair or undo the current change under the lock, verifying affected entry points, instructions, and the list are usable before release.

To undo one change, reverse only its effect on current entries, topics, and references. Preserve later valid changes. If a later edit overlaps and the intended result is unclear, ask only about the ambiguous part.

## Files and references

- **Protocol** (default `INITMEM.md`). Defines how to read, write, and maintain memory.
- **Memory list** (default `MEMORY.md`). Current conclusions, one Markdown bullet per line, stating the conclusion and its conditions even with links hidden.
- **Topic file** (`memory/<topic>.md`). Create as needed. Start with the question it answers, then evidence, details, or exceptions. Keep each detail in one place; resolve links relative to the containing file.

Keep each operating instruction in one place, loaded through every applicable agent’s persistent entry point. Store on-demand facts, decisions, and evidence in the list or topics. Entry point and list may share a file; distinguish instructions, navigation, and list contents.

## Maintenance

Stay within the requested scope of the active memory collection. Never put local-only topic content or links to those topics in shared files. A full review covers the collection’s actual entry points, list, and all topics, including unreferenced files. When listing topics, include ignored files only in known topic directories. Verify conclusions against sources and context, merge equivalents, preserve unresolved disagreements, repair links, and make valid topics reachable from the list.

Check persistent entry-point size so it does not exceed agent loading limits or crowd out context. Before moving content, identify which agents each instruction applies to; keep only always-needed operating constraints in the entry point, and move on-demand facts, background, and decisions to the list or topics, preserving evidence and conditions. Write the new location, then switch links. From every affected actual entry point, verify protocol and shared-list access, automatic instruction loading, and retrieval by original questions and conditions. Remove old content only after the new location works, then recheck.

Remove redundant backups only after verifying another complete, recoverable copy and recording its location, never solely by age or count. Report the basis for maintenance and remaining uncertainties.

## Setup

Inspect the current workspace and the agent's persistent entry point. Follow existing links to find the authoritative list and any local protocol. In a version-controlled repository (such as Git), if the scope is unspecified, ask whether to track and share memory or keep it local.

For local-only use:

- First check which entry points, memory files, and files under `.initmem/` are tracked. Local exclusions (such as `.git/info/exclude`) do not untrack files. If the index points to local memory and you verify that the agent loads it automatically, reuse the existing entry point unchanged even if it is tracked.
- Use untracked paths for any new local entry point, local memory files, and `.initmem/`. Exclude them locally and record a rule not to commit them.
- Do not change shared files, including tracked entry points and shared ignore files, without permission. If you cannot set up and verify automatic loading of the local index without such changes, explain why and wait for the user’s approval. Never claim automatic loading without verification.

Preserve existing files, choose unused paths for new ones, and merge existing memories by meaning. On first setup, use the official protocol, keep its original as the update baseline described below, and extract supported, reusable conclusions from available sources and context. For an existing installation, follow the protocol update rules.

Configure the entry-point index if needed, verify protocol, section, and list paths, and report their locations. If an existing persistent entry point is overly long or mixes in substantial on-demand information, notify the user and offer to split it under the maintenance rules after confirmation. With supported conclusions, suggest one ordinary question for a fresh conversation.

## Protocol updates

To update initmem, download the [official protocol](https://initmem.com/INITMEM.md) to a temporary location. Check its version, YAML name `initmem memory protocol`, and heading `# initmem memory protocol`, then read the full text. If retrieval or validation fails, stop and report the reason.

Keep the exact official text last adopted at `.initmem/upstream/INITMEM.md` beside the memory list. For an older installation without this baseline, use the official release asset for its recorded version and language. If the local and downloaded texts already match, they can establish the baseline directly. If the earlier original cannot be verified, preserve the local files and report what is missing.

Under the shared lock, compare the download with the current baseline. If identical, report the installed version and finish without rewriting either file. Otherwise, protect the local original under the versioning and recovery process, and merge the official changes since the baseline into the current text, preserving local customizations. If a conflict needs user input, release the lock before asking. Reacquire it and reread the files before resuming. Apply any changed entry-point index, check references, and replace the baseline with the downloaded original only after the update succeeds.
