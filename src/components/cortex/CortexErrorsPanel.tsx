/**
 * =============================================================================
 * CORTEX ERRORS PANEL - Floating panel for displaying IDE errors
 * =============================================================================
 * 
 * Figma Reference: Node 166:19019
 * Design: Floating panel with Header, Content, Footer structure
 * 
 * Features:
 * - Pixel-perfect dimensions from Figma
 * - Entrance/exit animations
 * - Collapsible error items
 * - Filter by severity
 * =============================================================================
 */

import { Component, JSX, createSignal, createMemo, For, Show } from "solid-js";
import { useDiagnostics, type UnifiedDiagnostic } from "@/context/DiagnosticsContext";
import type { DiagnosticSeverity } from "@/context/LSPContext";

export interface CortexFloatingPanelProps {
  class?: string;
  style?: JSX.CSSProperties;
  title?: string;
  count?: number;
  icon?: "error" | "warning" | "info" | "search";
  showFilters?: boolean;
  onClose?: () => void;
  onMinimize?: () => void;
  onExpand?: () => void;
  children?: JSX.Element;
}

// =============================================================================
// PANEL STYLES (Figma Exact)
// =============================================================================

const PANEL_SHADOW = "0px 4px 26px 15px rgba(38, 36, 37, 0.38), inset 0px 0px 13px 6px rgba(26, 24, 25, 0.2)";

const panelStyles: JSX.CSSProperties = {
  display: "flex",
  "flex-direction": "column",
  width: "100%",
  height: "100%",
  background: "var(--cortex-bg-primary)",
  "border-radius": "24px",
  border: "1px solid var(--cortex-border-default)",
  "box-shadow": PANEL_SHADOW,
  overflow: "hidden",
  "font-family": "var(--cortex-font-sans)",
  transform: "scale(1)",
  opacity: "1",
  transition: "transform 200ms cubic-bezier(0.34, 1.56, 0.64, 1), opacity 150ms ease",
};

const headerStyles: JSX.CSSProperties = {
  display: "flex",
  "align-items": "center",
  "justify-content": "space-between",
  height: "56px",
  "min-height": "56px",
  padding: "0 12px",
  "border-bottom": "1px solid var(--cortex-border-default)",
  background: "transparent",
  "flex-shrink": "0",
};

const contentStyles: JSX.CSSProperties = {
  flex: "1 1 auto",
  overflow: "auto",
  padding: "12px",
  display: "flex",
  "flex-direction": "column",
  gap: "12px",
};

const footerStyles: JSX.CSSProperties = {
  display: "flex",
  "align-items": "center",
  "justify-content": "space-between",
  height: "42px",
  "min-height": "42px",
  padding: "0 24px",
  "border-top": "1px solid var(--cortex-border-default)",
  background: "transparent",
  "flex-shrink": "0",
};

// =============================================================================
// SEVERITY CONFIG
// =============================================================================

const SEVERITY_CONFIG: Record<DiagnosticSeverity, { 
  icon: string; 
  color: string; 
  label: string; 
  bgColor: string;
}> = {
  error: { 
    icon: "circle-xmark", 
    color: "var(--cortex-error)", 
    label: "Errors",
    bgColor: "rgba(239, 68, 68, 0.1)",
  },
  warning: { 
    icon: "triangle-exclamation", 
    color: "var(--cortex-warning)", 
    label: "Warnings",
    bgColor: "rgba(245, 158, 11, 0.1)",
  },
  information: { 
    icon: "circle-info", 
    color: "var(--cortex-info)", 
    label: "Info",
    bgColor: "rgba(59, 130, 246, 0.1)",
  },
  hint: { 
    icon: "lightbulb", 
    color: "var(--cortex-text-muted)", 
    label: "Hints",
    bgColor: "rgba(255, 255, 255, 0.05)",
  },
};

// =============================================================================
// HELPER FUNCTIONS
// =============================================================================

const fileName = (uri: string): string => {
  const parts = uri.replace(/^file:\/\/\/?/, "").split(/[/\\]/);
  return parts[parts.length - 1] || parts[0];
};

const filePath = (uri: string): string => {
  const cleaned = uri.replace(/^file:\/\/\/?/, "");
  const parts = cleaned.split(/[/\\]/);
  return parts.slice(0, -1).join("/") || "";
};

// =============================================================================
// ICON COMPONENTS
// =============================================================================

const ErrorIcon: Component<{ size?: number; color?: string }> = (props) => (
  <svg width={props.size || 16} height={props.size || 16} viewBox="0 0 16 16" fill="none">
    <circle cx="8" cy="8" r="6" stroke={props.color || "var(--cortex-error)"} stroke-width="1.5" fill="none" />
    <path d="M5 5L11 11M11 5L5 11" stroke={props.color || "var(--cortex-error)"} stroke-width="1.5" stroke-linecap="round" />
  </svg>
);

const ChevronIcon: Component<{ open: boolean; size?: number }> = (props) => (
  <svg 
    width={props.size || 12} 
    height={props.size || 12} 
    viewBox="0 0 16 16" 
    fill="var(--cortex-text-muted)"
    style={{
      transform: props.open ? "rotate(90deg)" : "rotate(0deg)",
      transition: "transform 0.15s ease",
      "flex-shrink": "0",
    }}
  >
    <path d="M6 4l4 4-4 4V4z" />
  </svg>
);

const CloseIcon: Component<{ size?: number }> = (props) => (
  <svg width={props.size || 14} height={props.size || 14} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
    <line x1="18" y1="6" x2="6" y2="18" />
    <line x1="6" y1="6" x2="18" y2="18" />
  </svg>
);

const MinimizeIcon: Component<{ size?: number }> = (props) => (
  <svg width={props.size || 14} height={props.size || 14} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
    <line x1="5" y1="12" x2="19" y2="12" />
  </svg>
);

// =============================================================================
// FILTER BUTTON
// =============================================================================

interface FilterButtonProps {
  severity: DiagnosticSeverity;
  count: number;
  active: boolean;
  onClick: () => void;
}

const FilterButton: Component<FilterButtonProps> = (props) => {
  const config = () => SEVERITY_CONFIG[props.severity];

  return (
    <button
      onClick={props.onClick}
      aria-pressed={props.active}
      aria-label={`Toggle ${props.severity} filter`}
      style={{
        display: "flex",
        "align-items": "center",
        gap: "4px",
        background: "transparent",
        border: "none",
        cursor: "pointer",
        opacity: props.active ? "1" : "0.4",
        padding: "4px 8px",
        "border-radius": "6px",
        transition: "opacity 100ms ease, background 100ms ease",
      }}
      onMouseEnter={(e) => {
        if (props.active) {
          e.currentTarget.style.background = "var(--cortex-bg-hover)";
        }
      }}
      onMouseLeave={(e) => {
        e.currentTarget.style.background = "transparent";
      }}
    >
      <ErrorIcon size={14} color={config().color} />
      <span style={{
        color: "var(--cortex-text-primary)",
        "font-size": "12px",
        "font-weight": "500",
      }}>
        {props.count}
      </span>
    </button>
  );
};

// =============================================================================
// FILE GROUP COMPONENT
// =============================================================================

interface FileGroupProps {
  fileUri: string;
  diagnostics: UnifiedDiagnostic[];
  isCollapsed: boolean;
  onToggle: () => void;
  onDiagnosticClick: (diag: UnifiedDiagnostic) => void;
}

const FileGroup: Component<FileGroupProps> = (props) => {
  const errorCount = () => props.diagnostics.filter(d => d.severity === "error").length;
  const warningCount = () => props.diagnostics.filter(d => d.severity === "warning").length;

  return (
    <div style={{
      background: "var(--cortex-bg-secondary)",
      "border-radius": "12px",
      border: "1px solid var(--cortex-border-default)",
      overflow: "hidden",
    }}>
      {/* File header */}
      <div
        onClick={props.onToggle}
        style={{
          display: "flex",
          "align-items": "center",
          gap: "8px",
          padding: "8px 12px",
          cursor: "pointer",
          background: "var(--cortex-bg-secondary)",
          "border-bottom": props.isCollapsed ? "none" : "1px solid var(--cortex-border-default)",
          "user-select": "none",
        }}
        role="button"
        aria-expanded={!props.isCollapsed}
      >
        <ChevronIcon open={!props.isCollapsed} />
        <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="var(--cortex-info)" stroke-width="2">
          <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" />
          <polyline points="14 2 14 8 20 8" />
        </svg>
        <span style={{
          "font-size": "12px",
          "font-weight": "500",
          color: "var(--cortex-text-primary)",
          overflow: "hidden",
          "text-overflow": "ellipsis",
          "white-space": "nowrap",
        }}>
          {fileName(props.fileUri)}
        </span>
        <span style={{
          color: "var(--cortex-text-muted)",
          "font-size": "11px",
          flex: "1",
          overflow: "hidden",
          "text-overflow": "ellipsis",
          "white-space": "nowrap",
        }}>
          {filePath(props.fileUri)}
        </span>

        {/* Error/warning counts */}
        <Show when={errorCount() > 0}>
          <div style={{
            display: "flex",
            "align-items": "center",
            gap: "2px",
            padding: "2px 6px",
            background: "rgba(239, 68, 68, 0.15)",
            "border-radius": "4px",
          }}>
            <ErrorIcon size={10} color="var(--cortex-error)" />
            <span style={{
              "font-size": "11px",
              color: "var(--cortex-error)",
              "font-weight": "500",
            }}>
              {errorCount()}
            </span>
          </div>
        </Show>
        <Show when={warningCount() > 0}>
          <div style={{
            display: "flex",
            "align-items": "center",
            gap: "2px",
            padding: "2px 6px",
            background: "rgba(245, 158, 11, 0.15)",
            "border-radius": "4px",
          }}>
            <svg width="10" height="10" viewBox="0 0 16 16" fill="var(--cortex-warning)">
              <path d="M8 1L1 15h14L8 1zm0 3l5.5 10H2.5L8 4zM7 8v3h2V8H7zm0 4v1h2v-1H7z" />
            </svg>
            <span style={{
              "font-size": "11px",
              color: "var(--cortex-warning)",
              "font-weight": "500",
            }}>
              {warningCount()}
            </span>
          </div>
        </Show>
      </div>

      {/* Diagnostics list */}
      <Show when={!props.isCollapsed}>
        <For each={props.diagnostics}>
          {(diag) => (
            <div
              onClick={() => props.onDiagnosticClick(diag)}
              style={{
                display: "flex",
                "align-items": "flex-start",
                gap: "8px",
                padding: "8px 12px 8px 24px",
                cursor: "pointer",
                "border-top": "1px solid var(--cortex-border-subtle)",
                transition: "background 100ms ease",
              }}
              onMouseEnter={(e) => {
                e.currentTarget.style.background = "var(--cortex-bg-hover)";
              }}
              onMouseLeave={(e) => {
                e.currentTarget.style.background = "transparent";
              }}
              role="button"
              tabIndex={0}
            >
              <div style={{
                width: "16px",
                height: "16px",
                "flex-shrink": "0",
                display: "flex",
                "align-items": "center",
                "justify-content": "center",
                "margin-top": "2px",
              }}>
                <ErrorIcon size={14} color={SEVERITY_CONFIG[diag.severity].color} />
              </div>
              <div style={{ flex: "1", "min-width": "0" }}>
                <div style={{
                  "font-size": "13px",
                  color: "var(--cortex-text-primary)",
                  "line-height": "1.4",
                }}>
                  {diag.message}
                </div>
                <div style={{
                  "font-size": "11px",
                  color: "var(--cortex-text-muted)",
                  "margin-top": "4px",
                }}>
                  Line {diag.range.start.line + 1}, Column {diag.range.start.character + 1}
                </div>
              </div>
            </div>
          )}
        </For>
      </Show>
    </div>
  );
};

// =============================================================================
// MAIN ERRORS PANEL COMPONENT
// =============================================================================

export interface CortexErrorsPanelProps {
  class?: string;
  style?: JSX.CSSProperties;
  onClose?: () => void;
}

export const CortexErrorsPanel: Component<CortexErrorsPanelProps> = (props) => {
  const diagnostics = useDiagnostics();
  const [collapsedGroups, setCollapsedGroups] = createSignal<Set<string>>(new Set());

  const counts = createMemo(() => diagnostics.getCounts());
  const filter = createMemo(() => diagnostics.state.filter);
  const groupedByFile = createMemo(() => diagnostics.getDiagnosticsGroupedByFile());

  const sortedFileKeys = createMemo(() => {
    const groups = groupedByFile();
    return Array.from(groups.keys()).sort((a, b) => {
      const aCount = groups.get(a)?.length ?? 0;
      const bCount = groups.get(b)?.length ?? 0;
      return bCount - aCount;
    });
  });

  const toggleGroup = (key: string) => {
    setCollapsedGroups((prev) => {
      const next = new Set(prev);
      if (next.has(key)) next.delete(key);
      else next.add(key);
      return next;
    });
  };

  const toggleSeverityFilter = (severity: DiagnosticSeverity) => {
    const key = severity === "error" ? "showErrors" 
              : severity === "warning" ? "showWarnings" 
              : severity === "information" ? "showInformation" 
              : "showHints";
    diagnostics.setFilter({ [key]: !filter()[key] });
  };

  const handleDiagnosticClick = (diag: UnifiedDiagnostic) => {
    diagnostics.selectDiagnostic(diag.id);
    diagnostics.navigateToSelected();
  };

  return (
    <div
      class={props.class}
      style={{ ...panelStyles, ...props.style }}
      role="dialog"
      aria-label="Errors panel"
    >
      {/* Header */}
      <header style={headerStyles}>
        <div style={{ display: "flex", "align-items": "center", gap: "8px" }}>
          <h2 style={{
            "font-size": "14px",
            "font-weight": "600",
            color: "var(--cortex-text-primary)",
            margin: "0",
          }}>
            Errors
          </h2>
          <Show when={counts().total > 0}>
            <div style={{
              display: "flex",
              "align-items": "center",
              gap: "2px",
              padding: "2px 8px",
              background: counts().error > 0 ? "var(--cortex-error-bg)" : "var(--cortex-warning-bg)",
              "border-radius": "12px",
            }}>
              <span style={{
                "font-size": "12px",
                "font-weight": "600",
                color: counts().error > 0 ? "var(--cortex-error)" : "var(--cortex-warning)",
              }}>
                {counts().total}
              </span>
            </div>
          </Show>
        </div>

        {/* Filter buttons */}
        <div style={{ display: "flex", "align-items": "center", gap: "8px" }}>
          <FilterButton 
            severity="error" 
            count={counts().error} 
            active={filter().showErrors} 
            onClick={() => toggleSeverityFilter("error")} 
          />
          <FilterButton 
            severity="warning" 
            count={counts().warning} 
            active={filter().showWarnings} 
            onClick={() => toggleSeverityFilter("warning")} 
          />
          <FilterButton 
            severity="information" 
            count={counts().information} 
            active={filter().showInformation} 
            onClick={() => toggleSeverityFilter("information")} 
          />
        </div>

        {/* Window controls */}
        <div style={{ display: "flex", "align-items": "center", gap: "4px" }}>
          <button
            onClick={props.onClose}
            title="Minimize"
            style={{
              display: "flex",
              "align-items": "center",
              "justify-content": "center",
              width: "24px",
              height: "24px",
              padding: "0",
              background: "transparent",
              border: "none",
              color: "var(--cortex-text-muted)",
              "border-radius": "6px",
              cursor: "pointer",
              transition: "background 100ms ease",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.background = "var(--cortex-icon-button-hover-bg)";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.background = "transparent";
            }}
          >
            <MinimizeIcon />
          </button>
          <button
            onClick={props.onClose}
            title="Close"
            style={{
              display: "flex",
              "align-items": "center",
              "justify-content": "center",
              width: "24px",
              height: "24px",
              padding: "0",
              background: "transparent",
              border: "none",
              color: "var(--cortex-text-muted)",
              "border-radius": "6px",
              cursor: "pointer",
              transition: "background 100ms ease",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.background = "var(--cortex-icon-button-hover-bg)";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.background = "transparent";
            }}
          >
            <CloseIcon />
          </button>
        </div>
      </header>

      {/* Content */}
      <main style={contentStyles}>
        <Show
          when={sortedFileKeys().length > 0}
          fallback={
            <div style={{
              display: "flex",
              "flex-direction": "column",
              "align-items": "center",
              "justify-content": "center",
              height: "100%",
              gap: "12px",
              color: "var(--cortex-text-muted)",
            }}>
              <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="var(--cortex-success)" stroke-width="2">
                <circle cx="12" cy="12" r="10" />
                <path d="M9 12l2 2 4-4" stroke-linecap="round" stroke-linejoin="round" />
              </svg>
              <span style={{ "font-size": "14px" }}>No errors found</span>
              <span style={{ "font-size": "12px" }}>All diagnostics cleared</span>
            </div>
          }
        >
          <For each={sortedFileKeys()}>
            {(fileUri) => {
              const items = () => groupedByFile().get(fileUri) || [];
              const isCollapsed = () => collapsedGroups().has(fileUri);
              return (
                <FileGroup
                  fileUri={fileUri}
                  diagnostics={items()}
                  isCollapsed={isCollapsed()}
                  onToggle={() => toggleGroup(fileUri)}
                  onDiagnosticClick={handleDiagnosticClick}
                />
              );
            }}
          </For>
        </Show>
      </main>

      {/* Footer */}
      <footer style={footerStyles}>
        <div style={{ display: "flex", "align-items": "center", gap: "8px" }}>
          <span style={{
            "font-size": "12px",
            color: "var(--cortex-text-muted)",
          }}>
            {counts().total} {counts().total === 1 ? "problem" : "problems"} in {sortedFileKeys().length} {sortedFileKeys().length === 1 ? "file" : "files"}
          </span>
        </div>

        <div style={{ display: "flex", "align-items": "center", gap: "8px" }}>
          <button
            onClick={() => diagnostics.clearDiagnostics()}
            title="Clear all"
            style={{
              display: "flex",
              "align-items": "center",
              gap: "4px",
              padding: "6px 12px",
              background: "transparent",
              border: "1px solid var(--cortex-border-default)",
              color: "var(--cortex-text-primary)",
              "border-radius": "6px",
              cursor: "pointer",
              "font-size": "12px",
              transition: "background 100ms ease, border-color 100ms ease",
            }}
            onMouseEnter={(e) => {
              e.currentTarget.style.background = "var(--cortex-bg-hover)";
              e.currentTarget.style.borderColor = "var(--cortex-border-hover)";
            }}
            onMouseLeave={(e) => {
              e.currentTarget.style.background = "transparent";
              e.currentTarget.style.borderColor = "var(--cortex-border-default)";
            }}
          >
            Clear All
          </button>
        </div>
      </footer>
    </div>
  );
};

export default CortexErrorsPanel;
