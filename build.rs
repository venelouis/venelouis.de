//! Emits RULLST_VERSION from Cargo.lock and tracks data/asset rebuild triggers.

fn main() {
    println!("cargo:rerun-if-changed=Cargo.lock");
    println!("cargo:rerun-if-changed=data/credly_badges.json");
    println!("cargo:rerun-if-changed=data/linkedin.json");
    println!("cargo:rerun-if-changed=site-assets/site.css");
    println!("cargo:rerun-if-changed=site-assets/site.js");
    println!("cargo:rerun-if-changed=site-assets/theme-init.js");
    println!("cargo:rerun-if-changed=site-assets/vene-320.webp");
    println!("cargo:rerun-if-changed=site-assets/vene-320.png");
    println!("cargo:rerun-if-changed=site-assets/og-image.png");
    println!("cargo:rerun-if-changed=site-assets/favicon.svg");
    println!("cargo:rerun-if-changed=site-assets/favicon.png");
    println!("cargo:rerun-if-changed=site-assets/rullst-logo.webp");
    println!("cargo:rerun-if-changed=site-assets/rullst-logo.png");

    let lock = std::fs::read_to_string("Cargo.lock").unwrap_or_default();
    let mut lines = lock.lines();
    let mut version = None;
    while let Some(line) = lines.next() {
        if line.trim() == "name = \"rullst\"" {
            version = lines.next().and_then(|next| {
                next.trim()
                    .strip_prefix("version = \"")?
                    .strip_suffix('"')
                    .map(str::to_string)
            });
            break;
        }
    }
    let resolved = version.unwrap_or_else(|| "13.1.0".to_string());
    println!("cargo:rustc-env=RULLST_VERSION={resolved}");
}
