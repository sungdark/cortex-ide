import { describe, it, expect, beforeEach } from "vitest";
import { render, cleanup, fireEvent } from "@solidjs/testing-library";
import { AITerminalPanel } from "../AITerminalPanel";

describe("AITerminalPanel", () => {
  beforeEach(() => {
    cleanup();
  });

  it("renders with default variant", () => {
    const { container } = render(() => <AITerminalPanel data-testid="ai-panel" />);
    const panel = container.querySelector('[data-testid="ai-panel"]');
    expect(panel).toBeTruthy();
  });

  it("shows terminal content", () => {
    const { getByText } = render(() => <AITerminalPanel variant="default" />);
    expect(getByText("Clear")).toBeTruthy();
    expect(getByText("History")).toBeTruthy();
  });

  it("shows header with title", () => {
    const { getByText } = render(() => <AITerminalPanel />);
    expect(getByText("AI Terminal")).toBeTruthy();
  });

  it("shows footer with status", () => {
    const { getByText } = render(() => <AITerminalPanel />);
    expect(getByText("Ready")).toBeTruthy();
  });

  it("renders history variant with command input", () => {
    const { container } = render(() => <AITerminalPanel variant="history" />);
    const input = container.querySelector("input");
    expect(input).toBeTruthy();
  });

  it("shows recent commands in history variant", () => {
    const { getByText } = render(() => <AITerminalPanel variant="history" />);
    expect(getByText("Recent Commands")).toBeTruthy();
  });

  it("shows context files in add-file variant", () => {
    const { getByText, container } = render(() => <AITerminalPanel variant="add-file" />);
    expect(getByText("Context Files")).toBeTruthy();
    expect(container.querySelectorAll("button[class*='cursor-pointer']").length).toBeGreaterThan(0);
  });

  it("allows typing in input (history variant)", async () => {
    const { container } = render(() => <AITerminalPanel variant="history" />);
    const input = container.querySelector("input") as HTMLInputElement;
    expect(input).toBeTruthy();
    fireEvent.input(input, { target: { value: "npm test" } });
    expect(input.value).toBe("npm test");
  });

  it("renders with correct height for default variant", () => {
    const { container } = render(() => <AITerminalPanel variant="default" data-testid="ai-panel" />);
    const panel = container.querySelector('[data-testid="ai-panel"]') as HTMLElement;
    expect(panel.style.height).toContain("920");
  });

  it("renders with correct height for history variant", () => {
    const { container } = render(() => <AITerminalPanel variant="history" data-testid="ai-panel" />);
    const panel = container.querySelector('[data-testid="ai-panel"]') as HTMLElement;
    expect(panel.style.height).toContain("944");
  });

  it("applies custom class", () => {
    const { container } = render(() => <AITerminalPanel class="custom-terminal" />);
    const panel = container.querySelector(".custom-terminal");
    expect(panel).toBeTruthy();
  });
});
