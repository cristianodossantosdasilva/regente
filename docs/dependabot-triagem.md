# Triagem de dependencias (rascunho)

Data: 2026-12-06. Rascunho para revisao do mantenedor; nada aqui altera configuracoes do repositorio.

## Fonte dos dados

- `gh api repos/.../dependabot/alerts` (somente leitura) respondeu **403: "Dependabot alerts are disabled for this repository"**.
  Os alertas do GitHub ainda nao estao ativos, entao a lista abaixo vem de `npm audit` (baseado nos `package-lock.json`).
- `cargo audit` nao esta instalado nesta maquina. Os crates Rust ficam sem triagem automatica ate o Dependabot (ou `cargo audit` no CI) ser ativado.
- Ativar "Dependabot alerts" e "Dependabot security updates" em Settings > Code security e uma decisao do mantenedor; o `dependabot.yml` deste PR so cobre as atualizacoes de versao.

## npm (raiz): 3 pacotes de desenvolvimento

| Pacote | Severidade | Avisos | Correcao | Acao |
|---|---|---|---|---|
| tinypool <= 2.1.1 (via vitest) | critica | GHSA-5gmw-xhrv-c9v3, GHSA-85c8-ppgw-ccpr (prototype pollution, RCE em opcoes de worker) | vitest mais novo | Atualizar vitest (branch `kiro/vitest-vite`) |
| @vitest/mocker <= 4.1.11 (via vitest) | moderada | GHSA-82fw-gwwq-j7x9, GHSA-qxg6-89mg-rqv8 | vitest mais novo | Idem |
| esbuild <= 0.24.2 (via vite 5) | moderada | GHSA-67mh-4wv8-2f99 (qualquer site le respostas do servidor de desenvolvimento) | vite mais novo | Atualizar vite |

Todos sao `devDependencies`: nao entram no app distribuido. O risco real e na maquina de quem roda `npm run dev` ou `npm test`.

## npm (`e2e/`): 9 pacotes, severidade alta

basic-ftp, get-uri, pac-proxy-agent, proxy-agent, @puppeteer/browsers, extract-zip, zod, chromium-bidi e puppeteer-core.
Todos vem de `puppeteer-core ^24`; `npm audit fix --force` propoe puppeteer-core 26 (mudanca incompativel).
A pasta `e2e/` e usada so manualmente contra o app local e nao entra no CI nem no instalador. Prioridade baixa; tratar em PR proprio e rodar a suite e2e depois.

## Cargo

Sem dados de alerta. O `Cargo.lock` e versionado, entao o Dependabot abrira PRs de atualizacao semanais (agrupados por `tauri*`).
Observacao: o lock da `main` tinha `vswhom-sys` sem `source`/`checksum` (corrigido na branch `kiro/cargo-lock-origem`).

## GitHub Actions

`ci.yml` usa `actions/checkout@v4`, `actions/setup-node@v4`, `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2`. O Dependabot propoe novas versoes das actions.

## Configuracao proposta (`.github/dependabot.yml`)

- Ecossistemas: npm (`/`), npm (`/e2e`), cargo (`/`), github-actions (`/`).
- Frequencia semanal (segunda-feira).
- Limite de PRs abertos: 5 (raiz npm e cargo), 3 (e2e e actions).
- Grupos: `@tauri-apps/*`, `@xterm/*`, `vite/vitest/@vitejs/*/jsdom`, e crates `tauri*`, para evitar PRs duplicados do mesmo conjunto.

## Atualizacoes maiores que o Dependabot vai propor e merecem decisao

react 19, @xterm/xterm 6, marked 18: mudancas incompativeis. Revisar caso a caso (marked afeta a sanitizacao de Markdown).
