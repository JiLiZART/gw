## Why

With changes spread across many directories, finding one file in a long patch interrupts review. `gw diff -i` lets reviewers jump to a file by name and compare old and new lines while keeping their place in the tree.

## What Changes

- Open a read-only, full-screen viewer for `gw diff -i` or `gw diff --interactive` alone when both input and output are terminals. Show the index-to-work-tree changes from plain `git diff`.
- Put an expandable file tree on the left. Press `/` or `Ctrl-F` to fuzzy-search file names, including files inside collapsed directories. Preview the selected file immediately on the right.
- Start in **Combined** mode (`u`, unified patch). Press `s` for **Side by side** with the old lines on the left and new lines on the right. Keep the same file and hunk in view when switching.
- Show line numbers, green additions, red deletions, distinct hunk headers and a shortcut bar. Preserve readable markers without color.
- Keep ordinary `gw diff`, other argument combinations and non-terminal calls on the existing Git passthrough path.

## Capabilities

### New Capabilities

- `diff-interactive` defines the viewer, navigation, fuzzy search, diff layouts and terminal behavior.

### Modified Capabilities

- `passthrough` reserves the two interactive invocations on terminals and preserves every other diff invocation.

## Impact

- `apps/gw` handles dispatch, Git queries and the terminal session. `crates/gw-render` owns the tree, search and rendering. `crates/gw-parse` supplies structured patch data.
- Update CLI usage, README and tests. Reuse the existing terminal stack and fuzzy matcher. No new dependency or change to other viewers is expected.
