//! Structured profile, Credly badges, and ecosystem projects loaded at build time.

use std::collections::BTreeMap;

use serde::Deserialize;

const CREDLY_JSON: &str = include_str!("../data/credly_badges.json");
const LINKEDIN_JSON: &str = include_str!("../data/linkedin.json");

#[derive(Debug, Deserialize)]
pub struct CredlyDataset {
    pub synced_at: String,
    pub profile_url: String,
    pub total_count: usize,
    pub badges: Vec<CredlyBadge>,
}

#[derive(Debug, Deserialize)]
pub struct CredlyBadge {
    pub id: String,
    pub name: String,
    pub issuer: String,
    pub issuer_slug: String,
    pub issued_at: String,
    #[allow(dead_code)]
    pub expires_at: Option<String>,
    pub url: String,
    pub category: String,
    pub featured: bool,
    pub skills: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct LinkedInDataset {
    pub education: Vec<EducationItem>,
    pub experience: Vec<ExperienceItem>,
    pub linkedin_certifications: Vec<LinkedInCertItem>,
    pub honors: Vec<HonorItem>,
    #[serde(default)]
    pub volunteering: Vec<VolunteeringItem>,
    #[serde(default)]
    pub recommendations: Vec<RecommendationItem>,
}

#[derive(Debug, Deserialize)]
pub struct VolunteeringItem {
    pub org: String,
    pub role: String,
    pub period: String,
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub struct RecommendationItem {
    pub author: String,
    pub role: String,
    pub text: String,
}

#[derive(Debug, Deserialize)]
pub struct EducationItem {
    pub institution: String,
    pub program_pt: String,
    pub program_en: String,
    pub period_pt: String,
    pub period_en: String,
    pub focus_pt: String,
    pub focus_en: String,
    pub featured: bool,
}

#[derive(Debug, Deserialize)]
pub struct ExperienceItem {
    pub org: String,
    pub role_pt: String,
    pub role_en: String,
    pub period_pt: String,
    pub period_en: String,
    pub summary_pt: String,
    pub summary_en: String,
    pub featured: bool,
}

#[derive(Debug, Deserialize)]
pub struct LinkedInCertItem {
    pub name: String,
    pub issuer: String,
    pub date: Option<String>,
    pub url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct HonorItem {
    pub title_pt: String,
    pub title_en: String,
    pub detail_pt: String,
    pub detail_en: String,
}

pub struct IssuerSummary {
    pub issuer: String,
    pub slug: String,
    pub count: usize,
}

pub struct Project {
    pub domain: &'static str,
    pub href_pt: &'static str,
    pub href_en: &'static str,
    pub title_pt: &'static str,
    pub title_en: &'static str,
    pub body_pt: &'static str,
    pub body_en: &'static str,
    pub tags_pt: &'static [&'static str],
    pub tags_en: &'static [&'static str],
    pub cta_pt: &'static str,
    pub cta_en: &'static str,
}

pub const PROJECTS: [Project; 7] = [
    Project {
        domain: "rullst.win",
        href_pt: "https://rullst.win/pt-br/",
        href_en: "https://rullst.win/",
        title_pt: "Framework web full-stack em Rust (Rullst 13)",
        title_en: "Full-stack Rust web framework (Rullst 13)",
        body_pt: "Suíte open-source sobre Axum e SQLx com starters Blank, API e SaaS, segurança por padrão (CSP nonce, CSRF, WAF), i18n verificado em compilação e ferramentas de medição como cargo rullst footprint.",
        body_en: "Open-source suite on Axum and SQLx with Blank, API, and SaaS starters, security defaults (CSP nonce, CSRF, WAF), compile-time checked i18n, and footprint auditing.",
        tags_pt: &["Rust", "Axum & SQLx", "Open Source"],
        tags_en: &["Rust", "Axum & SQLx", "Open Source"],
        cta_pt: "Explorar rullst.win",
        cta_en: "Explore rullst.win",
    },
    Project {
        domain: "academy.rullst.win",
        href_pt: "https://academy.rullst.win/pt-BR",
        href_en: "https://academy.rullst.win/en",
        title_pt: "Rullst Academy: curso gratuito de Rust",
        title_en: "Rullst Academy: free Rust course",
        body_pt: "Trilhas gratuitas de Rust e Rullst, do primeiro programa ao deploy, com código que roda na página e projetos próprios. Dá para começar sem conta e sem instalar nada, a partir dos 13 anos.",
        body_en: "Free Rust and Rullst paths, from the first program to deployment, with code that runs on the page and projects of your own. Start without an account or any install, from age 13.",
        tags_pt: &["Gratuito", "Rust do zero", "13+ anos"],
        tags_en: &["Free", "Rust from zero", "Ages 13+"],
        cta_pt: "Começar na Academy",
        cta_en: "Start at the Academy",
    },
    Project {
        domain: "vene.win",
        href_pt: "https://vene.win/",
        href_en: "https://vene.win/en",
        title_pt: "vene.win — Aulas Particulares, Plataforma & Calendário Tech",
        title_en: "vene.win — Private Lessons, Platform & Tech Calendar",
        body_pt: "Aulas particulares online de programação, criação de jogos, IA e preparação para olimpíadas científicas (ICO, ACSL, OBI, IJAIO, USACO), plataforma gamificada e calendário aberto 2026–2030 construído com Rullst 13.",
        body_en: "Live online private lessons covering coding, game making, AI, and science olympiads (ICO, ACSL, OBI, IJAIO, USACO), plus a gamified learning platform and open 2026–2030 competition calendar powered by Rullst 13.",
        tags_pt: &["Educação", "ACSL & ICO", "Rullst 13"],
        tags_en: &["Education", "ACSL & ICO", "Rullst 13"],
        cta_pt: "Visitar vene.win",
        cta_en: "Visit vene.win",
    },
    Project {
        domain: "amplexoedu.com",
        href_pt: "https://amplexoedu.com/",
        href_en: "https://amplexoedu.com/",
        title_pt: "Clube Amplexo Educação — Excelência Olímpica",
        title_en: "Clube Amplexo Educação — Olympiad Excellence",
        body_pt: "Centro educacional referência em olimpíadas científicas, organizador oficial da ACSL no Brasil e casa das equipes medalhistas globais na International Computing Olympiad (ICO 2025).",
        body_en: "Leading Brazilian educational hub for science olympiads, official ACSL organizer in Brazil, and home to global top-3 teams at the 2025 International Computing Olympiad.",
        tags_pt: &["Olimpíadas", "ACSL Brasil", "ICO 2025"],
        tags_en: &["Olympiads", "ACSL Brazil", "ICO 2025"],
        cta_pt: "Visitar amplexoedu.com",
        cta_en: "Visit amplexoedu.com",
    },
    Project {
        domain: "creio.eu",
        href_pt: "https://creio.eu",
        href_en: "https://creio.eu",
        title_pt: "Creio.EU — Fé, Ciência e Tecnologia em Narrativa",
        title_en: "Creio.EU — Faith, Science & Technology Platform",
        body_pt: "Plataforma de conhecimento integral com progressão e desafios que aproxima pesquisa acadêmica, pensamento científico, tecnologia e revelação bíblica.",
        body_en: "Integral knowledge platform combining progression and discovery where academic research, scientific inquiry, technology, and biblical study meet.",
        tags_pt: &["Gamificação", "Bíblia & Ciência", "Pesquisa"],
        tags_en: &["Gamification", "Bible & Science", "Research"],
        cta_pt: "Visitar creio.eu",
        cta_en: "Visit creio.eu",
    },
    Project {
        domain: "biblia.creio.eu",
        href_pt: "https://biblia.creio.eu",
        href_en: "https://biblia.creio.eu",
        title_pt: "Estudo Bíblico Interlinear em 7 Idiomas Antigos",
        title_en: "Interlinear Bible Study in 7 Ancient Languages",
        body_pt: "Ferramenta de pesquisa textual para comparar hebraico, aramaico, grego, latim, ge'ez, síriaco e armênio com foco em estrutura e contexto histórico.",
        body_en: "Textual research tool to explore Hebrew, Aramaic, Greek, Latin, Ge'ez, Syriac, and Armenian with structural and historical context.",
        tags_pt: &["Interlinear", "7 Idiomas Antigos", "Filologia"],
        tags_en: &["Interlinear", "7 Ancient Languages", "Philology"],
        cta_pt: "Visitar biblia.creio.eu",
        cta_en: "Visit biblia.creio.eu",
    },
    Project {
        domain: "capoeira.vene.win",
        href_pt: "https://capoeira.vene.win/",
        href_en: "https://capoeira.vene.win/",
        title_pt: "Capoeira Vene — Cultura, Movimento e Disciplina",
        title_en: "Capoeira Vene — Culture, Movement & Discipline",
        body_pt: "Aulas de capoeira em Santo André (SP), com agendamento direto e aplicação web leve também construída com Rullst.",
        body_en: "Capoeira classes in Santo André, São Paulo, with direct booking and a lightweight web app also built with Rullst.",
        tags_pt: &["Santo André", "Artes Marciais", "Rullst"],
        tags_en: &["Santo André", "Martial Arts", "Rullst"],
        cta_pt: "Visitar capoeira.vene.win",
        cta_en: "Visit capoeira.vene.win",
    },
];

pub struct SiteData {
    pub credly: CredlyDataset,
    pub linkedin: LinkedInDataset,
    pub issuers: Vec<IssuerSummary>,
    pub linkedin_issuers: Vec<IssuerSummary>,
}

pub fn slugify_issuer(name: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    out.trim_end_matches('-').to_owned()
}

impl SiteData {
    pub fn load() -> Self {
        let credly: CredlyDataset =
            serde_json::from_str(CREDLY_JSON).expect("data/credly_badges.json must be valid JSON");
        let linkedin: LinkedInDataset =
            serde_json::from_str(LINKEDIN_JSON).expect("data/linkedin.json must be valid JSON");

        let mut counts: BTreeMap<String, (String, usize)> = BTreeMap::new();
        for badge in &credly.badges {
            let entry = counts
                .entry(badge.issuer_slug.clone())
                .or_insert_with(|| (badge.issuer.clone(), 0));
            entry.1 += 1;
        }
        let mut issuers: Vec<IssuerSummary> = counts
            .into_iter()
            .map(|(slug, (issuer, count))| IssuerSummary {
                issuer,
                slug,
                count,
            })
            .collect();
        issuers.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.issuer.cmp(&b.issuer)));

        let mut li_counts: BTreeMap<String, (String, usize)> = BTreeMap::new();
        for cert in &linkedin.linkedin_certifications {
            let slug = slugify_issuer(&cert.issuer);
            let entry = li_counts
                .entry(slug)
                .or_insert_with(|| (cert.issuer.clone(), 0));
            entry.1 += 1;
        }
        let mut linkedin_issuers: Vec<IssuerSummary> = li_counts
            .into_iter()
            .map(|(slug, (issuer, count))| IssuerSummary {
                issuer,
                slug,
                count,
            })
            .collect();
        linkedin_issuers
            .sort_by(|a, b| b.count.cmp(&a.count).then_with(|| a.issuer.cmp(&b.issuer)));

        Self {
            credly,
            linkedin,
            issuers,
            linkedin_issuers,
        }
    }

    pub fn featured_badges(&self) -> impl Iterator<Item = &CredlyBadge> {
        self.credly.badges.iter().filter(|b| b.featured)
    }
}

pub struct FaqItem {
    pub q_pt: &'static str,
    pub a_pt: &'static str,
    pub q_en: &'static str,
    pub a_en: &'static str,
}

pub const FAQS: [FaqItem; 4] = [
    FaqItem {
        q_pt: "Quem é Venelouis (Tio Vené)?",
        a_pt: "Venelouis T. S. Palhano é facilitador, instrutor, educador, mentor e advisor: facilitador com o maior número de conquistas de alunos no Google Cloud Arcade Brasil 2024, mentor das equipes brasileiras 1º e 3º lugar globais na ICO 2025, advisor e organizador da ACSL Brasil desde 2025, professor particular com alunos medalhistas e menção honrosa na IJAIO 2026 (Singapura) e criador e mantenedor do framework Rullst em Rust.",
        q_en: "Who is Venelouis (Tio Vené)?",
        a_en: "Venelouis T. S. Palhano is a facilitator, instructor, educator, mentor, and advisor: leader of the cohort with the highest number of student achievements in Google Cloud Arcade Brasil 2024, mentor of Brazil's 1st and 3rd global teams at ICO 2025, ACSL Brazil advisor and organizer since 2025, private coach for students earning medals and honorable mention at Singapore's IJAIO 2026, and creator and maintainer of the Rullst Rust framework.",
    },
    FaqItem {
        q_pt: "O que é o framework Rullst?",
        a_pt: concat!(
            "Rullst (rullst.win) é uma suíte open-source full-stack em Rust construída sobre Axum e SQLx, atualmente na versão ",
            env!("RULLST_VERSION"),
            ". Oferece starters Blank, API e SaaS, segurança habilitada por padrão (CSP nonce, CSRF e WAF), internacionalização verificada em compilação e ferramentas de medição como cargo rullst footprint."
        ),
        q_en: "What is the Rullst framework?",
        a_en: concat!(
            "Rullst (rullst.win) is an open-source full-stack Rust web framework suite built on Axum and SQLx, currently at version ",
            env!("RULLST_VERSION"),
            ". It provides Blank, API, and SaaS starters, security layers on by default (CSP nonce, CSRF, and WAF), compile-time checked i18n, and footprint auditing."
        ),
    },
    FaqItem {
        q_pt: "Como agendar aulas particulares ou mentoria para a ACSL?",
        a_pt: "As aulas particulares online (programação, criação de jogos, inteligência artificial e preparação para olimpíadas como ACSL, OBI, ICO e USACO) são organizadas pelo vene.win, com contato direto via WhatsApp (+55 85 98679-4831) ou formulário no próprio vene.win.",
        q_en: "How can I book private lessons or ACSL mentorship?",
        a_en: "Live online private lessons covering programming, game development, AI, and science olympiads (ACSL, OBI, ICO, USACO) are organized through vene.win, with direct booking via WhatsApp (+55 85 98679-4831) or the vene.win request form.",
    },
    FaqItem {
        q_pt: "Onde verificar as 58 certificações e badges do Credly?",
        a_pt: "Todas as 58 conquistas públicas verificadas (Google Cloud, AWS, Cisco, Coursera, IBM SkillsBuild, The Linux Foundation Quantum, OPSWAT, Certiprof e Pearson) estão listadas na página /credenciais/ deste site com links individuais para verificação oficial no Credly.",
        q_en: "Where can I verify the 58 Credly certifications and badges?",
        a_en: "All 58 public verified badges (Google Cloud, AWS, Cisco, Coursera, IBM SkillsBuild, The Linux Foundation Quantum, OPSWAT, Certiprof, and Pearson) are cataloged on /en/credentials/ with individual direct verification links on Credly.",
    },
];

#[cfg(test)]
mod tests {
    use super::SiteData;

    #[test]
    fn loads_all_credly_badges_and_linkedin_records() {
        let data = SiteData::load();
        assert_eq!(data.credly.total_count, data.credly.badges.len());
        assert!(data.credly.badges.len() >= 58);
        assert!(data.featured_badges().count() >= 10);
        assert!(data.linkedin.education.len() >= 5);
        assert!(data.linkedin.experience.len() >= 6);
        assert!(!data.issuers.is_empty());
    }
}
