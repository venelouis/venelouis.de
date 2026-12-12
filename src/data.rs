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
        title_pt: "Framework web full-stack em Rust (v13.0.0)",
        title_en: "Full-stack Rust web framework (v13.0.0)",
        body_pt: "Suíte open-source sobre Axum e SQLx com starters Blank, API e SaaS, segurança por padrão (CSP nonce, CSRF, WAF), i18n verificado em compilação e ferramentas de medição como cargo rullst footprint.",
        body_en: "Open-source suite on Axum and SQLx with Blank, API, and SaaS starters, security defaults (CSP nonce, CSRF, WAF), compile-time checked i18n, and footprint auditing.",
        tags_pt: &["Rust", "Axum & SQLx", "Open Source"],
        tags_en: &["Rust", "Axum & SQLx", "Open Source"],
        cta_pt: "Explorar rullst.win",
        cta_en: "Explore rullst.win",
    },
    Project {
        domain: "vene.win",
        href_pt: "https://vene.win/",
        href_en: "https://vene.win/en",
        title_pt: "Tio Vené — Aulas Particulares & Calendário de Competições",
        title_en: "Tio Vené — Private Lessons & Competitions Calendar",
        body_pt: "Aulas online ao vivo em português, inglês e espanhol de programação, jogos, IA e olimpíadas científicas, além de um calendário aberto com 938 competições (2026–2030) construído com Rullst 13.",
        body_en: "Live online lessons in Portuguese, English, and Spanish covering coding, game making, AI, and olympiads, plus an open 2026–2030 calendar of 938 tech competitions powered by Rullst 13.",
        tags_pt: &["Educação", "ACSL & ICO", "Rullst 13"],
        tags_en: &["Education", "ACSL & ICO", "Rullst 13"],
        cta_pt: "Visitar vene.win",
        cta_en: "Visit vene.win",
    },
    Project {
        domain: "academy.rullst.win",
        href_pt: "https://academy.rullst.win/pt-BR",
        href_en: "https://academy.rullst.win/",
        title_pt: "Rullst Academy — Trilhas gratuitas de Rust e Web",
        title_en: "Rullst Academy — Free Rust & Web Learning Paths",
        body_pt: "Lições gratuitas e progressivas do primeiro programa no terminal até aplicações web completas em Rust publicadas em produção.",
        body_en: "Free progressive lessons taking learners from their first terminal program in Rust to deployed full-stack web applications.",
        tags_pt: &["Rust", "Trilhas gratuitas", "Produção"],
        tags_en: &["Rust", "Free paths", "Production"],
        cta_pt: "Acessar Academy",
        cta_en: "Open Academy",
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
        body_pt: "Aulas de capoeira em Fortaleza (CE), com agendamento direto e aplicação web leve também construída com Rullst.",
        body_en: "Capoeira classes in Fortaleza, Ceará, with direct booking and a lightweight web app also built with Rullst.",
        tags_pt: &["Fortaleza", "Artes Marciais", "Rullst"],
        tags_en: &["Fortaleza", "Martial Arts", "Rullst"],
        cta_pt: "Visitar capoeira.vene.win",
        cta_en: "Visit capoeira.vene.win",
    },
];

pub struct SiteData {
    pub credly: CredlyDataset,
    pub linkedin: LinkedInDataset,
    pub issuers: Vec<IssuerSummary>,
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

        Self {
            credly,
            linkedin,
            issuers,
        }
    }

    pub fn featured_badges(&self) -> impl Iterator<Item = &CredlyBadge> {
        self.credly.badges.iter().filter(|b| b.featured)
    }
}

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
