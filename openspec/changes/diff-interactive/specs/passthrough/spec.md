## MODIFIED Requirements

### Requirement: Subcommand dispatch and argument passthrough
`gw <cmd> [args...]` SHALL run the real `git <cmd> [args...]` for `cmd` in {`push`, `pull`, `fetch`, `clone`, `merge`, `status`, `log`, `branch`, `commit`, `stash`, `add`}, passing every user argument unchanged and in order. Each of these commands SHALL fall back to plain `git <cmd> [args...]` under its own rule (output-format flags, arguments, or subcommands it does not format; `add` falls back whenever it has any argument). `gw diff` SHALL open the `diff-interactive` viewer only when its sole argument is `-i` or `--interactive` and both stdin and stdout are terminals. Every other `gw diff` invocation SHALL run plain `git diff` with all arguments unchanged and in order, inherited stdio and Git's exit status. Any other subcommand SHALL be executed as plain `git <cmd> [args...]` with inherited stdio and no formatting.

#### Scenario: Arguments forwarded
- **WHEN** the user runs `gw push -u origin feat --force-with-lease`
- **THEN** git receives `push -u origin feat --force-with-lease` (plus any flags `gw` needs for parsing that do not change git's behavior)

#### Scenario: Diff with ordinary arguments
- **WHEN** the user runs `gw diff --stat`
- **THEN** `git diff --stat` runs with its normal output and pager

#### Scenario: Formatted command falls back
- **WHEN** the user runs `gw log --oneline`
- **THEN** `git log --oneline` runs with its normal output and pager

#### Scenario: Add with arguments
- **WHEN** the user runs `gw add -p src/`
- **THEN** `git add -p src/` runs unchanged

#### Scenario: No subcommand
- **WHEN** the user runs `gw` with no arguments
- **THEN** a short usage message listing the formatted subcommands is printed and the exit code is non-zero

#### Scenario: Interactive diff
- **WHEN** the user runs `gw diff --interactive` with stdin and stdout on terminals in a work tree
- **THEN** the full-screen diff viewer opens

#### Scenario: Literal file name
- **WHEN** the user runs `gw diff -- -i`
- **THEN** Git receives `diff -- -i` unchanged

#### Scenario: Additional arguments
- **WHEN** the user runs `gw diff -i --cached`
- **THEN** Git receives `diff -i --cached` unchanged and no viewer opens

#### Scenario: Redirected diff
- **WHEN** the user runs `gw diff -i` with either stdin or stdout redirected
- **THEN** Git receives `diff -i` unchanged and gw adds no terminal controls

#### Scenario: Unknown subcommand
- **WHEN** the user runs `gw show HEAD`
- **THEN** `git show HEAD` runs with its normal output and pager
