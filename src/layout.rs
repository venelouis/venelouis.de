//! Shared HTML document shell, navigation bar, theme toggle, JSON-LD, and footer.

use rullst::html;
use rullst::html::{Markup, RawHtml};

use crate::assets::Assets;
use crate::data::{FAQS, SiteData};

pub const RULLST_VERSION: &str = env!("RULLST_VERSION");
pub const SITE_ORIGIN: &str = "https://venelouis.de";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    PtBr,
    En,
}

impl Lang {
    pub fn is_pt(self) -> bool {
        self == Lang::PtBr
    }

    pub fn code(self) -> &'static str {
        if self.is_pt() { "pt-BR" } else { "en" }
    }

    pub fn home_href(self) -> &'static str {
        if self.is_pt() { "/" } else { "/en/" }
    }

    pub fn credentials_href(self) -> &'static str {
        if self.is_pt() {
            "/credenciais/"
        } else {
            "/en/credentials/"
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivePage {
    Home,
    Credentials,
    NotFound,
}

pub struct PageMeta<'a> {
    pub lang: Lang,
    pub active: ActivePage,
    pub title: &'a str,
    pub description: &'a str,
    pub canonical: &'a str,
    pub pt_url: &'a str,
    pub en_url: &'a str,
    pub pt_path: &'a str,
    pub en_path: &'a str,
}

pub struct RenderContext<'a> {
    pub assets: &'a Assets,
    pub data: &'a SiteData,
}

fn json_ld(meta: &PageMeta, data: &SiteData) -> Markup {
    let creds: Vec<serde_json::Value> = data
        .featured_badges()
        .map(|b| {
            serde_json::json!({
                "@type": "EducationalOccupationalCredential",
                "name": b.name,
                "url": b.url,
                "recognizedBy": {
                    "@type": "Organization",
                    "name": b.issuer
                }
            })
        })
        .collect();

    let webpage_type = if meta.active == ActivePage::Home {
        "ProfilePage"
    } else {
        "WebPage"
    };

    let mut page_node = serde_json::json!({
        "@id": format!("{}#webpage", meta.canonical),
        "@type": webpage_type,
        "url": meta.canonical,
        "name": meta.title,
        "description": meta.description,
        "inLanguage": meta.lang.code(),
        "isPartOf": { "@id": format!("{SITE_ORIGIN}/#website") },
        "about": { "@id": format!("{SITE_ORIGIN}/#person") }
    });
    if meta.active == ActivePage::Home {
        page_node["mainEntity"] = serde_json::json!({ "@id": format!("{SITE_ORIGIN}/#person") });
    }

    let mut nodes = vec![
        serde_json::json!({
            "@id": format!("{SITE_ORIGIN}/#website"),
            "@type": "WebSite",
            "name": "Venelouis",
            "url": format!("{SITE_ORIGIN}/"),
            "inLanguage": ["pt-BR", "en"]
        }),
        page_node,
        serde_json::json!({
            "@id": format!("{SITE_ORIGIN}/#person"),
            "@type": "Person",
            "name": "Venelouis",
            "alternateName": ["Venelouis T. S. Palhano", "Tio Vené"],
            "url": format!("{SITE_ORIGIN}/"),
            "image": format!("{SITE_ORIGIN}/assets/og-image.png"),
            "jobTitle": "Technology Educator, Multi-Cloud Engineer & Rullst Framework Creator",
            "description": meta.description,
            "affiliation": {
                "@type": "EducationalOrganization",
                "name": "Clube Amplexo Educação",
                "url": "https://amplexoedu.com/"
            },
            "alumniOf": [
                { "@type": "CollegeOrUniversity", "name": "Gran Faculdade" },
                { "@type": "CollegeOrUniversity", "name": "University of Cambridge" },
                { "@type": "CollegeOrUniversity", "name": "The Hebrew University of Jerusalem" }
            ],
            "award": [
                "Facilitator with the highest number of student achievements at Google Cloud Arcade Brazil 2024",
                "Mentor of 1st and 3rd global teams at ICO 2025 (International Computing Olympiad)",
                "Official Organizer & Advisor of Brazilian teams at ACSL (American Computer Science League) since 2025",
                "Private coach for medalists and honorable mention at Singapore IJAIO (International Junior Artificial Intelligence Olympiad) since 2026",
                "LinkedIn Top Community Voice — Web Development & Web Applications"
            ],
            "knowsAbout": [
                "Rust",
                "Rullst Framework",
                "Multi-Cloud Architecture (AWS & Google Cloud)",
                "Artificial Intelligence",
                "Cybersecurity",
                "Computer Science Education",
                "Competitive Programming (ICO, ACSL, OBI)"
            ],
            "knowsLanguage": ["pt-BR", "en", "es"],
            "hasCredential": creds,
            "sameAs": [
                "https://www.linkedin.com/in/venelouis",
                "https://github.com/venelouis",
                "https://www.credly.com/users/venelouis/badges",
                "https://vene.win/",
                "https://rullst.win/",
                "https://academy.rullst.win/",
                "https://sessionize.com/venelouis",
                "https://dev.to/venelouis",
                "https://g.dev/venelouis",
                "https://instagram.com/venelouis",
                "https://youtube.com/@venelouis",
                "https://x.com/venelouis"
            ]
        }),
        serde_json::json!({
            "@id": "https://rullst.win/#software",
            "@type": "SoftwareApplication",
            "name": "Rullst",
            "softwareVersion": RULLST_VERSION,
            "applicationCategory": "DeveloperApplication",
            "operatingSystem": "Linux, macOS, Windows",
            "programmingLanguage": "Rust",
            "url": "https://rullst.win/",
            "author": { "@id": format!("{SITE_ORIGIN}/#person") },
            "creator": { "@id": format!("{SITE_ORIGIN}/#person") }
        }),
    ];

    if meta.active == ActivePage::Home {
        let faq_entities: Vec<serde_json::Value> = FAQS
            .iter()
            .map(|item| {
                let (q, a) = if meta.lang.is_pt() {
                    (item.q_pt, item.a_pt)
                } else {
                    (item.q_en, item.a_en)
                };
                serde_json::json!({
                    "@type": "Question",
                    "name": q,
                    "acceptedAnswer": {
                        "@type": "Answer",
                        "text": a
                    }
                })
            })
            .collect();

        nodes.push(serde_json::json!({
            "@id": format!("{}#faq", meta.canonical),
            "@type": "FAQPage",
            "inLanguage": meta.lang.code(),
            "mainEntity": faq_entities
        }));
    }

    let graph = serde_json::json!({
        "@context": "https://schema.org",
        "@graph": nodes
    });

    let safe_json = serde_json::to_string(&graph)
        .expect("JSON-LD serialization cannot fail")
        .replace("</", "<\\/");
    html! { <script type="application/ld+json">{RawHtml(safe_json)}</script> }
}

fn sun_icon() -> Markup {
    html! {
        <svg class="icon-sun" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <circle cx="12" cy="12" r="4" />
            <path d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M6.34 17.66l-1.41 1.41M19.07 4.93l-1.41 1.41" />
        </svg>
    }
}

fn moon_icon() -> Markup {
    html! {
        <svg class="icon-moon" viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            <path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
        </svg>
    }
}

fn menu_icon() -> Markup {
    html! {
        <svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
            <path d="M4 7h16M4 12h16M4 17h16" />
        </svg>
    }
}

fn brand_mark(cx: &RenderContext) -> Markup {
    html! {
        <img class="brand-mark" src={cx.assets.avatar.as_str()} alt="" width="42" height="42" />
    }
}

fn header(cx: &RenderContext, meta: &PageMeta) -> Markup {
    let pt = meta.lang.is_pt();
    let home = meta.lang.home_href();
    let creds = meta.lang.credentials_href();

    let (
        nav_label,
        menu_label,
        lang_label,
        home_txt,
        about_txt,
        eco_txt,
        creds_txt,
        journey_txt,
        contact_txt,
        to_light_txt,
        to_dark_txt,
    ) = if pt {
        (
            "Navegação principal",
            "Menu",
            "Idioma",
            "Início",
            "Sobre",
            "Ecossistema",
            "Credenciais",
            "Trajetória",
            "Contato",
            "Alternar para tema claro",
            "Alternar para tema escuro",
        )
    } else {
        (
            "Primary navigation",
            "Menu",
            "Language",
            "Home",
            "About",
            "Ecosystem",
            "Credentials",
            "Journey",
            "Contact",
            "Switch to light theme",
            "Switch to dark theme",
        )
    };

    let section_href = |hash: &str| -> String {
        if meta.active == ActivePage::Home {
            hash.to_string()
        } else {
            format!("{home}{hash}")
        }
    };

    let home_current = (meta.active == ActivePage::Home).then_some("page");
    let creds_current = (meta.active == ActivePage::Credentials).then_some("page");
    let pt_current = meta.lang.is_pt().then_some("page");
    let en_current = (!meta.lang.is_pt()).then_some("page");

    html! {
        <header class="site-header" data-site-header="true">
            <div class="shell nav-inner" data-nav-inner="true">
                <a class="brand" href={home} aria-label="Venelouis">
                    {brand_mark(cx)}
                    <span class="brand-text">"venelouis"<span class="brand-period">"."</span></span>
                </a>

                <nav class="site-nav" aria-label={nav_label}>
                    <button
                        class="menu-button"
                        type="button"
                        popovertarget="site-menu"
                        popovertargetaction="toggle"
                        aria-controls="site-menu"
                        aria-expanded="false"
                        data-menu-button="true"
                    >
                        {menu_icon()}
                        <span>{menu_label}</span>
                    </button>

                    <ul id="site-menu" class="site-menu">
                        <li><a href={home} aria-current?={home_current}>{home_txt}</a></li>
                        <li><a href={section_href("#sobre")}>{about_txt}</a></li>
                        <li><a href={section_href("#ecossistema")}>{eco_txt}</a></li>
                        <li><a href={creds} aria-current?={creds_current}>{creds_txt}</a></li>
                        <li><a href={section_href("#trajetoria")}>{journey_txt}</a></li>
                        <li><a href={section_href("#contato")}>{contact_txt}</a></li>
                        <li class="nav-cta-item">
                            <a class="nav-pill" href={if pt { "https://vene.win/" } else { "https://vene.win/en" }} target="_blank" rel="noopener noreferrer">
                                "vene.win ↗"
                            </a>
                        </li>
                    </ul>
                </nav>

                <div class="nav-tools">
                    <div class="lang-switch" role="group" aria-label={lang_label}>
                        <a href={meta.pt_path} hreflang="pt-BR" lang="pt-BR" aria-current?={pt_current}>
                            <img src="/assets/flags/br.svg" alt="" width="20" height="14" />
                            <span>"PT"</span>
                        </a>
                        <a href={meta.en_path} hreflang="en" lang="en" aria-current?={en_current}>
                            <img src="/assets/flags/us.svg" alt="" width="20" height="14" />
                            <span>"EN"</span>
                        </a>
                    </div>

                    <button
                        class="theme-toggle"
                        type="button"
                        data-theme-toggle="true"
                        aria-pressed="false"
                    >
                        {sun_icon()}
                        {moon_icon()}
                        <span class="theme-label-to-light sr-only">{to_light_txt}</span>
                        <span class="theme-label-to-dark sr-only">{to_dark_txt}</span>
                    </button>
                </div>
            </div>
        </header>
    }
}

fn footer(cx: &RenderContext, lang: Lang) -> Markup {
    let pt = lang.is_pt();
    let badge_count = cx.data.credly.total_count;
    let (
        tagline,
        col_eco,
        col_cred,
        col_open,
        rullst_kicker,
        rullst_title,
        rullst_body,
        rullst_site_cta,
        rullst_src_cta,
        built_line,
        top_txt,
        source_txt,
    ) = if pt {
        (
            "Educador de tecnologia, engenheiro multi-cloud, mentor olímpico (ICO & ACSL) e criador do framework Rullst.",
            "Ecossistema",
            "Credenciais & Perfis",
            "Transparência",
            format!("FEITO COM RULLST {RULLST_VERSION}"),
            "Gerado estaticamente em Rust com a macro html! do Rullst.",
            "Content-Security-Policy estrita, zero scripts de terceiros, zero fontes externas e zero cookies.",
            "Conhecer o Rullst ↗",
            "Código no GitHub ↗",
            format!("Rullst {RULLST_VERSION} (Rust) · {badge_count} badges verificados do Credly."),
            "Voltar ao topo ↑",
            "Código-fonte no GitHub ↗",
        )
    } else {
        (
            "Technology educator, multi-cloud engineer, olympiad mentor (ICO & ACSL), and creator of the Rullst framework.",
            "Ecosystem",
            "Credentials & Profiles",
            "Transparency",
            format!("BUILT WITH RULLST {RULLST_VERSION}"),
            "Statically generated in Rust with Rullst's html! macro.",
            "Strict Content-Security-Policy, zero third-party scripts, zero external fonts, and zero cookies.",
            "Explore Rullst ↗",
            "GitHub source ↗",
            format!("Rullst {RULLST_VERSION} (Rust) · {badge_count} verified Credly badges."),
            "Back to top ↑",
            "Source on GitHub ↗",
        )
    };

    html! {
        <div class="grid-floor" aria-hidden="true"><div></div></div>
        <footer class="site-footer">
            <div class="shell">
                <div class="footer-grid">
                    <div class="footer-brand">
                        <a class="brand" href={lang.home_href()}>
                            {brand_mark(cx)}
                            <span class="brand-text">"venelouis"<span class="brand-period">"."</span></span>
                        </a>
                        <p>{tagline}</p>
                        <p class="footer-epigraph">"\"Gold may glitter, but knowledge enlightens.\""</p>
                    </div>

                    <div class="footer-col">
                        <h2>{col_eco}</h2>
                        <a href="https://rullst.win/" target="_blank" rel="noopener noreferrer">"Rullst Framework ↗"</a>
                        <a href="https://vene.win/" target="_blank" rel="noopener noreferrer">"Tio Vené (vene.win) ↗"</a>
                        <a href="https://academy.rullst.win/" target="_blank" rel="noopener noreferrer">"Rullst Academy ↗"</a>
                        <a href="https://amplexoedu.com/" target="_blank" rel="noopener noreferrer">"Clube Amplexo Educação ↗"</a>
                        <a href="https://creio.eu" target="_blank" rel="noopener noreferrer">"Creio.EU ↗"</a>
                        <a href="https://biblia.creio.eu" target="_blank" rel="noopener noreferrer">"biblia.creio.eu ↗"</a>
                    </div>

                    <div class="footer-col">
                        <h2>{col_cred}</h2>
                        <a href={lang.credentials_href()}>{if pt { "Todas as credenciais" } else { "All credentials" }}</a>
                        <a href="https://www.credly.com/users/venelouis/badges" target="_blank" rel="noopener noreferrer">"Credly (58 badges) ↗"</a>
                        <a href="https://www.linkedin.com/in/venelouis" target="_blank" rel="noopener noreferrer">"LinkedIn ↗"</a>
                        <a href="https://sessionize.com/venelouis" target="_blank" rel="noopener noreferrer">"Sessionize ↗"</a>
                        <a href="https://dev.to/venelouis" target="_blank" rel="noopener noreferrer">"DEV Community ↗"</a>
                        <a href="https://g.dev/venelouis" target="_blank" rel="noopener noreferrer">"Google Developer ↗"</a>
                    </div>

                    <div class="footer-col">
                        <h2>{col_open}</h2>
                        <a href="/llms.txt">"llms.txt"</a>
                        <a href="/llms-full.txt">"llms-full.txt"</a>
                        <a href="/sitemap.xml">"sitemap.xml"</a>
                        <a href="https://github.com/venelouis/venelouis.de" target="_blank" rel="noopener noreferrer">{source_txt}</a>
                    </div>
                </div>

                <aside class="rullst-showcase" data-fx="true" aria-label={rullst_kicker}>
                    <div class="rullst-showcase-brand">
                        <picture>
                            <source srcset={cx.assets.rullst_webp.as_str()} type="image/webp" />
                            <img
                                src={cx.assets.rullst_png.as_str()}
                                alt="Rullst"
                                width="52"
                                height="52"
                                loading="lazy"
                                decoding="async"
                            />
                        </picture>
                        <div class="rullst-showcase-copy">
                            <p class="rullst-showcase-kicker">
                                <span class="status-dot" aria-hidden="true"></span>
                                {rullst_kicker}
                            </p>
                            <p class="rullst-showcase-title">{rullst_title}</p>
                            <p class="rullst-showcase-sub">{rullst_body}</p>
                        </div>
                    </div>
                    <div class="rullst-showcase-actions">
                        <a class="btn btn-primary" href={if pt { "https://rullst.win/pt-br/" } else { "https://rullst.win/" }} target="_blank" rel="noopener noreferrer">
                            {rullst_site_cta}
                        </a>
                        <a class="btn" href="https://github.com/Rullst/Rullst" target="_blank" rel="noopener noreferrer">
                            {rullst_src_cta}
                        </a>
                    </div>
                </aside>

                <div class="footer-bottom">
                    <span>{built_line}</span>
                    <a href="#main">{top_txt}</a>
                </div>
            </div>
        </footer>
    }
}

/// Boot screen and title card, hidden unless `theme-init.js` adds `intro-on` to the root.
fn intro(cx: &RenderContext, lang: Lang) -> Markup {
    let pt = lang.is_pt();
    let badges = cx.data.credly.total_count;
    let certs = cx.data.linkedin.linkedin_certifications.len();
    let (badges_txt, certs_txt, ico_val, trackers_txt, none_txt, start_txt) = if pt {
        (
            "Badges Credly",
            "Certificados",
            "1º e 3º do mundo",
            "Rastreadores",
            "nenhum",
            "Iniciando venelouis.de",
        )
    } else {
        (
            "Credly badges",
            "Certificates",
            "1st and 3rd worldwide",
            "Trackers",
            "none",
            "Starting venelouis.de",
        )
    };
    let (role, press_key, press_touch, skip) = if pt {
        (
            "professor, engenheiro multi-cloud, criador do Rullst",
            "Pressione Enter",
            "Toque para entrar",
            "Pular",
        )
    } else {
        (
            "teacher, multi-cloud engineer, creator of Rullst",
            "Press Enter",
            "Tap to enter",
            "Skip",
        )
    };

    html! {
        <div class="intro" data-intro="true" aria-hidden="true">
            <canvas class="intro-rain" data-intro-rain="true"></canvas>
            <div class="boot">
                <canvas class="boot-photo" data-boot-photo="true" width="320" height="320"></canvas>
                <p class="boot-title">{format!("VeneBIOS {RULLST_VERSION}")}</p>
                <dl>
                    <div data-boot-line="true"><dt>"CPU"</dt><dd>{format!("Rust + Rullst {RULLST_VERSION}")}</dd></div>
                    <div data-boot-line="true"><dt>{badges_txt}</dt><dd><span data-boot-count={badges}>{badges}</span>" OK"</dd></div>
                    <div data-boot-line="true"><dt>{certs_txt}</dt><dd><span data-boot-count={certs}>{certs}</span>" OK"</dd></div>
                    <div data-boot-line="true"><dt>"ICO 2025"</dt><dd>{ico_val}</dd></div>
                    <div data-boot-line="true"><dt>{trackers_txt}</dt><dd>{none_txt}</dd></div>
                </dl>
                <p data-boot-line="true">{start_txt}</p>
                <p class="boot-bar" data-boot-bar="true" data-boot-line="true">
                    @for _ in 0..24 {
                        <i></i>
                    }
                </p>
            </div>
            <div class="title-card">
                <canvas class="title-photo" data-title-photo="true" width="320" height="320"></canvas>
                <p class="intro-name"><span data-intro-name="venelouis"></span><span class="brand-period">"."</span></p>
                <p class="intro-role">{role}</p>
                <p class="intro-press"><span class="for-keys">{press_key}</span><span class="for-touch">{press_touch}</span></p>
            </div>
            <span class="intro-skip">{skip}</span>
        </div>
    }
}

pub fn document(cx: &RenderContext, meta: &PageMeta, body: Markup) -> Markup {
    let skip_text = if meta.lang.is_pt() {
        "Pular para o conteúdo"
    } else {
        "Skip to content"
    };
    let og_locale = if meta.lang.is_pt() { "pt_BR" } else { "en_US" };
    let og_alt = if meta.lang.is_pt() { "en_US" } else { "pt_BR" };
    let og_image_alt = if meta.lang.is_pt() {
        "Venelouis — Educador de tecnologia, engenheiro multi-cloud, mentor olímpico (ICO & ACSL) e criador do framework Rullst"
    } else {
        "Venelouis — Technology educator, multi-cloud engineer, olympiad mentor (ICO & ACSL), and creator of the Rullst framework"
    };
    let robots_noindex = (meta.active == ActivePage::NotFound).then_some("noindex");

    html! {
        <!doctype html>
        <html lang={meta.lang.code()}>
            <head>
                <meta charset="utf-8" />
                <meta name="viewport" content="width=device-width, initial-scale=1" />
                <meta name="color-scheme" content="light dark" />
                <script src={cx.assets.theme_init.as_str()}></script>
                <meta http-equiv="Content-Security-Policy" content="default-src 'self'; img-src 'self'; style-src 'self'; script-src 'self'; connect-src 'none'; font-src 'self'; object-src 'none'; base-uri 'none'; form-action 'none'" />
                <meta name="referrer" content="no-referrer" />
                @if let Some(robots) = robots_noindex {
                    <meta name="robots" content={robots} />
                }
                <meta name="description" content={meta.description} />
                <meta name="author" content="Venelouis" />
                <meta name="theme-color" content="#070b15" />
                <title>{meta.title}</title>
                <link rel="canonical" href={meta.canonical} />
                <link rel="alternate" hreflang="pt-BR" href={meta.pt_url} />
                <link rel="alternate" hreflang="en" href={meta.en_url} />
                <link rel="alternate" hreflang="x-default" href={meta.pt_url} />
                <link rel="alternate" type="text/markdown" href="https://venelouis.de/llms.txt" title="LLMs summary" />
                <meta property="og:type" content="website" />
                <meta property="og:site_name" content="Venelouis" />
                <meta property="og:url" content={meta.canonical} />
                <meta property="og:title" content={meta.title} />
                <meta property="og:description" content={meta.description} />
                <meta property="og:locale" content={og_locale} />
                <meta property="og:locale:alternate" content={og_alt} />
                <meta property="og:image" content="https://venelouis.de/assets/og-image.png" />
                <meta property="og:image:width" content="1200" />
                <meta property="og:image:height" content="630" />
                <meta property="og:image:alt" content={og_image_alt} />
                <meta name="twitter:card" content="summary_large_image" />
                <meta name="twitter:title" content={meta.title} />
                <meta name="twitter:description" content={meta.description} />
                <meta name="twitter:image" content="https://venelouis.de/assets/og-image.png" />
                <meta name="twitter:image:alt" content={og_image_alt} />
                <link rel="icon" type="image/png" sizes="64x64" href={cx.assets.favicon.as_str()} />
                <link rel="apple-touch-icon" href={cx.assets.touch_icon.as_str()} />
                <link rel="stylesheet" href={cx.assets.css.as_str()} />
                <script src={cx.assets.js.as_str()} defer></script>
                <script src={cx.assets.retro.as_str()} defer></script>
                @if meta.active == ActivePage::Home {
                    <script src={cx.assets.snake.as_str()} defer></script>
                }
                {json_ld(meta, cx.data)}
            </head>
            <body>
                <a class="skip-link" href="#main">{skip_text}</a>
                @if meta.active == ActivePage::Home {
                    {intro(cx, meta.lang)}
                }
                {header(cx, meta)}
                <main id="main">
                    {body}
                </main>
                {footer(cx, meta.lang)}
            </body>
        </html>
    }
}
