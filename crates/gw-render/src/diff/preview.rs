use gw_parse::patch::{Kind, Patch};
use unicode_width::UnicodeWidthStr;

/// Both layouts refer back to the same source lines. Metadata spans both columns.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub(super) enum DisplayRow {
    Full(usize),
    Pair(Option<usize>, Option<usize>),
}

impl DisplayRow {
    fn source(self) -> usize {
        match self {
            Self::Full(i) => i,
            Self::Pair(left, right) => left.or(right).unwrap_or_default(),
        }
    }

    fn contains(self, source: usize) -> bool {
        match self {
            Self::Full(i) => i == source,
            Self::Pair(left, right) => left == Some(source) || right == Some(source),
        }
    }
}

fn paired(patch: &Patch) -> Vec<DisplayRow> {
    use DisplayRow::*;
    use Kind::*;
    let mut result = Vec::new();
    let mut i = 0;
    while i < patch.lines.len() {
        let kind = patch.lines[i].kind;
        if matches!(kind, Addition | Removal) {
            let (mut old, mut new) = (Vec::new(), Vec::new());
            let mut notes = Vec::new();
            while let Some(line) = patch.lines.get(i) {
                match line.kind {
                    Removal => old.push(i),
                    Addition => new.push(i),
                    NoNewline => notes.push(Full(i)),
                    _ => break,
                }
                i += 1;
            }
            for n in 0..old.len().max(new.len()) {
                result.push(Pair(old.get(n).copied(), new.get(n).copied()));
            }
            result.extend(notes);
        } else {
            result.push(if kind == Context { Pair(Some(i), Some(i)) } else { Full(i) });
            i += 1;
        }
    }
    result
}

#[derive(Default)]
pub(super) struct Preview {
    pub patch: Patch,
    pub message: Option<String>,
    pub digits: usize,
    pub split: bool,
    pub top: usize,
    pub horizontal: usize,
    max_code_width: usize,
    max_header_width: usize,
    pairs: Vec<DisplayRow>,
    height: usize,
}

impl Preview {
    pub fn new(result: Result<Patch, String>) -> Self {
        match result {
            Err(msg) => Self { message: Some(msg), ..Self::default() },
            Ok(mut patch) => {
                let max = patch.lines.iter().filter_map(|line| line.old.max(line.new)).max().unwrap_or(1);
                let digits = max.to_string().len().max(3);
                let pairs = paired(&patch);
                let (mut max_code_width, mut max_header_width) = (0, 0);
                for line in &mut patch.lines {
                    if line.text.chars().any(char::is_control) {
                        line.text = crate::style::sanitize(&line.text);
                    }
                    let width = line.text.width();
                    if line.old.is_some() || line.new.is_some() {
                        max_code_width = max_code_width.max(width.saturating_sub(1));
                    } else {
                        max_header_width = max_header_width.max(width + 1);
                    }
                }
                Self { patch, pairs, digits, max_code_width, max_header_width, ..Self::default() }
            }
        }
    }

    pub fn row(&self, n: usize) -> Option<DisplayRow> {
        if self.split { self.pairs.get(n).copied() } else { self.patch.lines.get(n).map(|_| DisplayRow::Full(n)) }
    }

    pub fn layout(&mut self, split: bool, height: usize, width: usize) {
        if split != self.split {
            let source = self.row(self.top).map(DisplayRow::source).unwrap_or_default();
            self.top = if split { self.pairs.iter().position(|row| row.contains(source)).unwrap_or_default() } else { source };
            self.split = split;
        }
        self.height = height;
        let gutter = (self.digits + 1) * if split { 1 } else { 2 } + 2;
        let column = if split { width.saturating_sub(1) / 2 } else { width };
        let overflow = self.max_code_width.saturating_sub(column.saturating_sub(gutter));
        self.horizontal = self.horizontal.min(overflow.max(self.max_header_width.saturating_sub(width)));
        self.scroll(0);
    }

    pub fn scroll(&mut self, delta: isize) {
        let len = if self.split { self.pairs.len() } else { self.patch.lines.len() };
        self.top = self.top.saturating_add_signed(delta).min(len.saturating_sub(self.height.max(1)));
    }

    pub fn page(&mut self, direction: isize) {
        self.scroll(direction * self.height as isize);
    }
}

#[cfg(test)]
mod tests {
    use super::DisplayRow::*;
    use super::*;
    use gw_parse::patch::parse;

    #[test]
    fn aligns_changes_within_each_block() {
        let p = parse("@@ -5,4 +5,4 @@\n-old\n+new\n+extra\n same\n-removed\n last\n@@ -15,0 +15 @@\n+added");
        assert_eq!(
            paired(&p),
            vec![
                Full(0),
                Pair(Some(1), Some(2)),
                Pair(None, Some(3)),
                Pair(Some(4), Some(4)),
                Pair(Some(5), None),
                Pair(Some(6), Some(6)),
                Full(7),
                Pair(None, Some(8))
            ]
        );
        assert_eq!((p.lines[4].old, p.lines[4].new), (Some(6), Some(7)));
    }

    #[test]
    fn source_survives_projection() {
        let mut p = Preview::new(Ok(parse("@@ -1 +1 @@\n-a\n+b\n@@ -10 +10 @@\n-c\n+d")));
        p.layout(false, 2, 100);
        p.scroll(3);
        p.layout(true, 2, 100);
        assert_eq!(p.row(p.top), Some(Full(3)));
        p.layout(false, 2, 100);
        assert_eq!(p.top, 3);
    }
}
