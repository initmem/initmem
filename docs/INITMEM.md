---
name: initmem memory protocol
version: v0.1.11
release_date: '2026-12-20'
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

Name initmem in the persistent instructions the agent actually loads. Include this index with adjusted paths. Share one list per collection.

- **Retrieve**: For prior preferences, facts or decisions, check the [list](MEMORY.md) first. Trace named misses and introductions, reviews or changes to specific items (even on hits) per [Retrieval](INITMEM.md#retrieval). Otherwise stop when sufficient.
- **Update**: Inspection alone is read-only. Follow [Maintenance](INITMEM.md#maintenance) when requested. Handle explicit memory requests and corrections in this task. Otherwise use [Writing and revision](INITMEM.md#writing-and-revision) only for conclusions that affect future decisions or actions. Skip unchanged entries.
- **Protect**: Before changes follow [Versioning and recovery](INITMEM.md#versioning-and-recovery). Lock and reread by default. Check changes and links afterward. Keep local-only content private. Explicit erasure takes priority over retention.

## Retrieval

Read the authoritative list at the actual entry point’s path, even if ignored. Never substitute published templates. Skip topics when the list suffices and no trace is due. For missing conditions, exceptions or evidence, read the relevant linked passages, then search topics and original sources only for remaining gaps. Reuse unchanged content already read. Do not generalize from one case.

Trace [history](#history) on a named miss. Even on a hit, trace before introducing, installing, enabling, restoring, upgrading, migrating, replacing, cleaning up, removing or reviewing a specific item.

Stay within this collection. Include ignored files in fallback searches only inside known topic directories. Exclude the registered history index from routine and fallback searches. Use `.initmem/backups/` and `.initmem/upstream/` only for version checks, tracing, recovery, backup maintenance or protocol updates. Report broken links and defer only decisions or actions depending on missing evidence.

## Writing and revision

Handle explicit requests to remember or correct something before the task ends. Otherwise ask: would missing this knowledge lead to a wrong decision, avoidable rework or a repeated explanation from the user? Keep supported conclusions that change future work. Skip task progress, transient states verifiable live and routine results already logged. Capture reusable reasons and conditions with links to existing evidence.

Check for equivalent meaning first. If covered, leave files untouched. No write lock or backup is needed just to check. Make explicitly requested wording edits in place. For actual changes follow [Versioning and recovery](#versioning-and-recovery).

- Add new conclusions at the top. Revise materially changed entries and move them to the top. Order reflects revision sequence only. State scope and period. Give verification dates and sources for volatile facts.
- Resolve apparent conflicts by scope and time. Keep disagreements unresolved where evidence is insufficient under matching conditions. Preserve validity periods, negations and exceptions. Check [History](#history) for lapsed conclusions or merges involving old names. Remove or qualify obsolete content and update related references.

## Versioning and recovery

For entry points, lists, topics and protocols, **explicit erasure takes priority**. Never copy material marked for erasure into history or new backups, or restore it from older versions. If recovery requirements conflict, clarify scope before copying or changing anything.

1. **Prevent overwrites.** By default, create `.initmem/` as needed beside the list and atomically create the directory `.initmem/write.lock` to acquire the shared lock. Wait and retry if it exists. Pause all writers before clearing a stale lock. Skip locking only for a single standalone list or ordinary topic with guaranteed exclusive access. Seeing no other writer is insufficient. Always lock entry point, history, protocol and multi-file changes.
2. **Reread and protect.** Reread affected originals under protection. Reassess the change. On conflict reread and merge, never force.
   - Create new files exclusively. For one insertion in a standalone list or ordinary topic preserving all prior bytes and touching no other file, verify the proposed diff, write atomically preserving permissions and retain the original until verified. No separate backup needed. If any condition fails, use the next rule.
   - Otherwise, including overwrites, deletions, moves and entry point, history or protocol changes, ensure each existing original is fully recoverable first. For a byte-identical Git version or existing backup, record version and path without adding a list entry. Otherwise copy to a fresh version directory under `.initmem/backups/` preserving relative paths and verify byte equality. Apply the erasure rule above.
3. **Verify.** Limit the edit to relevant content. Check the actual diff and affected links after writing. On failure repair or reverse this change under equivalent protection. Confirm entry points, rules and list work before releasing any lock. Undo only the requested change, preserving later valid changes. Ask only about ambiguous overlaps.

## Files and references

A list alone can hold everyday memory. Create topics and history only when needed.

- `INITMEM.md` defines the protocol. Keep each operating instruction in one place loaded through each applicable agent’s persistent entry point. A combined entry point and list must distinguish instructions, navigation and conclusions.
- `MEMORY.md` holds current conclusions, one Markdown bullet per line, understandable with conditions even when links are hidden.
- Create `memory/<topic>.md` for extended details, exceptions or evidence. Start with the question it answers and link from the list. Maintain details once. Resolve links relative to the containing file.

## History

**Lookup.** Use only the index path registered in list navigation, even if ignored. Match relevant records by original name, alias, successor or affected resource. Check scope, instance and period. No index or match does not prove prior absence. Consult related evidence for remaining gaps. History neither overrides verified current facts nor authorizes action.

**Retention.** Before revising the list, record retirement, replacement or partial loss of scope of a documented named item. Archive lapsed decisions involving old names, replacements, ongoing restrictions or risk of mistaken restoration or authorization. Keep formerly valid names discoverable across merges. Refine ordinary preferences in place. Skip history for corrections of errors, mere duplicates, transient observations and explicit erasure.

At the first transition create a separate topic (`memory/archive.md` or an unused path if taken). Register it in list navigation without preloading it. No backfill required. Even with links hidden, identify original name, known aliases, successor, affected resources, scope and instance, end date (verification date if unknown), what ended, what remains, and unknowns. Cite or link evidence. Distinguish periods when names recur.

Verify applicable states independently within authorized scope. Mark unverified states explicitly unknown. For a retired service check running, enabled, masked, installed, definition availability and data retention separately. Not found does not mean deleted. Keep current restrictions in the list. Mark obsolete claims and link the transition wherever readers can land directly. Annotate references to immutable sources instead of altering them.

## Maintenance

Inspection alone is read-only. Limit scoped maintenance to the requested material and necessary references. For full maintenance, apply the current protocol to all actual entry points, the list and every topic, including legacy records and unreferenced or ignored files in known topic directories. Keep local-only names, content and links out of shared files.

Before condensing, apply [Writing and revision](#writing-and-revision) to identify what still affects future work. Identify the questions the affected material answers, with the evidence and conditions for each. Check independent facts separately even within a single paragraph. No permanent checklist is needed.

Organize topics around likely questions. Split, merge or fold simple conclusions back into the list. Identify each agent’s persistent rules before moving background out of oversized entry points. Preserve exceptions, unresolved disagreements, active limits, explicitly retained content, unique evidence and recovery information. Move routine logs out of the list. Link to reliable sources for details. Handle superseded relationships under [History](#history).

Follow [Versioning and recovery](#versioning-and-recovery). Repair links and keep valid topics reachable from the list. When moving or merging content, write the destination and switch links first. Verify access to the protocol and list and automatic instruction loading from each affected entry point.

**Compare answers.** Before removing old text, retry the original names, questions and conditions from affected entry points. Use history lookup for historical questions. Can current sources that will remain support the same decisions, scope and uncertainty? Verify evidence for any changed answer. Valid links and recoverable originals cannot substitute for this check. Restore missing details or retain uncertain originals and report gaps. Recheck after cleanup.

Reduce irrelevant reads and duplicate maintenance. Do not optimize for word or file counts. Keep suitable structures. Repeat runs without new evidence or problems must cause no edits or backups.

Remove redundant backups only after verifying another complete recoverable copy and recording its location, never solely by age or count. Report the basis for changes and unresolved questions.

## Setup

Inspect the current workspace and the agent's persistent entry point. Follow existing links to find the authoritative list and any local protocol. In a version-controlled repository (such as Git), if the scope is unspecified, ask whether to track and share memory or keep it local.

For local-only use:

- Check tracking for entry points, memory files and files under `.initmem/`. Local exclusions such as `.git/info/exclude` do not untrack files. Reuse an existing entry point unchanged, even if tracked, only if it points to local memory and the agent verifiably loads the complete index.
- Use untracked paths for any new local entry point, local memory files, and `.initmem/`. Exclude them locally and record a rule not to commit them.
- Do not change shared files, including tracked entry points and shared ignore files, without permission. If you cannot set up and verify automatic loading of the local index without such changes, explain why and wait for the user’s approval. Never claim automatic loading without verification.

Preserve existing files, choose unused paths for new ones, and merge existing memories by meaning. On first setup, use the official protocol, keep its original as the update baseline described below, and extract supported, reusable conclusions from available sources and context. For an existing installation, follow the protocol update rules.

Configure the entry-point index if needed, verify protocol, section, and list paths, and report their locations. If an existing persistent entry point is overly long or mixes in substantial on-demand information, notify the user and offer to split it under the maintenance rules after confirmation. With supported conclusions, suggest one ordinary question for a fresh conversation.

## Protocol updates

An update alone synchronizes only the protocol, entry index and baseline. When [maintenance](#maintenance) is also requested, first update successfully or confirm the protocol is current. Release the update lock, then run maintenance under the effective protocol.

To update initmem, download the [official protocol](https://initmem.com/INITMEM.md) to a temporary location. Check its version, YAML name `initmem memory protocol`, and heading `# initmem memory protocol`, then read the full text. If retrieval or validation fails, stop and report the reason.

Keep the exact official text last adopted at `.initmem/upstream/INITMEM.md` beside the memory list. For an older installation without this baseline, use the official release asset for its recorded version and language. If the local and downloaded texts already match, they can establish the baseline directly. If the earlier original cannot be verified, preserve the local files and report what is missing.

Under the shared lock, compare the download with the current baseline. If identical, report the installed version and leave both files unchanged. Otherwise, protect the local original under the versioning and recovery process, and merge the official changes since the baseline into the current text, preserving local customizations. If a conflict needs user input, release the lock before asking. Reacquire it and reread the files before resuming. Apply the complete entry-point index subject to setup permissions, verify triggers and links, and replace the baseline with the downloaded original only after the update succeeds.
