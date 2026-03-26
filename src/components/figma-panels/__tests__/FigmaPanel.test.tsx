import { describe, it, expect, vi, beforeEach } from "vitest";
import { render, cleanup } from "@solidjs/testing-library";
import { FigmaPanel, FigmaPanelHeader, FigmaPanelContent, FigmaPanelFooter, FigmaPanelSidebar, figmaTokens } from "../FigmaPanel";

describe("figmaTokens", () => {
  it("exports correct panel background color", () => {
    expect(figmaTokens.colors.panelBg).toBe("#141415");
  });

  it("exports correct panel border color", () => {
    expect(figmaTokens.colors.panelBorder).toBe("#2e2e31");
  });

  it("exports correct panel radius", () => {
    expect(figmaTokens.dimensions.panelRadius).toBe(24);
  });

  it("exports correct header height", () => {
    expect(figmaTokens.dimensions.headerHeight).toBe(56);
  });

  it("exports correct footer height", () => {
    expect(figmaTokens.dimensions.footerHeight).toBe(42);
  });
});

describe("FigmaPanel", () => {
  beforeEach(() => {
    cleanup();
  });

  it("renders with default variant", () => {
    const { container } = render(() => <FigmaPanel data-testid="test-panel">Content</FigmaPanel>);
    const panel = container.querySelector('[data-testid="test-panel"]');
    expect(panel).toBeTruthy();
    expect(panel?.getAttribute("data-variant")).toBe("default");
  });

  it("renders with active variant", () => {
    const { container } = render(() => <FigmaPanel variant="active" data-testid="test-panel">Content</FigmaPanel>);
    const panel = container.querySelector('[data-testid="test-panel"]');
    expect(panel?.getAttribute("data-variant")).toBe("active");
  });

  it("applies correct background color", () => {
    const { container } = render(() => <FigmaPanel data-testid="test-panel">Content</FigmaPanel>);
    const panel = container.querySelector('[data-testid="test-panel"]') as HTMLElement;
    expect(panel.style.background).toContain("rgb(20, 20, 21)");
  });

  it("applies correct border radius", () => {
    const { container } = render(() => <FigmaPanel data-testid="test-panel">Content</FigmaPanel>);
    const panel = container.querySelector('[data-testid="test-panel"]') as HTMLElement;
    expect(panel.style.borderRadius).toContain("24px");
  });

  it("applies box shadow for depth effect", () => {
    const { container } = render(() => <FigmaPanel data-testid="test-panel">Content</FigmaPanel>);
    const panel = container.querySelector('[data-testid="test-panel"]') as HTMLElement;
    expect(panel.style.boxShadow).toBeTruthy();
  });

  it("does not control header visibility - parent controls children", () => {
    const { container } = render(() => (
      <FigmaPanel data-testid="test-panel">
        <FigmaPanelHeader title="Test" />
      </FigmaPanel>
    ));
    expect(container.querySelector("header")).toBeTruthy();
  });

  it("does not control footer visibility - parent controls children", () => {
    const { container } = render(() => (
      <FigmaPanel data-testid="test-panel">
        <FigmaPanelFooter />
      </FigmaPanel>
    ));
    expect(container.querySelector("footer")).toBeTruthy();
  });

  it("renders children correctly", () => {
    const { getByText } = render(() => (
      <FigmaPanel>
        <div>Test Content</div>
      </FigmaPanel>
    ));
    expect(getByText("Test Content")).toBeTruthy();
  });

  it("handles click events", () => {
    const handleClick = vi.fn();
    const { container } = render(() => (
      <FigmaPanel onClick={handleClick} data-testid="test-panel">Content</FigmaPanel>
    ));
    const panel = container.querySelector('[data-testid="test-panel"]') as HTMLElement;
    panel?.click();
    expect(handleClick).toHaveBeenCalledTimes(1);
  });
});

describe("FigmaPanelHeader", () => {
  beforeEach(() => {
    cleanup();
  });

  it("renders with title", () => {
    const { getByText } = render(() => <FigmaPanelHeader title="Test Header" />);
    expect(getByText("Test Header")).toBeTruthy();
  });

  it("renders with default variant", () => {
    const { container } = render(() => <FigmaPanelHeader variant="default" />);
    const header = container.querySelector("header");
    expect(header).toBeTruthy();
  });

  it("renders with active variant", () => {
    const { container } = render(() => <FigmaPanelHeader variant="active" title="Active" />);
    const header = container.querySelector("header") as HTMLElement;
    expect(header.style.borderBottom).toContain("1px solid");
  });

  it("renders actions on the right side", () => {
    const { getByText } = render(() => (
      <FigmaPanelHeader title="Test" actions={<button>Action Button</button>} />
    ));
    expect(getByText("Action Button")).toBeTruthy();
  });

  it("renders with icon", () => {
    const { container } = render(() => (
      <FigmaPanelHeader 
        title="Test" 
        icon={<span data-testid="test-icon">Icon</span>}
      />
    ));
    expect(container.querySelector('[data-testid="test-icon"]')).toBeTruthy();
  });

  it("handles click events", () => {
    const handleClick = vi.fn();
    const { container } = render(() => <FigmaPanelHeader onClick={handleClick} />);
    const header = container.querySelector("header");
    header?.click();
    expect(handleClick).toHaveBeenCalledTimes(1);
  });
});

describe("FigmaPanelFooter", () => {
  beforeEach(() => {
    cleanup();
  });

  it("renders with default variant", () => {
    const { container } = render(() => <FigmaPanelFooter variant="default" />);
    const footer = container.querySelector("footer");
    expect(footer).toBeTruthy();
  });

  it("renders with active variant", () => {
    const { container } = render(() => <FigmaPanelFooter variant="active" />);
    const footer = container.querySelector("footer") as HTMLElement;
    expect(footer.style.borderTop).toContain("1px solid");
  });

  it("renders left content", () => {
    const { getByText } = render(() => (
      <FigmaPanelFooter leftContent={<span>Left Content</span>} />
    ));
    expect(getByText("Left Content")).toBeTruthy();
  });

  it("renders right content", () => {
    const { getByText } = render(() => (
      <FigmaPanelFooter rightContent={<span>Right Content</span>} />
    ));
    expect(getByText("Right Content")).toBeTruthy();
  });

  it("applies correct padding", () => {
    const { container } = render(() => <FigmaPanelFooter />);
    const footer = container.querySelector("footer") as HTMLElement;
    expect(footer.style.padding).toContain("8px 24px");
  });
});

describe("FigmaPanelContent", () => {
  beforeEach(() => {
    cleanup();
  });

  it("renders children", () => {
    const { getByText } = render(() => (
      <FigmaPanelContent>
        <div>Content Area</div>
      </FigmaPanelContent>
    ));
    expect(getByText("Content Area")).toBeTruthy();
  });

  it("applies scroll by default", () => {
    const { container } = render(() => <FigmaPanelContent>Content</FigmaPanelContent>);
    const content = container.querySelector('[role="main"]') as HTMLElement;
    expect(content.style.overflow).toBe("auto");
  });

  it("can disable scroll", () => {
    const { container } = render(() => <FigmaPanelContent scroll={false}>Content</FigmaPanelContent>);
    const content = container.querySelector('[role="main"]') as HTMLElement;
    expect(content.style.overflow).toBe("hidden");
  });
});

describe("FigmaPanelSidebar", () => {
  beforeEach(() => {
    cleanup();
  });

  it("renders children", () => {
    const { getByText } = render(() => (
      <FigmaPanelSidebar>
        <div>Sidebar Content</div>
      </FigmaPanelSidebar>
    ));
    expect(getByText("Sidebar Content")).toBeTruthy();
  });

  it("applies default width of 52px", () => {
    const { container } = render(() => <FigmaPanelSidebar />);
    const sidebar = container.querySelector("aside") as HTMLElement;
    expect(sidebar.style.width).toContain("52px");
  });

  it("applies custom width", () => {
    const { container } = render(() => <FigmaPanelSidebar width={100} />);
    const sidebar = container.querySelector("aside") as HTMLElement;
    expect(sidebar.style.width).toContain("100px");
  });

  it("applies correct border radius", () => {
    const { container } = render(() => <FigmaPanelSidebar />);
    const sidebar = container.querySelector("aside") as HTMLElement;
    expect(sidebar.style.borderRadius).toContain("8px");
  });
});
