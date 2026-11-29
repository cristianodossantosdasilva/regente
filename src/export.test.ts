// @vitest-environment jsdom
import { beforeEach, describe, expect, it, vi } from "vitest";

const invoke = vi.fn(async (_cmd: string, _args?: unknown) => null);
vi.mock("@tauri-apps/api/core", () => ({ invoke }));
vi.mock("@tauri-apps/api/event", () => ({ listen: vi.fn(async () => () => {}), emit: vi.fn() }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn(), save: vi.fn() }));
vi.mock("@tauri-apps/plugin-notification", () => ({ sendNotification: vi.fn(), isPermissionGranted: vi.fn(), requestPermission: vi.fn() }));

describe("exportar workspace", () => {
  beforeEach(async () => {
    invoke.mockClear();
    const { setState } = await import("./store");
    const { createWorkspace } = await import("./lib/workspace");
    setState({ ws: createWorkspace("Meu Teste", "D:/x") });
  });

  const toasts = async () => JSON.stringify((await import("./store")).getState());

  it("pede ao backend a janela Salvar como, sem escolher o caminho", async () => {
    invoke.mockResolvedValueOnce("D:/saida/meu.json" as never);
    const { exportWorkspace } = await import("./actions");
    await exportWorkspace();
    expect(invoke).toHaveBeenCalledWith("export_json", { name: expect.stringMatching(/\.regente\.json$/), text: expect.stringContaining("Meu Teste") });
    expect(await toasts()).toContain("D:/saida/meu.json");
  });

  it("não avisa nada se o usuário cancelar", async () => {
    const { exportWorkspace } = await import("./actions");
    const antes = await toasts();
    await exportWorkspace();
    expect(await toasts()).toBe(antes);
  });

  it("mostra o erro se a gravação falhar", async () => {
    invoke.mockRejectedValueOnce(new Error("disco cheio"));
    const { exportWorkspace } = await import("./actions");
    await exportWorkspace();
    expect(await toasts()).toContain("disco cheio");
  });
});
