//! What the window remembers between runs: whether it was in mini mode and
//! where the mini window sat. A small text file in the config directory.

use std::fs;
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Saved {
    pub mini: bool,
    /// Top-left corner of the mini window, in points.
    pub mini_pos: Option<[f32; 2]>,
}

fn path() -> Option<PathBuf> {
    let base = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))?;
    Some(base.join("sparkgauge").join("state"))
}

pub fn parse(s: &str) -> Saved {
    let mut saved = Saved::default();
    for line in s.lines() {
        match line.split_once('=') {
            Some(("mini", v)) => saved.mini = v.trim() == "1",
            Some(("mini_pos", v)) => {
                saved.mini_pos = v
                    .split_once(',')
                    .and_then(|(x, y)| Some([x.trim().parse().ok()?, y.trim().parse().ok()?]))
            }
            _ => {}
        }
    }
    saved
}

pub fn format(s: &Saved) -> String {
    let mut out = format!("mini={}\n", u8::from(s.mini));
    if let Some([x, y]) = s.mini_pos {
        out.push_str(&format!("mini_pos={x:.0},{y:.0}\n"));
    }
    out
}

pub fn load() -> Saved {
    path()
        .and_then(|p| fs::read_to_string(p).ok())
        .map(|s| parse(&s))
        .unwrap_or_default()
}

pub fn save(s: &Saved) {
    let Some(p) = path() else { return };
    if let Some(dir) = p.parent() {
        let _ = fs::create_dir_all(dir);
    }
    let _ = fs::write(p, format(s));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let s = Saved {
            mini: true,
            mini_pos: Some([1580.0, 24.0]),
        };
        assert_eq!(parse(&format(&s)), s);
        assert_eq!(parse(&format(&Saved::default())), Saved::default());
    }

    #[test]
    fn unreadable_lines_are_ignored() {
        assert_eq!(parse("mini=1\nmini_pos=abc\nother=2\n").mini_pos, None);
        assert!(parse("mini=1\n").mini);
    }
}
