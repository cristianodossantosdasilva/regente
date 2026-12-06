# Sugestões de issues para iniciantes

Lista de tarefas pequenas, bem delimitadas e baseadas no código atual do repositório para quem quer fazer a primeira contribuição ao Regente.

> Siga sempre as regras de [CONTRIBUTING.md](../CONTRIBUTING.md): textos de interface em `pt-BR` e `en`, testes para toda regra/correção nova e nada de dependências ou código de terceiros sem registro.

---

## 1. CLI: adicionar flag `--version` / `-V` no `regente`

- **Rótulos sugeridos:** `good first issue`, `enhancement`
- **Contexto e arquivos relevantes:**
  - `cli/src/main.rs` (constante `USO`, função `debug` e `main`)
  - `cli/Cargo.toml`
  - Atualmente, `debug()` já imprime `env!("CARGO_PKG_VERSION")`, mas `main()` só trata `-h`, `--help`, `help` e `mcp-config` antes de chamar `Env::load()`. Executar `regente --version` ou `regente -V` fora de um terminal do Regente falha pedindo `REGENTE_PIPE` e `REGENTE_TOKEN`.
- **Critério de aceite:**
  - `regente --version` e `regente -V` imprimem `regente <versão>` (usando `CARGO_PKG_VERSION`) e encerram com código `0` sem exigir `Env::load()`.
  - A constante `USO` (exibida em `--help`) documenta a opção.
  - Há teste automatizado cobrindo a saída de `--version` / `-V`.

---

## 2. Nó de Arquivo (`FileNode`): botão para recarregar arquivo do disco

- **Rótulos sugeridos:** `good first issue`, `enhancement`
- **Contexto e arquivos relevantes:**
  - `src/components/nodes/FileNode.tsx` (`FileView`, `useEffect` e `.file-bar`)
  - `src/components/Icon.tsx`
  - `src/locales/pt-BR.json` e `src/locales/en.json`
  - Hoje o `FileView` só relê o arquivo quando `node.path` muda. Se um agente ou editor externo alterar o arquivo no disco, a visualização permanece desatualizada até o usuário reabrir o caminho ou o workspace.
- **Critério de aceite:**
  - Botão de recarregar na `.file-bar` (desabilitado quando `!node.path`), com `title`/rótulo nos dois idiomas (`pt-BR.json` e `en.json`).
  - Ao clicar, o componente relê texto, Markdown ou imagem a partir do disco via `api.readText` / `api.readBase64`.
  - Coberto por teste no front-end (`npm test`).

---

## 3. Modal de Templates (`TemplatesModal`): salvar ao pressionar `Enter` no campo de nome

- **Rótulos sugeridos:** `good first issue`, `enhancement`
- **Contexto e arquivos relevantes:**
  - `src/components/TemplatesModal.tsx` (campo `<input>` do nome e botão `tpl.save`)
  - `src/components/nodes/FileNode.tsx` (exemplo de `onKeyDown` tratando `Enter`)
  - No formulário de salvar template atual, pressionar `Enter` dentro do `<input>` de nome não dispara `saveCurrentAsTemplate(name)`.
- **Critério de aceite:**
  - Pressionar `Enter` no `<input>` com `ws` aberto e `name.trim()` não vazio chama `saveCurrentAsTemplate(name)` e limpa o campo.
  - Se o nome estiver vazio ou não houver workspace aberto, `Enter` não dispara salvamento.
  - Coberto por teste de componente em Vitest (`npm test`).

---

## 4. Busca global (`SearchPanel`): incluir papel de terminais, URL do navegador e caixas de diagrama

- **Rótulos sugeridos:** `good first issue`, `enhancement`
- **Contexto e arquivos relevantes:**
  - `src/components/Modals.tsx` (`SearchPanel`, filtro de `ws.nodes`)
  - `src/types.ts` (`TerminalNode`, `BrowserNode`, `DiagramNode`)
  - Atualmente o filtro de nós na busca global considera apenas `title`, `note.text` e `file.path`. Conteúdos úteis como `rolePrompt` de terminais, `url` de nós navegador e rótulos das caixas de diagramas ficam fora dos resultados.
- **Critério de aceite:**
  - A busca de nós em `SearchPanel` passa a incluir `rolePrompt` (quando `terminal`), `url` (quando `browser`) e os textos das caixas (`diagram`).
  - A extração do texto pesquisável fica em função pura testada unitariamente (`npm test`).

---

## 5. Documentação: traduzir `docs/USER_GUIDE.md` para inglês em `docs/en/`

- **Rótulos sugeridos:** `good first issue`, `documentation`
- **Contexto e arquivos relevantes:**
  - `docs/USER_GUIDE.md`
  - `README.en.md`
  - `CONTRIBUTING.md` (seção *Formas de ajudar* e *Documentação*, que prevê traduções em `docs/en/…` linkadas a partir de `README.en.md`)
- **Critério de aceite:**
  - Arquivo `docs/en/USER_GUIDE.md` traduzido de forma clara e fiel ao comportamento real descrito em `docs/USER_GUIDE.md` (sem adicionar funcionalidades inexistentes).
  - Link para `docs/en/USER_GUIDE.md` adicionado em `README.en.md`.
