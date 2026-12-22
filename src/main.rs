//! Static site generator for https://venelouis.de/ built with Rullst 13 (`rullst::html!`).

mod assets;
mod data;
mod discovery;
mod layout;
mod pages;
mod verify;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use assets::Assets;
use data::SiteData;
use layout::RenderContext;

const USAGE: &str = "usage: venelouis-site --out DIRECTORY [--clean]";

struct Args {
    out: PathBuf,
    clean: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut out = None;
    let mut clean = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--out" => {
                let val = args.next().ok_or("--out requires a directory path")?;
                out = Some(PathBuf::from(val));
            }
            "--clean" => clean = true,
            other => return Err(format!("unknown argument: {other}")),
        }
    }
    Ok(Args {
        out: out.unwrap_or_else(|| PathBuf::from("dist")),
        clean,
    })
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    fs::write(path, bytes).map_err(|e| format!("{}: {e}", path.display()))
}

fn run(args: &Args) -> Result<usize, String> {
    let assets = Assets::new();
    let data = SiteData::load();
    let cx = RenderContext {
        assets: &assets,
        data: &data,
    };

    let html_pages = pages::render_all(&cx);
    for (route, markup) in &html_pages {
        verify::verify_page(route, markup.as_str(), &assets, &data)?;
    }

    if args.clean && args.out.exists() {
        fs::remove_dir_all(&args.out).map_err(|e| format!("{}: {e}", args.out.display()))?;
    }
    if args.out.exists() && fs::read_dir(&args.out).is_ok_and(|mut it| it.next().is_some()) {
        return Err(format!(
            "output directory is not empty (pass --clean): {}",
            args.out.display()
        ));
    }

    let mut count = 0;
    for (route, markup) in &html_pages {
        write_file(&args.out.join(route), markup.as_str().as_bytes())?;
        count += 1;
    }
    for (path, bytes) in assets.files() {
        write_file(&args.out.join(path), bytes)?;
        count += 1;
    }

    let sitemap = discovery::sitemap_xml(&data.credly.synced_at);
    let llms = discovery::llms_txt(&data);
    let llms_full = discovery::llms_full_txt(&data);
    for (path, content) in [
        ("CNAME", discovery::cname().as_bytes()),
        ("robots.txt", discovery::robots_txt().as_bytes()),
        (
            ".well-known/security.txt",
            discovery::security_txt().as_bytes(),
        ),
        ("sitemap.xml", sitemap.as_bytes()),
        ("llms.txt", llms.as_bytes()),
        ("llms-full.txt", llms_full.as_bytes()),
    ] {
        write_file(&args.out.join(path), content)?;
        count += 1;
    }

    Ok(count)
}

fn main() -> ExitCode {
    if std::env::args().any(|arg| arg == "--help" || arg == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let args = match parse_args() {
        Ok(args) => args,
        Err(err) => {
            eprintln!("venelouis-site: {err}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    match run(&args) {
        Ok(total) => {
            println!(
                "Built venelouis.de with Rullst {}: wrote {total} files to {}",
                layout::RULLST_VERSION,
                args.out.display()
            );
            ExitCode::SUCCESS
        }
        Err(err) => {
            eprintln!("venelouis-site error: {err}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_and_verifies_all_pages() {
        let assets = Assets::new();
        let data = SiteData::load();
        let cx = RenderContext {
            assets: &assets,
            data: &data,
        };
        let pages = pages::render_all(&cx);
        assert_eq!(pages.len(), 5);
        for (route, markup) in &pages {
            verify::verify_page(route, markup.as_str(), &assets, &data)
                .unwrap_or_else(|e| panic!("verification failed for {route}: {e}"));
        }
    }
}
