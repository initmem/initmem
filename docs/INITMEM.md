---
name: initmem memory protocol
version: v0.1.4
release_date: '2026-12-02'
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

## Files and references

- **Entry point.** In the persistent instructions the agent actually loads, identify initmem, link the protocol and the list, and include this cue: “Before answering, deciding, or acting, consult memory if you rely on earlier preferences, agreements, facts, decisions, or their basis. Handle requests to remember something or correct an existing memory during the current task, following the protocol. If you confirm a reusable new conclusion or find that an earlier one has changed or expired, update memory before the task ends.” All entry points for the same collection share one list. The entry point and list may occupy the same file.
- **Protocol** (default `INITMEM.md`). Defines how to read, write, and maintain memory.
- **Memory list** (default `MEMORY.md`). Holds current conclusions, one per Markdown bullet on a single line. Each entry states the conclusion and the conditions under which it applies, even if its links are hidden.
- **Topic file** (`memory/<topic>.md`). Create one when a conclusion needs more detail. Open with the question the file answers, then give the evidence, details, or exceptions. Keep each detail in one place. Resolve relative links from the file containing the link.

## Retrieval

Follow the entry point to the list. Look for entries that match the task and its conditions. Follow links when you need to verify or expand a conclusion. If the list yields no match, search topic files and original sources. Stop once you have enough information. Skip unchanged files already read during this lookup.

## Setup

Inspect the current workspace and the agent's persistent entry point. Follow existing links to find the authoritative list and any local protocol. Preserve existing files, choose unused paths for new ones, and merge existing memories by meaning. On first setup, use the official protocol and keep its original as the update baseline described below. For an existing installation, follow the update rules.

Verify that the entry point leads to the actual protocol and list. Report their locations. If the list contains a supported conclusion, suggest one ordinary question it can answer in a fresh conversation.

## Writing and revision

Keep each operating instruction in one place and ensure every agent it applies to loads it through its persistent entry point. Put facts, decisions, and evidence for on-demand retrieval in the list or topics. Limit routine writes to the conclusion at hand and the topics and references it affects.

1. Record conclusions that have supporting evidence and are worth retrieving again. Keep each claim within the scope and time frame supported by its evidence. Treat a one-time request as applying only to that occasion. For a conclusion likely to change, include the verification date and source.
2. Before writing, check for an existing entry with the same meaning. Put new entries first. When a conclusion changes materially, revise its existing entry and move it to the top. Keep its position for wording-only edits.
3. When two entries appear to conflict, check their conditions and periods of validity. If their conditions differ, state each explicitly. If the conditions match and the evidence is inconclusive, preserve the disagreement until it can be verified. List order indicates only the sequence of revisions.
4. Remove obsolete conclusions from the current list, or state their period or scope of validity if they still need to be referenced. Update the related topics and links.

## Versioning and recovery

Before modifying, moving, or deleting an existing entry point, list, or topic file, verify that its complete current contents can be recovered. If a stored version matches exactly, record its version identifier and file path. Otherwise, copy the original into a fresh version directory under `.initmem/backups/`, preserving its relative path, and verify the copy byte for byte. Proceed once recovery is assured.

All writers to a shared collection use the same lock. Next to the shared list, create the parent directory `.initmem/` if needed, then acquire the lock by atomically creating the directory `.initmem/write.lock`. If it exists, wait and retry. Pause all writers before clearing an abandoned lock.

While holding the lock, reread the affected files, protect their current contents, merge your changes, and write. Check the diff and references before releasing the lock. If a write or check fails, repair or undo the current change while holding the lock. Verify that affected entry points, instructions, and the list are usable before releasing it. To undo one change, reverse only its effect on the current entries, topics, and references. Preserve later valid changes. If a later edit overlaps and the intended result is unclear, ask about that edit.

## Maintenance

When the user asks to organize a topic, review only the relevant entries, topic notes, and affected references. For a full review, inspect the persistent entry points, list, and every topic, including unreferenced files. Verify conclusions against available sources and context. During initial setup, also extract supported conclusions worth retrieving again.

Before moving content, identify which agents each operating instruction applies to. Move facts and decisions used on demand from entry points into the list or topics, preserving valid evidence, conditions, and unresolved disagreements. Write the new content first, then switch references. From each affected entry point that agents actually load, verify that it leads to the protocol and the shared list, that applicable instructions still load automatically, and that the original questions and conditions still lead to valid conclusions. Once the new location is in use, remove the old content and repeat the loading and retrieval checks from the affected entry points. If an entry point and list share a file, clearly distinguish operating instructions, memory navigation, and list contents.

Merge equivalent entries, investigate disagreements, repair broken references, and make every still-relevant topic reachable from the list. Read backups only for tracing history or recovery. Report the basis for revisions and anything that still needs verification.

## Protocol updates

To update initmem, download the [official protocol](https://initmem.com/INITMEM.md) to a temporary location. Check its version, YAML name `initmem memory protocol`, and heading `# initmem memory protocol`, then read the full text. If retrieval or validation fails, stop and report the reason.

Keep the exact official text last adopted at `.initmem/upstream/INITMEM.md` beside the memory list. For an older installation without this baseline, use the official release asset for its recorded version and language. If the local and downloaded texts already match, they can establish the baseline directly. If the earlier original cannot be verified, preserve the local files and report what is missing.

Under the shared lock, compare the download with the current baseline. If identical, report the installed version and finish without rewriting either file. Otherwise, protect the local original and merge the official changes since the baseline into the current local text. If a conflict needs user input, release the lock before asking. Reacquire it and reread the files before resuming. Apply any changed entry-point instructions, check the affected references, and replace the baseline with the downloaded original only after the update succeeds.
