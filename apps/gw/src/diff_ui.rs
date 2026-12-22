//! Read-only working tree diff browser.
use std::process::{Command, Stdio};

use crate::stage::{Repo, first_line};
use gw_parse::patch::{self, File, Patch};
use gw_render::{
    diff::{App, Effect, view},
    style::no_color_env,
};
use ratatui::{
    DefaultTerminal,
    crossterm::event::{self, Event, KeyEventKind},
};

fn read(mut cmd: Command) -> Result<Vec<u8>, String> {
    let output = cmd.stdin(Stdio::null()).output().map_err(|e| e.to_string())?;
    if output.status.success() { Ok(output.stdout) } else { Err(first_line(&output.stderr)) }
}

fn diff(repo: &Repo) -> Command {
    let mut cmd = repo.git(&["diff", "--no-ext-diff", "--no-textconv", "--no-color", "--no-relative"]);
    // Keep Git from refreshing index stat information during a read-only review.
    cmd.env("GIT_OPTIONAL_LOCKS", "0").env("LC_ALL", "C");
    cmd
}

fn inventory(repo: &Repo) -> Result<Vec<File>, String> {
    let mut cmd = diff(repo);
    cmd.args(["--name-status", "-z"]);
    Ok(patch::files(&read(cmd)?))
}

fn preview(repo: &Repo, file: &File) -> Result<Patch, String> {
    let mut cmd = diff(repo);
    cmd.args(["--patch", "--"]).arg(&file.path);
    if file.code == 'R' {
        cmd.args(&file.orig);
    }
    let bytes = read(cmd)?;
    if bytes.is_empty() {
        return Err("No changes left in this file. Ctrl-R to reload".into());
    }
    Ok(patch::parse(&String::from_utf8_lossy(&bytes)))
}

fn load_selected(app: &mut App, repo: &Repo) {
    if let Some(file) = app.selected() {
        app.set_preview(preview(repo, file));
    } else {
        app.clear_preview();
    }
}

fn event_loop(term: &mut DefaultTerminal, app: &mut App, repo: &Repo) -> std::io::Result<()> {
    let color = !no_color_env();
    loop {
        term.draw(|f| view::draw(f, app, color))?;
        let key = match event::read()? {
            Event::Key(key) if key.kind != KeyEventKind::Release => key,
            _ => continue,
        };
        let selected = app.selected().map(|f| f.path.clone());
        match app.key(key) {
            Effect::Quit => return Ok(()),
            Effect::Reload => match inventory(repo) {
                Ok(files) => app.reload(files),
                Err(message) => {
                    app.set_preview(Err(message));
                    continue;
                }
            },
            Effect::None if selected.as_ref() == app.selected().map(|f| &f.path) => continue,
            Effect::None => {}
        }
        load_selected(app, repo);
    }
}

pub fn run() -> i32 {
    let repo = match Repo::open(&[]) {
        Ok(repo) => repo,
        Err(code) => return code,
    };
    let files = match inventory(&repo) {
        Ok(files) => files,
        Err(message) => {
            eprintln!("{}", gw_render::style::sanitize(&message));
            return 128;
        }
    };
    let mut app = App::new(files);
    load_selected(&mut app, &repo);
    // Ratatui also installs a panic hook to restore raw mode and the alternate screen.
    let mut term = ratatui::init();
    let result = event_loop(&mut term, &mut app, &repo);
    ratatui::restore();
    if let Err(e) = result {
        eprintln!("gw: {e}");
        return 1;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::PathBuf};

    struct Dir(PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn reads_only_unstaged_literal_paths() {
        let path = std::env::temp_dir().join(format!("gw-diff-{}", std::process::id()));
        fs::create_dir(&path).unwrap();
        let dir = Dir(path);
        let repo = Repo { top: dir.0.to_string_lossy().into(), prefix: String::new(), args: vec![] };
        read(repo.git(&["init", "-q"])).unwrap();
        fs::create_dir(dir.0.join("src")).unwrap();
        let names = ["src/file.rs", "src/other.rs", "staged"];
        for name in names {
            fs::write(dir.0.join(name), "index\n").unwrap();
        }
        #[cfg(unix)]
        fs::write(dir.0.join("src/f*.rs"), "index\n").unwrap();
        read(repo.git(&["add", "."])).unwrap();
        fs::write(dir.0.join("untracked"), "new").unwrap();
        assert!(inventory(&repo).unwrap().is_empty());
        fs::write(dir.0.join(names[0]), "other\n").unwrap();
        #[cfg(unix)]
        fs::write(dir.0.join("src/f*.rs"), "literal\n").unwrap();
        let files = inventory(&repo).unwrap();
        assert_eq!(files.len(), if cfg!(unix) { 2 } else { 1 });
        let p = preview(&repo, &files[0]).unwrap();
        assert_eq!((p.removed, p.added), (1, 1));
        #[cfg(unix)]
        assert!(p.lines.iter().any(|l| l.text == "+literal"));
        fs::write(dir.0.join(&files[0].path), "index\n").unwrap();
        assert!(preview(&repo, &files[0]).unwrap_err().contains("No changes left"));
        drop(dir);
        assert!(inventory(&repo).is_err());
    }

    #[test]
    fn rename_and_conflict() {
        let files = patch::files(b"R100\0old\0new\0U\0a\0M\0a\0");
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].code, 'U');
        assert_eq!(files[1].path, PathBuf::from("new"));
        assert_eq!(files[1].orig, Some("old".into()));
    }
}
