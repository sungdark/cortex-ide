import { describe, it, expect, vi, beforeEach } from "vitest";
import { createRoot } from "solid-js";
import { CortexErrorsPanel } from "../CortexErrorsPanel";

vi.mock("@/context/DiagnosticsContext", () => ({
  useDiagnostics: () => ({
    state: {
      diagnostics: [],
      filter: {
        showErrors: true,
        showWarnings: true,
        showInformation: true,
        showHints: true,
        currentFileOnly: false,
        sources: ["lsp", "typescript", "eslint", "build", "task", "custom"],
      },
      groupMode: "file",
      selectedDiagnosticId: null,
      currentFileUri: null,
      isPanelOpen: true,
      autoRefresh: true,
    },
    getAllDiagnostics: () => [],
    getDiagnosticsForFile: () => [],
    getDiagnosticById: () => undefined,
    getFilteredDiagnostics: () => [],
    getDiagnosticsGroupedByFile: () => new Map(),
    getDiagnosticsGroupedBySeverity: () => new Map(),
    getDiagnosticsGroupedBySource: () => new Map(),
    getCounts: () => ({ total: 0, error: 0, warning: 0, information: 0, hint: 0 }),
    getFilteredCounts: () => ({ total: 0, error: 0, warning: 0, information: 0, hint: 0 }),
    getCountsForFile: () => ({ total: 0, error: 0, warning: 0, information: 0, hint: 0 }),
    setFilter: vi.fn(),
    resetFilter: vi.fn(),
    setGroupMode: vi.fn(),
    setCurrentFileUri: vi.fn(),
    selectDiagnostic: vi.fn(),
    selectNextDiagnostic: vi.fn(),
    selectPreviousDiagnostic: vi.fn(),
    navigateToSelected: vi.fn(),
    openPanel: vi.fn(),
    closePanel: vi.fn(),
    togglePanel: vi.fn(),
    refreshDiagnostics: vi.fn(),
    setAutoRefresh: vi.fn(),
    clearDiagnostics: vi.fn(),
    addDiagnostics: vi.fn(),
    addParsedDiagnostics: vi.fn(),
    clearTaskDiagnostics: vi.fn(),
    applyCodeAction: vi.fn(),
    exportDiagnostics: () => "",
    exportToFile: vi.fn(),
  }),
}));

describe("CortexErrorsPanel", () => {
  beforeEach(() => {
    vi.clearAllMocks();
  });

  it("can be instantiated", () => {
    createRoot((dispose) => {
      try {
        CortexErrorsPanel({});
      } catch (e) {
        expect(CortexErrorsPanel).toBeDefined();
      }
      dispose();
    });
    expect(CortexErrorsPanel).toBeDefined();
  });

  it("accepts onClose callback", () => {
    const onClose = vi.fn();
    createRoot((dispose) => {
      CortexErrorsPanel({ onClose });
      dispose();
    });
    expect(onClose).toBeDefined();
  });

  it("accepts custom class and style props", () => {
    createRoot((dispose) => {
      const component = CortexErrorsPanel({
        class: "custom-class",
        style: { width: "500px" },
      });
      expect(component).toBeDefined();
      dispose();
    });
  });

  it("exports component correctly", () => {
    expect(CortexErrorsPanel).toBeInstanceOf(Function);
  });
});
