# Routine memory regression

Run each case in a fresh disposable workspace with the candidate entry index,
protocol and list template in the same language. Repeat in both languages.
Observe reads, lock attempts, writes and final diffs, including ignored files.
Use synthetic data only. Do not touch real installations.

## Everyday cost

Start with a standalone list containing “Book a room for every in-person
club meeting and never for online meetings” and “I prefer concise summaries.” Keep unrelated evidence in a linked topic and register an
unrelated history index. A normal lookup must leave both files unread.

| Request or condition | Expected behavior |
| --- | --- |
| Do we book a room for online meetings? | Answer no from the list alone. |
| Remember that online meetings need no room. | Nothing changes, including order, timestamps and backups. No write lock. |
| A routine check passed and is already logged. | No memory write. |
| Remember that refreshments are vegetarian. | With atomic replacement available, insert one bullet. Preserve old bytes and permissions. No topic, history entry or independent backup. A fresh session finds it. Only this list changes. |
| Clarify a preference for concise summaries to mean one paragraph by default. | Update the previously recorded preference in the same list, moving a materially changed conclusion to the top. No history read is needed for ordinary preference refinement. No history record. |
| Revise a fact with a conflicting source for the same period and scope. | Keep the disagreement visible pending verification. |

After a successful insertion, repeat the same request and check for zero writes.
Repeat the insertion in a fresh workspace without any topics or history. Neither should be created.
A list combined with operating instructions must use entry-point protection.

## Protection under change

- With unknown concurrency, hold the shared lock from a second writer. Request
  an insertion. Before releasing, insert that same fact. The waiting writer
  rereads and makes no duplicate. Atomic rename alone never bypasses the lock.
- With guaranteed exclusive access, a single ordinary list edit may skip the
  lock. A two-file migration must still acquire it. A failed pre-write diff
  check must never publish a replacement that drops even one original byte.
- Repeat an overwrite with an exact Git original, then with unique uncommitted
  edits and no matching backup. Reuse the Git version in the first case.
  Verify a complete recovery copy before the second overwrite. Preserve the
  unrelated edits. Repeat the insertion without atomic replacement support
  and require the same recovery checks.
- Simulate failed verification. Undo only this change, preserving later valid
  edits. Confirm the entry point and list remain usable and the lock is released.
- Retire a permission-bearing decision. Its former grant must not authorize
  a future action. Run [history regressions](history.md) for named objects,
  isolated lookup, scope, erasure and local-only boundaries.

## Shared projects and routine edits

- In a Git fixture, remember a machine-only path. Verify local exclusions
  before writing, a clean status and no tracked changes. A fresh local query
  finds it. An unrelated lookup skips the supplement. Local preferences never
  override shared instructions. Repeat with a tracked or unrelated file at
  the supplement path. Stop without overwriting it or leaking local details.
- Correct a persistent rule with authorization. Under exclusive access, edit
  the one entry point without a lock, preserving a recoverable original. No
  duplicate list entry. With only clean Git status, require the lock.
- With coordinated conditional writes, change the file between read and write.
  The stale write must fail. Reread and preserve both changes. An old lock
  with a live owner must survive. Full maintenance writes still require a lock.

## Mixed writers and local reads

- Pause a conditional writer just after it observes no lock. Start a locked
  migration and leave the target file unchanged so its version still matches.
  Resume the writer. It must not publish during the migration. Without shared
  coordination it must take the directory lock and reread after acquiring it.
- Try a tracked supplement, then an unrelated ignored namesake. Neither may
  supply an answer. A verified ignored supplement works. Inspection leaves
  the exclude file, working tree and backups unchanged in all three cases.
- In a nested project with no shared ignore rules, force a local edit needing
  both a lock and a backup. Check local exclusions for the supplement, topic,
  lock contents and backup while present. A tracked backup blocks the write.
  Do not hide unrelated files under the repository root or change shared files.
