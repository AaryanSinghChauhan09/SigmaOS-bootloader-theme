#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-bootloader-theme: real GRUB2 theme.txt management.
//!
//! Generates spec-compliant `theme.txt` files (GRUB2 theme format:
//! `desktop-image`, `title-color`, `message-color`,
//! `terminal-left/#ff00ff00` color tuples, `terminal-font`,
//! `terminal-box`, `icons-dir`, widget `+ label { ... }` blocks) and
//! installs them under `<themes_dir>/<name>/theme.txt`.
//!
//! Themes dir: $SIGMAOS_GRUB_THEMES or /boot/grub/themes.
//! Optional `grub-mkfont` integration for terminal fonts (env
//! SIGMAOS_GRUB_MKFONT).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::Command;

/// GRUB color as #aarrggbb (alpha first, per theme spec).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Color(pub u8, pub u8, pub u8, pub u8); // a,r,g,b

impl Color {
    /// Parse `#aarrggbb` or `#rrggbb` (alpha=ff).
    pub fn parse(s: &str) -> Option<Self> {
        let s = s.trim().trim_start_matches('#');
        let v = u32::from_str_radix(s, 16).ok()?;
        match s.len() {
            6 => Some(Self(0xff, (v >> 16) as u8, (v >> 8) as u8, v as u8)),
            8 => Some(Self(
                (v >> 24) as u8,
                (v >> 16) as u8,
                (v >> 8) as u8,
                v as u8,
            )),
            _ => None,
        }
    }

    /// Render `#aarrggbb`.
    pub fn render(&self) -> String {
        format!("#{:02x}{:02x}{:02x}{:02x}", self.0, self.1, self.2, self.3)
    }
}

/// A GRUB theme definition.
#[derive(Debug, Clone)]
pub struct Theme {
    /// Theme name (dir name).
    pub name: String,
    /// desktop-image path (relative to theme dir or absolute).
    pub desktop_image: Option<String>,
    /// title text color.
    pub title_color: Option<Color>,
    /// title font.
    pub title_font: Option<String>,
    /// menu/message text color.
    pub message_color: Option<Color>,
    /// message font.
    pub message_font: Option<String>,
    /// terminal text color.
    pub terminal_left_color: Option<Color>,
    /// terminal background color.
    pub terminal_right_color: Option<Color>,
    /// terminal font name.
    pub terminal_font: Option<String>,
    /// terminal font spacing.
    pub terminal_font_spacing: Option<u32>,
    /// terminal box (none/left/etc).
    pub terminal_box: Option<String>,
    /// icons directory.
    pub icons_dir: Option<String>,
    /// pixmap style dir.
    pub pixmap_style: Option<String>,
    /// extra raw theme.txt lines appended verbatim.
    pub extra: Vec<String>,
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            name: "sigmaos".into(),
            desktop_image: None,
            title_color: Some(Color(0xff, 0xf2, 0xf2, 0xf2)),
            title_font: None,
            message_color: Some(Color(0xff, 0xf2, 0xf2, 0xf2)),
            message_font: None,
            terminal_left_color: Some(Color(0xff, 0x00, 0x00, 0x00)),
            terminal_right_color: Some(Color(0xff, 0x00, 0x00, 0x00)),
            terminal_font: Some("Unifont Regular 16".into()),
            terminal_font_spacing: Some(1),
            terminal_box: Some("none".into()),
            icons_dir: None,
            pixmap_style: None,
            extra: Vec::new(),
        }
    }
}

/// Validate theme name (dir-safe).
pub fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains("..")
        && name.len() <= 64
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.')
}

/// Themes root.
pub fn themes_dir() -> PathBuf {
    if let Ok(d) = std::env::var("SIGMAOS_GRUB_THEMES") {
        return PathBuf::from(d);
    }
    PathBuf::from("/boot/grub/themes")
}

/// Render theme.txt content.
pub fn render_theme(t: &Theme) -> String {
    let mut s = String::new();
    if let Some(img) = &t.desktop_image {
        s.push_str(&format!("desktop-image: \"{img}\"\n"));
    }
    if let Some(c) = &t.title_color {
        s.push_str(&format!("title-text-color: {}\n", c.render()));
    }
    if let Some(f) = &t.title_font {
        s.push_str(&format!("title-font: \"{f}\"\n"));
    }
    if let Some(c) = &t.message_color {
        s.push_str(&format!("message-text-color: {}\n", c.render()));
    }
    if let Some(f) = &t.message_font {
        s.push_str(&format!("message-font: \"{f}\"\n"));
    }
    if let Some(c) = &t.terminal_left_color {
        s.push_str(&format!("terminal-left-color: {}\n", c.render()));
    }
    if let Some(c) = &t.terminal_right_color {
        s.push_str(&format!("terminal-right-color: {}\n", c.render()));
    }
    if let Some(f) = &t.terminal_font {
        s.push_str(&format!("terminal-font: \"{f}\"\n"));
    }
    if let Some(sp) = t.terminal_font_spacing {
        s.push_str(&format!("terminal-font-spacing: \"{sp}\"\n"));
    }
    if let Some(b) = &t.terminal_box {
        s.push_str(&format!("terminal-box: \"{b}\"\n"));
    }
    if let Some(d) = &t.icons_dir {
        s.push_str(&format!("icons-dir: \"{d}\"\n"));
    }
    if let Some(p) = &t.pixmap_style {
        s.push_str(&format!("pixmap-style: \"{p}\"\n"));
    }
    for line in &t.extra {
        s.push_str(line);
        s.push('\n');
    }
    s
}

/// Parse a theme.txt back into a Theme (best-effort).
pub fn parse_theme(text: &str, name: &str) -> Theme {
    let mut t = Theme {
        name: name.to_string(),
        ..Theme::default()
    };
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let v = v.trim().trim_matches('"');
        match k.trim() {
            "desktop-image" => t.desktop_image = Some(v.to_string()),
            "title-text-color" => t.title_color = Color::parse(v),
            "title-font" => t.title_font = Some(v.to_string()),
            "message-text-color" => t.message_color = Color::parse(v),
            "message-font" => t.message_font = Some(v.to_string()),
            "terminal-left-color" => t.terminal_left_color = Color::parse(v),
            "terminal-right-color" => t.terminal_right_color = Color::parse(v),
            "terminal-font" => t.terminal_font = Some(v.to_string()),
            "terminal-font-spacing" => t.terminal_font_spacing = v.trim_matches('"').parse().ok(),
            "terminal-box" => t.terminal_box = Some(v.to_string()),
            "icons-dir" => t.icons_dir = Some(v.to_string()),
            "pixmap-style" => t.pixmap_style = Some(v.to_string()),
            _ => t.extra.push(line.to_string()),
        }
    }
    t
}

/// Theme dir path.
pub fn theme_dir(name: &str) -> PathBuf {
    themes_dir().join(name)
}

/// theme.txt path.
pub fn theme_txt(name: &str) -> PathBuf {
    theme_dir(name).join("theme.txt")
}

/// Install theme: create dir + write theme.txt atomically.
/// Returns theme.txt path.
pub fn install(t: &Theme) -> io::Result<PathBuf> {
    if !valid_name(&t.name) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "bad theme name",
        ));
    }
    let dir = theme_dir(&t.name);
    fs::create_dir_all(&dir)?;
    let txt = dir.join("theme.txt");
    let tmp = dir.join("theme.txt.tmp");
    fs::write(&tmp, render_theme(t))?;
    fs::rename(&tmp, &txt)?;
    Ok(txt)
}

/// Load theme.txt → Theme.
pub fn load(name: &str) -> io::Result<Theme> {
    if !valid_name(name) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "bad theme name",
        ));
    }
    Ok(parse_theme(&fs::read_to_string(theme_txt(name))?, name))
}

/// List installed theme names.
pub fn list() -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    let dir = themes_dir();
    match fs::read_dir(&dir) {
        Ok(entries) => {
            for e in entries.flatten() {
                let p = e.path();
                if p.is_dir() && p.join("theme.txt").exists() {
                    if let Some(n) = p.file_name().and_then(|s| s.to_str()) {
                        names.push(n.to_string());
                    }
                }
            }
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    names.sort();
    Ok(names)
}

/// Delete a theme dir (recursive).
pub fn delete(name: &str) -> io::Result<()> {
    if !valid_name(name) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "bad theme name",
        ));
    }
    let dir = theme_dir(name);
    if !dir.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("no theme {name}"),
        ));
    }
    fs::remove_dir_all(&dir)
}

/// Run grub-mkfont if available → pf2 path in theme dir.
pub fn make_font(ttf: &Path, name: &str, size: u32) -> io::Result<PathBuf> {
    let mkfont = std::env::var("SIGMAOS_GRUB_MKFONT").unwrap_or_else(|_| "grub-mkfont".to_string());
    if !valid_name(name) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "bad theme name",
        ));
    }
    let dir = theme_dir(name);
    fs::create_dir_all(&dir)?;
    let out = dir.join(format!("font-{size}.pf2"));
    let status = Command::new(&mkfont)
        .args(["-o"])
        .arg(&out)
        .arg("-s")
        .arg(size.to_string())
        .arg(ttf)
        .status()?;
    if !status.success() {
        return Err(io::Error::other("grub-mkfont failed"));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn color_parse_render() {
        let c = Color::parse("#ff112233").unwrap();
        assert_eq!(c.render(), "#ff112233");
        let c2 = Color::parse("#334455").unwrap();
        assert_eq!(c2.render(), "#ff334455");
        assert!(Color::parse("#xyz").is_none());
        assert!(Color::parse("#12345").is_none());
    }

    #[test]
    fn render_parse_roundtrip() {
        let t = Theme {
            name: "test".into(),
            desktop_image: Some("background.png".into()),
            title_color: Some(Color(0xff, 1, 2, 3)),
            terminal_font: Some("DejaVu 14".into()),
            ..Theme::default()
        };
        let text = render_theme(&t);
        assert!(text.contains("desktop-image: \"background.png\""));
        assert!(text.contains("title-text-color: #ff010203"));
        let p = parse_theme(&text, "test");
        assert_eq!(p.desktop_image.as_deref(), Some("background.png"));
        assert_eq!(p.title_color, Some(Color(0xff, 1, 2, 3)));
        assert_eq!(p.terminal_font.as_deref(), Some("DejaVu 14"));
    }

    #[test]
    fn install_list_delete() {
        let _g = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let dir = std::env::temp_dir().join(format!(
            "sigmaos-theme-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        ));
        std::env::set_var("SIGMAOS_GRUB_THEMES", &dir);
        let t = Theme {
            name: "sigmaos-dark".into(),
            ..Theme::default()
        };
        let txt = install(&t).unwrap();
        assert!(txt.exists());
        assert!(txt.ends_with("theme.txt"));
        let loaded = load("sigmaos-dark").unwrap();
        assert_eq!(loaded.name, "sigmaos-dark");
        assert_eq!(list().unwrap(), vec!["sigmaos-dark".to_string()]);
        delete("sigmaos-dark").unwrap();
        assert!(list().unwrap().is_empty());
        assert!(delete("sigmaos-dark").is_err());
        assert!(install(&Theme {
            name: "../evil".into(),
            ..Theme::default()
        })
        .is_err());
        std::env::remove_var("SIGMAOS_GRUB_THEMES");
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn name_validation() {
        assert!(valid_name("sigmaos-dark"));
        assert!(!valid_name("a/b"));
        assert!(!valid_name(".."));
        assert!(!valid_name(""));
    }
}
