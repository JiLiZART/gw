## Purpose

Let reviewers browse unstaged changes by file name and compare the selected patch in unified or side-by-side form without leaving the terminal.

## ADDED Requirements

### Requirement: Read-only review session
On a terminal, `gw diff -i` and `gw diff --interactive` alone SHALL open a full-screen viewer for the index-to-work-tree comparison of `git diff`. The viewer SHALL leave the index and work tree unchanged. Outside a work tree it SHALL report Git's error and exit status before opening the screen. It SHALL restore the screen, cursor and input mode on quit, error or panic. Outside search input, `q` SHALL quit with status 0.

#### Scenario: Mixed changes
- **WHEN** a file has both staged and unstaged edits and other files are staged only or untracked
- **THEN** the viewer shows only the first file and its unstaged edits

#### Scenario: Quit without changes
- **WHEN** the reviewer browses several patches, switches modes and presses `q`
- **THEN** the terminal is restored, the command exits 0 and the index and work tree are unchanged

#### Scenario: Empty comparison
- **WHEN** there are no unstaged changes
- **THEN** the viewer shows `No unstaged changes` with an empty preview and allows reload and quit

### Requirement: File tree and focus
The viewer SHALL show an initially expanded directory tree of changed paths with change codes on the left and the selected file's patch on the right. It SHALL initially focus the tree and select the first file in path order. Up/Down or `k`/`j` SHALL move through visible entries. Left SHALL collapse an expanded directory or move to the parent. Right SHALL expand a collapsed directory or move to its first child. A directory selection SHALL clear the preview. Selecting a different file SHALL show its patch from the top. `Tab` SHALL switch focus, and the focused pane and selected row SHALL be marked.

#### Scenario: Browse siblings
- **WHEN** the tree contains `src/a.rs` and `src/b.rs` and the reviewer moves from the first file to the second
- **THEN** both appear beneath one `src/` node and the preview immediately shows `src/b.rs`

#### Scenario: Collapse and reopen
- **WHEN** the reviewer presses Left twice from a leaf, then Right on its collapsed parent
- **THEN** the parent is expanded again and its children are visible

#### Scenario: Scroll the selected patch
- **WHEN** the reviewer presses `Tab` from the tree and uses Up/Down, `j`/`k`, `PgUp`/`PgDn`, `g`/`G` or Left/Right
- **THEN** the patch scrolls by line, page, to the start or end, or horizontally respectively, without changing the selected file

### Requirement: Fuzzy file search
`/` or `Ctrl-F` SHALL focus a live search over all changed file names, including collapsed descendants. Matches SHALL be case-insensitive ordered subsequences of the basename, ranked by match quality with full path as the tie-breaker. Results SHALL show directory context and mark the matched characters. The first match SHALL be previewed as the query changes. While typing, printable keys SHALL edit the query, Up/Down SHALL select a result and `Enter` SHALL keep the filter and return focus to the results. `Esc` during search or while filtered SHALL clear the query, restore the tree and reveal the selected match, or the pre-search selection if there is no match.

#### Scenario: Find duplicate names
- **WHEN** `src/view.rs` and `tests/view.rs` are inside collapsed directories and the reviewer types `/Vwr`
- **THEN** both results show their distinct paths with the matching letters marked and `src/view.rs` is previewed first

#### Scenario: Select a match
- **WHEN** the reviewer moves to `tests/view.rs`, presses `Enter` and then `Esc`
- **THEN** the filter stays active until `Esc`, after which the tree opens to `tests/view.rs` and its preview remains visible

#### Scenario: Search shortcuts as text
- **WHEN** the reviewer types `squ` in the input and no file matches
- **THEN** the query reads `squ`, the mode is unchanged, the viewer stays open and shows `No matching files` with an empty preview

### Requirement: Combined and side-by-side modes
The viewer SHALL start in Combined mode, a single unified patch in Git line order with old and new line numbers. Outside search input, `s` SHALL select Side by side and `u` SHALL select Combined from either pane. The viewer SHALL preserve focus, filter, selection and the visible hunk when switching, and retain the mode across file selections. In Side by side, the old index lines SHALL appear on the left and new work-tree lines on the right within the preview. Context lines SHALL align, adjacent deletion and addition runs SHALL pair in order with blank cells on the shorter side, and both columns SHALL scroll together.

#### Scenario: Unequal replacements
- **WHEN** a hunk replaces one line with two lines and the reviewer presses `s`
- **THEN** the deleted line sits opposite the first added line, a blank old cell sits opposite the second addition, and the next context line aligns across both sides

#### Scenario: Return to combined
- **WHEN** the reviewer scrolls to the second hunk of a filtered file and presses `u`
- **THEN** the second hunk stays visible as one unified patch with the same file, filter and focus

### Requirement: Visual cues and display safety
The preview SHALL identify the path, current layout and addition/deletion counts for text patches. It SHALL show green additions with `+`, red deletions with `-`, distinct hunk headers and subdued line-number gutters. The footer SHALL advertise search, focus, layout keys, reload and quit, with input help while searching. With non-empty `NO_COLOR`, the viewer SHALL use plain text markers without color or styling. Repository-controlled text SHALL be rendered with control characters escaped or expanded safely.

#### Scenario: Review without color
- **WHEN** `NO_COLOR=1 gw diff -i` opens on a one-line replacement
- **THEN** the title includes `+1 -1`, the changed lines retain their signs and the selection and focus are identifiable without styling

#### Scenario: Control character in content
- **WHEN** a name or added line contains an escape byte followed by `[2J`
- **THEN** the preview shows the escaped text without clearing the terminal

### Requirement: Responsive layout
Below 80 terminal columns only the focused pane SHALL be shown. When the preview has fewer than 60 usable columns, the viewer SHALL temporarily show Combined with a visible width hint if Side by side was requested. Resizing SHALL preserve selection and restore the requested layout when space permits.

#### Scenario: Resize while comparing
- **WHEN** a reviewer focused on a side-by-side patch shrinks the terminal from 140 to 50 columns and back
- **THEN** the same file appears first as a single Combined pane and then beside the tree in Side by side

### Requirement: Special files and refresh
The viewer SHALL request selected paths literally, show both names for renames, identify binary changes without dumping bytes, show metadata for changes without hunks and display unsupported multi-parent patches as readable text. Failed or stale previews SHALL show an explanation in place of previous content. `Ctrl-R` SHALL refresh the file list and preview while keeping the mode, filter and selected path when available, otherwise selecting the first remaining match or showing the applicable empty state.

#### Scenario: Literal path
- **WHEN** both `f*.txt` and `foo.txt` have changes and the reviewer selects `f*.txt`
- **THEN** the preview shows only the literal file's patch

#### Scenario: Binary change
- **WHEN** the reviewer moves from a text file to a changed binary file
- **THEN** the binary file's name and a binary change label replace the text patch

#### Scenario: External edit
- **WHEN** the selected file becomes clean outside the viewer and the reviewer presses `Ctrl-R`
- **THEN** the file disappears and the preview follows the new selection or clears if no files remain
