# Investigação: pico raro de RAM por terminal no Windows

## Contexto e código analisado

A medição e o alerta de RAM por terminal passam pelos seguintes pontos:

- **Coleta no backend (`src-tauri/src/sys.rs`, `src-tauri/src/lib.rs`)**:
  - `pty_stats` (`src-tauri/src/lib.rs:168-202`) bloqueia `st.sys` (`sysinfo::System`, `sysinfo = "0.32"` no `Cargo.toml`, resolvido para `sysinfo 0.32.1`) e chama `sys::tree_usage(&mut sysm, roots)`.
  - `tree_usage` (`src-tauri/src/sys.rs:57-75`) chama `sys.refresh_processes(ProcessesToUpdate::All, true)`, monta `children_map(sys)` (`sys.rs:40-54`), percorre `tree_of(root, &children)` (`sys.rs:23-37`, limite de 512 processos) e soma `p.memory()` em `rss_bytes`.
  - `is_real_child(child_start, parent_start)` (`src-tauri/src/sys.rs:18-20`) tenta filtrar PIDs reaproveitados pelo Windows:
    ```rust
    fn is_real_child(child_start: u64, parent_start: u64) -> bool {
        child_start == 0 || child_start >= parent_start
    }
    ```
- **Alerta e exibição no front-end (`src/actions.ts`, `src/components/nodes/TerminalNode.tsx`, `src/components/Sidebar.tsx`)**:
  - `pollStats` (`src/actions.ts:518-559`) roda a cada 2 s, calcula `mb = s.rssBytes / 1048576` e dispara alerta (`memAlerts[s.id]`, toast e notificação nativa) quando `mb > settings.memAlertMb` (padrão `1500` MB em `src/lib/workspace.ts:14`).
- **Testes existentes (`src-tauri/tests/many_terminals.rs`, `e2e/mem.mjs`)**:
  - `e2e/mem.mjs` valida apenas o fluxo de UI do alerta (baixa `memAlertMb` para `10` MB e verifica `.toast` e `.node-hdr .chip.warn.mono`), não a precisão da árvore de processos.
  - `many_terminals.rs` sobe 20 terminais (`cmd.exe` no Windows), mede `tree_usage` e imprime `tree_report` se `total_mb > 400.0` (falha acima de `1500.0` MB).

---

## Medições e tentativas de reprodução no worktree

Em `D:/Projetos/Ativos/regente-wt-agy` (sem fechar, reiniciar ou mexer no Regente em uso):

1. **Testes unitários de `sys::tests`** (`cargo test --manifest-path src-tauri/Cargo.toml --lib sys::tests -- --nocapture`):
   - **7 de 8 passaram**, incluindo `tree_usage_sees_current_process`, `process_with_a_reused_parent_id_is_not_a_child` e `tree_counts_each_process_once_even_with_a_cycle`.
   - `context_target_refuses_links_that_leave_the_workspace` falhou no `mklink /J` por restrição do ambiente sandboxed.
2. **Teste de carga `many_terminals`** (`cargo test --manifest-path src-tauri/Cargo.toml --test many_terminals -- --nocapture`):
   - Compilado e executado em build separado do worktree; `twenty_terminals_stay_responsive_and_bounded` falhou por timeout na etapa de saída (`src-tauri/tests/many_terminals.rs:64`, `"algum terminal não terminou a saída a tempo"` após 40 s no sandbox), antes de chegar à leitura de `tree_usage` (linha 114).
   - Consultas WMI/CIM (`Get-CimInstance Win32_Process`) e visibilidade global de processos também ficam isoladas pelo sandbox (`Get-Process` enxerga apenas os processos do próprio job do sandbox).
3. **Inspeção direta do `sysinfo 0.32.1` usado no build** (`src/windows/process.rs` e `src/windows/system.rs`):
   - Confirmou-se exatamente como `memory()`, `start_time()` e `parent()` são preenchidos no Windows (detalhes abaixo).

---

## Hipóteses para o pico raro de RAM no Windows

A análise do código de `src-tauri/src/sys.rs` e do `sysinfo 0.32.1` aponta quatro mecanismos que explicam picos raros e inflação de RAM no Windows:

### 1. `child_start == 0` em `is_real_child` adota processos protegidos/inacessíveis com PPID reciclado (causa mais provável de picos abruptos)
- No `sysinfo 0.32.1` (`src/windows/process.rs:252-257`), `start_time` é lido via `OpenProcess(...)` + `GetProcessTimes(...)`. Se `OpenProcess` falhar (processo elevado, protegido, de sistema, ou já encerrando), `get_process_handler(pid)` retorna `None` e **`start_time()` fica `0`**.
- Em `sys.rs:19`, `is_real_child(0, parent_start)` retorna **`true`**.
- Se um processo inacessível tiver `InheritedFromUniqueProcessId` apontando para um PID antigo que foi reaproveitado pela raiz de um terminal (ou por um subprocesso dele), esse processo (e seus descendentes) passa a ser somado na árvore do terminal.

### 2. Granularidade de 1 segundo em `start_time()` (janela de colisão no mesmo segundo)
- `sysinfo::Process::start_time()` retorna segundos inteiros desde o epoch Unix (`u64`), perdendo a resolução de 100 ns do `FILETIME` de `GetProcessTimes`.
- `is_real_child` usa `>=` (`child_start >= parent_start`), aceitando `child_start == parent_start`.
- Se um processo antigo encerrar e o Windows reaproveitar o mesmo PID para um terminal novo dentro do **mesmo segundo**, órfãos criados naquele segundo têm `child_start == parent_start` e são adotados.
- Além disso, em `sysinfo 0.32.1` (`src/windows/system.rs:317-325`), o cache interno de `System` compara `get_start_time() == proc_.start_time()` para detectar troca de dono do PID; com resolução de 1 s, uma reutilização no mesmo segundo também pode reaproveitar o registro antigo no `System`.

### 3. `WorkingSetSize` somado por processo conta memória compartilhada múltiplas vezes
- No `sysinfo 0.32.1` (`src/windows/process.rs:299`), `p.memory()` retorna `pi.WorkingSetSize` (Working Set total), **não** Private Working Set nem Commit privado (`PrivatePageCount` / `PrivateUsage`).
- Somar `WorkingSetSize` de todos os processos da árvore (`cmd.exe`/`pwsh.exe`, `conhost.exe`/`OpenConsole.exe`, runtimes Node/WebView/agentes) multiplica páginas compartilhadas (DLLs do sistema e memória mapeada), inflando o valor exibido em `rssBytes` e aproximando do limiar `memAlertMb`.

### 4. `parent_start == 0` quando o próprio pai não está mais acessível
- Em `sys.rs:48`, `let parent_start = sys.process(parent).map_or(0, |x| x.start_time());`. Se o processo-pai tiver `start_time() == 0`, qualquer filho com `start_time() >= 0` passa no filtro.

---

## Proposta de correção (não implementada nesta etapa)

1. **Ajuste conservador em `src-tauri/src/sys.rs` (baixo risco):**
   - No Windows, para nós abaixo de uma raiz com `parent_start > 0`, **não** aceitar `child_start == 0`: exigir `child_start > 0 && parent_start > 0 && child_start >= parent_start`. Processos filhos criados dentro do terminal do usuário pertencem à mesma sessão/usuário e permitem leitura de horário; processos com `start_time() == 0` são tipicamente processos protegidos/sistema inacessíveis com PPID reciclado.
   - Adicionar teste unitário cobrindo `!is_real_child(0, 50)` (ou regra equivalente específica para Windows/raiz válida).
2. **Diagnóstico em campo quando o alerta disparar (`src-tauri/src/lib.rs` / `sys.rs`):**
   - Registrar `sys::tree_report` em log (com controle de taxa, sem vazar conteúdo de saída) quando um terminal ultrapassar `memAlertMb` pela primeira vez, permitindo confirmar em uso real qual processo causou o pico.
3. **Precisão nativa no Windows (médio prazo):**
   - Ler `CreateTime` (resolução de **100 ns**) e `WorkingSetPrivateSize` / `PrivatePageCount` diretamente via `NtQuerySystemInformation(SystemProcessInformation)` ou `GetProcessMemoryInfo` (`PROCESS_MEMORY_COUNTERS_EX`), eliminando tanto a colisão de 1 segundo quanto a dupla contagem de memória compartilhada.
