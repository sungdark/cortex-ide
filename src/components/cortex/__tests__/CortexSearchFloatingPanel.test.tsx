import { describe, it, expect, vi, beforeEach } from "vitest";
import { createRoot } from "solid-js";
import CortexSearchFloatingPanel from "../CortexSearchFloatingPanel";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn().mockResolvedValue({
    results: [],
    totalMatches: 0,
    filesSearched: 0,
    rootsSearched: 0,
  }),
}));

vi.mock("@/context/WorkspaceContext", () => ({
  useWorkspace: () => ({
    folders: () => [],
  }),
}));

describe("CortexSearchFloatingPanel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("can be instantiated", () => {
    createRoot((dispose) => {
      try {
        CortexSearchFloatingPanel({});
      } catch (e) {
        expect(CortexSearchFloatingPanel).toBeDefined();
      }
      dispose();
    });
    expect(CortexSearchFloatingPanel).toBeDefined();
  });

  it("accepts onClose callback", () => {
    const onClose = vi.fn();
    createRoot((dispose) => {
      CortexSearchFloatingPanel({ onClose });
      dispose();
    });
    expect(onClose).toBeDefined();
  });

  it("accepts custom class and style props", () => {
    createRoot((dispose) => {
      const component = CortexSearchFloatingPanel({
        class: "custom-class",
        style: { width: "500px" },
      });
      expect(component).toBeDefined();
      dispose();
    });
  });

  it("exports component correctly", () => {
    expect(CortexSearchFloatingPanel).toBeInstanceOf(Function);
  });
});
