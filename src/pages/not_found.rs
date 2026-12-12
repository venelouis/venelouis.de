//! Bilingual 404 fallback page (`404.html`).

use rullst::html;
use rullst::html::Markup;

use crate::layout::{ActivePage, Lang, PageMeta, RenderContext, document};

pub fn page(cx: &RenderContext) -> Markup {
    let meta = PageMeta {
        lang: Lang::PtBr,
        active: ActivePage::NotFound,
        title: "404 · Página não encontrada | Venelouis",
        description: "Página não encontrada em venelouis.de.",
        canonical: "https://venelouis.de/404.html",
        pt_url: "https://venelouis.de/",
        en_url: "https://venelouis.de/en/",
        pt_path: "/",
        en_path: "/en/",
    };

    let body = html! {
        <section class="not-found">
            <div class="shell">
                <p class="kicker">"404 · NOT FOUND"</p>
                <h1>"404"</h1>
                <p>
                    "Esta rota não existe no venelouis.de. Use os links abaixo para voltar à página inicial em português ou inglês, ou abrir o arquivo completo de credenciais."
                </p>
                <div class="hero-actions" style="justify-content:center">
                    <a class="btn btn-primary" href="/">"Início (PT-BR)"</a>
                    <a class="btn" href="/en/">"Home (EN)"</a>
                    <a class="btn" href="/credenciais/">"Credenciais"</a>
                </div>
            </div>
        </section>
    };

    document(cx, &meta, body)
}
