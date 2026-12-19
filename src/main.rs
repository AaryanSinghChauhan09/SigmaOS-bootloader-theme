// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! SigmaOS-bootloader-theme — GRUB2 theme.txt manager.
//!
//! Commands:
//!   create <name> [--image P] [--title-color C] [--message-color C]
//!          [--terminal-font F] [--terminal-box B] [--icons-dir D]
//!   show <name>
//!   list
//!   delete <name>
//!   render <name>                     print theme.txt
//!   make-font <name> <ttf> [size]     grub-mkfont → pf2 in theme dir
//!
//! Themes dir: $SIGMAOS_GRUB_THEMES or /boot/grub/themes.

use std::process::ExitCode;

use bootloader_theme::{self as bt, Color, Theme};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("sigmaos-grub-theme: {msg}");
    ExitCode::from(1)
}

fn usage() -> ExitCode {
    eprintln!("usage: sigmaos-grub-theme <create|show|list|delete|render|make-font> ...");
    ExitCode::from(2)
}

fn flag(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
        .or_else(|| {
            args.iter()
                .find_map(|a| a.strip_prefix(&format!("{name}=")).map(|v| v.to_string()))
        })
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        return usage();
    };
    match cmd.as_str() {
        "create" => {
            let Some(name) = args.get(1) else {
                return usage();
            };
            let mut t = Theme {
                name: name.clone(),
                ..Theme::default()
            };
            if let Some(v) = flag(&args, "--image") {
                t.desktop_image = Some(v);
            }
            if let Some(v) = flag(&args, "--title-color") {
                match Color::parse(&v) {
                    Some(c) => t.title_color = Some(c),
                    None => return fail(format!("bad color {v}")),
                }
            }
            if let Some(v) = flag(&args, "--message-color") {
                match Color::parse(&v) {
                    Some(c) => t.message_color = Some(c),
                    None => return fail(format!("bad color {v}")),
                }
            }
            if let Some(v) = flag(&args, "--terminal-font") {
                t.terminal_font = Some(v);
            }
            if let Some(v) = flag(&args, "--terminal-box") {
                t.terminal_box = Some(v);
            }
            if let Some(v) = flag(&args, "--icons-dir") {
                t.icons_dir = Some(v);
            }
            match bt::install(&t) {
                Ok(p) => {
                    println!("installed {} -> {}", name, p.display());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(format!("install failed: {e}")),
            }
        }
        "show" => {
            let Some(name) = args.get(1) else {
                return usage();
            };
            match bt::load(name) {
                Ok(t) => {
                    println!("name: {}", t.name);
                    if let Some(i) = &t.desktop_image {
                        println!("desktop-image: {i}");
                    }
                    if let Some(c) = &t.title_color {
                        println!("title-text-color: {}", c.render());
                    }
                    if let Some(f) = &t.terminal_font {
                        println!("terminal-font: {f}");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => fail(format!("show failed: {e}")),
            }
        }
        "list" => match bt::list() {
            Ok(names) => {
                for n in names {
                    println!("{n}");
                }
                ExitCode::SUCCESS
            }
            Err(e) => fail(format!("list failed: {e}")),
        },
        "delete" => {
            let Some(name) = args.get(1) else {
                return usage();
            };
            match bt::delete(name) {
                Ok(()) => {
                    println!("deleted {name}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(format!("delete failed: {e}")),
            }
        }
        "render" => {
            let Some(name) = args.get(1) else {
                return usage();
            };
            match bt::load(name) {
                Ok(t) => {
                    print!("{}", bt::render_theme(&t));
                    ExitCode::SUCCESS
                }
                Err(e) => fail(format!("render failed: {e}")),
            }
        }
        "make-font" => {
            let (Some(name), Some(ttf)) = (args.get(1), args.get(2)) else {
                return usage();
            };
            let size: u32 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(16);
            match bt::make_font(std::path::Path::new(ttf), name, size) {
                Ok(p) => {
                    println!("{}", p.display());
                    ExitCode::SUCCESS
                }
                Err(e) => fail(format!("make-font failed: {e}")),
            }
        }
        _ => usage(),
    }
}
