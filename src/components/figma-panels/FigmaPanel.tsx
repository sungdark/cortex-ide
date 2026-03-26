/**
 * =============================================================================
 * FIGMA PANEL - Panel container matching Figma design specs
 * =============================================================================
 * 
 * Based on Figma nodes 166:2183, 166:2184, 262:5946
 * 
 * Design tokens from Figma:
 * - Background: #141415
 * - Border: #2e2e31, 1px
 * - Border Radius: 24px
 * - Shadow: Drop shadow + inner shadow
 * - Header: 56px height
 * - Footer: 42px height
 * 
 * Usage:
 *   <FigmaPanel variant="active">
 *     <FigmaPanelHeader variant="active" title="Panel Title" />
 *     <FigmaPanelContent>
 *       {/* Panel content *\/}
 *     </FigmaPanelContent>
 *     <FigmaPanelFooter variant="active" />
 *   </FigmaPanel>
 * =============================================================================
 */

import {
  ParentProps,
  Show,
  JSX,
  mergeProps,
} from "solid-js";

// =============================================================================
// TYPES
// =============================================================================

export type FigmaPanelVariant = "default" | "active";

export interface FigmaPanelProps extends ParentProps {
  /** Panel variant - affects header/footer default styling */
  variant?: FigmaPanelVariant;
  /** Custom class name */
  class?: string;
  /** Custom styles */
  style?: JSX.CSSProperties;
  /** Panel width (default: 1543px from Figma) */
  width?: number | string;
  /** Panel height (default: 952px for default, 929px for active) */
  height?: number | string;
  /** Show header */
  showHeader?: boolean;
  /** Show footer */
  showFooter?: boolean;
  /** Click handler */
  onClick?: () => void;
  /** Data test ID */
  "data-testid"?: string;
}

export interface FigmaPanelHeaderProps {
  /** Header variant */
  variant?: FigmaPanelVariant;
  /** Header title */
  title?: string;
  /** Header icon */
  icon?: JSX.Element;
  /** Actions to display on the right side */
  actions?: JSX.Element;
  /** Custom class name */
  class?: string;
  /** Custom styles */
  style?: JSX.CSSProperties;
  /** Click handler */
  onClick?: () => void;
}

export interface FigmaPanelFooterProps {
  /** Footer variant */
  variant?: FigmaPanelVariant;
  /** Content to display on the left side */
  leftContent?: JSX.Element;
  /** Content to display on the right side */
  rightContent?: JSX.Element;
  /** Custom class name */
  class?: string;
  /** Custom styles */
  style?: JSX.CSSProperties;
}

export interface FigmaPanelContentProps extends ParentProps {
  /** Custom class name */
  class?: string;
  /** Custom styles */
  style?: JSX.CSSProperties;
  /** Scroll behavior */
  scroll?: boolean;
}

export interface FigmaPanelSidebarProps extends ParentProps {
  /** Custom class name */
  class?: string;
  /** Custom styles */
  style?: JSX.CSSProperties;
  /** Sidebar width (default: 52px from Figma) */
  width?: number;
}

// =============================================================================
// DESIGN TOKENS FROM FIGMA
// =============================================================================

const figmaTokens = {
  colors: {
    panelBg: "#141415",
    panelBorder: "#2e2e31",
    sectionBg: "#444444",
    textPrimary: "#fcfcfc",
    textSecondary: "#ffffff",
  },
  dimensions: {
    panelRadius: 24,
    headerHeight: 56,
    footerHeight: 42,
    sidebarWidth: 52,
    headerGap: 44,
    footerGap: 40,
  },
  shadows: {
    panel: `
      0px 4px 26px -15px rgba(38, 36, 37, 0.38),
      inset 0px 0px 13px -6px rgba(25, 23, 24, 0.2)
    `,
  },
  typography: {
    fontFamily: "JetBrains Mono, monospace",
    codeSize: "14px",
    codeWeight: 200,
  },
};

// =============================================================================
// FIGMA PANEL COMPONENT
// =============================================================================

export function FigmaPanel(props: FigmaPanelProps) {
  const merged = mergeProps(
    {
      variant: "default" as FigmaPanelVariant,
      showHeader: true,
      showFooter: true,
      width: 1543,
      height: props.variant === "active" ? 929 : 952,
    },
    props
  );

  const panelStyle = (): JSX.CSSProperties => ({
    position: "relative",
    display: "flex",
    "flex-direction": "column",
    width: typeof merged.width === "number" ? `${merged.width}px` : merged.width,
    height: typeof merged.height === "number" ? `${merged.height}px` : merged.height,
    background: figmaTokens.colors.panelBg,
    border: `1px solid ${figmaTokens.colors.panelBorder}`,
    "border-radius": `${figmaTokens.dimensions.panelRadius}px`,
    "box-shadow": figmaTokens.shadows.panel,
    overflow: "hidden",
    "flex-shrink": "0",
    ...merged.style,
  });

  return (
    <div
      class={merged.class}
      style={panelStyle()}
      onClick={merged.onClick}
      data-testid={merged["data-testid"]}
      data-variant={merged.variant}
      role="region"
    >
      {merged.children}
    </div>
  );
}

// =============================================================================
// FIGMA PANEL HEADER
// =============================================================================

export function FigmaPanelHeader(props: FigmaPanelHeaderProps) {
  const merged = mergeProps(
    {
      variant: "default" as FigmaPanelVariant,
    },
    props
  );

  const headerStyle = (): JSX.CSSProperties => ({
    display: "flex",
    "flex-direction": "row",
    "align-items": "center",
    "justify-content": "space-between",
    gap: `${figmaTokens.dimensions.headerGap}px`,
    height: `${figmaTokens.dimensions.headerHeight}px`,
    padding: "0 0 0 8px",
    "border-bottom": merged.variant === "active" 
      ? `1px solid ${figmaTokens.colors.panelBorder}`
      : "1px solid transparent",
    "flex-shrink": "0",
    "user-select": "none",
    ...merged.style,
  });

  const titleStyle = (): JSX.CSSProperties => ({
    "font-size": "14px",
    "font-weight": merged.variant === "active" ? 600 : 400,
    color: figmaTokens.colors.textPrimary,
    "letter-spacing": "0.02em",
  });

  return (
    <header
      class={merged.class}
      style={headerStyle()}
      onClick={merged.onClick}
      role="banner"
    >
      <div style={{ display: "flex", "align-items": "center", gap: "12px" }}>
        <Show when={merged.icon}>
          <span style={{ 
            display: "flex", 
            "align-items": "center", 
            "justify-content": "center",
            width: "24px",
            height: "24px",
          }}>
            {merged.icon}
          </span>
        </Show>
        <Show when={merged.title}>
          <span style={titleStyle()}>{merged.title}</span>
        </Show>
      </div>
      <Show when={merged.actions}>
        <div style={{ 
          display: "flex", 
          "align-items": "center", 
          gap: "8px",
          padding: "0 8px",
        }}>
          {merged.actions}
        </div>
      </Show>
    </header>
  );
}

// =============================================================================
// FIGMA PANEL FOOTER
// =============================================================================

export function FigmaPanelFooter(props: FigmaPanelFooterProps) {
  const merged = mergeProps(
    {
      variant: "default" as FigmaPanelVariant,
    },
    props
  );

  const footerStyle = (): JSX.CSSProperties => ({
    display: "flex",
    "flex-direction": "row",
    "align-items": "center",
    "justify-content": "space-between",
    gap: `${figmaTokens.dimensions.footerGap}px`,
    height: `${figmaTokens.dimensions.footerHeight}px`,
    padding: "8px 24px",
    "border-top": merged.variant === "active"
      ? `1px solid ${figmaTokens.colors.panelBorder}`
      : "1px solid transparent",
    "flex-shrink": "0",
    "user-select": "none",
    ...merged.style,
  });

  return (
    <footer
      class={merged.class}
      style={footerStyle()}
      role="contentinfo"
    >
      <Show when={merged.leftContent}>
        <div style={{ display: "flex", "align-items": "center", gap: "8px" }}>
          {merged.leftContent}
        </div>
      </Show>
      <div style={{ flex: 1 }} />
      <Show when={merged.rightContent}>
        <div style={{ display: "flex", "align-items": "center", gap: "8px" }}>
          {merged.rightContent}
        </div>
      </Show>
    </footer>
  );
}

// =============================================================================
// FIGMA PANEL CONTENT
// =============================================================================

export function FigmaPanelContent(props: FigmaPanelContentProps) {
  const merged = mergeProps(
    {
      scroll: true,
    },
    props
  );

  const contentStyle = (): JSX.CSSProperties => ({
    display: "flex",
    "flex-direction": "column",
    flex: 1,
    padding: "0 12px",
    overflow: merged.scroll ? "auto" : "hidden",
    "min-height": 0,
    ...merged.style,
  });

  return (
    <div
      class={merged.class}
      style={contentStyle()}
      role="main"
    >
      {merged.children}
    </div>
  );
}

// =============================================================================
// FIGMA PANEL SIDEBAR
// =============================================================================

export function FigmaPanelSidebar(props: FigmaPanelSidebarProps) {
  const merged = mergeProps(
    {
      width: figmaTokens.dimensions.sidebarWidth,
    },
    props
  );

  const sidebarStyle = (): JSX.CSSProperties => ({
    display: "flex",
    "flex-direction": "column",
    width: `${merged.width}px`,
    "flex-shrink": 0,
    border: `1px solid ${figmaTokens.colors.panelBorder}`,
    "border-radius": "8px",
    background: "rgba(255, 255, 255, 0.02)",
    ...merged.style,
  });

  return (
    <aside
      class={merged.class}
      style={sidebarStyle()}
      role="complementary"
    >
      {merged.children}
    </aside>
  );
}

// =============================================================================
// EXPORTS
// =============================================================================

export default FigmaPanel;

// Re-export tokens for external use
export { figmaTokens };
