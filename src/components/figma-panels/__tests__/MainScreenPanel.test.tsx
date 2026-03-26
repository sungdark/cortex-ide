import { describe, it, expect, beforeEach } from "vitest";
import { render, cleanup } from "@solidjs/testing-library";
import { MainScreenPanel } from "../MainScreenPanel";

describe("MainScreenPanel", () => {
  beforeEach(() => {
    cleanup();
  });

  it("renders with default variant", () => {
    const { container } = render(() => <MainScreenPanel data-testid="main-panel" />);
    const panel = container.querySelector('[data-testid="main-panel"]');
    expect(panel).toBeTruthy();
    expect(panel?.getAttribute("data-variant")).toBe("default");
  });

  it("renders with active variant", () => {
    const { container } = render(() => <MainScreenPanel variant="active" data-testid="main-panel" />);
    const panel = container.querySelector('[data-testid="main-panel"]');
    expect(panel?.getAttribute("data-variant")).toBe("active");
  });

  it("shows empty state in default variant", () => {
    const { getByText } = render(() => <MainScreenPanel variant="default" />);
    expect(getByText("Open a file to start")).toBeTruthy();
  });

  it("shows file explorer in active variant", () => {
    const { getByText } = render(() => <MainScreenPanel variant="active" />);
    expect(getByText("Explorer")).toBeTruthy();
  });

  it("shows navigation sidebar in active variant", () => {
    const { container } = render(() => <MainScreenPanel variant="active" />);
    const buttons = container.querySelectorAll("button");
    expect(buttons.length).toBeGreaterThan(0);
  });

  it("shows header actions in active variant", () => {
    const { getByText } = render(() => <MainScreenPanel variant="active" />);
    expect(getByText("File")).toBeTruthy();
  });

  it("shows footer with status", () => {
    const { getByText } = render(() => <MainScreenPanel variant="active" />);
    expect(getByText("Ready")).toBeTruthy();
  });

  it("applies correct height for default variant (952px)", () => {
    const { container } = render(() => <MainScreenPanel variant="default" data-testid="main-panel" />);
    const panel = container.querySelector('[data-testid="main-panel"]') as HTMLElement;
    expect(panel.style.height).toContain("952");
  });

  it("applies correct height for active variant (929px)", () => {
    const { container } = render(() => <MainScreenPanel variant="active" data-testid="main-panel" />);
    const panel = container.querySelector('[data-testid="main-panel"]') as HTMLElement;
    expect(panel.style.height).toContain("929");
  });

  it("renders code-project variant with same layout as active", () => {
    const { getByText, container } = render(() => <MainScreenPanel variant="code-project" />);
    expect(getByText("Explorer")).toBeTruthy();
    expect(container.querySelector("aside")).toBeTruthy();
  });

  it("renders files in explorer", () => {
    const { getByText } = render(() => <MainScreenPanel variant="active" />);
    expect(getByText("src")).toBeTruthy();
    expect(getByText("components")).toBeTruthy();
  });

  it("renders custom class", () => {
    const { container } = render(() => <MainScreenPanel class="custom-class" />);
    const panel = container.querySelector(".custom-class");
    expect(panel).toBeTruthy();
  });
});
