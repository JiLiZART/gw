## 1. Patch data and Git reads

- [x] 1.1 Add a unified patch parser to `crates/gw-parse` with old/new coordinates, metadata and fallback text. Run `cargo test -p gw-parse` with fixtures for multiple hunks, omitted and zero lengths, header-like source lines, missing final newlines, binary and multi-parent patches.
- [x] 1.2 Add the repository inventory and literal per-file loader in `apps/gw/src/diff_ui.rs` and register the module. Verify with temporary repositories that only unstaged changes appear, nested and glob-like paths load accurately, rename pairs survive parsing and failures differ from empty results.

## 2. File tree and search

- [x] 2.1 Build the tree and focus state in `crates/gw-render/src/diff`. Unit-test initial selection, expansion, collapse, traversal, directory selection, empty trees and selection by path after reload.
- [x] 2.2 Integrate the browser fuzzy matcher and search input. Test ranking, duplicate basenames, collapsed descendants, literal shortcut characters, live preview, no matches, Enter and Esc.
- [x] 2.3 Draw the tree, results, selection, focus and footer. Verify Ratatui test buffers show parent context, change codes, highlighted matches, sanitized names and clear empty states.

## 3. Patch display

- [x] 3.1 Project parsed hunks into unified and paired rows. Unit-test unequal runs, insertion-only and deletion-only blocks, context alignment, numbering and hunk boundaries.
- [x] 3.2 Draw both layouts with titles, counts, gutters, hunk styling, line colors and special-file summaries. Check test buffers for both modes, control characters, wide characters and plain markers under `NO_COLOR`.
- [x] 3.3 Wire `s`, `u`, scrolling, focus and responsive layout to the view state. Test that switching or resizing preserves the visible hunk, selection and filter, that narrow views recover the requested mode, and that scrolling never requests a new patch.

## 4. CLI and verification

- [x] 4.1 Connect the read-only event loop, on-demand preview, `Ctrl-R` and terminal cleanup. Test with a counting Git wrapper that only selection changes and reloads fetch patches, and that a failed read clears stale content.
- [x] 4.2 Add exact CLI dispatch and usage in `apps/gw/src/main.rs`. Extend integration tests for both interactive forms, ordinary diff, extra arguments, `-- -i`, redirected streams and repository errors. Verify argument order and exit codes with `cargo test -p git-gw`.
- [x] 4.3 Document scope, shortcuts and passthrough in `README.md`. Run `cargo run --bin gw -- diff -i` in a disposable work tree and follow the documented keys through search, split, combined, resize, reload and quit. Confirm terminal restoration and unchanged staged and unstaged patches.
- [x] 4.4 Run `cargo test --workspace` and `openspec validate diff-interactive --strict`. Verify existing viewer tests and all change scenarios pass their respective checks.
