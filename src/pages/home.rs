//! Bilingual home page (`/` and `/en/`).

use rullst::html;
use rullst::html::Markup;

use crate::data::{FAQS, PROJECTS};
use crate::layout::{ActivePage, Lang, PageMeta, RenderContext, SITE_ORIGIN, document};

fn hero(cx: &RenderContext, lang: Lang) -> Markup {
    let pt = lang.is_pt();
    let badge_count = cx.data.credly.total_count;

    let (
        eyebrow,
        h1_lead,
        h1_accent,
        h1_tail,
        lede,
        cta_eco,
        cta_creds,
        cta_lessons,
        lessons_href,
        role_line,
        fact_olympiad_label,
        fact_olympiad_val,
        fact_cloud_label,
        fact_cloud_val,
        fact_lang_label,
        fact_lang_val,
    ) = if pt {
        (
            "Professor de tecnologia · Engenheiro Multi-Cloud · Criador do Rullst",
            "Tecnologia que ",
            "ensina",
            ", constrói e permanece.",
            "Sou o professor Venelouis, o Tio Vené. Preparo estudantes para olimpíadas internacionais de computação e IA, ensino nuvem e programação, e criei o Rullst, um framework web full-stack em Rust.",
            "Explorar ecossistema",
            format!("{badge_count} badges Credly"),
            "Aulas particulares ↗",
            "https://vene.win/",
            "Educador Tech · Multi-Cloud · Criador do Rullst",
            "Olimpíadas Internacionais",
            "ICO 2025 (1º & 3º) · IJAIO 2026 · ACSL Brasil",
            "Nuvem, IA & Segurança",
            "Google ACE · AWS AI & Cloud · Cisco CCNA/CyberOps",
            "Base acadêmica & credenciais",
            "16 formações · 58 badges Credly · 216 certs LinkedIn",
        )
    } else {
        (
            "Technology Educator · Multi-Cloud Engineer · Creator of Rullst",
            "Technology that ",
            "teaches",
            ", builds, and endures.",
            "I'm Professor Venelouis, also known as Tio Vené. I coach students for international computing and AI olympiads, teach cloud and programming, and created Rullst, a full-stack web framework in Rust.",
            "Explore ecosystem",
            format!("{badge_count} Credly badges"),
            "Private lessons ↗",
            "https://vene.win/en",
            "Tech Educator · Multi-Cloud · Creator of Rullst",
            "International Olympiads",
            "ICO 2025 (1st & 3rd) · IJAIO 2026 · ACSL Brazil",
            "Cloud, AI & Security",
            "Google ACE · AWS AI & Cloud · Cisco CCNA/CyberOps",
            "Education & Credentials",
            "16 institutions · 58 Credly badges · 216 LinkedIn certs",
        )
    };

    html! {
        <section class="hero">
            <canvas class="hero-rain" data-hero-rain="true" aria-hidden="true"></canvas>
            <div class="shell">
                <div class="hero-grid">
                    <div class="hero-copy">
                        <p class="eyebrow">
                            {eyebrow}
                        </p>
                        <h1>{h1_lead}<span>{h1_accent}</span>{h1_tail}</h1>
                        <p class="hero-lede">{lede}</p>

                        <div class="hero-actions">
                            <a class="btn btn-primary" href="#ecossistema">{cta_eco}</a>
                            <a class="btn" href={lang.credentials_href()}>{cta_creds}</a>
                            <a class="btn" href={lessons_href} target="_blank" rel="noopener noreferrer">{cta_lessons}</a>
                        </div>

                        <div class="pill-row">
                            <span class="pill">"Rust & Rullst 13"</span>
                            <span class="pill">"AWS & Google Cloud"</span>
                            <span class="pill">"ICO & ACSL"</span>
                            <span class="pill">"Cybersecurity"</span>
                            <span class="pill">"AI & Quantum"</span>
                        </div>
                    </div>

                    <aside class="term-card" aria-label={if pt { "Resumo de perfil" } else { "Profile summary" }}>
                        <div class="term-bar">
                            <span>"venelouis.de"</span>
                            <button type="button" class="term-replay" data-intro-replay="true">{if pt { "Rever abertura" } else { "Replay intro" }}</button>
                        </div>
                        <div class="term-body">
                            <p class="term-cmd" aria-hidden="true">"whoami"</p>
                            <div class="portrait-wrap">
                                <picture>
                                    <source srcset={cx.assets.portrait_webp.as_str()} type="image/webp" />
                                    <img
                                        src={cx.assets.portrait_png.as_str()}
                                        alt="Venelouis"
                                        width="132"
                                        height="132"
                                        fetchpriority="high"
                                        decoding="async"
                                    />
                                </picture>
                                <div class="portrait-id">
                                    <strong>"Venelouis T. S. Palhano"</strong>
                                    <span>{role_line}</span>
                                    <span class="mono-handle">"@venelouis"</span>
                                </div>
                            </div>
                            <p class="term-cmd" aria-hidden="true">{if pt { "cat conquistas.txt" } else { "cat highlights.txt" }}</p>
                            <dl class="meta-facts">
                                <div>
                                    <dt>{fact_olympiad_label}</dt>
                                    <dd>{fact_olympiad_val}</dd>
                                </div>
                                <div>
                                    <dt>{fact_cloud_label}</dt>
                                    <dd>{fact_cloud_val}</dd>
                                </div>
                                <div>
                                    <dt>{fact_lang_label}</dt>
                                    <dd>{fact_lang_val}</dd>
                                </div>
                            </dl>
                            <p class="term-cmd" aria-hidden="true"><span class="caret"></span></p>
                        </div>
                    </aside>
                </div>

                <div class="proof-grid" aria-label={if pt { "Indicadores principais" } else { "Key highlights" }}>
                    <article class="proof-card">
                        <span class="proof-index">"ICO · IJAIO · ACSL"</span>
                        <p class="proof-value">{if pt { "Medalhas & Top 3 Global" } else { "Medals & Top 3 Global" }}</p>
                        <p class="proof-desc">{if pt { "ICO 2025 (1º & 3º globais), IJAIO 2026 Singapura (medalhas e menção honrosa) e ACSL Brasil desde 2025." } else { "ICO 2025 (1st & 3rd global), Singapore IJAIO 2026 (medals & honorable mention), and ACSL Brazil since 2025." }}</p>
                    </article>

                    <article class="proof-card">
                        <span class="proof-index">"RULLST 13"</span>
                        <p class="proof-value">"Rust Web Suite"</p>
                        <p class="proof-desc">{if pt { "Criador do framework full-stack em produção no rullst.win, vene.win e capoeira.vene.win." } else { "Creator of the full-stack Rust framework powering rullst.win, vene.win, and capoeira.vene.win." }}</p>
                    </article>

                    <article class="proof-card">
                        <span class="proof-index">{if pt { "CREDLY VERIFICADO" } else { "CREDLY VERIFIED" }}</span>
                        <p class="proof-value">{format!("{badge_count} Badges")}</p>
                        <p class="proof-desc">{if pt { "Google Cloud, AWS, Cisco, Coursera, IBM, OPSWAT e Linux Foundation Quantum." } else { "Google Cloud, AWS, Cisco, Coursera, IBM, OPSWAT, and Linux Foundation Quantum." }}</p>
                    </article>

                    <article class="proof-card">
                        <span class="proof-index">{if pt { "ENSINO VIVO" } else { "LIVE TEACHING" }}</span>
                        <p class="proof-value">{if pt { "vene.win · 938 Eventos" } else { "vene.win · 938 Events" }}</p>
                        <p class="proof-desc">{if pt { "Aulas particulares, plataforma gamificada, resultados e calendário aberto 2026–2030 de competições." } else { "Private lessons, gamified platform, verified results and an open 2026–2030 competition calendar." }}</p>
                    </article>
                </div>
            </div>
        </section>
    }
}

fn about(lang: Lang) -> Markup {
    let pt = lang.is_pt();
    if pt {
        html! {
            <section class="section" id="sobre" aria-labelledby="sobre-heading">
                <div class="shell">
                    <div class="section-head">
                        <div>
                            <p class="kicker">"Sobre & Filosofia"</p>
                            <h2 id="sobre-heading">"Engenharia calma, rigor acadêmico e mentoria com propósito."</h2>
                        </div>
                    </div>

                    <div class="about-grid">
                        <article class="panel">
                            <blockquote class="epigraph">
                                "O ouro pode brilhar, mas o conhecimento ilumina. O ouro é o tesouro, mas a sabedoria é a chave para ele."
                            </blockquote>
                            <p>
                                "Olá, eu sou o professor Venelouis (Tio Vené): facilitador, instrutor, educador, mentor e advisor. Fui o facilitador com o maior número de conquistas de alunos no programa Google Cloud Arcade Brasil em 2024, mentor das equipes brasileiras que conquistaram o 1º e o 3º lugar globais na ICO (International Computing Olympiad) 2025 e, desde 2025, advisor e organizador da ACSL (American Computer Science League) Brasil, em que estudantes tiveram ótimas conquistas nacionais e internacionais. Também atuo como professor particular para competições e olimpíadas, como a IJAIO (International Junior Artificial Intelligence Olympiad) de Singapura, da qual participo desde 2026 e na qual meus alunos conquistaram medalhas e menção honrosa. Além disso, sou criador e mantenedor do Rullst, um framework web full-stack desenvolvido na linguagem de programação Rust."
                            </p>
                            <p>
                                "Minha atuação une sala de aula, engenharia de software e preparação de alto rendimento. No "
                                <strong>"Clube Amplexo Educação"</strong>
                                ", formo estudantes do Brasil para desafios internacionais de computação e IA — como a "
                                <strong>"ICO"</strong>" e a "<strong>"ACSL"</strong>
                                " — e oriento profissionais rumo a certificações em nuvem."
                            </p>
                            <p>
                                "Como engenheiro e criador do "<strong>"Rullst"</strong>
                                ", defendo software enxuto, seguro por padrão e transparente: aplicações web em Rust que consomem dezenas de megabytes de RAM, entregam páginas em dezenas de kilobytes e respeitam a privacidade de quem visita."
                            </p>
                            <p>
                                "Na pesquisa interdisciplinar, desenvolvo o ecossistema "<strong>"Creio.EU"</strong>
                                " e o "<strong>"biblia.creio.eu"</strong>
                                ", conectando ciência, computação e línguas antigas."
                            </p>
                        </article>

                        <aside class="panel">
                            <p class="kicker">"Áreas de atuação"</p>
                            <div class="focus-grid">
                                <div class="focus-item">
                                    <strong>"Rust & Rullst"</strong>
                                    <span>"Axum, SQLx, macros, segurança padrão e sites estáticos rápidos."</span>
                                </div>
                                <div class="focus-item">
                                    <strong>"Multi-Cloud & DevOps"</strong>
                                    <span>"Google Cloud ACE, AWS AI & Cloud, Terraform e redes Cisco."</span>
                                </div>
                                <div class="focus-item">
                                    <strong>"Olimpíadas Científicas"</strong>
                                    <span>"Mentoria ICO, ACSL Brasil, OBI, IJAIO e Bebras."</span>
                                </div>
                                <div class="focus-item">
                                    <strong>"IA & Cibersegurança"</strong>
                                    <span>"Vertex AI, Gemini, CyberOps, Hackers do Bem (RNP) e OPSWAT."</span>
                                </div>
                                <div class="focus-item">
                                    <strong>"Educação 4–99 anos"</strong>
                                    <span>"Do Scratch e criação de jogos a algoritmos avançados no vene.win."</span>
                                </div>
                                <div class="focus-item">
                                    <strong>"Línguas & Humanidades"</strong>
                                    <span>"Hebraico, estudos bíblicos interlineares e filosofia aplicada."</span>
                                </div>
                            </div>
                        </aside>
                    </div>
                </div>
            </section>
        }
    } else {
        html! {
            <section class="section" id="sobre" aria-labelledby="sobre-heading">
                <div class="shell">
                    <div class="section-head">
                        <div>
                            <p class="kicker">"About & Philosophy"</p>
                            <h2 id="sobre-heading">"Calm engineering, academic rigor, and purposeful mentorship."</h2>
                        </div>
                    </div>

                    <div class="about-grid">
                        <article class="panel">
                            <blockquote class="epigraph">
                                "Gold may glitter, but knowledge enlightens. Gold is the treasure, but wisdom is the key to it."
                            </blockquote>
                            <p>
                                "Hello, I am Professor Venelouis (Tio Vené): facilitator, instructor, educator, mentor, and advisor. I was the facilitator with the highest number of student achievements in the 2024 Google Cloud Arcade Brazil program, mentor of the Brazilian teams that won 1st and 3rd place worldwide at the 2025 ICO (International Computing Olympiad) and, since 2025, advisor and organizer of ACSL (American Computer Science League) Brazil, where students have earned excellent national and international results. I also coach students privately for competitions and olympiads, such as Singapore's IJAIO (International Junior Artificial Intelligence Olympiad), which I have taken part in since 2026 and where my students won medals and an honorable mention. I am also the creator and maintainer of Rullst, a full-stack web framework built in the Rust programming language."
                            </p>
                            <p>
                                "My work brings together classroom teaching, systems engineering, and competitive mentorship. At "
                                <strong>"Clube Amplexo Educação"</strong>
                                ", I prepare Brazilian students for international computing and AI challenges — including "
                                <strong>"ICO"</strong>" and "<strong>"ACSL"</strong>
                                " — while mentoring learners toward cloud certifications."
                            </p>
                            <p>
                                "As a software engineer and creator of "<strong>"Rullst"</strong>
                                ", I advocate for lean, secure-by-default, transparent software: Rust web applications that run in megabytes of RAM, ship lightweight pages, and respect visitors' privacy."
                            </p>
                            <p>
                                "In interdisciplinary research, I build "<strong>"Creio.EU"</strong>
                                " and "<strong>"biblia.creio.eu"</strong>
                                ", bridging science, computing, and ancient languages."
                            </p>
                        </article>

                        <aside class="panel">
                            <p class="kicker">"Core Domains"</p>
                            <div class="focus-grid">
                                <div class="focus-item">
                                    <strong>"Rust & Rullst"</strong>
                                    <span>"Axum, SQLx, macros, default security, and fast static HTML."</span>
                                </div>
                                <div class="focus-item">
                                    <strong>"Multi-Cloud & DevOps"</strong>
                                    <span>"Google Cloud ACE, AWS AI & Cloud, Terraform, and Cisco networking."</span>
                                </div>
                                <div class="focus-item">
                                    <strong>"Science Olympiads"</strong>
                                    <span>"Mentoring for ICO, ACSL Brazil, OBI, IJAIO, and Bebras."</span>
                                </div>
                                <div class="focus-item">
                                    <strong>"AI & Cybersecurity"</strong>
                                    <span>"Vertex AI, Gemini, CyberOps, RNP Hackers do Bem, and OPSWAT."</span>
                                </div>
                                <div class="focus-item">
                                    <strong>"Education (Ages 4+)"</strong>
                                    <span>"From Scratch and game creation to algorithms at vene.win."</span>
                                </div>
                                <div class="focus-item">
                                    <strong>"Languages & Humanities"</strong>
                                    <span>"Hebrew, interlinear biblical research, and applied ethics."</span>
                                </div>
                            </div>
                        </aside>
                    </div>
                </div>
            </section>
        }
    }
}

fn ecosystem(lang: Lang) -> Markup {
    let pt = lang.is_pt();
    let cards: Markup = PROJECTS
        .iter()
        .map(|p| {
            let href = if pt { p.href_pt } else { p.href_en };
            let title = if pt { p.title_pt } else { p.title_en };
            let body = if pt { p.body_pt } else { p.body_en };
            let tags = if pt { p.tags_pt } else { p.tags_en };
            let cta = if pt { p.cta_pt } else { p.cta_en };
            html! {
                <article class="project-card">
                    <div>
                        <span class="project-domain">{p.domain}</span>
                        <h3>{title}</h3>
                        <p>{body}</p>
                    </div>
                    <div>
                        <div class="tag-row">
                            @for tag in tags {
                                <span class="tag">{*tag}</span>
                            }
                        </div>
                        <p class="card-cta">
                            <a class="card-link" href={href} target="_blank" rel="noopener noreferrer">
                                <span>{cta}</span>
                                <span aria-hidden="true">"↗"</span>
                            </a>
                        </p>
                    </div>
                </article>
            }
        })
        .collect();

    html! {
        <section class="section" id="ecossistema" aria-labelledby="eco-heading">
            <div class="shell">
                <div class="section-head">
                    <div>
                        <p class="kicker">{if pt { "Ecossistema" } else { "Ecosystem" }}</p>
                        <h2 id="eco-heading">{if pt { "Plataformas, código aberto e educação no ar." } else { "Live platforms, open source, and education." }}</h2>
                        <p class="section-sub">{if pt { "Do framework em Rust às plataformas de ensino, olimpíadas científicas e pesquisa interlinear." } else { "From the Rust web framework to learning platforms, science olympiads, and interlinear research." }}</p>
                    </div>
                </div>

                <div class="card-grid">
                    {cards}
                </div>
            </div>
        </section>
    }
}

fn credentials_preview(cx: &RenderContext, lang: Lang) -> Markup {
    let pt = lang.is_pt();
    let total = cx.data.credly.total_count;

    let edu_cards: Markup = cx
        .data
        .linkedin
        .education
        .iter()
        .filter(|e| e.featured)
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

    let issuer_pills: Markup = cx
        .data
        .issuers
        .iter()
        .map(|item| {
            html! {
                <span class="issuer-pill">
                    <span>{&item.issuer}</span>
                    <strong>{item.count}</strong>
                </span>
            }
        })
        .collect();

    let featured_badges: Markup = cx
        .data
        .featured_badges()
        .take(9)
        .map(|badge| {
            let verify_label = if pt { "Verificar no Credly ↗" } else { "Verify on Credly ↗" };
            html! {
                <article class="badge-card">
                    <div>
                        <div class="badge-meta">
                            <span>{&badge.issuer}</span>
                            <span class="badge-cat">{&badge.category}</span>
                        </div>
                        <h3 class="badge-title">{&badge.name}</h3>
                        <p class="badge-date">{&badge.issued_at}</p>
                    </div>
                    <a class="badge-verify" href={badge.url.as_str()} target="_blank" rel="noopener noreferrer">{verify_label}</a>
                </article>
            }
        })
        .collect();

    html! {
        <section class="section" id="credenciais" aria-labelledby="cred-heading">
            <div class="shell">
                <div class="section-head">
                    <div>
                        <p class="kicker">{if pt { "Formação & Certificações" } else { "Education & Certifications" }}</p>
                        <h2 id="cred-heading">{if pt { "Base acadêmica e conquistas verificadas." } else { "Academic foundation and verified credentials." }}</h2>
                        <p class="section-sub">{if pt { format!("Principais formações do LinkedIn e destaques entre {total} badges públicos verificados no Credly.") } else { format!("Core academic studies from LinkedIn and highlights from {total} public verified Credly badges.") }}</p>
                    </div>
                    <a class="btn btn-primary" href={lang.credentials_href()}>
                        {if pt { format!("Ver todos os {total} badges e formações →") } else { format!("View all {total} badges & studies →") }}
                    </a>
                </div>

                <div class="edu-grid">
                    {edu_cards}
                </div>

                <div class="issuer-strip" aria-label={if pt { "Emissores no Credly" } else { "Credly issuers" }}>
                    {issuer_pills}
                </div>

                <div class="badge-grid">
                    {featured_badges}
                </div>
            </div>
        </section>
    }
}

fn journey(cx: &RenderContext, lang: Lang) -> Markup {
    let pt = lang.is_pt();
    let exp_cards: Markup = cx
        .data
        .linkedin
        .experience
        .iter()
        .filter(|e| e.featured)
        .map(|exp| {
            let role = if pt { &exp.role_pt } else { &exp.role_en };
            let period = if pt { &exp.period_pt } else { &exp.period_en };
            let summary = if pt { &exp.summary_pt } else { &exp.summary_en };
            html! {
                <article class="timeline-card">
                    <span class="period">{period}</span>
                    <h3>{&exp.org}</h3>
                    <p class="role">{role}</p>
                    <p>{summary}</p>
                </article>
            }
        })
        .collect();

    let honor_cards: Markup = cx
        .data
        .linkedin
        .honors
        .iter()
        .map(|honor| {
            let title = if pt { &honor.title_pt } else { &honor.title_en };
            let detail = if pt {
                &honor.detail_pt
            } else {
                &honor.detail_en
            };
            html! {
                <article class="honor-card">
                    <strong>{title}</strong>
                    <span>{detail}</span>
                </article>
            }
        })
        .collect();

    html! {
        <section class="section" id="trajetoria" aria-labelledby="traj-heading">
            <div class="shell">
                <div class="section-head">
                    <div>
                        <p class="kicker">{if pt { "Trajetória & Comunidade" } else { "Journey & Community" }}</p>
                        <h2 id="traj-heading">{if pt { "Experiências, docência e liderança técnica." } else { "Teaching, engineering, and community leadership." }}</h2>
                    </div>
                </div>

                <div class="timeline-grid">
                    {exp_cards}
                </div>

                <div class="honors-grid" aria-label={if pt { "Prêmios e reconhecimentos" } else { "Honors and awards" }}>
                    {honor_cards}
                </div>

                @if !cx.data.linkedin.volunteering.is_empty() {
                    <div class="sub-block">
                        <p class="kicker">{if pt { "Voluntariado & Comunidade" } else { "Volunteering & Community" }}</p>
                        <div class="honors-grid trio-grid">
                            @for vol in &cx.data.linkedin.volunteering {
                                <article class="honor-card">
                                    <strong>{format!("{} — {}", vol.role, vol.org)}</strong>
                                    <span>{&vol.period}</span>
                                    @if !vol.description.is_empty() {
                                        <p class="vol-desc">{&vol.description}</p>
                                    }
                                </article>
                            }
                        </div>
                    </div>
                }

                @if !cx.data.linkedin.recommendations.is_empty() {
                    <div class="sub-block">
                        <p class="kicker">{if pt { "Recomendações no LinkedIn" } else { "LinkedIn Recommendations" }}</p>
                        <div class="honors-grid rec-grid">
                            @for rec in &cx.data.linkedin.recommendations {
                                <blockquote class="honor-card rec-card">
                                    <p class="rec-text">{format!("“{}”", rec.text)}</p>
                                    <footer class="rec-author">
                                        <strong>{&rec.author}</strong>
                                        <span>{&rec.role}</span>
                                    </footer>
                                </blockquote>
                            }
                        </div>
                    </div>
                }
            </div>
        </section>
    }
}

fn contact(lang: Lang) -> Markup {
    let pt = lang.is_pt();
    let (kicker, title, body, wa_cta, lessons_cta) = if pt {
        (
            "Contato & Redes",
            "Vamos conversar sobre ensino, nuvem, Rust ou palestras.",
            "Para palestras, consultoria pedagógica ou técnica, projetos em Rust/Rullst, parcerias educacionais ou mentoria em olimpíadas, fale diretamente pelo WhatsApp ou e-mail. Para aulas particulares, acesse também o vene.win.",
            "WhatsApp direto ↗",
            "Agendar aula no vene.win ↗",
        )
    } else {
        (
            "Contact & Profiles",
            "Let's talk about teaching, cloud, Rust, or speaking.",
            "For conference talks, educational or technical consulting, Rust/Rullst projects, or olympiad mentorship, reach out directly via WhatsApp or email. For private lessons, visit vene.win.",
            "Direct WhatsApp ↗",
            "Book lessons on vene.win ↗",
        )
    };

    html! {
        <section class="section" id="contato" aria-labelledby="contato-heading">
            <div class="shell">
                <div class="contact-grid">
                    <div class="panel">
                        <p class="kicker">{kicker}</p>
                        <h2 id="contato-heading" class="contact-title">{title}</h2>
                        <p>{body}</p>
                        <div class="hero-actions flush">
                            <a class="btn btn-primary" href="https://wa.me/5585986794831" target="_blank" rel="noopener noreferrer">{wa_cta}</a>
                            <a class="btn" href="mailto:venelouistyago@gmail.com">"venelouistyago@gmail.com"</a>
                            <a class="btn" href={if pt { "https://vene.win/" } else { "https://vene.win/en" }} target="_blank" rel="noopener noreferrer">{lessons_cta}</a>
                        </div>
                    </div>

                    <div class="social-grid" aria-label={if pt { "Perfis verificados" } else { "Verified profiles" }}>
                        <a class="social-link" href="https://www.linkedin.com/in/venelouis" target="_blank" rel="noopener noreferrer">
                            <strong>"LinkedIn"</strong><span>"/in/venelouis ↗"</span>
                        </a>
                        <a class="social-link" href="https://www.credly.com/users/venelouis/badges" target="_blank" rel="noopener noreferrer">
                            <strong>"Credly"</strong><span>"58 badges ↗"</span>
                        </a>
                        <a class="social-link" href="https://github.com/venelouis" target="_blank" rel="noopener noreferrer">
                            <strong>"GitHub"</strong><span>"@venelouis ↗"</span>
                        </a>
                        <a class="social-link" href="https://sessionize.com/venelouis" target="_blank" rel="noopener noreferrer">
                            <strong>"Sessionize"</strong><span>"Speaker ↗"</span>
                        </a>
                        <a class="social-link" href="https://dev.to/venelouis" target="_blank" rel="noopener noreferrer">
                            <strong>"DEV.to"</strong><span>"Articles ↗"</span>
                        </a>
                        <a class="social-link" href="https://g.dev/venelouis" target="_blank" rel="noopener noreferrer">
                            <strong>"Google Dev"</strong><span>"g.dev ↗"</span>
                        </a>
                        <a class="social-link" href="https://instagram.com/venelouis" target="_blank" rel="noopener noreferrer">
                            <strong>"Instagram"</strong><span>"@venelouis ↗"</span>
                        </a>
                        <a class="social-link" href="https://youtube.com/@venelouis" target="_blank" rel="noopener noreferrer">
                            <strong>"YouTube"</strong><span>"@venelouis ↗"</span>
                        </a>
                        <a class="social-link" href="https://x.com/venelouis" target="_blank" rel="noopener noreferrer">
                            <strong>"X"</strong><span>"@venelouis ↗"</span>
                        </a>
                        <a class="social-link" href="https://rullst.win/" target="_blank" rel="noopener noreferrer">
                            <strong>"Rullst"</strong><span>"rullst.win ↗"</span>
                        </a>
                    </div>
                </div>
            </div>
        </section>
    }
}

fn faq(lang: Lang) -> Markup {
    let pt = lang.is_pt();
    let items: Markup = FAQS
        .iter()
        .map(|item| {
            let (q, a) = if pt {
                (item.q_pt, item.a_pt)
            } else {
                (item.q_en, item.a_en)
            };
            html! {
                <details class="faq-item">
                    <summary>{q}</summary>
                    <p>{a}</p>
                </details>
            }
        })
        .collect();

    html! {
        <section class="section" id="faq" aria-labelledby="faq-heading">
            <div class="shell">
                <div class="section-head">
                    <div>
                        <p class="kicker">"FAQ"</p>
                        <h2 id="faq-heading">{if pt { "Perguntas frequentes." } else { "Frequently asked questions." }}</h2>
                    </div>
                </div>
                <div class="faq-list">
                    {items}
                </div>
            </div>
        </section>
    }
}

pub fn page(cx: &RenderContext, lang: Lang) -> Markup {
    let pt = lang.is_pt();
    let meta = PageMeta {
        lang,
        active: ActivePage::Home,
        title: if pt {
            "Venelouis | Educador Tech, Multi-Cloud & Criador do Rullst"
        } else {
            "Venelouis | Tech Educator, Multi-Cloud Engineer & Rullst Creator"
        },
        description: if pt {
            "Venelouis (Tio Vené): professor de tecnologia no Clube Amplexo Educação, engenheiro multi-cloud, mentor 1º e 3º lugar globais na ICO 2025, advisor ACSL Brasil e criador do framework Rullst 13 em Rust."
        } else {
            "Venelouis (Tio Vené): technology educator at Clube Amplexo Educação, multi-cloud engineer, mentor of 1st & 3rd global teams at ICO 2025, ACSL Brazil advisor, and creator of Rullst 13 in Rust."
        },
        canonical: if pt {
            const_str_pt_home()
        } else {
            const_str_en_home()
        },
        pt_url: const_str_pt_home(),
        en_url: const_str_en_home(),
        pt_path: "/",
        en_path: "/en/",
    };

    let body = html! {
        {hero(cx, lang)}
        {about(lang)}
        {ecosystem(lang)}
        {credentials_preview(cx, lang)}
        {journey(cx, lang)}
        {faq(lang)}
        {contact(lang)}
    };

    document(cx, &meta, body)
}

const fn const_str_pt_home() -> &'static str {
    concat!("https://venelouis.de", "/")
}

const fn const_str_en_home() -> &'static str {
    concat!("https://venelouis.de", "/en/")
}

// Keep unused constant clean if needed
#[allow(dead_code)]
const _ORIGIN: &str = SITE_ORIGIN;
