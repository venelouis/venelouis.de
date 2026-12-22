//! Full verified Credly badges + LinkedIn academic & certification catalog (`/credenciais/` and `/en/credentials/`).

use rullst::html;
use rullst::html::Markup;

use crate::layout::{ActivePage, Lang, PageMeta, RenderContext, document};

pub fn page(cx: &RenderContext, lang: Lang) -> Markup {
    let pt = lang.is_pt();
    let total_badges = cx.data.credly.total_count;
    let total_issuers = cx.data.issuers.len();
    let total_edu = cx.data.linkedin.education.len();
    let total_li_certs = cx.data.linkedin.linkedin_certifications.len();
    let synced_at = &cx.data.credly.synced_at;

    let meta = PageMeta {
        lang,
        active: ActivePage::Credentials,
        title: if pt {
            "Credenciais & Formações | Venelouis"
        } else {
            "Credentials & Education | Venelouis"
        },
        description: if pt {
            "Catálogo completo de formações acadêmicas do LinkedIn, honras e todas as 58 conquistas verificadas no Credly de Venelouis (Google Cloud, AWS, Cisco, Linux Foundation Quantum, Coursera)."
        } else {
            "Complete catalog of Venelouis's LinkedIn academic education, honors, and all 58 verified Credly badges (Google Cloud, AWS, Cisco, Linux Foundation Quantum, Coursera)."
        },
        canonical: if pt {
            "https://venelouis.de/credenciais/"
        } else {
            "https://venelouis.de/en/credentials/"
        },
        pt_url: "https://venelouis.de/credenciais/",
        en_url: "https://venelouis.de/en/credentials/",
        pt_path: "/credenciais/",
        en_path: "/en/credentials/",
    };

    let edu_cards: Markup = cx
        .data
        .linkedin
        .education
        .iter()
        .map(|edu| {
            let program = if pt { &edu.program_pt } else { &edu.program_en };
            let period = if pt { &edu.period_pt } else { &edu.period_en };
            let focus = if pt { &edu.focus_pt } else { &edu.focus_en };
            html! {
                <article class="edu-card">
                    <span class="edu-period">{period}</span>
                    <h3>{&edu.institution}</h3>
                    <p class="edu-program">{program}</p>
                    <p class="edu-focus">{focus}</p>
                </article>
            }
        })
        .collect();

    let filter_buttons: Markup = cx
        .data
        .issuers
        .iter()
        .map(|iss| {
            html! {
                <button
                    class="filter-btn"
                    type="button"
                    data-issuer-filter={iss.slug.as_str()}
                    aria-pressed="false"
                >
                    {format!("{} ({})", iss.issuer, iss.count)}
                </button>
            }
        })
        .collect();

    let badge_cards: Markup = cx
        .data
        .credly
        .badges
        .iter()
        .map(|badge| {
            let search_haystack = format!(
                "{} {} {} {}",
                badge.name,
                badge.issuer,
                badge.category,
                badge.skills.join(" ")
            )
            .to_lowercase();
            let verify_label = if pt {
                "Verificar no Credly ↗"
            } else {
                "Verify on Credly ↗"
            };
            html! {
                <article
                    class="badge-card"
                    data-badge-card="true"
                    data-issuer={badge.issuer_slug.as_str()}
                    data-search={search_haystack}
                >
                    <div>
                        <div class="badge-meta">
                            <span>{&badge.issuer}</span>
                            <span class="badge-cat">{&badge.category}</span>
                        </div>
                        <h3 class="badge-title">{&badge.name}</h3>
                        <p class="badge-date">{format!("{} · {}", badge.issued_at, badge.id)}</p>
                        @if !badge.skills.is_empty() {
                            <div class="tag-row badge-tags">
                                @for skill in badge.skills.iter().take(3) {
                                    <span class="tag">{skill}</span>
                                }
                            </div>
                        }
                    </div>
                    <a class="badge-verify" href={badge.url.as_str()} target="_blank" rel="noopener noreferrer">
                        {verify_label}
                    </a>
                </article>
            }
        })
        .collect();

    let li_filter_buttons: Markup = cx
        .data
        .linkedin_issuers
        .iter()
        .take(14)
        .map(|iss| {
            html! {
                <button
                    class="filter-btn"
                    type="button"
                    data-issuer-filter={iss.slug.as_str()}
                    aria-pressed="false"
                >
                    {format!("{} ({})", iss.issuer, iss.count)}
                </button>
            }
        })
        .collect();

    let extra_certs: Markup = cx
        .data
        .linkedin
        .linkedin_certifications
        .iter()
        .map(|cert| {
            let slug = crate::data::slugify_issuer(&cert.issuer);
            let haystack = format!(
                "{} {} {}",
                cert.name,
                cert.issuer,
                cert.date.as_deref().unwrap_or("")
            )
            .to_lowercase();
            html! {
                <article
                    class="honor-card"
                    data-badge-card="true"
                    data-issuer={slug.as_str()}
                    data-search={haystack}
                >
                    <strong>{&cert.name}</strong>
                    <span>
                        {&cert.issuer}
                        @if let Some(date) = &cert.date {
                            {format!(" · {date}")}
                        }
                    </span>
                    @if let Some(url) = &cert.url {
                        <p class="cert-link-row">
                            <a class="badge-verify" href={url.as_str()} target="_blank" rel="noopener noreferrer">
                                {if pt { "Abrir certificado ↗" } else { "Open credential ↗" }}
                            </a>
                        </p>
                    }
                </article>
            }
        })
        .collect();

    let li_count_template = if pt {
        "Exibindo {n} certificações do LinkedIn"
    } else {
        "Showing {n} LinkedIn certifications"
    };

    let count_template = if pt {
        "Exibindo {n} conquistas verificadas"
    } else {
        "Showing {n} verified badges"
    };

    let body = html! {
        <section class="hero">
            <div class="shell">
                <p class="kicker">
                    <span class="short-line" aria-hidden="true"></span>
                    {if pt { "Arquivo Público de Credenciais" } else { "Public Credentials Archive" }}
                </p>
                <h1 class="creds-hero-title">
                    {if pt { "Formações & " } else { "Education & " }}
                    <span class="accent-text">{format!("{total_badges} Badges Verificados")}</span>
                </h1>
                <p class="hero-lede">
                    {if pt {
                        format!("Todas as conquistas sincronizadas da API pública do Credly (atualizado em {synced_at}) junto às {total_edu} formações acadêmicas e {total_li_certs} certificações registradas no LinkedIn — servidas localmente sem rastreadores externos.")
                    } else {
                        format!("Every badge synced from Credly's public profile (synced {synced_at}) alongside {total_edu} LinkedIn academic studies and {total_li_certs} recorded certifications — served locally with zero external trackers.")
                    }}
                </p>

                <div class="proof-grid creds-proof-grid">
                    <article class="proof-card">
                        <span class="proof-index">"CREDLY"</span>
                        <p class="proof-value">{total_badges}</p>
                        <p class="proof-desc">{if pt { "Badges públicos com verificação criptográfica direta." } else { "Public badges with direct verification links." }}</p>
                    </article>
                    <article class="proof-card">
                        <span class="proof-index">{if pt { "LINKEDIN CERTS" } else { "LINKEDIN CERTS" }}</span>
                        <p class="proof-value">{total_li_certs}</p>
                        <p class="proof-desc">{if pt { format!("{total_issuers} emissores Credly + Google, AWS, Cisco, Oracle, ISC2, RNP e universidades.") } else { format!("{total_issuers} Credly issuers plus Google, AWS, Cisco, Oracle, ISC2, RNP and universities.") }}</p>
                    </article>
                    <article class="proof-card">
                        <span class="proof-index">{if pt { "FORMAÇÃO" } else { "EDUCATION" }}</span>
                        <p class="proof-value">{total_edu}</p>
                        <p class="proof-desc">{if pt { "Instituições registradas no perfil acadêmico do LinkedIn." } else { "Academic institutions recorded on LinkedIn." }}</p>
                    </article>
                    <article class="proof-card">
                        <span class="proof-index">{if pt { "SINCRONIZADO" } else { "LAST SYNC" }}</span>
                        <p class="proof-value">{synced_at}</p>
                        <p class="proof-desc">
                            <a class="accent-link" href={cx.data.credly.profile_url.as_str()} target="_blank" rel="noopener noreferrer">
                                {if pt { "Perfil oficial no Credly ↗" } else { "Official Credly profile ↗" }}
                            </a>
                        </p>
                    </article>
                </div>
            </div>
        </section>

        <section class="section" aria-labelledby="edu-full-heading">
            <div class="shell">
                <div class="section-head">
                    <div>
                        <p class="kicker">"LinkedIn · Education"</p>
                        <h2 id="edu-full-heading">{if pt { "Formação acadêmica e estudos internacionais." } else { "Academic education and international studies." }}</h2>
                    </div>
                </div>
                <div class="edu-grid">
                    {edu_cards}
                </div>
            </div>
        </section>

        <section class="section" aria-labelledby="credly-all-heading">
            <div class="shell" data-badge-browser="true">
                <div class="section-head">
                    <div>
                        <p class="kicker">"Credly · Verified Badges"</p>
                        <h2 id="credly-all-heading">{if pt { format!("Todas as {total_badges} conquistas verificadas.") } else { format!("All {total_badges} verified achievements.") }}</h2>
                    </div>
                </div>

                <div class="filter-bar">
                    <div class="filter-buttons" role="group" aria-label={if pt { "Filtrar por emissor" } else { "Filter by issuer" }}>
                        <button class="filter-btn" type="button" data-issuer-filter="all" aria-pressed="true">
                            {if pt { format!("Todos ({total_badges})") } else { format!("All ({total_badges})") }}
                        </button>
                        {filter_buttons}
                    </div>

                    <div class="filter-controls">
                        <label class="sr-only" for="badge-search">
                            {if pt { "Buscar badge ou habilidade" } else { "Search badge or skill" }}
                        </label>
                        <input
                            id="badge-search"
                            class="search-input"
                            type="search"
                            data-badge-search="true"
                            placeholder={if pt { "Filtrar por nome, nuvem, IA, segurança..." } else { "Filter by name, cloud, AI, security..." }}
                        />
                        <span class="filter-count" aria-live="polite" data-badge-count="true" data-count-template={count_template}>
                            {count_template.replace("{n}", &total_badges.to_string())}
                        </span>
                    </div>
                </div>

                <div class="badge-grid">
                    {badge_cards}
                </div>
            </div>
        </section>

        <section class="section" aria-labelledby="extra-certs-heading">
            <div class="shell" data-badge-browser="true">
                <div class="section-head">
                    <div>
                        <p class="kicker">{if pt { "LinkedIn · Licenças & Cursos" } else { "LinkedIn · Certifications & Courses" }}</p>
                        <h2 id="extra-certs-heading">{if pt { format!("Todas as {total_li_certs} certificações registradas no LinkedIn.") } else { format!("All {total_li_certs} certifications recorded on LinkedIn.") }}</h2>
                    </div>
                    <a class="btn" href={lang.home_href()}>{if pt { "← Voltar ao início" } else { "← Back to home" }}</a>
                </div>

                <div class="filter-bar">
                    <div class="filter-buttons" role="group" aria-label={if pt { "Filtrar certificações por emissor" } else { "Filter certifications by issuer" }}>
                        <button class="filter-btn" type="button" data-issuer-filter="all" aria-pressed="true">
                            {if pt { format!("Todas ({total_li_certs})") } else { format!("All ({total_li_certs})") }}
                        </button>
                        {li_filter_buttons}
                    </div>

                    <div class="filter-controls">
                        <label class="sr-only" for="li-cert-search">
                            {if pt { "Buscar certificação no LinkedIn" } else { "Search LinkedIn certification" }}
                        </label>
                        <input
                            id="li-cert-search"
                            class="search-input"
                            type="search"
                            data-badge-search="true"
                            placeholder={if pt { "Filtrar por Google, AWS, Cisco, IA, segurança, Rust..." } else { "Filter by Google, AWS, Cisco, AI, security, Rust..." }}
                        />
                        <span class="filter-count" aria-live="polite" data-badge-count="true" data-count-template={li_count_template}>
                            {li_count_template.replace("{n}", &total_li_certs.to_string())}
                        </span>
                    </div>
                </div>

                <div class="honors-grid">
                    {extra_certs}
                </div>
            </div>
        </section>
    };

    document(cx, &meta, body)
}
