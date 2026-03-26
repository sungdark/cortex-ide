import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, cleanup, fireEvent } from "@solidjs/testing-library";
import { RunDebugPanel } from "../RunDebugPanel";

describe("RunDebugPanel", () => {
  beforeEach(() => {
    cleanup();
  });

  it("renders with default variant", () => {
    const { container } = render(() => <RunDebugPanel data-testid="debug-panel" />);
    const panel = container.querySelector('[data-testid="debug-panel"]');
    expect(panel).toBeTruthy();
  });

  it("shows empty state when not debugging", () => {
    const { getByText } = render(() => <RunDebugPanel variant="default" />);
    expect(getByText("No debug session active")).toBeTruthy();
  });

  it("shows start debugging button in default state", () => {
    const { getByText } = render(() => <RunDebugPanel variant="default" />);
    expect(getByText("Start Debugging")).toBeTruthy();
  });

  it("shows F5 hint in default state", () => {
    const { getByText } = render(() => <RunDebugPanel variant="default" />);
    expect(getByText(/F5 to start/)).toBeTruthy();
  });

  it("shows debug tabs when running", () => {
    const { getByText } = render(() => <RunDebugPanel variant="running" />);
    expect(getByText("Variables")).toBeTruthy();
    expect(getByText("Watch")).toBeTruthy();
    expect(getByText("Call Stack")).toBeTruthy();
    expect(getByText("Breakpoints")).toBeTruthy();
  });

  it("shows stop button when running", () => {
    const { getByText } = render(() => <RunDebugPanel variant="running" />);
    expect(getByText("Stop")).toBeTruthy();
  });

  it("shows continue button when running", () => {
    const { getByText } = render(() => <RunDebugPanel variant="running" />);
    expect(getByText("Continue")).toBeTruthy();
  });

  it("shows paused status in footer when paused", () => {
    const { container } = render(() => <RunDebugPanel variant="paused" />);
    const footer = container.querySelector("footer");
    expect(footer?.textContent).toContain("Paused");
  });

  it("shows running status when running", () => {
    const { getByText } = render(() => <RunDebugPanel variant="running" />);
    expect(getByText("Running")).toBeTruthy();
  });

  it("shows variables when Variables tab is active", () => {
    const { getByText } = render(() => <RunDebugPanel variant="running" />);
    expect(getByText("count")).toBeTruthy();
  });

  it("switches tabs on click", async () => {
    const { getByText } = render(() => <RunDebugPanel variant="running" />);
    const watchTab = getByText("Watch");
    fireEvent.click(watchTab);
    expect(getByText("No watch expressions")).toBeTruthy();
  });

  it("shows call stack when tab is clicked", async () => {
    const { getByText } = render(() => <RunDebugPanel variant="running" />);
    fireEvent.click(getByText("Call Stack"));
    expect(getByText("renderApp")).toBeTruthy();
  });

  it("shows breakpoints when tab is clicked", async () => {
    const { getByText } = render(() => <RunDebugPanel variant="running" />);
    fireEvent.click(getByText("Breakpoints"));
    expect(getByText(/index.tsx:42/)).toBeTruthy();
  });

  it("calls onDebugStart when start button is clicked", async () => {
    const onDebugStart = vi.fn();
    const { getByText } = render(() => <RunDebugPanel variant="default" onDebugStart={onDebugStart} />);
    const startBtn = getByText("Start Debugging");
    fireEvent.click(startBtn);
    expect(onDebugStart).toHaveBeenCalledTimes(1);
  });

  it("calls onDebugStop when stop button is clicked", async () => {
    const onDebugStop = vi.fn();
    const { getByText } = render(() => <RunDebugPanel variant="running" onDebugStop={onDebugStop} />);
    const stopBtn = getByText("Stop");
    fireEvent.click(stopBtn);
    expect(onDebugStop).toHaveBeenCalledTimes(1);
  });

  it("calls onContinue when continue button is clicked", async () => {
    const onContinue = vi.fn();
    const { getByText } = render(() => <RunDebugPanel variant="running" onContinue={onContinue} />);
    const continueBtn = getByText("Continue");
    fireEvent.click(continueBtn);
    expect(onContinue).toHaveBeenCalledTimes(1);
  });

  it("applies custom class", () => {
    const { container } = render(() => <RunDebugPanel class="custom-debug" />);
    const panel = container.querySelector(".custom-debug");
    expect(panel).toBeTruthy();
  });
});
