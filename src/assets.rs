//! Embedded static assets with SHA-256 content-versioned paths.

use sha2::{Digest, Sha256};

const CSS: &[u8] = include_bytes!("../site-assets/site.css");
const JS: &[u8] = include_bytes!("../site-assets/site.js");
const INTRO: &[u8] = include_bytes!("../site-assets/intro.js");
const THEME_INIT: &[u8] = include_bytes!("../site-assets/theme-init.js");
const FAVICON_SVG: &[u8] = include_bytes!("../site-assets/favicon.svg");
const FAVICON_PNG: &[u8] = include_bytes!("../site-assets/favicon.png");
const PORTRAIT_WEBP: &[u8] = include_bytes!("../site-assets/vene-320.webp");
const PORTRAIT_PNG: &[u8] = include_bytes!("../site-assets/vene-320.png");
const RULLST_WEBP: &[u8] = include_bytes!("../site-assets/rullst-logo.webp");
const RULLST_PNG: &[u8] = include_bytes!("../site-assets/rullst-logo.png");
const OG_IMAGE: &[u8] = include_bytes!("../site-assets/og-image.png");
const FLAG_BR: &[u8] = include_bytes!("../site-assets/flags/br.svg");
const FLAG_US: &[u8] = include_bytes!("../site-assets/flags/us.svg");

/// Published path of each embedded static asset and its raw bytes.
pub const FILES: [(&str, &[u8]); 13] = [
    ("assets/site.css", CSS),
    ("assets/site.js", JS),
    ("assets/intro.js", INTRO),
    ("assets/theme-init.js", THEME_INIT),
    ("assets/favicon.svg", FAVICON_SVG),
    ("assets/favicon.png", FAVICON_PNG),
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
    pub intro: String,
    pub theme_init: String,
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
            intro: format!("/assets/intro.js?v={}", version(INTRO)),
            theme_init: format!("/assets/theme-init.js?v={}", version(THEME_INIT)),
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
            "assets/intro.js" => Some(&self.intro),
            "assets/theme-init.js" => Some(&self.theme_init),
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
