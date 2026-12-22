//! Build-time HTML verification checks (canonical, strict CSP, asset versions, JSON-LD, badges).

use std::collections::HashSet;

use crate::assets::Assets;
use crate::data::SiteData;

fn canonical_for(page: &str) -> Option<&'static str> {
    match page {
        "index.html" => Some("https://venelouis.de/"),
        "en/index.html" => Some("https://venelouis.de/en/"),
        "credenciais/index.html" => Some("https://venelouis.de/credenciais/"),
        "en/credentials/index.html" => Some("https://venelouis.de/en/credentials/"),
        "404.html" => Some("https://venelouis.de/404.html"),
        _ => None,
    }
}

fn extract_asset_refs(html: &str) -> Vec<&str> {
    let mut found = Vec::new();
    for prefix in ["href=\"/assets/", "src=\"/assets/"] {
        let mut rest = html;
        while let Some(pos) = rest.find(prefix) {
            let after = &rest[pos + prefix.len() - "assets/".len()..];
            let end = after.find('"').unwrap_or(after.len());
            found.push(&after[..end]);
            rest = &after[end..];
        }
    }
    found
}

pub fn verify_page(page: &str, html: &str, assets: &Assets, data: &SiteData) -> Result<(), String> {
    let canonical = canonical_for(page).ok_or_else(|| format!("unknown page route: {page}"))?;
    if !html.contains(&format!("<link rel=\"canonical\" href=\"{canonical}\" />")) {
        return Err(format!("{page}: missing canonical URL {canonical}"));
    }
    if !html.contains("<meta http-equiv=\"Content-Security-Policy\" content=\"") {
        return Err(format!("{page}: missing strict Content-Security-Policy"));
    }
    if !html.contains("<meta name=\"color-scheme\" content=\"light dark\" />") {
        return Err(format!(
            "{page}: missing <meta name=\"color-scheme\" content=\"light dark\" />"
        ));
    }
    if !html.contains("<meta property=\"og:image:alt\"") {
        return Err(format!("{page}: missing og:image:alt"));
    }
    if !html.contains("href=\"https://venelouis.de/llms.txt\"") {
        return Err(format!("{page}: missing absolute llms.txt alternate link"));
    }
    if page == "404.html" && !html.contains("<meta name=\"robots\" content=\"noindex\" />") {
        return Err(format!("{page}: missing noindex robots meta"));
    }

    // Disallow third-party scripts or stylesheets
    for bad in ["<script src=\"http", "<link rel=\"stylesheet\" href=\"http"] {
        if html.contains(bad) {
            return Err(format!(
                "{page}: disallowed external asset reference ({bad})"
            ));
        }
    }

    let refs = extract_asset_refs(html);
    for reference in &refs {
        let (path, _query) = reference.split_once('?').unwrap_or((reference, ""));
        if !Assets::publishes(path) {
            return Err(format!("{page}: references unpublished asset /{path}"));
        }
        if let Some(expected) = assets.expected_query_url(path)
            && format!("/{reference}") != expected
        {
            return Err(format!(
                "{page}: stale asset version /{reference}, expected {expected}"
            ));
        }
    }

    let has_ref = |expected: &str| refs.iter().any(|r| format!("/{r}") == expected);
    if !has_ref(&assets.css) || !has_ref(&assets.js) || !has_ref(&assets.theme_init) {
        return Err(format!(
            "{page}: missing content-versioned css/js/theme-init"
        ));
    }

    // Validate inline JSON-LD parses cleanly
    if let Some(start) = html.find("<script type=\"application/ld+json\">") {
        let rest = &html[start + "<script type=\"application/ld+json\">".len()..];
        let end = rest
            .find("</script>")
            .ok_or_else(|| format!("{page}: unterminated JSON-LD script"))?;
        let raw_json = rest[..end].replace("<\\/", "</");
        let parsed = serde_json::from_str::<serde_json::Value>(&raw_json)
            .map_err(|err| format!("{page}: invalid JSON-LD: {err}"))?;
        if matches!(page, "index.html" | "en/index.html") {
            let graph = parsed
                .get("@graph")
                .and_then(|v| v.as_array())
                .ok_or_else(|| format!("{page}: JSON-LD missing @graph"))?;
            let has_type = |expected: &str| {
                graph
                    .iter()
                    .any(|node| node.get("@type").and_then(|t| t.as_str()) == Some(expected))
            };
            for req in ["ProfilePage", "FAQPage", "SoftwareApplication"] {
                if !has_type(req) {
                    return Err(format!("{page}: JSON-LD missing {req} node"));
                }
            }
        }
    } else {
        return Err(format!("{page}: missing JSON-LD metadata"));
    }

    // Credentials pages must render every single Credly badge ID
    if page.contains("credencia") || page.contains("credentials") {
        let missing: Vec<&str> = data
            .credly
            .badges
            .iter()
            .filter(|b| !html.contains(&b.id))
            .map(|b| b.id.as_str())
            .collect();
        if !missing.is_empty() {
            return Err(format!(
                "{page}: missing {} Credly badges (e.g. {})",
                missing.len(),
                missing[0]
            ));
        }

        // Ensure no duplicate badge IDs rendered
        let ids: HashSet<&str> = data.credly.badges.iter().map(|b| b.id.as_str()).collect();
        if ids.len() != data.credly.total_count {
            return Err(format!("{page}: Credly badge count mismatch"));
        }
    }

    Ok(())
}
