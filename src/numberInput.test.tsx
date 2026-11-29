// @vitest-environment jsdom
import { act, useState } from "react";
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

function typeValue(input: HTMLInputElement, val: string) {
  const setter = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value")!.set!;
  act(() => {
    setter.call(input, val);
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
}

function blurInput(input: HTMLInputElement) {
  act(() => {
    input.dispatchEvent(new FocusEvent("focusout", { bubbles: true }));
  });
}

beforeEach(() => {
  host = document.createElement("div");
  document.body.appendChild(host);
  root = createRoot(host);
});

afterEach(() => {
  act(() => root.unmount());
  host.remove();
});

describe("NumberInput", () => {
  it("grava ao perder foco (blur)", async () => {
    const { NumberInput } = await import("./components/Modals");
    const onCommit = vi.fn();
    act(() => root.render(<NumberInput value={13} min={8} max={28} fallback={13} onCommit={onCommit} />));
    const input = host.querySelector("input")!;
    typeValue(input, "18");
    blurInput(input);
    expect(onCommit).toHaveBeenCalledTimes(1);
    expect(onCommit).toHaveBeenCalledWith(18);
  });

  it("grava ao pressionar Enter e não duplica ao desmontar", async () => {
    const { NumberInput } = await import("./components/Modals");
    const onCommit = vi.fn();
    act(() => root.render(<NumberInput value={13} min={8} max={28} fallback={13} onCommit={onCommit} />));
    const input = host.querySelector("input")!;
    typeValue(input, "20");
    act(() => {
      input.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter", bubbles: true }));
    });
    expect(onCommit).toHaveBeenCalledTimes(1);
    expect(onCommit).toHaveBeenCalledWith(20);
    act(() => root.unmount());
    expect(onCommit).toHaveBeenCalledTimes(1);
  });

  it("grava ao fechar o Modal com Escape", async () => {
    const { Modal, NumberInput } = await import("./components/Modals");
    const onCommit = vi.fn();
    function Harness() {
      const [open, setOpen] = useState(true);
      if (!open) return null;
      return (
        <Modal onClose={() => setOpen(false)}>
          <NumberInput value={1500} min={10} max={1000000} fallback={1500} onCommit={onCommit} />
        </Modal>
      );
    }
    act(() => root.render(<Harness />));
    const input = host.querySelector("input")!;
    typeValue(input, "10");
    act(() => {
      window.dispatchEvent(new KeyboardEvent("keydown", { key: "Escape", bubbles: true }));
    });
    expect(host.querySelector("input")).toBeNull();
    expect(onCommit).toHaveBeenCalledTimes(1);
    expect(onCommit).toHaveBeenCalledWith(10);
  });

  it("grava ao fechar o Modal clicando no overlay", async () => {
    const { Modal, NumberInput } = await import("./components/Modals");
    const onCommit = vi.fn();
    function Harness() {
      const [open, setOpen] = useState(true);
      if (!open) return null;
      return (
        <Modal onClose={() => setOpen(false)}>
          <NumberInput value={20} min={8} max={80} fallback={20} onCommit={onCommit} />
        </Modal>
      );
    }
    act(() => root.render(<Harness />));
    const input = host.querySelector("input")!;
    typeValue(input, "32");
    const overlay = host.querySelector(".overlay")!;
    act(() => {
      overlay.dispatchEvent(new Event("pointerdown", { bubbles: true }));
    });
    expect(host.querySelector("input")).toBeNull();
    expect(onCommit).toHaveBeenCalledTimes(1);
    expect(onCommit).toHaveBeenCalledWith(32);
  });

  it("aplica clamp (min/max), fallback e ignora valor inalterado", async () => {
    const { NumberInput } = await import("./components/Modals");
    const onCommit = vi.fn();
    act(() => root.render(<NumberInput value={20} min={10} max={80} fallback={25} onCommit={onCommit} />));
    const input = host.querySelector("input")!;

    typeValue(input, "20");
    blurInput(input);
    expect(onCommit).not.toHaveBeenCalled();

    typeValue(input, "3");
    blurInput(input);
    expect(onCommit).toHaveBeenLastCalledWith(10);
    expect(input.value).toBe("10");

    typeValue(input, "999");
    blurInput(input);
    expect(onCommit).toHaveBeenLastCalledWith(80);
    expect(input.value).toBe("80");

    typeValue(input, "");
    blurInput(input);
    expect(onCommit).toHaveBeenLastCalledWith(25);
    expect(input.value).toBe("25");
  });
});
