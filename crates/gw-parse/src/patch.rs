//! One file's unified patch. Raw lines retain their Git prefixes for unified display.
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct File {
    pub path: PathBuf,
    pub orig: Option<PathBuf>,
    pub code: char,
}

fn path(bytes: &[u8]) -> PathBuf {
    #[cfg(unix)]
    {
        use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
        PathBuf::from(OsStr::from_bytes(bytes))
    }
    #[cfg(not(unix))]
    PathBuf::from(String::from_utf8_lossy(bytes).as_ref())
}

pub fn files(bytes: &[u8]) -> Vec<File> {
    let mut entries: Vec<_> =
        crate::log::name_status(bytes).map(|(code, name, orig)| File { path: path(name), orig: orig.map(path), code }).collect();
    // Unmerged paths may have both a U and an M record.
    entries.sort_by(|a, b| (&a.path, a.code != 'U').cmp(&(&b.path, b.code != 'U')));
    entries.dedup_by(|a, b| a.path == b.path);
    entries
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Kind {
    Metadata,
    Hunk,
    Context,
    Removal,
    Addition,
    NoNewline,
}

#[derive(Debug)]
pub struct Line {
    pub kind: Kind,
    pub text: String,
    pub old: Option<usize>,
    pub new: Option<usize>,
}

#[derive(Debug, Default)]
pub struct Patch {
    pub lines: Vec<Line>,
    pub added: usize,
    pub removed: usize,
    pub binary: bool,
    pub combined_merge: bool,
}

fn range(s: &str) -> Option<(usize, usize)> {
    let (start, count) = s.split_once(',').unwrap_or((s, "1"));
    Some((start.parse().ok()?, count.parse().ok()?))
}

fn hunk(s: &str) -> Option<((usize, usize), (usize, usize))> {
    let (ranges, _) = s.strip_prefix("@@ -")?.split_once(" @@")?;
    let (old, new) = ranges.split_once(" +")?;
    Some((range(old)?, range(new)?))
}

fn take((number, left): &mut (usize, usize)) -> Option<usize> {
    *left = left.checked_sub(1)?;
    let n = *number;
    *number = n.saturating_add(1);
    Some(n)
}

pub fn parse(input: &str) -> Patch {
    use Kind::*;
    let mut patch = Patch::default();
    let (mut old, mut new) = ((0, 0), (0, 0));
    for text in input.lines() {
        let mut line = Line { text: text.into(), kind: Metadata, old: None, new: None };
        if let Some(ranges) = hunk(text) {
            (old, new) = ranges;
            line.kind = Hunk;
        } else if text.starts_with('\\') {
            line.kind = NoNewline;
        } else if old.1 > 0 || new.1 > 0 {
            match text.as_bytes().first() {
                Some(b'-') => {
                    line.kind = Removal;
                    line.old = take(&mut old);
                    patch.removed += 1;
                }
                Some(b'+') => {
                    line.kind = Addition;
                    line.new = take(&mut new);
                    patch.added += 1;
                }
                Some(b' ') | None => {
                    line.kind = Context;
                    line.old = take(&mut old);
                    line.new = take(&mut new);
                }
                _ => {}
            }
        } else {
            patch.combined_merge |= text.starts_with("@@@");
            patch.binary |= text.starts_with("Binary files ") || text == "GIT binary patch";
        }
        patch.lines.push(line);
    }
    patch
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn headers_and_source_are_distinct() {
        let p = parse("--- a\n+++ b\n@@ -5 +5,2 @@ fn x\n--- old\n+++ new\n+extra\n@@ -20,0 +22 @@\n+last\n\\ No newline at end of file\n");
        assert_eq!((p.added, p.removed), (3, 1));
        assert_eq!(p.lines[0].kind, Kind::Metadata);
        assert_eq!(p.lines[3].old, Some(5));
        assert_eq!(p.lines[4].new, Some(5));
        assert_eq!(p.lines[5].new, Some(6));
        assert_eq!(p.lines[7].new, Some(22));
        assert_eq!(p.lines[8].kind, Kind::NoNewline);
        let p = parse("@@ -1,2 +1 @@\n-x\n y\n");
        assert_eq!((p.lines[2].old, p.lines[2].new), (Some(2), Some(1)));
    }

    #[test]
    fn special_patches() {
        assert!(parse("Binary files a and b differ\n").binary);
        let p = parse("@@@ -1 -2 +1 @@@\n++merge");
        assert!(p.combined_merge);
        assert_eq!(p.lines[1].text, "++merge");
        assert_eq!(p.added, 0);
    }
}
