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
                        <h1>{h1_lead}<span class="glitch" data-text={h1_accent}>{h1_accent}</span>{h1_tail}</h1>
                        <p class="hero-lede">{lede}</p>

                        <div class="hero-actions">
                            <a class="btn btn-primary" href="#ecossistema">{cta_eco}</a>
                            <a class="btn" href={lang.credentials_href()}>{cta_creds}</a>
                            <a class="btn" href={lessons_href} target="_blank" rel="noopener noreferrer">{cta_lessons}</a>
                        </div>

                    </div>

                    <aside class="term-card win" aria-label={if pt { "Resumo de perfil" } else { "Profile summary" }}>
                        <div class="win-bar">
                            <span>"venelouis.de"</span>
                            <button type="button" class="term-replay" data-intro-replay="true">{if pt { "Reiniciar" } else { "Reboot" }}</button>
                        </div>
                        <div class="term-body">
                            <p class="term-cmd" aria-hidden="true">"whoami"</p>
                            <div class="portrait-wrap">
                                <div class="portrait" data-portrait-frame="true">
                                    <picture>
                                        <source srcset={cx.assets.portrait_webp.as_str()} type="image/webp" />
                                        <img
                                            src={cx.assets.portrait_png.as_str()}
                                            alt="Venelouis"
                                            width="150"
                                            height="150"
                                            fetchpriority="high"
                                            decoding="async"
                                            data-portrait="true"
                                        />
                                    </picture>
                                    <canvas data-portrait-fx="true" width="320" height="320" aria-hidden="true"></canvas>
                                </div>
                                <div class="portrait-id">
                                    <strong>"Venelouis T. S. Palhano"</strong>
                                    <span>{role_line}</span>
                                    <span class="mono-handle">"@venelouis"</span>
                                </div>
                            </div>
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
                            {terminal_prompt(lang)}
                            {snake_game(lang)}
                        </div>
                    </aside>
                </div>
            </div>
        </section>
    }
}

/// Small command prompt under the profile. `retro.js` reads the localized commands from the
/// hidden list: `data-cmd` holds the accepted words, `data-do` an optional action.
fn terminal_prompt(lang: Lang) -> Markup {
    let pt = lang.is_pt();
    let commands: [(&str, &str, &str); 13] = if pt {
        [
            (
                "ajuda help ?",
                "",
                "Comandos: sobre, projetos, recordes, credenciais, aulas, contato, academy, jogar, desafio, tema, reiniciar, limpar",
            ),
            ("sobre about", "#sobre", "Abrindo LEIAME.TXT"),
            (
                "projetos ecossistema projects",
                "#ecossistema",
                "Abrindo 7 projetos",
            ),
            ("recordes placar scores", "#recordes", "Carregando placar"),
            ("credenciais badges", "#credenciais", "Inserindo disquetes"),
            (
                "aulas aula",
                "",
                "Aulas particulares de programação, jogos, IA e olimpíadas: vene.win",
            ),
            ("contato whatsapp email", "#contato", "Discando"),
            (
                "jogar jogo cobrinha snake play",
                "play",
                "Carregando COBRINHA.EXE",
            ),
            (
                "academy rust curso",
                "",
                "Curso gratuito de Rust e Rullst, a partir dos 13 anos: academy.rullst.win",
            ),
            ("desafio quiz desafios", "quiz", "Carregando DESAFIO.EXE"),
            ("tema cor theme", "theme", "Trocando o monitor"),
            ("reiniciar reboot matrix intro", "reboot", "Reiniciando"),
            ("limpar clear cls", "clear", ""),
        ]
    } else {
        [
            (
                "help ajuda ?",
                "",
                "Commands: about, projects, scores, credentials, lessons, contact, academy, play, quiz, theme, reboot, clear",
            ),
            ("about sobre", "#sobre", "Opening README.TXT"),
            (
                "projects ecosystem projetos",
                "#ecossistema",
                "Opening 7 projects",
            ),
            (
                "scores highscores recordes",
                "#recordes",
                "Loading scoreboard",
            ),
            (
                "credentials badges",
                "#credenciais",
                "Inserting floppy disks",
            ),
            (
                "lessons lesson",
                "",
                "Private lessons in coding, games, AI and olympiads: vene.win/en",
            ),
            ("contact whatsapp email", "#contato", "Dialing"),
            ("play game snake jogar", "play", "Loading SNAKE.EXE"),
            (
                "academy rust course",
                "",
                "Free Rust and Rullst course, from age 13: academy.rullst.win",
            ),
            ("quiz challenge desafio", "quiz", "Loading QUIZ.EXE"),
            ("theme color tema", "theme", "Swapping the monitor"),
            ("reboot restart matrix intro", "reboot", "Rebooting"),
            ("clear cls limpar", "clear", ""),
        ]
    };
    let (label, unknown, chips) = if pt {
        (
            "Digite um comando",
            "{cmd}: comando não encontrado. Digite ajuda.",
            ["jogar", "desafio", "ajuda", "projetos"],
        )
    } else {
        (
            "Type a command",
            "{cmd}: command not found. Type help.",
            ["play", "quiz", "help", "projects"],
        )
    };

    html! {
        <div class="term-shell">
            <div class="term-log" data-term-log="true" role="log"></div>
            <form class="term-cmd" data-term-form="true" data-unknown={unknown}>
                <input
                    id="term-input"
                    type="text"
                    aria-label={label}
                    placeholder={label}
                    autocomplete="off"
                    autocapitalize="off"
                    spellcheck="false"
                    maxlength="40"
                />
            </form>
            <div class="term-chips">
                @for chip in chips {
                    <button type="button" data-term-run={chip}>{chip}</button>
                }
            </div>
            {quiz(lang)}
            <div hidden="hidden" data-term-commands="true">
                @for (words, action, output) in commands {
                    <span data-cmd={words} data-do={action}>{output}</span>
                }
            </div>
        </div>
    }
}

/// Logic questions for the "desafio"/"quiz" command. Each entry is (question, options, answer,
/// explanation); `retro.js` asks them in this order inside the terminal log.
fn quiz(lang: Lang) -> Markup {
    let pt = lang.is_pt();
    let questions: [(&str, &str, &str, &str); 5] = if pt {
        [
            (
                "Qual é o próximo número? 3, 7, 15, 31, ?",
                "45 59 63 72",
                "63",
                "Dobre e some 1: 31 × 2 + 1 = 63.",
            ),
            (
                "Um robô anda 3 passos para a frente e 1 para trás. Depois de 4 rodadas, a quantos passos ele está do início?",
                "8 9 11 12",
                "8",
                "Cada rodada avança 2 passos: 4 × 2 = 8.",
            ),
            (
                "Quanto vale o número binário 1101?",
                "11 12 13 14",
                "13",
                "8 + 4 + 0 + 1 = 13.",
            ),
            (
                "total = 0. Para i de 1 até 4: total = total + i. Quanto vale total no fim?",
                "4 8 10 16",
                "10",
                "1 + 2 + 3 + 4 = 10.",
            ),
            (
                "Num torneio mata-mata com 16 jogadores, quantas partidas são jogadas até sair o campeão?",
                "8 15 16 31",
                "15",
                "Cada partida elimina 1 jogador, e 15 precisam sair.",
            ),
        ]
    } else {
        [
            (
                "What comes next? 3, 7, 15, 31, ?",
                "45 59 63 72",
                "63",
                "Double it and add 1: 31 × 2 + 1 = 63.",
            ),
            (
                "A robot walks 3 steps forward and 1 step back. After 4 rounds, how many steps is it from the start?",
                "8 9 11 12",
                "8",
                "Each round gains 2 steps: 4 × 2 = 8.",
            ),
            (
                "What is the binary number 1101 worth?",
                "11 12 13 14",
                "13",
                "8 + 4 + 0 + 1 = 13.",
            ),
            (
                "total = 0. For i from 1 to 4: total = total + i. What is total at the end?",
                "4 8 10 16",
                "10",
                "1 + 2 + 3 + 4 = 10.",
            ),
            (
                "In a knockout tournament with 16 players, how many matches are played to get a champion?",
                "8 15 16 31",
                "15",
                "Each match knocks out 1 player, and 15 have to go.",
            ),
        ]
    };
    let (right, wrong, retry, end, quit, stopped, prompt) = if pt {
        (
            "Certo!",
            "Ainda não.",
            "Escolha uma das opções ou digite sair.",
            "Você acertou {n} de {total}. Treino para olimpíadas: vene.win",
            "sair",
            "Desafio encerrado.",
            "Digite a resposta",
        )
    } else {
        (
            "Right!",
            "Not yet.",
            "Pick one of the options or type quit.",
            "You got {n} out of {total}. Olympiad training: vene.win/en",
            "quit",
            "Quiz closed.",
            "Type your answer",
        )
    };

    html! {
        <div
            hidden="hidden"
            data-quiz="true"
            data-right={right}
            data-wrong={wrong}
            data-retry={retry}
            data-end={end}
            data-quit={quit}
            data-stopped={stopped}
            data-prompt={prompt}
        >
            @for (question, options, answer, why) in questions {
                <span data-options={options} data-answer={answer} data-why={why}>{question}</span>
            }
        </div>
    }
}

/// Snake window content, hidden until the terminal runs "jogar"/"play". Logic in `snake.js`.
fn snake_game(lang: Lang) -> Markup {
    let pt = lang.is_pt();
    let (words, board_label, score_txt, best_txt, close_txt) = if pt {
        (
            "RUST NUVEM JOGO CODIGO REDES ROBO PYTHON RULLST CAPOEIRA ALGORITMO",
            "Jogo da cobrinha. Use as setas para virar, Enter para pausar e Esc para sair.",
            "Pontos",
            "Recorde",
            "Sair",
        )
    } else {
        (
            "RUST CLOUD GAME CODE ROBOT PYTHON RULLST NETWORK CAPOEIRA ALGORITHM",
            "Snake game. Use the arrow keys to turn, Enter to pause and Esc to quit.",
            "Score",
            "Best",
            "Quit",
        )
    };
    let (ready, paused, over, record) = if pt {
        (
            "Coma as letras na ordem e monte a palavra. Aperte uma seta ou deslize para começar.",
            "Pausado. Aperte uma seta ou deslize para continuar.",
            "Você se mordeu! {n} pontos. Enter ou toque para jogar de novo.",
            "Novo recorde: {n} pontos! Enter ou toque para jogar de novo.",
        )
    } else {
        (
            "Eat the letters in order to spell the word. Press an arrow or swipe to start.",
            "Paused. Press an arrow or swipe to continue.",
            "You bit yourself! {n} points. Enter or tap to play again.",
            "New record: {n} points! Enter or tap to play again.",
        )
    };
    let turns = if pt {
        [
            ("left", "←", "Esquerda"),
            ("up", "↑", "Cima"),
            ("down", "↓", "Baixo"),
            ("right", "→", "Direita"),
        ]
    } else {
        [
            ("left", "←", "Left"),
            ("up", "↑", "Up"),
            ("down", "↓", "Down"),
            ("right", "→", "Right"),
        ]
    };

    html! {
        <div
            class="game"
            hidden="hidden"
            data-game="true"
            data-words={words}
            data-ready={ready}
            data-paused={paused}
            data-over={over}
            data-record={record}
        >
            <div class="game-status">
                <span class="game-word" data-game-word="true"></span>
                <span>{score_txt}" "<b data-game-score="true">"0"</b></span>
                <span>{best_txt}" "<b data-game-best="true">"0"</b></span>
            </div>
            <div class="game-board" data-game-board="true" tabindex="0" role="application" aria-label={board_label}>
                <canvas width="480" height="360"></canvas>
                <p class="game-message" role="status" data-game-message="true"></p>
            </div>
            <div class="game-pad">
                @for (direction, arrow, label) in turns {
                    <button type="button" data-game-turn={direction} aria-label={label}>{arrow}</button>
                }
            </div>
            <button type="button" class="game-close" data-game-close="true">{close_txt}</button>
        </div>
    }
}

/// Scrolling LED band between the hero and the scoreboard.
fn ticker(lang: Lang) -> Markup {
    let items = if lang.is_pt() {
        [
            "Rust e Rullst 13",
            "AWS e Google Cloud",
            "ICO, IJAIO e ACSL Brasil",
            "Cibersegurança",
            "IA e computação quântica",
            "Aulas para todas as idades",
            "7 idiomas antigos",
            "Capoeira em Santo André",
        ]
    } else {
        [
            "Rust and Rullst 13",
            "AWS and Google Cloud",
            "ICO, IJAIO and ACSL Brazil",
            "Cybersecurity",
            "AI and quantum computing",
            "Lessons for all ages",
            "7 ancient languages",
            "Capoeira in Santo André",
        ]
    };
    html! {
        <div class="ticker">
            <div class="ticker-track">
                <ul>
                    @for item in items {
                        <li>{item}</li>
                    }
                </ul>
                <ul aria-hidden="true">
                    @for item in items {
                        <li>{item}</li>
                    }
                </ul>
            </div>
        </div>
    }
}

/// Arcade-style scoreboard: olympiad results plus four counters.
fn scoreboard(cx: &RenderContext, lang: Lang) -> Markup {
    let pt = lang.is_pt();
    let rows = if pt {
        [
            (
                "1º",
                "ICO 2025",
                "Equipe brasileira em 1º lugar global, como mentor",
            ),
            (
                "3º",
                "ICO 2025",
                "Equipe brasileira em 3º lugar global, como mentor",
            ),
            (
                "Nº 1",
                "Google Cloud Arcade 2024",
                "Facilitador com mais conquistas de alunos no Brasil",
            ),
            (
                "Medalhas",
                "IJAIO 2026, Singapura",
                "Alunos particulares com medalhas e menção honrosa",
            ),
            (
                "Advisor",
                "ACSL Brasil",
                "Organizador da liga no país desde 2025",
            ),
        ]
    } else {
        [
            (
                "1st",
                "ICO 2025",
                "Brazilian team in 1st place worldwide, as mentor",
            ),
            (
                "3rd",
                "ICO 2025",
                "Brazilian team in 3rd place worldwide, as mentor",
            ),
            (
                "No. 1",
                "Google Cloud Arcade 2024",
                "Facilitator with the most student achievements in Brazil",
            ),
            (
                "Medals",
                "IJAIO 2026, Singapore",
                "Private students with medals and an honorable mention",
            ),
            (
                "Advisor",
                "ACSL Brazil",
                "Organizer of the league in the country since 2025",
            ),
        ]
    };
    let counters = [
        (
            cx.data.credly.total_count,
            if pt {
                "badges verificados no Credly"
            } else {
                "verified Credly badges"
            },
        ),
        (
            cx.data.linkedin.linkedin_certifications.len(),
            if pt {
                "certificações no LinkedIn"
            } else {
                "LinkedIn certifications"
            },
        ),
        (
            cx.data.linkedin.education.len(),
            if pt {
                "formações acadêmicas"
            } else {
                "academic programs"
            },
        ),
        (
            938,
            if pt {
                "eventos no calendário 2026–2030 do vene.win"
            } else {
                "events in the 2026–2030 vene.win calendar"
            },
        ),
    ];

    html! {
        <section class="section scores" id="recordes" aria-labelledby="scores-heading">
            <div class="shell">
                <div class="section-head">
                    <h2 id="scores-heading">{if pt { "Recordes" } else { "High scores" }}</h2>
                </div>
                <div class="score-grid">
                    <ol class="score-table">
                        @for (rank, event, detail) in rows {
                            <li data-fx="true">
                                <span class="score-rank">{rank}</span>
                                <strong>{event}</strong>
                                <span class="score-detail">{detail}</span>
                            </li>
                        }
                    </ol>
                    <ul class="counters">
                        @for (value, label) in counters {
                            <li><strong data-count="true">{value}</strong><span>{label}</span></li>
                        }
                    </ul>
                </div>
            </div>
        </section>
    }
}

fn trophy_icon() -> Markup {
    html! {
        <svg class="trophy" viewBox="0 0 12 12" width="36" height="36" shape-rendering="crispEdges" aria-hidden="true">
            <path fill="currentColor" d="M3 1h6v1h2v3h-1v1h-1v1H8v1H7v2h2v1H3v-1h2V8H4V7H3V6H2V5H1V2h2zM2 3v2h1V3zm7 0v2h1V3z" />
        </svg>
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
                        <article class="panel win" data-fx="true">
                            <div class="win-bar"><span>"LEIAME.TXT"</span></div>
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

                        <aside class="modules">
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
                                    <strong>"Educação para todas as idades"</strong>
                                    <span>"Do primeiro projeto às olimpíadas internacionais, no vene.win. Basta já saber ler e conseguir interagir."</span>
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
                        <article class="panel win" data-fx="true">
                            <div class="win-bar"><span>"README.TXT"</span></div>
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

                        <aside class="modules">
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
                                    <strong>"Education for all ages"</strong>
                                    <span>"From the first project to international olympiads, at vene.win. All it takes is being able to read and interact."</span>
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
                <article class="project-card win" data-fx="true">
                    <div class="win-bar"><span>{p.domain}</span></div>
                    <div class="project-copy">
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
                <li>
                    <span>{&item.issuer}</span>
                    <span class="seg-bar" aria-hidden="true">
                        @for _ in 0..item.count {
                            <i></i>
                        }
                    </span>
                    <strong>{item.count}</strong>
                </li>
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
                <article class="badge-card" data-fx="true">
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

                <ul class="issuer-bars" data-fx="true" aria-label={if pt { "Badges por emissor no Credly" } else { "Credly badges by issuer" }}>
                    {issuer_pills}
                </ul>

                <div class="badge-grid floppy-grid">
                    {featured_badges}
                </div>
            </div>
        </section>
    }
}

/// Turns bare URLs inside imported LinkedIn text into short links.
fn with_links(text: &str) -> Markup {
    text.split_whitespace()
        .map(|word| {
            if let Some(rest) = word.strip_prefix("https://") {
                let host = rest.split('/').next().unwrap_or(rest);
                let label = format!("{} ↗", host.trim_start_matches("www."));
                html! { <a href={word} target="_blank" rel="noopener noreferrer">{label}</a>" " }
            } else {
                html! { {word}" " }
            }
        })
        .collect()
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
                <article class="timeline-card" data-fx="true">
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
                <article class="honor-card trophy-card" data-fx="true">
                    {trophy_icon()}
                    <div>
                        <strong>{title}</strong>
                        <span>{with_links(detail)}</span>
                    </div>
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
                        <div class="timeline-grid">
                            @for vol in &cx.data.linkedin.volunteering {
                                <article class="timeline-card">
                                    <span class="period">{&vol.period}</span>
                                    <h3>{&vol.org}</h3>
                                    <p class="role">{&vol.role}</p>
                                    <p>{with_links(&vol.description)}</p>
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

    let wa_href = if pt {
        "https://wa.me/5585986794831?text=Ol%C3%A1%2C%20Venelouis!%20Vim%20pelo%20venelouis.de%20e%20gostaria%20de%20conversar."
    } else {
        "https://wa.me/5585986794831?text=Hello%2C%20Venelouis!%20I%20found%20you%20on%20venelouis.de%20and%20would%20like%20to%20talk."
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
                            <a class="btn btn-primary" href={wa_href} target="_blank" rel="noopener noreferrer">{wa_cta}</a>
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
        {ticker(lang)}
        {scoreboard(cx, lang)}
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
