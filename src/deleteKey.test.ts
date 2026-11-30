// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: vi.fn(async () => null) }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn(async () => () => {}), emit: vi.fn() }));
vi.mock("@tauri-apps/plugin-opener", () => ({ openUrl: vi.fn() }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn(), save: vi.fn() }));
vi.mock("@tauri-apps/plugin-notification", () => ({ sendNotification: vi.fn(), isPermissionGranted: vi.fn(), requestPermission: vi.fn() }));

async function setup() {
  const store = await import("./store");
  const { removeNodeByKey } = await import("./actions");
  const { createWorkspace } = await import("./lib/workspace");
  const ws = createWorkspace("Teste", "x");
  ws.nodes = [
    { id: "t1", kind: "terminal", x: 0, y: 0, w: 600, h: 380, z: 1, title: "Agente", profileId: "shell", cwd: "x", resume: false },
    { id: "n1", kind: "note", x: 0, y: 450, w: 380, h: 300, z: 2, title: "Plano", text: "" },
  ];
  store.setState({ ws });
  const ids = () => store.getState().ws!.nodes.map((n) => n.id);
  return { store, removeNodeByKey, ids };
}

describe("tecla Delete", () => {
  beforeEach(() => vi.resetModules());

  it("só fecha um terminal depois da confirmação", async () => {
    const { store, removeNodeByKey, ids } = await setup();
    const cancelled = removeNodeByKey("t1");
    expect(store.getState().ui.prompt?.title).toContain("Agente");
    expect(ids()).toContain("t1");
    store.getState().ui.prompt!.resolve(null);
    await cancelled;
    expect(ids()).toContain("t1");

    const confirmed = removeNodeByKey("t1");
    store.getState().ui.prompt!.resolve("");
    await confirmed;
    expect(ids()).not.toContain("t1");
  });

  it("remove os outros nós direto, como antes", async () => {
    const { store, removeNodeByKey, ids } = await setup();
    await removeNodeByKey("n1");
    expect(store.getState().ui.prompt).toBeNull();
    expect(ids()).not.toContain("n1");
  });
});
