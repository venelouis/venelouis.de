# Venelouis (`venelouis.de`)

Hub pessoal de autoridade de **Venelouis** (Educador de Tecnologia, Engenheiro Multi-Cloud, Mentor Olímpico ICO/ACSL e criador do framework **Rullst**), gerado estaticamente em **Rust** com a macro `html!` do **Rullst 13.1.0** para publicação no GitHub Pages.

## Destaques

- **Gerador estático em Rullst 13 (`rullst::html!`)**: páginas PT-BR (`/`, `/credenciais/`) e EN (`/en/`, `/en/credentials/`), `404.html`, `sitemap.xml`, `robots.txt`, `llms.txt` e `llms-full.txt`.
- **Zero dependências externas em runtime**: Content-Security-Policy estrita, zero fontes/scripts/rastreadores de terceiros, assets com cache-busting SHA-256.
- **Tema claro e escuro**: segue `prefers-color-scheme` com alternância manual sem flash (`site-assets/theme-init.js` + `light-dark()`).
- **Visual retrô**: tela de boot na primeira visita da sessão (pulável), chuva de caracteres, terminal com comandos, placar e disquetes em `site-assets/retro.js` e `site-assets/site.css`. Com `prefers-reduced-motion` tudo fica parado; a abertura só roda pelo botão Reiniciar.
- **Desafio no terminal**: o comando `desafio` faz 5 perguntas de lógica (lista em `quiz`, `src/pages/home.rs`).
- **Cobrinha no terminal**: o comando `jogar` abre um jogo em que a cobra come letras e forma palavras (`site-assets/snake.js`).
- **Fontes auto-hospedadas** (Pixelify Sans, VT323, IBM Plex Sans; licença em `site-assets/fonts/OFL.txt`).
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
