// All theme files and fonts are embedded at compile time.
// Source paths are relative to this file (src/embed.rs):
//   ../../          == uit-slides/
//   ../../slides/   == uit-slides/slides/  (Typst project root)

// ─── Theme ────────────────────────────────────────────────────────────────────

pub struct Theme {
    pub name: &'static str,
    pub theme_typ: &'static str,
}

pub const THEMES: &[Theme] = &[Theme {
    name: "aqua",
    theme_typ: include_str!("../../slides/theme.typ"),
}];

pub fn theme_by_name(name: &str) -> Option<&'static Theme> {
    THEMES.iter().find(|t| t.name == name)
}

pub fn available_themes() -> Vec<&'static str> {
    THEMES.iter().map(|t| t.name).collect()
}

// ─── Fonts ────────────────────────────────────────────────────────────────────

pub struct EmbeddedFont {
    pub filename: &'static str,
    pub data: &'static [u8],
}

macro_rules! font {
    ($filename:expr) => {
        EmbeddedFont {
            filename: $filename,
            data: include_bytes!(concat!("../../slides/fonts/", $filename)),
        }
    };
}

pub const FONTS: &[EmbeddedFont] = &[
    // TeX Gyre Adventor — heading font
    font!("texgyreadventor-regular.otf"),
    font!("texgyreadventor-bold.otf"),
    font!("texgyreadventor-italic.otf"),
    font!("texgyreadventor-bolditalic.otf"),
    // CMU Serif — body font
    font!("cmunrm.ttf"),
    font!("cmunbx.ttf"),
    font!("cmunit.ttf"),
    font!("cmunbi.ttf"),
    font!("cmunti.ttf"),
    font!("cmuntt.ttf"),
    font!("cmuntx.ttf"),
    font!("cmunbtl.ttf"),
    font!("cmunbto.ttf"),
    font!("cmunst.ttf"),
    font!("cmuntb.ttf"),
    // Google Sans Code — monospace / code font
    font!("GoogleSansCode-Regular.ttf"),
    font!("GoogleSansCode-Light.ttf"),
    font!("GoogleSansCode-LightItalic.ttf"),
    font!("GoogleSansCode-Italic.ttf"),
    font!("GoogleSansCode-Medium.ttf"),
    font!("GoogleSansCode-MediumItalic.ttf"),
    font!("GoogleSansCode-SemiBold.ttf"),
    font!("GoogleSansCode-SemiBoldItalic.ttf"),
    font!("GoogleSansCode-Bold.ttf"),
    font!("GoogleSansCode-BoldItalic.ttf"),
    font!("GoogleSansCode-ExtraBold.ttf"),
    font!("GoogleSansCode-ExtraBoldItalic.ttf"),
];
