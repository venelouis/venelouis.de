//! Discovery and hosting metadata files: CNAME, robots.txt, sitemap.xml, llms.txt, llms-full.txt.

use crate::data::{PROJECTS, SiteData};
use crate::layout::RULLST_VERSION;

pub fn cname() -> &'static str {
    "venelouis.de\n"
}

pub fn robots_txt() -> &'static str {
    "User-agent: *\nAllow: /\n\nSitemap: https://venelouis.de/sitemap.xml\n"
}

pub fn security_txt() -> &'static str {
    "Contact: mailto:venelouistyago@gmail.com\n\
     Expires: 2027-12-12T00:00:00.000Z\n\
     Preferred-Languages: pt, en\n\
     Canonical: https://venelouis.de/.well-known/security.txt\n"
}

pub fn sitemap_xml(lastmod: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"
        xmlns:xhtml="http://www.w3.org/1999/xhtml">
  <url>
    <loc>https://venelouis.de/</loc>
    <lastmod>{lastmod}</lastmod>
    <xhtml:link rel="alternate" hreflang="pt-BR" href="https://venelouis.de/" />
    <xhtml:link rel="alternate" hreflang="en" href="https://venelouis.de/en/" />
    <xhtml:link rel="alternate" hreflang="x-default" href="https://venelouis.de/" />
  </url>
  <url>
    <loc>https://venelouis.de/en/</loc>
    <lastmod>{lastmod}</lastmod>
    <xhtml:link rel="alternate" hreflang="pt-BR" href="https://venelouis.de/" />
    <xhtml:link rel="alternate" hreflang="en" href="https://venelouis.de/en/" />
    <xhtml:link rel="alternate" hreflang="x-default" href="https://venelouis.de/" />
  </url>
  <url>
    <loc>https://venelouis.de/credenciais/</loc>
    <lastmod>{lastmod}</lastmod>
    <xhtml:link rel="alternate" hreflang="pt-BR" href="https://venelouis.de/credenciais/" />
    <xhtml:link rel="alternate" hreflang="en" href="https://venelouis.de/en/credentials/" />
    <xhtml:link rel="alternate" hreflang="x-default" href="https://venelouis.de/credenciais/" />
  </url>
  <url>
    <loc>https://venelouis.de/en/credentials/</loc>
    <lastmod>{lastmod}</lastmod>
    <xhtml:link rel="alternate" hreflang="pt-BR" href="https://venelouis.de/credenciais/" />
    <xhtml:link rel="alternate" hreflang="en" href="https://venelouis.de/en/credentials/" />
    <xhtml:link rel="alternate" hreflang="x-default" href="https://venelouis.de/credenciais/" />
  </url>
</urlset>
"#
    )
}

pub fn llms_txt(data: &SiteData) -> String {
    let badge_count = data.credly.total_count;
    format!(
        "# Venelouis (venelouis.de)

> Personal authority hub of Venelouis (Tio Vené / Venelouis T. S. Palhano) — Facilitator, Instructor, Educator, Mentor & Advisor; Google Cloud Arcade Brazil 2024 top student achievements; ICO 2025 (1st & 3rd global) & ACSL Brazil (since 2025); IJAIO Singapore coach (since 2026, medals & honorable mention); and Creator & Maintainer of Rullst in Rust (v{RULLST_VERSION}).

## Pages
- [Home (Português)](https://venelouis.de/): Visão geral, trajetória, ecossistema de projetos, formações e certificações em destaque.
- [Home (English)](https://venelouis.de/en/): Overview, journey, ecosystem projects, academic formation, and featured certifications.
- [Credenciais & Formações (PT-BR)](https://venelouis.de/credenciais/): Catálogo completo com {badge_count} badges verificados no Credly, formações acadêmicas e honras.
- [Credentials & Education (EN)](https://venelouis.de/en/credentials/): Complete catalog of {badge_count} verified Credly badges, academic background, and honors.

## Key Ecosystem Links
- [Rullst Framework](https://rullst.win/): Full-stack Rust web framework suite on Axum & SQLx.
- [Tio Vené (vene.win)](https://vene.win/): Private lessons in programming, games, AI, and 2026–2030 competitions calendar (938 events).
- [Rullst Academy](https://academy.rullst.win/): Free Rust & Rullst lessons.
- [Clube Amplexo Educação](https://amplexoedu.com/): Olympiad excellence & official ACSL Brazil organization.
- [Creio.EU](https://creio.eu) & [biblia.creio.eu](https://biblia.creio.eu): Faith, science, technology & 7-language interlinear Bible study.

## Extended Context & Verification
- [Complete LLM profile (llms-full.txt)](https://venelouis.de/llms-full.txt)
- [Credly Public Profile](https://www.credly.com/users/venelouis/badges)
- [LinkedIn](https://www.linkedin.com/in/venelouis)
- [GitHub](https://github.com/venelouis)
- [Sessionize](https://sessionize.com/venelouis)
"
    )
}

pub fn llms_full_txt(data: &SiteData) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "# Venelouis — Complete Profile & Verified Credentials (venelouis.de)\n\n\
         > Built statically with Rullst {RULLST_VERSION}. Credly synced at {}.\n\n",
        data.credly.synced_at
    ));

    out.push_str("## Identity & Highlights\n");
    out.push_str("- **Name:** Venelouis (Venelouis T. S. Palhano / Tio Vené)\n");
    out.push_str("- **Roles:** Facilitator, Instructor, Educator, Mentor & Advisor; Creator & Maintainer of Rullst (built in the Rust programming language); Multi-Cloud Engineer.\n");
    out.push_str("- **Olympiad & Program Highlights:** Highest number of student achievements as a facilitator in Google Cloud Arcade Brazil 2024; Mentor of 1st and 3rd global teams at ICO 2025; Advisor & Organizer for ACSL Brazil since 2025 (national and international achievements); Private coach for Singapore IJAIO since 2026 (medals and honorable mention).\n");
    out.push_str("- **Teaching Languages:** Portuguese (native), English, Spanish.\n\n");

    out.push_str("## Ecosystem Projects\n");
    for p in PROJECTS {
        out.push_str(&format!(
            "- **{}** ({}): {}\n",
            p.title_en, p.href_en, p.body_en
        ));
    }
    out.push('\n');

    out.push_str("## Education (LinkedIn)\n");
    for edu in &data.linkedin.education {
        out.push_str(&format!(
            "- **{}** — {} ({}): {}\n",
            edu.institution, edu.program_en, edu.period_en, edu.focus_en
        ));
    }
    out.push('\n');

    out.push_str("## Experience & Community\n");
    for exp in &data.linkedin.experience {
        out.push_str(&format!(
            "- **{}** — {} ({}): {}\n",
            exp.org, exp.role_en, exp.period_en, exp.summary_en
        ));
    }
    out.push('\n');

    out.push_str(&format!(
        "## Verified Credly Badges ({})\n",
        data.credly.total_count
    ));
    for badge in &data.credly.badges {
        out.push_str(&format!(
            "- [{}] {} ({}) — {}\n",
            badge.issuer, badge.name, badge.issued_at, badge.url
        ));
    }

    out
}
