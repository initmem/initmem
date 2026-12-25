---
name: initmem memory protocol
version: v0.1.12
release_date: '2026-12-25'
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

Name initmem in the persistent instructions the agent actually loads. Include this index with adjusted paths. Use one authoritative list per collection.

- **Retrieve**: Check the [list](MEMORY.md) first. Follow [Retrieval](INITMEM.md#retrieval) for local or personal settings and to trace named misses. Trace before introducing, reviewing or changing an item even on hits. Otherwise stop when sufficient.
- **Update**: Inspection alone is read-only. Follow [Maintenance](INITMEM.md#maintenance) when requested. Apply [Writing and revision](INITMEM.md#writing-and-revision) now for explicit requests and corrections. Otherwise keep only what changes future decisions or actions. Skip unchanged entries.
- **Protect**: Follow [Versioning and recovery](INITMEM.md#versioning-and-recovery) to prevent overwrites. Reread before writing. Check changes and links afterward. Keep local-only content private. Explicit erasure takes priority over retention.

## Retrieval

Read the authoritative list at the actual entry point’s path, even if ignored. Never substitute published templates. Skip topics when the list suffices and no trace is due. For missing conditions, exceptions or evidence, read the relevant linked passages, then search topics and original sources only for remaining gaps. Reuse unchanged content already read. Do not generalize from one case.

For machine settings, personal preferences or local tools, also read the verified [local supplement](#setup) if present, even if ignored. It cannot override shared rules. Skip local topics in unrelated searches. Trace local history via the supplement only.

Trace [history](#history) on a named miss. Even on a hit, trace before introducing, installing, enabling, restoring, upgrading, migrating, replacing, cleaning up, removing or reviewing a specific item.

Stay within this collection. Include ignored files in fallback searches only inside known topic directories. Exclude the registered history index from routine and fallback searches. Use `.initmem/backups/` and `.initmem/upstream/` only for version checks, tracing, recovery, backup maintenance or protocol updates. Report broken links and defer only decisions or actions depending on missing evidence.

## Writing and revision

Handle explicit requests to remember or correct something before the task ends. Otherwise ask: would missing this knowledge lead to a wrong decision, avoidable rework or a repeated explanation from the user? Keep supported conclusions that change future work. Skip task progress, transient states verifiable live and routine results already logged. Capture reusable reasons and conditions with links to existing evidence.

Check the loaded instructions, list and relevant sources for equivalent meaning. Revise the authoritative text within authorization. Keep rules that must always apply in the persistent instructions. When a rule moves there, retire duplicate list text and retain only distinct facts or reasons. A correction needs no second entry. Route machine-specific or personal details to the [local supplement](#setup) in shared projects. If covered, leave files untouched. No write lock or backup is needed just to check. Make explicitly requested wording edits in place. For actual changes follow [Versioning and recovery](#versioning-and-recovery).

- Add new conclusions at the top. For material changes, revise the existing entry and move it to the top. Group by topic when it helps detect duplicates. Apply this ordering within each group. Order reflects revision time only. State scope and period. Date and source volatile facts. Qualify isolated observations by environment and date.
- Resolve apparent conflicts by scope and time. Keep disagreements unresolved where evidence is insufficient under matching conditions. Preserve validity periods, negations and exceptions. Check [History](#history) for lapsed conclusions or merges involving old names. Remove or qualify obsolete content and update related references.

## Versioning and recovery

For entry points, lists, topics and protocols, **explicit erasure takes priority**. Never copy material marked for erasure into history or new backups, or restore it from older versions. If recovery requirements conflict, clarify scope before copying or changing anything.

1. **Prevent overwrites.** For a routine edit to a single entry point, list or ordinary topic, skip locking only if access is guaranteed exclusive or all writers share a mechanism that atomically rejects stale writes and prevents conditional writes from overlapping locked operations. Never bypass an existing lock. A prior lock check, clean Git status or atomic replacement alone is insufficient.
   Otherwise, including full maintenance, migrations, history, protocol and multi-file changes, create `.initmem/` as needed beside the list and acquire the shared lock by atomically creating the directory `.initmem/write.lock`. Local supplements use the same lock. Wait and retry on contention. Clear a stale lock only after confirming the owner has stopped and pausing all writers. Age alone is insufficient.
2. **Reread and protect.** Reread affected originals under protection. Reassess the change. On conflict reread and merge, never force.
   - Create new files exclusively. For one insertion in a standalone list or ordinary topic preserving all prior bytes and touching no other file, verify the proposed diff, write atomically preserving permissions and retain the original until verified. No separate backup needed. If any condition fails, use the next rule.
   - Otherwise, including overwrites, deletions, moves and entry point, history or protocol changes, ensure each existing original is fully recoverable first. For a byte-identical Git version, durable snapshot or existing backup, record version and path without adding a list entry. Otherwise copy to a fresh version directory under `.initmem/backups/` preserving relative paths and verify byte equality. Apply the erasure rule above.
3. **Verify.** Limit the edit to relevant content. Check the actual diff and affected links after writing. On failure repair or reverse this change under equivalent protection. Confirm entry points, rules and list work before releasing any lock. Undo only the requested change, preserving later valid changes. Ask only about ambiguous overlaps.

## Files and references

A list alone can hold everyday memory. Index each topic only in its own layer’s list. Keep project documentation links intact. Create topics and history only when needed.

- `INITMEM.md` defines the protocol. Keep each operating instruction in one place loaded through each applicable agent’s persistent entry point. A combined entry point and list must distinguish instructions, navigation and conclusions.
- `MEMORY.md` holds current conclusions, one Markdown bullet per line, understandable with conditions even when links are hidden.
- Create `memory/<topic>.md` for extended details, exceptions or evidence. Start with the question it answers and link from the list. Maintain details once. Resolve links relative to the containing file.

## History

**Lookup.** Use only the index path registered in list navigation, even if ignored. Match relevant records by original name, alias, successor or affected resource. Check scope, instance and period. No index or match does not prove prior absence. Consult related evidence for remaining gaps. History neither overrides verified current facts nor authorizes action.

**Retention.** Before revising the list, record retirement, replacement or partial loss of scope of a documented named item. Archive lapsed decisions involving old names, replacements, ongoing restrictions or risk of mistaken restoration or authorization. Keep formerly valid names discoverable across merges. Refine ordinary preferences in place. Skip history for corrections of errors, mere duplicates, transient observations and explicit erasure.

At the first transition create a separate topic (`memory/archive.md` or an unused path if taken). Register it in list navigation without preloading it. No backfill required. Even with links hidden, identify original name, known aliases, successor, affected resources, scope and instance, end date (verification date if unknown), what ended, what remains, and unknowns. Cite or link evidence. Distinguish periods when names recur.

Verify applicable states independently within authorized scope. Mark unverified states explicitly unknown. For a retired service check running, enabled, masked, installed, definition availability and data retention separately. Not found does not mean deleted. Keep current restrictions in the list. Consolidate any necessary retirement notice in one list entry. Drop incidental archive references elsewhere in the list. Mark directly accessible obsolete topic claims and link their transitions. Annotate references to immutable sources instead of altering them.

## Maintenance

Inspection alone is read-only. Limit scoped maintenance to the requested material and necessary references. For full maintenance, apply the current protocol to all actual entry points, the list, any local supplement and every topic, including legacy records and unreferenced or ignored files in known topic directories. Keep local-only names, content and links out of shared files.

**Review structure.** Within scope, compare loaded rules, list entries and topics. What would need updating twice? Look for conflicting intent, competing indexes, misplaced local details, obsolete versions and outdated workarounds. Can required rules be missed? Could seldom-used details load on demand?

Fix clear issues within authorization. For unclear intent, changes of scope or edits beyond the request, keep the affected text and group questions with locations, impact and recommendations. Continue independent work. Release locks before asking and recheck under protection on resuming. Memory maintenance alone does not authorize rewriting project instructions.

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

**Local supplement.** In shared Git projects, use `MEMORY.local.md` beside the shared list only when needed. Put machine-specific or personal topics in `memory/local/`. Register local topics and history only in the supplement. Keep shared decisions in shared memory. Never store secrets.

Before reading or writing, use `git ls-files` to verify that local paths are untracked. Confirm existing files belong to this layer from local configuration, an explicit purpose marker or user confirmation. A matching name or ignore rule is insufficient. Skip and report uncertain files. Leave exclusions unchanged on reads.

Choose free paths for new files and state the supplement’s purpose when creating it. Before writing, verify that local paths, `.initmem/write.lock/` and `.initmem/backups/` are untracked. Locate the local exclude file with `git rev-parse --git-path info/exclude`, add missing repository-relative exclusions and verify with `git check-ignore`. Stop the affected write on collision or failed isolation. Do not edit shared files to enable this layer.

## Protocol updates

An update alone synchronizes only the protocol, entry index and baseline. When [maintenance](#maintenance) is also requested, first update successfully or confirm the protocol is current. Release the update lock, then run maintenance under the effective protocol.

To update initmem, download the [official protocol](https://initmem.com/INITMEM.md) to a temporary location. Check its version, YAML name `initmem memory protocol`, and heading `# initmem memory protocol`, then read the full text. If retrieval or validation fails, stop and report the reason.

Keep the exact official text last adopted at `.initmem/upstream/INITMEM.md` beside the memory list. For an older installation without this baseline, use the official release asset for its recorded version and language. If the local and downloaded texts already match, they can establish the baseline directly. If the earlier original cannot be verified, preserve the local files and report what is missing.

Under the shared lock, compare the download with the current baseline. If identical, report the installed version and leave both files unchanged. Otherwise, protect the local original under the versioning and recovery process, and merge the official changes since the baseline into the current text, preserving local customizations. If a conflict needs user input, release the lock before asking. Reacquire it and reread the files before resuming. Apply the complete entry-point index subject to setup permissions, verify triggers and links, and replace the baseline with the downloaded original only after the update succeeds.
