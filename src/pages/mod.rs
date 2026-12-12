//! Published HTML pages rendered by Rullst's `html!` macro.

mod credentials;
mod home;
mod not_found;

use rullst::html::Markup;

use crate::layout::{Lang, RenderContext};

pub fn render_all(cx: &RenderContext) -> Vec<(&'static str, Markup)> {
    vec![
        ("index.html", home::page(cx, Lang::PtBr)),
        ("en/index.html", home::page(cx, Lang::En)),
        ("credenciais/index.html", credentials::page(cx, Lang::PtBr)),
        ("en/credentials/index.html", credentials::page(cx, Lang::En)),
        ("404.html", not_found::page(cx)),
    ]
}
