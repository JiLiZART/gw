use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use super::{App, Row, name, sanitize};

const ACCENT: Color = Color::Indexed(81);
const MUTED: Color = Color::Indexed(245);
const ADD: Color = Color::LightGreen;
const DEL: Color = Color::LightRed;
const GOLD: Color = Color::LightYellow;

#[derive(Clone, Copy)]
struct Theme(bool);

impl Theme {
    fn fg(self, color: Color) -> Style {
        if self.0 { Style::new().fg(color) } else { Style::new() }
    }

    fn key(self) -> Style {
        if self.0 { self.fg(ACCENT).add_modifier(Modifier::BOLD) } else { Style::new() }
    }

    fn pane(self, title: String, focused: bool) -> Block<'static> {
        let marker = if focused { "▸ " } else { "" };
        Block::new()
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(self.fg(if focused { ACCENT } else { MUTED }))
            .title(Span::styled(format!(" {marker}{title} "), if focused { self.key() } else { self.fg(Color::White) }))
    }
}

/// Keep the filename visible at the end of a long path.
fn tail(s: &str, width: usize) -> String {
    if s.width() <= width {
        return s.to_owned();
    }
    let mut left = width.saturating_sub(1);
    let mut start = s.len();
    for (i, c) in s.char_indices().rev() {
        let Some(rem) = left.checked_sub(c.width().unwrap_or(0)) else { break };
        left = rem;
        start = i;
    }
    format!("…{}", &s[start..])
}

fn tree_line(app: &App, row: &Row, selected: bool, width: usize, theme: Theme) -> Line<'static> {
    let mut spans = vec![Span::styled(if selected { "› " } else { "  " }, theme.key())];
    let label = name(&row.path);
    let depth = row.path.components().count().saturating_sub(1);
    if app.query.is_empty() {
        spans.push(Span::raw(" ".repeat((2 * depth).min(width.saturating_sub(12)))));
    }
    if let Some(i) = row.file {
        let file = &app.files[i];
        let color = match file.code {
            'D' => DEL,
            'A' => ADD,
            'M' => GOLD,
            _ => ACCENT,
        };
        spans.push(Span::styled(format!("{} ", file.code), theme.fg(color)));
        if app.query.is_empty() {
            spans.push(Span::raw(label));
        } else {
            for (j, c) in label.chars().enumerate() {
                if row.marks.binary_search(&j).is_ok() {
                    if theme.0 {
                        spans.push(Span::styled(c.to_string(), theme.fg(GOLD).add_modifier(Modifier::BOLD | Modifier::UNDERLINED)));
                    } else {
                        spans.push(Span::raw(format!("[{c}]")));
                    }
                } else {
                    spans.push(Span::raw(c.to_string()));
                }
            }
            if let Some(dir) = row.path.parent().filter(|p| !p.as_os_str().is_empty()) {
                let left = width.saturating_sub(spans.iter().map(Span::width).sum::<usize>() + 2);
                spans.push(Span::styled(format!("  {}", tail(&sanitize(&dir.to_string_lossy()), left)), theme.fg(MUTED)));
            }
        }
        if let Some(orig) = &file.orig {
            spans.push(Span::styled(format!(" ← {}", sanitize(&orig.to_string_lossy())), theme.fg(MUTED)));
        }
    } else {
        let arrow = if app.collapsed.contains(&row.path) { "▸" } else { "▾" };
        spans.push(Span::styled(format!("{arrow} {label}/"), theme.fg(ACCENT)));
    }
    let line = Line::from(spans);
    if selected && theme.0 { line.style(Style::new().bg(Color::Indexed(24))) } else { line }
}

fn tree(f: &mut Frame, app: &App, area: Rect, theme: Theme) {
    let title = if app.query.is_empty() { format!("Files ({})", app.files.len()) } else { format!("Matches ({})", app.rows.len()) };
    let block = theme.pane(title, !app.in_diff);
    let mut body = block.inner(area);
    f.render_widget(block, area);
    if app.editing || !app.query.is_empty() {
        let query = tail(&sanitize(&app.query), body.width.saturating_sub(4) as usize);
        let cursor = if app.editing { "▏" } else { "" };
        f.render_widget(Line::styled(format!(" / {query}{cursor}"), theme.key()), body);
        body.y += 1;
        body.height = body.height.saturating_sub(1);
    }
    if app.rows.is_empty() {
        let msg = if app.files.is_empty() { "No unstaged changes" } else { "No matching files" };
        f.render_widget(Line::styled(msg, theme.fg(MUTED)), body);
        return;
    }
    let height = body.height as usize;
    let start = app.cursor.saturating_sub(height / 2).min(app.rows.len().saturating_sub(height));
    for (i, row) in app.rows.iter().enumerate().skip(start).take(height) {
        let area = Rect::new(body.x, body.y + (i - start) as u16, body.width, 1);
        let line = tree_line(app, row, i == app.cursor, body.width as usize, theme);
        f.render_widget(Paragraph::new(line), area);
    }
}

fn footer(f: &mut Frame, app: &App, area: Rect, theme: Theme) {
    let keys: &[(&str, &str)] = if app.editing {
        &[("↑↓", "Select"), ("Enter", "Keep"), ("Esc", "Clear")]
    } else if area.width < 76 {
        &[("s", "Split"), ("u", "Unified"), ("/", "Find"), ("Tab", "Pane"), ("^R", "Load"), ("q", "Quit")]
    } else {
        &[("/", "Search"), ("Tab", "Focus"), ("s", "Side by side"), ("u", "Combined"), ("Ctrl-R", "Reload"), ("q", "Quit")]
    };
    let mut spans = vec![];
    for &(key, action) in keys {
        spans.push(Span::styled(format!(" {key} "), theme.key()));
        spans.push(Span::raw(format!("{action} ")));
    }
    f.render_widget(Line::from(spans), area);
}

fn scroll_text(mut text: &str, mut columns: usize) -> &str {
    while columns > 0 {
        let Some(c) = text.chars().next() else { break };
        columns = columns.saturating_sub(c.width().unwrap_or_default());
        text = &text[c.len_utf8()..];
    }
    text
}

fn code_line(f: &mut Frame, area: Rect, p: &super::Preview, index: usize, side: Option<bool>, theme: Theme) {
    use gw_parse::patch::Kind::*;
    let line = &p.patch.lines[index];
    let mut spans = Vec::new();
    let mut background = Style::new();
    match line.kind {
        Addition | Removal | Context => {
            let digits = p.digits;
            let number = |n: Option<usize>| {
                let text = n.map(|n| n.to_string()).unwrap_or_default();
                Span::styled(format!("{text:>digits$} "), theme.fg(MUTED))
            };
            if side != Some(true) {
                spans.push(number(line.old));
            }
            if side != Some(false) {
                spans.push(number(line.new));
            }
            let (sign, ink, fill) = match line.kind {
                Addition => ("+ ", theme.fg(ADD), 22),
                Removal => ("- ", theme.fg(DEL), 52),
                _ => ("  ", Style::new(), 0),
            };
            if theme.0 && fill != 0 {
                background = background.bg(Color::Indexed(fill));
            }
            spans.push(Span::styled(sign, ink));
            let content = line.text.get(1..).unwrap_or_default();
            spans.push(Span::styled(scroll_text(content, p.horizontal), ink));
        }
        _ => {
            if line.kind == Hunk && theme.0 {
                background = background.bg(Color::Indexed(17));
            }
            let overflow = (line.text.width() + 1).saturating_sub(area.width as usize);
            let text = scroll_text(&line.text, p.horizontal.min(overflow));
            spans.push(Span::raw(" "));
            spans.push(Span::styled(text, theme.fg(if line.kind == Hunk { ACCENT } else { MUTED })));
        }
    }
    f.render_widget(Paragraph::new(Line::from(spans)).style(background), area);
}

fn preview(f: &mut Frame, app: &mut App, area: Rect, theme: Theme) {
    use super::preview::DisplayRow::*;
    let patch = &app.preview.patch;
    let narrow = area.width.saturating_sub(2) < 60;
    let split = app.side_by_side && !narrow && !patch.combined_merge && !patch.binary;
    let mode = if patch.combined_merge {
        "Merge patch"
    } else if patch.binary {
        "Binary"
    } else if split {
        "Side by side"
    } else if app.side_by_side && narrow {
        "Combined (narrow)"
    } else {
        "Combined"
    };
    let mut title = mode.to_owned();
    if let Some(file) = app.selected() {
        if app.preview.message.is_none() && !patch.binary && !patch.combined_merge {
            title.push_str(&format!("  +{} -{}", patch.added, patch.removed));
        }
        let mut path = sanitize(&file.path.to_string_lossy());
        if let Some(old) = &file.orig {
            path = format!("{} → {path}", sanitize(&old.to_string_lossy()));
        }
        let room = (area.width as usize).saturating_sub(title.width() + 8);
        title = format!("{title}  {}", tail(&path, room));
    }
    let block = theme.pane(title, app.in_diff);
    let mut body = block.inner(area);
    f.render_widget(block, area);
    if body.is_empty() {
        return;
    }
    let p = &mut app.preview;
    if let Some(ref msg) = p.message {
        f.render_widget(Line::styled(sanitize(msg), theme.fg(GOLD)), body);
        return;
    }
    if p.patch.binary {
        f.render_widget(Line::styled(" Binary file changed", theme.fg(GOLD)), body);
        return;
    }
    let half = body.width.saturating_sub(1) / 2;
    let at = |r: Rect, y| Rect::new(r.x, y, r.width, 1);
    let sides =
        |r: Rect| (Rect { width: half, ..r }, Rect::new(r.x + half, r.y, 1, 1), Rect::new(r.x + half + 1, r.y, r.width - half - 1, 1));
    if split && !p.patch.lines.is_empty() {
        let (left, _, right) = sides(at(body, body.y));
        f.render_widget(Line::styled(" − Index", theme.fg(DEL)), left);
        f.render_widget(Line::styled(" + Work tree", theme.fg(ADD)), right);
        body.y += 1;
        body.height -= 1;
    }
    p.layout(split, body.height as usize, body.width as usize);
    for n in 0..body.height {
        let area = at(body, body.y + n);
        match p.row(p.top + n as usize) {
            Some(Full(i)) => code_line(f, area, p, i, None, theme),
            Some(Pair(old, new)) => {
                let (left, bar, right) = sides(area);
                if let Some(i) = old {
                    code_line(f, left, p, i, Some(false), theme);
                }
                if let Some(i) = new {
                    code_line(f, right, p, i, Some(true), theme);
                }
                f.render_widget(Span::styled("│", theme.fg(MUTED)), bar);
            }
            None => break,
        }
    }
}

pub fn draw(f: &mut Frame, app: &mut App, color: bool) {
    let area = f.area();
    if area.is_empty() {
        return;
    }
    let theme = Theme(color);
    let body = Rect { height: area.height - 1, ..area };
    let width = if area.width < 80 { if app.in_diff { 0 } else { area.width } } else { (area.width / 4).clamp(24, 52) };
    if width > 0 {
        tree(f, app, Rect { width, ..body }, theme);
    }
    if width < area.width {
        preview(f, app, Rect::new(body.x + width, body.y, area.width - width, body.height), theme);
    }
    footer(f, app, Rect::new(area.x, area.bottom() - 1, area.width, 1), theme);
}

#[cfg(test)]
mod tests {
    use super::*;
    use gw_parse::patch::files;
    use ratatui::{
        Terminal,
        backend::TestBackend,
        buffer::Buffer,
        crossterm::event::{KeyCode, KeyEvent},
    };

    fn render(app: &mut App, w: u16, h: u16, color: bool) -> (Buffer, String) {
        let mut term = Terminal::new(TestBackend::new(w, h)).unwrap();
        term.draw(|f| draw(f, app, color)).unwrap();
        let buf = term.backend().buffer().clone();
        let text =
            buf.content.chunks(w as usize).map(|row| row.iter().map(|c| c.symbol()).collect::<String>()).collect::<Vec<_>>().join("\n");
        (buf, text)
    }

    #[test]
    fn layouts_color_and_plain_text() {
        let mut app = App::new(files(b"M\0src/view.rs\0"));
        app.set_preview(Ok(gw_parse::patch::parse("@@ -1 +1,2 @@\n-old\n+new\x1b[2J\n+界")));
        let (b, t) = render(&mut app, 132, 12, true);
        assert!(t.contains("Combined  +2 -1  src/view.rs") && t.contains("+ new\\x1b[2J") && t.contains("界"));
        assert!(b.content.iter().any(|c| c.symbol() == "+" && c.fg == ADD));
        assert!(b.content.iter().any(|c| c.symbol() == "-" && c.fg == DEL));
        app.key(KeyEvent::from(KeyCode::Char('s')));
        let (b, t) = render(&mut app, 132, 12, false);
        assert!(t.contains("Side by side") && t.contains("Index") && t.contains("Work tree"));
        assert!(t.lines().any(|r| r.contains("- old") && r.contains("+ new")));
        assert!(b.content.iter().all(|c| c.fg == Color::Reset && c.bg == Color::Reset && c.modifier.is_empty()));
        app.set_preview(Ok(gw_parse::patch::parse("Binary files a and b differ")));
        assert!(render(&mut app, 132, 12, true).1.contains("Binary file changed"));
        app.set_preview(Ok(gw_parse::patch::parse("old mode 100644\nnew mode 100755")));
        assert!(render(&mut app, 132, 12, true).1.contains("new mode 100755"));
        app.set_preview(Ok(gw_parse::patch::parse("@@@ -1 -2 +1 @@@\n++merge")));
        assert!(render(&mut app, 132, 12, true).1.contains("++merge"));
    }

    #[test]
    fn horizontal_scroll_stops_at_end_and_error_replaces_patch() {
        let mut app = App::new(files(b"M\0a\0"));
        let patch = format!("@@ -0,0 +1 @@\n+{}END", "界".repeat(40));
        app.set_preview(Ok(gw_parse::patch::parse(&patch)));
        app.key(KeyEvent::from(KeyCode::Tab));
        assert!(!render(&mut app, 50, 8, true).1.contains("END"));
        for _ in 0..50 {
            app.key(KeyEvent::from(KeyCode::Right));
        }
        assert!(render(&mut app, 50, 8, true).1.contains("END"));
        app.set_preview(Err("deleted\x1b[2J".to_string()));
        let (_, t) = render(&mut app, 50, 8, true);
        assert!(t.contains("deleted\\x1b[2J") && !t.contains("END"));
    }

    #[test]
    fn resize_and_scroll() {
        let mut app = App::new(files(b"M\0view.rs\0"));
        app.set_preview(Ok(gw_parse::patch::parse("@@ -1 +1 @@\n-old\n+new\n@@ -8,3 +8,3 @@\n-a\n+b\n c\n d")));
        for key in [KeyCode::Char('/'), KeyCode::Char('v'), KeyCode::Enter, KeyCode::Tab, KeyCode::Char('s')] {
            app.key(KeyEvent::from(key));
        }
        render(&mut app, 140, 8, true);
        assert!(app.preview.split);
        app.key(KeyEvent::from(KeyCode::Char('G')));
        let (_, t) = render(&mut app, 50, 8, true);
        assert!(t.contains("Combined (narrow)") && t.contains("@@ -8") && !t.contains("Matches"));
        let (_, t) = render(&mut app, 140, 8, true);
        assert!(t.contains("Side by side") && t.contains("@@ -8") && t.contains("Matches"));
        app.key(KeyEvent::from(KeyCode::Char('u')));
        let (_, t) = render(&mut app, 140, 8, true);
        assert!(t.contains("Combined") && t.contains("@@ -8"));
        assert_eq!(app.query, "v");
        assert!(app.in_diff);
        for size in [1, 2, 3, 5, 60, 79, 80] {
            render(&mut app, size, size, false);
        }
    }

    #[test]
    fn tree_and_results() {
        let mut app = App::new(files(b"M\0src/view.rs\0D\0src/z\x1b[2J\0"));
        let (_, t) = render(&mut app, 128, 12, true);
        assert!(t.contains("▸ Files (2)") && t.contains("▾ src/") && t.contains("M view.rs"));
        assert!(t.contains("D z\\x1b[2J") && t.contains("Side by side"));
        for c in "/vw".chars() {
            app.key(KeyEvent::from(KeyCode::Char(c)));
        }
        let (b, t) = render(&mut app, 128, 12, true);
        assert!(t.contains("view.rs  src") && t.contains("Esc"));
        assert!(b.content.iter().any(|c| c.symbol() == "v" && c.modifier.contains(Modifier::UNDERLINED)));
        assert!(render(&mut app, 128, 12, false).1.contains("[v]ie[w].rs"));
        app.key(KeyEvent::from(KeyCode::Char('z')));
        assert!(render(&mut app, 128, 12, true).1.contains("No matching files"));
        assert!(render(&mut App::default(), 128, 12, true).1.contains("No unstaged changes"));
    }
}
