//! State and rendering for the read-only working tree diff browser.
mod preview;
pub mod view;
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use gw_parse::patch::File;
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{browser::fuzzy, style::sanitize};
use preview::Preview;

#[derive(Debug, PartialEq, Eq)]
pub enum Effect {
    None,
    Reload,
    Quit,
}

struct Row {
    path: PathBuf,
    file: Option<usize>,
    marks: Vec<usize>,
}

fn name(path: &Path) -> String {
    sanitize(&path.file_name().unwrap_or_default().to_string_lossy())
}

#[derive(Default)]
pub struct App {
    files: Vec<File>,
    collapsed: HashSet<PathBuf>,
    rows: Vec<Row>,
    cursor: usize,
    in_diff: bool,
    editing: bool,
    query: String,
    before_search: Option<PathBuf>,
    side_by_side: bool,
    preview: Preview,
}

impl App {
    pub fn new(files: Vec<File>) -> Self {
        let mut app = Self::default();
        app.reload(files);
        app
    }

    pub fn reload(&mut self, files: Vec<File>) {
        let selected = self.path();
        self.files = files;
        self.rebuild(selected);
    }

    fn path(&self) -> Option<PathBuf> {
        self.rows.get(self.cursor).map(|r| r.path.clone())
    }

    pub fn selected(&self) -> Option<&File> {
        self.rows.get(self.cursor)?.file.map(|i| &self.files[i])
    }

    pub fn set_preview(&mut self, result: Result<gw_parse::patch::Patch, String>) {
        self.preview = Preview::new(result);
    }

    pub fn clear_preview(&mut self) {
        self.preview = Preview::default();
    }

    fn rebuild(&mut self, keep: Option<PathBuf>) {
        self.rows.clear();
        if self.query.is_empty() {
            let mut seen = HashSet::new();
            for (i, file) in self.files.iter().enumerate() {
                let parents: Vec<_> = file.path.ancestors().skip(1).filter(|p| !p.as_os_str().is_empty()).collect();
                let hidden = parents.into_iter().rev().any(|dir| {
                    if seen.insert(dir) {
                        self.rows.push(Row { path: dir.into(), file: None, marks: vec![] });
                    }
                    self.collapsed.contains(dir)
                });
                if !hidden {
                    self.rows.push(Row { path: file.path.clone(), file: Some(i), marks: vec![] });
                }
            }
        } else {
            let mut hits: Vec<_> = self
                .files
                .iter()
                .enumerate()
                .filter_map(|(i, f)| {
                    let (score, mut marks) = fuzzy::score(&self.query, &[&name(&f.path)])?;
                    Some((score, Row { path: f.path.clone(), file: Some(i), marks: marks.remove(0) }))
                })
                .collect();
            // Stable sorting preserves path order for ties.
            hits.sort_by_key(|(score, _)| std::cmp::Reverse(*score));
            self.rows.extend(hits.into_iter().map(|(_, row)| row));
        }
        self.cursor = self
            .rows
            .iter()
            .position(|r| Some(&r.path) == keep.as_ref())
            .or_else(|| self.rows.iter().position(|r| r.file.is_some()))
            .unwrap_or(0);
    }

    fn branch(&mut self, right: bool) {
        let Some(row) = self.rows.get(self.cursor) else { return };
        let path = row.path.clone();
        if right {
            if row.file.is_none() {
                if self.collapsed.remove(&path) {
                    self.rebuild(Some(path));
                } else {
                    self.cursor += 1;
                }
            }
        } else if row.file.is_none() && self.collapsed.insert(path.clone()) {
            self.rebuild(Some(path));
        } else if let Some(i) = self.rows.iter().position(|r| Some(r.path.as_path()) == path.parent()) {
            self.cursor = i;
        }
    }

    fn move_by(&mut self, delta: isize) {
        self.cursor = self.cursor.saturating_add_signed(delta).min(self.rows.len().saturating_sub(1));
    }

    fn clear_search(&mut self) {
        let keep = self.path().or(self.before_search.take());
        if let Some(path) = &keep {
            for dir in path.ancestors().skip(1) {
                self.collapsed.remove(dir);
            }
        }
        self.query.clear();
        self.editing = false;
        self.in_diff = false;
        self.rebuild(keep);
    }

    pub fn key(&mut self, key: KeyEvent) -> Effect {
        use KeyCode::*;
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && key.code == Char('c') {
            return Effect::Quit;
        }
        if ctrl && key.code == Char('r') {
            return Effect::Reload;
        }
        if self.editing {
            match key.code {
                Esc => self.clear_search(),
                Enter => self.editing = false,
                Up => self.move_by(-1),
                Down => self.move_by(1),
                Backspace => {
                    self.query.pop();
                    self.rebuild(None);
                }
                Char(c) if !ctrl => {
                    self.query.push(c);
                    self.rebuild(None);
                }
                _ => {}
            }
            return Effect::None;
        }
        match key.code {
            Char('q') => return Effect::Quit,
            Char('/') | Char('f') if key.code == Char('/') || ctrl => {
                if self.query.is_empty() {
                    self.before_search = self.path();
                }
                self.in_diff = false;
                self.editing = true;
            }
            Esc if !self.query.is_empty() => self.clear_search(),
            Tab | BackTab => self.in_diff = !self.in_diff,
            Esc => self.in_diff = false,
            Char('s') => self.side_by_side = true,
            Char('u') => self.side_by_side = false,
            code if self.in_diff => match code {
                Up | Char('k') => self.preview.scroll(-1),
                Down | Char('j') => self.preview.scroll(1),
                PageUp => self.preview.page(-1),
                PageDown => self.preview.page(1),
                Char('g') | Home => self.preview.scroll(isize::MIN),
                Char('G') | End => self.preview.scroll(isize::MAX),
                Left => self.preview.horizontal = self.preview.horizontal.saturating_sub(4),
                Right => self.preview.horizontal = self.preview.horizontal.saturating_add(4),
                _ => {}
            },
            Up | Char('k') if !self.in_diff => self.move_by(-1),
            Down | Char('j') if !self.in_diff => self.move_by(1),
            Left | Right if !self.in_diff && self.query.is_empty() => self.branch(key.code == Right),
            _ => {}
        }
        Effect::None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;
    use gw_parse::patch::files;

    fn press(app: &mut App, code: KeyCode) {
        assert_eq!(app.key(KeyEvent::from(code)), Effect::None);
    }

    fn sample() -> App {
        App::new(files(b"M\0src/view.rs\0D\0src/z.rs\0M\0tests/view.rs\0"))
    }

    #[test]
    fn tree_navigation_and_reload() {
        let mut app = sample();
        assert_eq!(app.path().unwrap(), Path::new("src/view.rs"));
        press(&mut app, Left);
        assert!(app.selected().is_none());
        press(&mut app, Left);
        assert_eq!(app.rows.len(), 3);
        press(&mut app, Right);
        press(&mut app, Right);
        press(&mut app, Char('j'));
        app.reload(files(b"M\0a\0M\0src/z.rs\0"));
        assert_eq!(app.path().unwrap(), Path::new("src/z.rs"));
        app.reload(files(b"M\0a\0"));
        assert_eq!(app.path().unwrap(), Path::new("a"));
        app.reload(vec![]);
        press(&mut app, Down);
        assert!(app.selected().is_none());
    }

    #[test]
    fn search_collapsed_and_reveal() {
        let mut app = sample();
        press(&mut app, Left);
        press(&mut app, Left);
        for c in "/Vwr".chars() {
            press(&mut app, Char(c));
        }
        assert_eq!(app.rows.len(), 2);
        assert_eq!(app.rows[0].marks, [0, 3, 5]);
        assert_eq!(app.path().unwrap(), Path::new("src/view.rs"));
        press(&mut app, Down);
        press(&mut app, Enter);
        assert_eq!(app.query, "Vwr");
        press(&mut app, Esc);
        assert_eq!(app.path().unwrap(), Path::new("tests/view.rs"));
        app.key(KeyEvent::new(Char('f'), KeyModifiers::CONTROL));
        for c in "squ".chars() {
            press(&mut app, Char(c));
        }
        assert_eq!(app.query, "squ");
        assert!(app.selected().is_none());
        press(&mut app, Esc);
        assert_eq!(app.path().unwrap(), Path::new("tests/view.rs"));
    }

    #[test]
    fn search_ranks_basename_only() {
        let mut app = App::new(files(b"M\0a/xvyw\0M\0vw/f\0M\0z/vw\0"));
        for c in "/vw".chars() {
            press(&mut app, Char(c));
        }
        assert_eq!(app.rows.len(), 2);
        assert_eq!(app.path().unwrap(), Path::new("z/vw"));
    }
}
