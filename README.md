# gw

**git, but readable.** `gw` runs your usual git commands and turns their output into something you can take in at a glance: a live progress bar instead of scrolling counters, server messages in a box with clickable links, colored ref updates, a grouped `status` with per-file line counts, and a full-screen `log` browser.

It isn't a new VCS and it doesn't hide git from you. Arguments go to git unchanged, git's exit code comes back unchanged, and when the output isn't a terminal `gw` *is* plain git.

[![CI](https://github.com/JiLiZART/gw/actions/workflows/ci.yml/badge.svg)](https://github.com/JiLiZART/gw/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)

```sh
cargo install git-gw --locked
```

## Before and after

The same push to GitLab. Plain git:

![git push: progress counters, wrapped remote: lines, porcelain ref line](docs/screenshots/push-git.svg)

With gw:

![gw push: one progress bar, the merge request link in a box, a colored ref line](docs/screenshots/push.svg)

The progress is one animated line: a spinner, the stage name, then a bar with `cur/total` and the percent inside. It settles into a `✔` when the push succeeds. The `remote:` lines turn into a titled box (**Merge request**, **Pull request**, or **remote**) with the URL as a clickable link. The ref update is one colored line under the target.

## What you get

### `gw pull`: every line colored, submodules included

![gw pull: per-repo ref headers, colored Updating/Fast-forward/diffstat, Submodules section](docs/screenshots/pull.svg)

- **One header per repository.** A recursive fetch puts the superproject's updates and each submodule's updates (`-> submodule ui-kit`) under their own headers, never mixed together.
- **A colored summary.** `Updating old..new`, the fast-forward, merge, or rebase result, conflicts in red, diffstat bars, the insertions and deletions totals, and `create mode`/`delete mode` lines.
- **A Submodules section.** It lists each checked-out submodule with its new commit, instead of git's `Submodule path '…': checked out '<40-char sha>'`.

### `gw merge`: conflicts you can't miss

![gw merge: conflicts in red, a Merge conflict box with the files and next steps, then a hint box for a refused fast-forward](docs/screenshots/merge-conflict.svg)

- **Auto-merging lines are dimmed**, so the conflicts stand out in red: `CONFLICT …`, `Failed to merge submodule …`.
- **A Merge conflict box** lists the files left unmerged and the commands to continue or abort, for a merge or a `gw pull --rebase` that stops on a conflict. It replaces git's `Automatic merge failed…` line.
- **A hint box.** For `gw merge` and `gw pull`, git's `hint:` lines go in one box without the prefix, wrapped to the terminal width.
- **A clean merge or fast-forward** gets the same colored summary and diffstat as `gw pull`.
- **git's messages:** `error:` and `fatal:` in red, `warning:` in yellow. For `push`, `fetch`, and `clone` the `hint:` lines are dimmed.

### `gw status`: grouped, counted, no hints

![gw status: branch header, Staged/Changed/Submodules/Untracked groups with files in a directory tree, +N -M, Total](docs/screenshots/status.svg)

- **The header** shows the branch, its upstream, and ahead/behind as `↑N ↓M`.
- **The groups** are Conflicts, Staged, Changed, Submodules, and Untracked. Each file gets GitHub-style `+N -M` counts, and a **Total** line sums them.
- **Files sit in a directory tree**, so deep paths don't push lines past a narrow terminal. A shared prefix like `packages/app/` is printed once, with `api/` and `modules/` nested under it. Top-level files come first; a rename within one directory shows as `old.rs -> new.rs` under it, one across directories in full.
- **Submodules** show the recorded and checked-out commits (`db0d316 → 9c75318`) and what's going on inside: `staged`, `new commits`, `modified content`, `untracked content`.
- **No `(use "git add <file>..." …)` advice lines.**

### `gw status -i`: stage, unstage, and revert by file

![gw status -i: status groups on the left, the selected file's diff on the right, key bar](docs/screenshots/status-interactive.svg)

- **The same groups as `gw status`** on the left, the selected file's diff on the right: the staged diff for a Staged entry, the unstaged one for a Changed entry, the whole file for an untracked one.
- **One key per action:** `Space` stages or unstages the file, `a` stages everything, `u` unstages everything, `c` hands the terminal to `git commit` and comes back.
- **`r` reverts the file** to its last committed state (an untracked file is deleted). It always asks first and lists what will be lost; conflicts and submodules are never reverted from here.

![gw status -i revert confirmation: Revert src/cart.ts? This can't be undone.](docs/screenshots/status-interactive-revert.svg)

### `gw diff -i` browses unstaged changes

Run `gw diff -i` or `gw diff --interactive` for a read-only view of the changes between the index and your working tree. The left pane shows an expandable file tree. The right pane previews the selected patch with line numbers, green additions and red deletions. Staged-only changes and untracked files stay out of this view.

Press `/`, type part of a filename and press `Enter` to keep the matches. Press `s` to compare the index and working tree side by side, or `u` to return to the combined patch. The viewer keeps your place in the current hunk. Narrow terminals show one pane at a time and temporarily use the combined layout when two columns won't fit.

The viewer opens only with the flag alone and both input and output attached to terminals. All other invocations pass through unchanged, including `gw diff --cached`, `gw diff -- src/` and redirected `gw diff -i`. Git handles any unsupported flags in those cases.

### `gw add`: tick the files to stage

![gw add: one checkbox row per changed file on the left, the selected file's diff on the right](docs/screenshots/add-interactive.svg)

- **Bare `gw add` opens a checklist** of every changed and untracked file: `[x]` staged, `[~]` partly staged, `[ ]` not staged.
- **`Space` stages or unstages the file right away**; `a` stages everything, `u` unstages everything. No more `git add` once per file.
- The right pane shows the file's whole change (staged part first). `gw add <anything>`, including `gw add -i` and `gw add -p`, is plain `git add`.

### `gw stash -i`: browse, apply, drop, and make stashes

![gw stash -i: stash list, files in the selected stash, and the file's diff](docs/screenshots/stash-interactive.svg)

- **Three panes:** your stashes, the files in the selected one (untracked files included), and the selected file's diff.
- **`a` applies, `p` pops, `d` drops** the selected stash. Drop always asks first, and nothing happens if the stash list changed under you.
- **`n` makes a new stash:** untick the files to keep out, press `Enter`, type a message or leave it empty for git's default, `Enter` again.

![gw stash -i new stash: two of three files ticked, message prompt](docs/screenshots/stash-new.svg)

### `gw branch -i`: see what a branch brings, then act on it

![gw branch -i: local and remote branches, files the selected branch changed, and the file's diff](docs/screenshots/branch-interactive.svg)

- **Three panes:** local branches (current first, then by last commit) and remote branches, the files the selected branch changed since it split from yours (with line counts), and the selected file's diff. On the current branch the files pane shows your working tree instead.
- **`Enter` checks out** the selected branch. A remote branch gets a local tracking branch, or switches to the local one if it already exists.
- **`n` new branch** from the selected one, **`R` rename**, **`d` delete** (asks first, then asks again before force-deleting an unmerged branch; on a remote branch it deletes it on the server), **`m` merge** it into the current branch with the usual `gw merge` output.

### `gw switch`: pick a branch

![gw switch with no arguments: the branch list as a picker](docs/screenshots/switch-picker.svg)

With no arguments `gw switch` opens the same screen as a picker: `Enter` switches to the selected branch and exits, `q` exits without switching.

### `gw switch <branch>` and `gw checkout`: colored output

With arguments, `gw switch` and `gw checkout` run git's own command and color what it prints: `Switched to branch` in green with the branch name, `Already on` dimmed, files carried over (`M`, `A`, `D`) by status, and the upstream line by state (up to date dimmed, ahead green, behind yellow, diverged or gone red). `error:` and `fatal:` lines are red, and `hint:` lines go in a box as with `gw merge`.

### `gw log`: a commit browser in your terminal

![gw log: graph with branches and tags on the left, changed files with line counts on the right, key bar](docs/screenshots/log.svg)

- **The commit list** has the branch graph on the left, with refs and tags inline. The **changed files** of the selected commit are on the right with line counts. Press `Enter` on a file to see its diff.
- **The view starts on the current branch.** Press `a` for all branches, or `b` to pick one, `d` for a date range (`2 weeks ago`, `2026-10-01`), or `u` for an author.
- **Fuzzy search** with `/` matches hash, subject, author, and refs:

![gw log fuzzy search: matches highlighted in subjects](docs/screenshots/log-search.svg)

- **Actions on any commit** with `Space`: cherry-pick, revert, checkout, new branch, reset (soft / mixed / hard, always confirmed; a hard reset first lists the files you would lose), copy the hash, or create a tag:

![gw log actions panel](docs/screenshots/log-actions.svg)

### `gw branch`, `gw commit`, `gw stash list`

![gw branch: branches by recency with upstream, ahead/behind, age, subject](docs/screenshots/branch.svg)

![gw commit: one-line summary with hash, branch, subject, and +N -M](docs/screenshots/commit.svg)

![gw stash list: index, age, branch, message, file and line counts](docs/screenshots/stash.svg)

## Safe to drop in

- **Same arguments, same exit code.** `gw` passes your arguments to git untouched and exits with git's code (`128 + signal` if git was killed, 127 if git is missing).
- **Pipes and scripts get plain git.** When stdout is not a terminal (pipes, CI, `$(...)`), `gw` behaves exactly like `git`.
- **Machine formats pass through.** `gw status -s` / `--porcelain` / `-z`, `gw log --oneline` / `--format` / `-p` / `--graph`, `gw commit --dry-run`, `gw merge --edit` / `--continue` / `--abort`, `gw branch <anything>` except `-i`, `gw switch` / `gw checkout` with `-p` / `--patch` or `-h` / `--help`, `gw add <anything>`, and every `gw stash` form except `list` and `-i` run plain git.
- **Anything else is plain git.** `gw diff --stat`, `gw rebase`, `gw show`, … just run git.
- **Untrusted text is inert.** Control characters in file names, branch names, and server messages are shown as `\xNN`, so a hostile remote or file name can't inject terminal escape sequences.
- **Any locale.** `gw push`, `pull`, `fetch`, `clone`, `merge`, `switch` and `checkout` run git with `LC_ALL=C` so their output can be parsed; git's own messages there are in English. Every other command keeps your language.
- **`NO_COLOR` is respected.** Colors turn off, the layout stays the same, the bar uses `#` and `.`, and links stay clickable.

## Install

```sh
cargo install git-gw --locked
```

The crate is `git-gw` (the name `gw` is taken on crates.io); the installed command is `gw`. You need Rust 1.88 or newer and `git` 2.41 or newer on `PATH`.

From source:

```sh
git clone https://github.com/JiLiZART/gw.git
cd gw
cargo install --path apps/gw --locked
```

If you installed an earlier build from source, remove it first, or cargo refuses because both provide `gw`:

```sh
cargo uninstall gw
```

## Usage

```sh
gw push [git push args...]
gw pull [git pull args...]
gw fetch [git fetch args...]
gw clone [git clone args...]
gw merge [git merge args...]
gw status [pathspec...]
gw status -i [pathspec...]
gw diff -i
gw add
gw log [revisions] [-- paths]
gw branch
gw branch -i
gw switch [git switch args...]
gw checkout [git checkout args...]
gw commit [git commit args...]
gw stash list
gw stash -i
```

To use a git binary other than the first `git` on `PATH`, put `--git <path>` before the subcommand or set `GW_GIT`:

```sh
gw --git /opt/homebrew/bin/git pull
export GW_GIT=/opt/homebrew/bin/git
```

### Use it from git

Add shell aliases so `gw` runs behind short git commands:

```sh
git config --global alias.p  '!gw push'
git config --global alias.pl '!gw pull'
git config --global alias.f  '!gw fetch'
git config --global alias.st '!gw status'
git config --global alias.l  '!gw log'
git config --global alias.br '!gw branch'
git config --global alias.ci '!gw commit'

git p origin feat    # runs: gw push origin feat
```

Alias names can't shadow built-in commands: git ignores an alias named `push`, `pull`, `status`, and so on.

### `gw status -i` keys

| Keys | Action |
|---|---|
| `j`/`k`, `↑`/`↓`, `PgUp`/`PgDn`, `g`/`G` | Move between files (or scroll the diff) |
| `Tab` | Switch between the file list and the diff |
| `Space` | Stage the file, or unstage it if it is staged (on a conflict: mark resolved) |
| `a` / `u` | Stage all / unstage all |
| `r` | Revert the file, after a `y` confirmation |
| `c` | Commit with git's editor |
| `Ctrl-R` | Reload |
| `q`, `Esc` | Quit |

### `gw diff -i` keys

| Keys | Action |
|---|---|
| `j` / `k`, `↓` / `↑` | Select a tree entry or scroll the preview |
| `←` / `→` | Collapse or expand a directory, move to parent or child, or scroll the patch horizontally |
| `/`, `Ctrl-F` | Fuzzy-search filenames, including those in collapsed folders |
| `↑` / `↓`, `Enter`, `Esc` | Choose a match, keep the filter, or clear it and reveal the selection |
| `Tab` | Switch between the tree and the patch |
| `s` / `u` | Side by side / Combined (unified, the default) |
| `PgUp` / `PgDn`, `g` / `G` | Scroll by page or jump to the beginning or end of the patch |
| `Ctrl-R` | Refresh the tree and preview |
| `q` | Quit outside search input |

### `gw add` keys

| Keys | Action |
|---|---|
| `j`/`k`, `↑`/`↓`, `PgUp`/`PgDn`, `g`/`G` | Move between files (or scroll the diff) |
| `Tab` | Switch between the file list and the diff |
| `Space` | Stage the file (`[ ]`, `[~]`), or unstage it (`[x]`) |
| `a` / `u` | Stage all / unstage all |
| `Ctrl-R` | Reload |
| `q`, `Esc` | Quit |

### `gw stash -i` keys

| Keys | Action |
|---|---|
| `j`/`k`, `↑`/`↓`, `PgUp`/`PgDn`, `g`/`G` | Move in the focused pane (or scroll the diff) |
| `Tab` / `Shift-Tab` | Next / previous pane: stashes, files, diff |
| `a` / `p` | Apply / pop the selected stash |
| `d` | Drop the selected stash, after a `y` confirmation |
| `n` | New stash: `Space` toggles a file, `A` toggles all, `Enter` asks for a message, `Enter` stashes, `Esc` goes back |
| `Ctrl-R` | Reload |
| `q`, `Esc` | Quit |

### `gw branch -i` keys

| Keys | Action |
|---|---|
| `j`/`k`, `↑`/`↓`, `PgUp`/`PgDn`, `g`/`G` | Move in the focused pane (or scroll the diff) |
| `Tab` / `Shift-Tab` | Next / previous pane: branches, files, diff |
| `Enter` | Check out the selected branch |
| `n` | New branch from the selected one (type a name, `Enter`) |
| `R` | Rename the selected local branch |
| `d` | Delete the selected branch, after a `y` confirmation (and a second `y` to force an unmerged one) |
| `m` | Merge the selected branch into the current one, after a `y` confirmation |
| `Ctrl-R` | Reload |
| `q`, `Esc` | Quit |

In the `gw switch` picker only `Enter` (switch and exit), `Tab`, `Ctrl-R` and `q`/`Esc` work.

### `gw log` keys

| Keys | Action |
|---|---|
| `j`/`k`, `↑`/`↓`, `PgUp`/`PgDn`, `g`/`G` | Move |
| `Tab` | Switch between commits and files |
| `Enter` (on a file) | Show its diff; `Esc` goes back |
| `/` or `Ctrl-F` | Fuzzy search by hash, subject, author, or ref; `Enter` keeps it, `Esc` clears it |
| `a` | Toggle current branch / all branches |
| `b` | Pick a branch |
| `d` | Date range (Since / Until, e.g. `2 weeks ago`, `2026-10-01`) |
| `u` | Pick an author, or type any author pattern |
| `x` | Clear all filters |
| `Space` | Actions on the selected commit |
| `q`, `Ctrl-C` | Quit |

Actions (`Space`, then a key): `p` cherry-pick, `v` revert, `o` checkout (detached), `n` new branch here, `r` reset (`s`oft / `m`ixed / `h`ard), `y` copy hash, `t` tag.
Cherry-pick, revert, checkout, and reset hand the terminal to git, so editors and conflict messages work; press Enter to come back.
Copying uses the terminal clipboard (OSC 52); in tmux this needs `set -g set-clipboard on`.

## How it's built

```
apps/gw          binary: dispatch, runs git, live progress line, gw log event loop
crates/gw-parse  pure parsers for git output, tested against captured fixtures
crates/gw-render progress bar, static ANSI views, and the gw log UI (ratatui)
```

`gw` never reimplements git. It runs git, asks for machine-readable output where git offers it (`--porcelain`, `-z`, `LC_ALL=C` for the network commands), parses the stream as it arrives, and renders. The parsers have no dependencies and are tested against output captured from real git runs.

The screenshots above are real `gw` output from a demo repository, rendered to SVG.

## License

MIT. See [LICENSE](LICENSE).
