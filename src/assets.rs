//! Embedded static assets with SHA-256 content-versioned paths.

use sha2::{Digest, Sha256};

const CSS: &[u8] = include_bytes!("../site-assets/site.css");
const JS: &[u8] = include_bytes!("../site-assets/site.js");
const RETRO: &[u8] = include_bytes!("../site-assets/retro.js");
const SNAKE: &[u8] = include_bytes!("../site-assets/snake.js");
const THEME_INIT: &[u8] = include_bytes!("../site-assets/theme-init.js");
const FAVICON_PNG: &[u8] = include_bytes!("../site-assets/favicon.png");
const TOUCH_ICON: &[u8] = include_bytes!("../site-assets/touch-icon.png");
const AVATAR: &[u8] = include_bytes!("../site-assets/avatar.webp");
const FONT_PIXEL: &[u8] = include_bytes!("../site-assets/fonts/pixelify-700.woff2");
const FONT_TERM: &[u8] = include_bytes!("../site-assets/fonts/vt323.woff2");
const FONT_BODY: &[u8] = include_bytes!("../site-assets/fonts/plex-400.woff2");
const FONT_BODY_BOLD: &[u8] = include_bytes!("../site-assets/fonts/plex-600.woff2");
const FONT_LICENSE: &[u8] = include_bytes!("../site-assets/fonts/OFL.txt");
const PORTRAIT_WEBP: &[u8] = include_bytes!("../site-assets/vene-320.webp");
const PORTRAIT_PNG: &[u8] = include_bytes!("../site-assets/vene-320.png");
const RULLST_WEBP: &[u8] = include_bytes!("../site-assets/rullst-logo.webp");
const RULLST_PNG: &[u8] = include_bytes!("../site-assets/rullst-logo.png");
const OG_IMAGE: &[u8] = include_bytes!("../site-assets/og-image.png");
const FLAG_BR: &[u8] = include_bytes!("../site-assets/flags/br.svg");
const FLAG_US: &[u8] = include_bytes!("../site-assets/flags/us.svg");

/// Published path of each embedded static asset and its raw bytes.
pub const FILES: [(&str, &[u8]); 20] = [
    ("assets/site.css", CSS),
    ("assets/site.js", JS),
    ("assets/retro.js", RETRO),
    ("assets/snake.js", SNAKE),
    ("assets/theme-init.js", THEME_INIT),
    ("assets/favicon.png", FAVICON_PNG),
    ("assets/touch-icon.png", TOUCH_ICON),
    ("assets/avatar.webp", AVATAR),
    ("assets/fonts/pixelify-700.woff2", FONT_PIXEL),
    ("assets/fonts/vt323.woff2", FONT_TERM),
    ("assets/fonts/plex-400.woff2", FONT_BODY),
    ("assets/fonts/plex-600.woff2", FONT_BODY_BOLD),
    ("assets/fonts/OFL.txt", FONT_LICENSE),
    ("assets/vene-320.webp", PORTRAIT_WEBP),
    ("assets/vene-320.png", PORTRAIT_PNG),
    ("assets/rullst-logo.webp", RULLST_WEBP),
    ("assets/rullst-logo.png", RULLST_PNG),
    ("assets/og-image.png", OG_IMAGE),
    ("assets/flags/br.svg", FLAG_BR),
    ("assets/flags/us.svg", FLAG_US),
];

/// Content-versioned URLs referenced by pages (`/assets/site.css?v=<16 hex>`).
pub struct Assets {
    pub css: String,
    pub js: String,
    pub retro: String,
    pub snake: String,
    pub theme_init: String,
    pub favicon: String,
    pub touch_icon: String,
    pub avatar: String,
    pub portrait_webp: String,
    pub portrait_png: String,
    pub rullst_webp: String,
    pub rullst_png: String,
}

/// First 16 hex digits of SHA-256(bytes).
pub fn version(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .take(8)
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

impl Assets {
    pub fn new() -> Self {
        Self {
            css: format!("/assets/site.css?v={}", version(CSS)),
            js: format!("/assets/site.js?v={}", version(JS)),
            retro: format!("/assets/retro.js?v={}", version(RETRO)),
            snake: format!("/assets/snake.js?v={}", version(SNAKE)),
            theme_init: format!("/assets/theme-init.js?v={}", version(THEME_INIT)),
            favicon: format!("/assets/favicon.png?v={}", version(FAVICON_PNG)),
            touch_icon: format!("/assets/touch-icon.png?v={}", version(TOUCH_ICON)),
            avatar: format!("/assets/avatar.webp?v={}", version(AVATAR)),
            portrait_webp: format!("/assets/vene-320.webp?v={}", version(PORTRAIT_WEBP)),
            portrait_png: format!("/assets/vene-320.png?v={}", version(PORTRAIT_PNG)),
            rullst_webp: format!("/assets/rullst-logo.webp?v={}", version(RULLST_WEBP)),
            rullst_png: format!("/assets/rullst-logo.png?v={}", version(RULLST_PNG)),
        }
    }

    pub fn files(&self) -> impl Iterator<Item = (&'static str, &'static [u8])> {
        FILES.into_iter()
    }

    pub fn publishes(path: &str) -> bool {
        FILES.iter().any(|(published, _)| *published == path)
    }

    pub fn expected_query_url(&self, path: &str) -> Option<&str> {
        match path {
            "assets/site.css" => Some(&self.css),
            "assets/site.js" => Some(&self.js),
            "assets/retro.js" => Some(&self.retro),
            "assets/snake.js" => Some(&self.snake),
            "assets/theme-init.js" => Some(&self.theme_init),
            "assets/favicon.png" => Some(&self.favicon),
            "assets/touch-icon.png" => Some(&self.touch_icon),
            "assets/avatar.webp" => Some(&self.avatar),
            "assets/vene-320.webp" => Some(&self.portrait_webp),
            "assets/vene-320.png" => Some(&self.portrait_png),
            "assets/rullst-logo.webp" => Some(&self.rullst_webp),
            "assets/rullst-logo.png" => Some(&self.rullst_png),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sha256_prefix_is_sixteen_hex_chars() {
        assert_eq!(super::version(b"abc"), "ba7816bf8f01cfea");
    }
}
