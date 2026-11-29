// @vitest-environment jsdom
import { act } from "react";
import { createRoot, type Root } from "react-dom/client";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => null) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn(async () => () => {}), emit: vi.fn() }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: vi.fn() }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn(), save: vi.fn() }));
vi.mock("@tauri-apps/plugin-notification", () => ({ sendNotification: vi.fn(), isPermissionGranted: vi.fn(), requestPermission: vi.fn() }));

(globalThis as { IS_REACT_ACT_ENVIRONMENT?: boolean }).IS_REACT_ACT_ENVIRONMENT = true;

let host: HTMLDivElement;
let root: Root;

beforeEach(() => {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe("cabeçalho do nó", () => {
  it("tira o foco do terminal, para o Ctrl+K voltar a abrir a paleta", async () => {
    const { NodeFrame } = await import("./components/NodeFrame");
    const node = { id: "t1", kind: "terminal" as const, x: 0, y: 0, w: 600, h: 380, z: 1, title: "Agente", profileId: "shell", cwd: "", resume: false };
    act(() =>
      root.render(
        <NodeFrame node={node} zoom={1} vx={0} vy={0} selected={false} snapOn={false} grid={20} connectable={false} onConnectStart={() => {}} raw={() => <div className="xterm"><textarea /></div>} />,
      ),
    );
    const textarea = host.querySelector("textarea")!;
    textarea.focus();
    expect(document.activeElement).toBe(textarea);
    act(() => {
      host.querySelector(".node-hdr")!.dispatchEvent(new MouseEvent("pointerdown", { bubbles: true, cancelable: true }));
      window.dispatchEvent(new MouseEvent("pointerup"));
    });
    expect(document.activeElement).not.toBe(textarea);
  });
});
