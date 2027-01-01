# Venelouis (`venelouis.de`)

Hub pessoal de autoridade de **Venelouis** (Educador de Tecnologia, Engenheiro Multi-Cloud, Mentor Olímpico ICO/ACSL e criador do framework **Rullst**), gerado estaticamente em **Rust** com a macro `html!` do **Rullst 13.1.0** para publicação no GitHub Pages.

## Destaques

- **Gerador estático em Rullst 13 (`rullst::html!`)**: páginas PT-BR (`/`, `/credenciais/`) e EN (`/en/`, `/en/credentials/`), `404.html`, `sitemap.xml`, `robots.txt`, `llms.txt` e `llms-full.txt`.
- **Zero dependências externas em runtime**: Content-Security-Policy estrita, zero fontes/scripts/rastreadores de terceiros, assets com cache-busting SHA-256.
- **Tema claro e escuro**: segue `prefers-color-scheme` com alternância manual sem flash (`site-assets/theme-init.js` + `light-dark()`).
- **Abertura animada**: terminal + chuva de caracteres na página inicial (`site-assets/intro.js`), uma vez por sessão, pulável com clique, tecla ou rolagem, e desligada com `prefers-reduced-motion`.
- **Credenciais verificadas**: catálogo completo dos 58 badges públicos do **Credly** (`data/credly_badges.json`) + formações, experiências e honras do **LinkedIn** (`data/linkedin.json`).

## Comandos locais

```bash
# Rodar verificações e testes (canonical, CSP, JSON-LD, assets e 58 badges)
cargo test

# Gerar o site estático em ./dist
cargo run --release -- --out dist --clean

# Visualizar localmente
python3 -m http.server -d dist 8080
```

## Atualizar Credly e LinkedIn

1. **Sincronizar novos badges do Credly:**
   ```bash
   python3 scripts/sync_credly.py
   ```
2. **Importar exportação completa em CSV do LinkedIn** (*Configurações e privacidade → Privacidade de dados → Obter uma cópia dos seus dados*):
   ```bash
   python3 scripts/import_linkedin_csv.py ~/Downloads/Basic_LinkedInDataExport.zip
   ```
3. **Regenerar imagens otimizadas** (a partir de `assets/vene.png`):
   ```bash
   python3 scripts/optimize_assets.py
   ```

## Publicação (GitHub Pages)

O workflow `.github/workflows/pages.yml` compila e publica `./dist` automaticamente a cada push na branch `main`. No repositório do GitHub, certifique-se de que **Settings → Pages → Build and deployment → Source** esteja configurado para **GitHub Actions**.
