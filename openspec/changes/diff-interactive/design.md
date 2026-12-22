## Context

`apps/gw/src/main.rs` currently passes every diff invocation to Git. The branch and status screens already separate Git and terminal I/O in `apps/gw` from Ratatui state and drawing in `gw-render`. Their line-oriented previews lack the old and new coordinates needed for aligned columns. See [the proposal](proposal.md) for the review workflow.

## Goals / Non-Goals

**Goals**

- Keep all Git reads independent of terminal width, search keystrokes that leave the same file selected, and mode switches.
- Use one patch representation for both layouts. Make the alignment and cursor behavior testable without a terminal.

**Non-Goals**

- Staging, editing, reverting, staged or revision comparisons in the TUI, and persistent preferences.
- Changing the other diff panes, adding an external pager, or implementing a merge editor.

## Decisions

### Dispatch only the exact command

Add `diff` to the usage and dispatch table with an explicit passthrough arm before the network fallback. Match a single argument with the existing `is_interactive` helper and require both TTYs. Scanning the whole argument vector could consume a file named `-i` after `--`. Keep the current non-TTY path unchanged, consistent with interactive branch calls.

### Load the inventory once and the selected patch on demand

Use a dedicated `apps/gw/src/diff_ui.rs` driver following `branch_ui.rs`, the configured Git executable, repository discovery and the terminal restoration pattern. Check for a work tree and load the inventory before entering raw mode. Keep the driver read-only and separate from the staging action handlers.

- From the repository root, use `git diff --name-status -z --no-ext-diff --no-textconv` and the existing name-status parser where lossless. Keep original path bytes as identity and use sanitized text only for display and search. Deduplicate unmerged paths and preserve both names of a rename.
- For a selected leaf, use `git --literal-pathspecs diff --patch --no-color --no-ext-diff --no-textconv -- <path>`, including the old path for a rename. Pass paths as individual OS arguments. Fetch only on selection change or explicit reload. A whole-repository patch would increase startup cost and require matching quoted headers to tree entries.
- Cache the active patch only. Clear it immediately on selection change. Surface a read failure or a vanished diff in its place. Keep navigation and reload available.

### Keep tree and search selection tied to paths

Model directories and leaves in `gw_render::diff`. Flatten expanded nodes for browsing. For a query, score all leaf basenames with `browser::fuzzy::score`, order ties by full path, and draw a result list with directory context and highlighted matches. This keeps ranking clear even when matches are several directories apart. Preserve expansion state and reveal the selected leaf when clearing the filter. Handle search input before normal key bindings.

Example at a comfortable width, with color represented here by signs and gutters.

```text
 Files (3)                  src/view.rs   +2 -1                 Side by side
 ▾ src/                     @@ -40,3 +40,4 @@
   M main.rs                Index                     │ Work tree
 > M view.rs                40   fn paint() {         │ 40   fn paint() {
 ▸ tests/                   41 -   old();             │ 41 +   new();
                                                      │ 42 +   flush();
                            42   }                    │ 43   }

 / Search   Tab Focus   s Side by side   u Combined   Ctrl-R Reload   q Quit
```

### Project one parsed patch into two layouts

In `gw-parse`, read unified hunk headers and track old/new line numbers separately. Keep metadata, context, deletions, additions and missing-newline markers distinct. Classify lines within hunk boundaries so source lines beginning with `+++` or `---` keep their meaning. Derive counts from the patch. Preserve unsupported or multi-parent hunks as sanitized text.

In `gw-render`, Combined draws rows in source order. Side by side pairs successive deletions and additions by ordinal within each contiguous change block, padding its shorter side. Context and hunk boundaries end the block. The two columns share vertical scrolling. Pairing by position avoids a second diff algorithm and gives deterministic results for repeated lines.

Track the first visible source row by hunk and row offset. Map it into the new layout after a mode switch or resize and clamp at the end. Use terminal cell widths for clipping and horizontal scrolling. Below 80 terminal columns, draw only the focused pane. Below 60 usable diff columns, temporarily render Combined and remember the requested mode. Keep the layout label and mode keys visible in a compact footer.

## Risks / Trade-offs

- Large individual patches can take time to load. Keep a single patch in memory and style only visible rows. Avoid Git calls during scrolling or layout changes.
- A file can change after the list loads. `Ctrl-R` refreshes the inventory and patch, retaining the selected path when possible.
- Repository content may include terminal controls. Reuse `style::sanitize` for names, patch lines and errors before drawing. Honor `NO_COLOR` with textual selection, match and line markers.
- Git can produce binary, mode-only or multi-parent changes. Show a summary or the original readable patch when two-column alignment would be misleading.
