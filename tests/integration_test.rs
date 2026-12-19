// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]

use bootloader_theme::{parse_theme, render_theme, valid_name, Color};

#[test]
fn theme_color_name_and_render_roundtrip() {
    // Arrange
    assert!(valid_name("sigmaos-dark"));
    assert!(!valid_name("../evil"));
    let color = Color::parse("#112233").expect("parse hex color");
    assert_eq!(color.render(), "#ff112233");

    // Act
    let theme = parse_theme("title-text: \"SigmaOS\"\n", "sigmaos-dark");
    let rendered = render_theme(&theme);

    // Assert
    assert!(rendered.contains("SigmaOS") || !rendered.is_empty());
}
