/** Ícones em SVG: não dependem de fontes de símbolos/emoji (no Linux/WSL elas costumam faltar). */
export const PATHS = {
  menu: "M4 6h16M4 12h16M4 18h16",
  terminal: "M4 17l6-5-6-5M12 19h8",
  note: "M5 3h14v18H5zM8 8h8M8 12h8M8 16h5",
  sketch: "M4 20l4-1L19 8l-3-3L5 16z",
  diagram: "M3 3h7v7H3zM14 14h7v7h-7zM10 7h7v7",
  file: "M6 3h8l4 4v14H6zM14 3v4h4",
  globe: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18",
  zone: "M4 8V4h4M16 4h4v4M20 16v4h-4M8 20H4v-4",
  search: "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14M20 20l-4-4",
  agents: "M9 11a4 4 0 1 0 0-8 4 4 0 0 0 0 8M2 21a7 7 0 0 1 14 0M17 4a3.5 3.5 0 0 1 0 7M18 14a6 6 0 0 1 4 7",
  gear: "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6M12 2v3M12 19v3M2 12h3M19 12h3M5 5l2 2M17 17l2 2M19 5l-2 2M7 17l-2 2",
  close: "M6 6l12 12M18 6L6 18",
  pause: "M8 5v14M16 5v14",
  play: "M7 5l12 7-12 7z",
  trash: "M4 7h16M9 7V4h6v3M6 7l1 14h10l1-14M10 11v6M14 11v6",
  crown: "M3 18h18M3 18L2 7l6 4 4-7 4 7 6-4-1 11",
  bell: "M18 8a6 6 0 0 0-12 0c0 7-3 9-3 9h18s-3-2-3-9M13.7 21a2 2 0 0 1-3.4 0",
  branch: "M6 3v12M18 9a3 3 0 1 0 0-6 3 3 0 0 0 0 6M6 21a3 3 0 1 0 0-6 3 3 0 0 0 0 6M18 9a9 9 0 0 1-9 9",
  resume: "M3 12a9 9 0 1 0 3-6.7L3 8M3 3v5h5",
  refresh: "M21 12a9 9 0 0 0-15.5-6.3L3 8M3 3v5h5M3 12a9 9 0 0 0 15.5 6.3L21 16M21 21v-5h-5",
  lock: "M6 11h12v10H6zM8 11V7a4 4 0 0 1 8 0v4",
  keyboard: "M2 6h20v12H2zM6 10h1M11 10h1M16 10h1M8 14h8",
} as const;

export type IconName = keyof typeof PATHS;

export function Icon({ name, size = 15 }: { name: IconName; size?: number }) {
  return (
    <svg className="ico" width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d={PATHS[name]} />
    </svg>
  );
}
