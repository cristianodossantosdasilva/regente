import type { AgentProfile } from "../types";

/** Aspas simples do PowerShell: ' vira ''. */
export function psQuote(arg: string): string {
  if (/^[A-Za-z0-9_\-.:\\/=+,@]+$/.test(arg)) return arg;
  return `'${arg.replace(/'/g, "''")}'`;
}

export interface SpawnPlan {
  program: string;
  args: string[];
}

/**
 * Agentes rodam dentro do shell do usuário (`-NoExit`): assim o PATH, os atalhos .cmd/.ps1 e os
 * aliases funcionam, e o terminal continua útil depois que o agente encerra.
 */
export function buildSpawnPlan(profile: AgentProfile, shell: string, resume: boolean): SpawnPlan {
  const isPs = /pwsh|powershell/i.test(shell);
  if (!profile.command.trim()) return { program: shell, args: isPs ? ["-NoLogo"] : [] };
  const parts = [profile.command, ...profile.args, ...(resume ? profile.resumeArgs : [])];
  if (isPs) {
    const [cmd, ...rest] = parts;
    const head = /^[A-Za-z0-9_\-.]+$/.test(cmd) ? cmd : `& ${psQuote(cmd)}`;
    return { program: shell, args: ["-NoLogo", "-NoExit", "-Command", [head, ...rest.map(psQuote)].join(" ")] };
  }
  // -l -i: carrega ~/.profile e ~/.bashrc, onde as CLIs entram no PATH (ex.: ~/.local/bin).
  const shQuote = (p: string) => `'${p.replace(/'/g, "'\\''")}'`;
  const fallbackShell = shell.replace(/(["$\\`])/g, "\\$1");
  // fish não entende ${VAR:-x}; nele fica o $SHELL simples.
  const next = /(^|\/)fish$/.test(shell) ? '"$SHELL"' : `"\${SHELL:-${fallbackShell}}"`;
  return { program: shell, args: ["-l", "-i", "-c", `${parts.map(shQuote).join(" ")}; exec ${next} -i`] };
}

/** Quantas colunas/linhas cabem em (w x h) pixels de mundo, dado o tamanho da fonte base. */
/** Altura da caixa de um caractere em relação ao tamanho da fonte (fontes mono comuns ficam entre 1,15 e 1,2). */
export const GLYPH_H = 1.2;

/**
 * Estimativa da grade usada antes de o xterm medir a fonte (spawn e terminais dormentes).
 * O xterm aplica o lineHeight sobre a altura real do glifo (não sobre o tamanho da fonte); por isso
 * a célula é ceil(fonte × GLYPH_H) × lineHeight. Subestimar a célula cria linhas que não cabem
 * e cortam a parte de baixo do terminal (onde fica o campo de digitação dos agentes).
 */
export function gridFor(w: number, h: number, fontSize: number, lineHeight = 1.2) {
  const cellW = fontSize * 0.6;
  const cellH = Math.ceil(Math.ceil(fontSize * GLYPH_H) * lineHeight);
  return { cols: Math.max(10, Math.floor((w - 12) / cellW)), rows: Math.max(2, Math.floor((h - 8) / cellH)), cellW, cellH };
}
