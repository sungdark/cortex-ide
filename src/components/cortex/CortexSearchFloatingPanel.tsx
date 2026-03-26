import { Component, JSX, createSignal, Show, For, onMount, onCleanup } from "solid-js";
import { invoke } from "@tauri-apps/api/core";
import { useWorkspace } from "@/context/WorkspaceContext";
import { DestructiveActionDialog } from "@/components/ui/DestructiveActionDialog";

interface SearchMatch {
  line: number;
  column: number;
  text: string;
  matchStart: number;
  matchEnd: number;
}

interface SearchFileResult {
  file: string;
  root: string;
  matches: SearchMatch[];
}

interface SearchResponse {
  results: SearchFileResult[];
  totalMatches: number;
  filesSearched: number;
  rootsSearched: number;
}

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
  display: "flex",
  "flex-direction": "column",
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

const getFilename = (p: string): string => p.split("/").pop()?.split("\\").pop() ?? p;
const getRelPath = (p: string, root: string): string => {
  if (p.startsWith(root)) {
    const r = p.slice(root.length);
    return r.startsWith("/") || r.startsWith("\\") ? r.slice(1) : r;
  }
  return p;
};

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

export interface CortexSearchFloatingPanelProps {
  class?: string;
  style?: JSX.CSSProperties;
  onClose?: () => void;
}

export const CortexSearchFloatingPanel: Component<CortexSearchFloatingPanelProps> = (props) => {
  const workspace = useWorkspace();
  let searchRef: HTMLInputElement | undefined;

  const [query, setQuery] = createSignal("");
  const [replace, setReplace] = createSignal("");
  const [caseSensitive, setCaseSensitive] = createSignal(false);
  const [wholeWord, setWholeWord] = createSignal(false);
  const [useRegex, setUseRegex] = createSignal(false);
  const [showReplace, setShowReplace] = createSignal(false);
  const [showFilters, setShowFilters] = createSignal(false);
  const [include, setInclude] = createSignal("");
  const [exclude, setExclude] = createSignal("");
  const [results, setResults] = createSignal<SearchFileResult[]>([]);
  const [expanded, setExpanded] = createSignal<Set<string>>(new Set());
  const [searching, setSearching] = createSignal(false);
  const [error, setError] = createSignal<string | null>(null);
  const [showReplaceAllDialog, setShowReplaceAllDialog] = createSignal(false);

  const totalMatches = () => results().reduce((s, r) => s + r.matches.length, 0);

  const toggleFile = (f: string) => {
    setExpanded(prev => {
      const n = new Set(prev);
      if (n.has(f)) n.delete(f); else n.add(f);
      return n;
    });
  };

  const handleSearch = async () => {
    const q = query().trim();
    if (!q) return;
    const folders = workspace.folders();
    if (!folders.length) { setError("No workspace folders open"); return; }

    setSearching(true);
    setError(null);
    setResults([]);

    try {
      const response = await invoke<SearchResponse>("search_workspace_ripgrep", {
        roots: folders.map(f => f.path),
        query: q,
        caseSensitive: caseSensitive(),
        regex: useRegex(),
        wholeWord: wholeWord(),
        includePatterns: include() ? include().split(",").map(s => s.trim()) : undefined,
        excludePatterns: exclude() ? exclude().split(",").map(s => s.trim()) : undefined,
        contextLines: 0,
        maxResults: 5000,
      });
      setResults(response.results);
      setExpanded(new Set(response.results.map(r => r.file)));
    } catch (err) { setError(String(err)); }
    finally { setSearching(false); }
  };

  const handleReplaceAll = async () => {
    const cur = results();
    if (!cur.length || !replace()) return;
    try {
      const uniqueFiles = [...new Set(cur.map(fr => fr.file))];
      const replacements = uniqueFiles.map(file => ({
        filePath: file,
        searchText: query(),
        replaceText: replace(),
        isRegex: useRegex(),
        caseSensitive: caseSensitive(),
        wholeWord: wholeWord(),
      }));
      await invoke("replace_in_files", { replacements, dryRun: false });
      setResults([]);
      setShowReplaceAllDialog(false);
    } catch (err) { setError(`Replace failed: ${String(err)}`); }
  };

  const openMatch = (file: string, line: number, column: number) => {
    window.dispatchEvent(new CustomEvent("editor:goto", { detail: { file, line, column } }));
  };

  const onViewSearch = () => searchRef?.focus();
  onMount(() => window.addEventListener("view:search", onViewSearch));
  onCleanup(() => window.removeEventListener("view:search", onViewSearch));

  return (
    <div class={props.class} style={{ ...panelStyles, ...props.style }} role="dialog" aria-label="Search panel">
      <header style={headerStyles}>
        <div style={{ display: "flex", "align-items": "center", gap: "8px" }}>
          <h2 style={{
            "font-size": "14px",
            "font-weight": "600",
            color: "var(--cortex-text-primary)",
            margin: "0",
          }}>
            Search
          </h2>
          <Show when={totalMatches() > 0}>
            <div style={{
              display: "flex",
              "align-items": "center",
              gap: "2px",
              padding: "2px 8px",
              background: "var(--cortex-accent-muted)",
              "border-radius": "12px",
            }}>
              <span style={{
                "font-size": "12px",
                "font-weight": "600",
                color: "var(--cortex-accent-primary)",
              }}>
                {totalMatches()}
              </span>
            </div>
          </Show>
        </div>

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

      <main style={contentStyles}>
        <div style={{ padding: "12px 16px", "border-bottom": "1px solid var(--cortex-border-default)" }}>
          <div style={{ position: "relative", "margin-bottom": "8px" }}>
            <input 
              ref={searchRef} 
              type="text" 
              value={query()} 
              onInput={e => setQuery(e.currentTarget.value)}
              onKeyDown={e => e.key === "Enter" && handleSearch()} 
              placeholder="Search"
              style={{
                width: "100%",
                background: "var(--cortex-bg-elevated)",
                border: "1px solid var(--cortex-border-default)",
                "border-radius": "var(--cortex-radius-md)",
                color: "var(--cortex-text-primary)",
                "font-size": "13px",
                outline: "none",
                height: "32px",
                "box-sizing": "border-box",
                padding: "0 90px 0 32px",
              }} 
            />
            <svg width="16" height="16" viewBox="0 0 16 16" fill="var(--cortex-text-muted)" style={{ position: "absolute", left: "10px", top: "50%", transform: "translateY(-50%)" }}>
              <path d="M11.7 10.3c.9-1.2 1.4-2.6 1.4-4.2 0-3.9-3.1-7-7-7S-.1 2.2-.1 6.1s3.1 7 7 7c1.6 0 3.1-.5 4.2-1.4l3.8 3.8.7-.7-3.9-3.5zM6.9 12c-3.3 0-6-2.7-6-6s2.7-6 6-6 6 2.7 6 6-2.7 6-6 6z"/>
            </svg>
            <div style={{ position: "absolute", right: "4px", top: "50%", transform: "translateY(-50%)", display: "flex", "align-items": "center", gap: "2px" }}>
              <Show when={totalMatches() > 0}>
                <span style={{ "font-size": "11px", color: "var(--cortex-text-muted)", "margin-right": "4px", "white-space": "nowrap" }}>
                  {totalMatches()} results
                </span>
              </Show>
              <button 
                onClick={() => setCaseSensitive(!caseSensitive())} 
                title="Match Case"
                style={{
                  background: caseSensitive() ? "var(--cortex-accent-muted)" : "transparent",
                  border: caseSensitive() ? "1px solid var(--cortex-accent-primary)" : "1px solid transparent",
                  color: caseSensitive() ? "var(--cortex-accent-primary)" : "var(--cortex-text-muted)",
                  cursor: "pointer",
                  padding: "2px 6px",
                  "border-radius": "var(--cortex-radius-sm)",
                  "font-size": "11px",
                  "font-family": "var(--cortex-font-mono)",
                }}
              >Aa</button>
              <button 
                onClick={() => setWholeWord(!wholeWord())} 
                title="Match Whole Word"
                style={{
                  background: wholeWord() ? "var(--cortex-accent-muted)" : "transparent",
                  border: wholeWord() ? "1px solid var(--cortex-accent-primary)" : "1px solid transparent",
                  color: wholeWord() ? "var(--cortex-accent-primary)" : "var(--cortex-text-muted)",
                  cursor: "pointer",
                  padding: "2px 6px",
                  "border-radius": "var(--cortex-radius-sm)",
                  "font-size": "11px",
                  "font-family": "var(--cortex-font-mono)",
                }}
              >ab</button>
              <button 
                onClick={() => setUseRegex(!useRegex())} 
                title="Use Regex"
                style={{
                  background: useRegex() ? "var(--cortex-accent-muted)" : "transparent",
                  border: useRegex() ? "1px solid var(--cortex-accent-primary)" : "1px solid transparent",
                  color: useRegex() ? "var(--cortex-accent-primary)" : "var(--cortex-text-muted)",
                  cursor: "pointer",
                  padding: "2px 6px",
                  "border-radius": "var(--cortex-radius-sm)",
                  "font-size": "11px",
                  "font-family": "var(--cortex-font-mono)",
                }}
              >.*</button>
            </div>
          </div>

          <button onClick={() => setShowReplace(!showReplace())} style={{
            background: "transparent",
            border: "none",
            color: "var(--cortex-text-muted)",
            cursor: "pointer",
            padding: "4px 0",
            "font-size": "12px",
            display: "flex",
            "align-items": "center",
            gap: "4px",
            transition: "color 100ms ease",
          }}>
            <ChevronIcon open={showReplace()} />
            Replace
          </button>
          <Show when={showReplace()}>
            <div style={{ display: "flex", "align-items": "center", gap: "6px", "margin-top": "8px" }}>
              <input 
                type="text" 
                value={replace()} 
                onInput={e => setReplace(e.currentTarget.value)}
                placeholder="Replace"
                style={{
                  flex: "1",
                  background: "var(--cortex-bg-elevated)",
                  border: "1px solid var(--cortex-border-default)",
                  "border-radius": "var(--cortex-radius-md)",
                  color: "var(--cortex-text-primary)",
                  "font-size": "13px",
                  outline: "none",
                  height: "28px",
                  "box-sizing": "border-box",
                  padding: "0 8px",
                }} 
              />
              <button 
                onClick={() => setShowReplaceAllDialog(true)}
                title="Replace All"
                style={{
                  background: "var(--cortex-bg-hover)",
                  border: "1px solid var(--cortex-border-default)",
                  color: "var(--cortex-text-primary)",
                  padding: "6px 12px",
                  "border-radius": "var(--cortex-radius-sm)",
                  cursor: "pointer",
                  "font-size": "12px",
                  "white-space": "nowrap",
                  transition: "background 100ms ease",
                }}
              >Replace All</button>
            </div>
          </Show>

          <button onClick={() => setShowFilters(!showFilters())} style={{
            background: "transparent",
            border: "none",
            color: "var(--cortex-text-muted)",
            cursor: "pointer",
            padding: "4px 0",
            "margin-top": "4px",
            "font-size": "12px",
            display: "flex",
            "align-items": "center",
            gap: "4px",
          }}>
            <ChevronIcon open={showFilters()} />
            Filters
          </button>
          <Show when={showFilters()}>
            <div style={{ display: "flex", "flex-direction": "column", gap: "6px", "margin-top": "8px" }}>
              <input 
                type="text" 
                value={include()} 
                onInput={e => setInclude(e.currentTarget.value)}
                placeholder="Files to include (e.g. *.ts, src/**)"
                style={{
                  background: "var(--cortex-bg-elevated)",
                  border: "1px solid var(--cortex-border-default)",
                  "border-radius": "var(--cortex-radius-md)",
                  color: "var(--cortex-text-primary)",
                  "font-size": "12px",
                  outline: "none",
                  height: "28px",
                  "box-sizing": "border-box",
                  padding: "0 8px",
                }} 
              />
              <input 
                type="text" 
                value={exclude()} 
                onInput={e => setExclude(e.currentTarget.value)}
                placeholder="Files to exclude (e.g. node_modules, dist)"
                style={{
                  background: "var(--cortex-bg-elevated)",
                  border: "1px solid var(--cortex-border-default)",
                  "border-radius": "var(--cortex-radius-md)",
                  color: "var(--cortex-text-primary)",
                  "font-size": "12px",
                  outline: "none",
                  height: "28px",
                  "box-sizing": "border-box",
                  padding: "0 8px",
                }} 
              />
            </div>
          </Show>
        </div>

        <div style={{ flex: "1", overflow: "auto" }}>
          <Show when={searching()}>
            <div style={{ padding: "24px", color: "var(--cortex-text-muted)", "text-align": "center" }}>
              <div style={{
                width: "24px",
                height: "24px",
                border: "2px solid var(--cortex-border-default)",
                "border-top-color": "var(--cortex-accent-primary)",
                "border-radius": "50%",
                animation: "spin 1s linear infinite",
                margin: "0 auto 12px",
              }} />
              Searching...
            </div>
          </Show>
          <Show when={error()}>
            <div style={{ padding: "16px", color: "var(--cortex-error)", "text-align": "center" }}>{error()}</div>
          </Show>

          <Show when={!searching() && results().length === 0 && query() && !error()}>
            <div style={{
              display: "flex",
              "flex-direction": "column",
              "align-items": "center",
              "justify-content": "center",
              height: "100%",
              gap: "12px",
              color: "var(--cortex-text-muted)",
              padding: "24px",
            }}>
              <svg width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="var(--cortex-text-muted)" stroke-width="1.5">
                <circle cx="11" cy="11" r="8" />
                <line x1="21" y1="21" x2="16.65" y2="16.65" />
              </svg>
              <span style={{ "font-size": "14px" }}>No results found</span>
              <span style={{ "font-size": "12px" }}>Try adjusting your search query</span>
            </div>
          </Show>

          <Show when={!searching() && results().length > 0}>
            <div style={{ padding: "8px 16px", color: "var(--cortex-text-muted)", "font-size": "12px", "border-bottom": "1px solid var(--cortex-border-default)" }}>
              {totalMatches()} results in {results().length} files
            </div>
            <For each={results()}>
              {(fr) => (
                <div style={{ "border-bottom": "1px solid var(--cortex-border-default)" }}>
                  <div 
                    onClick={() => toggleFile(fr.file)} 
                    style={{ 
                      display: "flex", 
                      "align-items": "center", 
                      padding: "8px 16px", 
                      cursor: "pointer", 
                      gap: "8px",
                      transition: "background 100ms ease",
                    }}
                    onMouseEnter={(e) => { e.currentTarget.style.background = "var(--cortex-bg-hover)"; }}
                    onMouseLeave={(e) => { e.currentTarget.style.background = "transparent"; }}
                  >
                    <ChevronIcon open={expanded().has(fr.file)} />
                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="var(--cortex-info)" stroke-width="2" style={{ "flex-shrink": "0" }}>
                      <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" />
                      <polyline points="14 2 14 8 20 8" />
                    </svg>
                    <span style={{ "font-weight": "500", overflow: "hidden", "text-overflow": "ellipsis", "white-space": "nowrap" }}>
                      {getFilename(fr.file)}
                    </span>
                    <span style={{ color: "var(--cortex-text-muted)", "font-size": "12px", overflow: "hidden", "text-overflow": "ellipsis", "white-space": "nowrap", flex: "1", "min-width": "0" }}>
                      {getRelPath(fr.file, fr.root)}
                    </span>
                    <span style={{ 
                      color: "var(--cortex-accent-text)", 
                      background: "var(--cortex-accent-primary)", 
                      "border-radius": "var(--cortex-radius-sm)", 
                      padding: "1px 6px", 
                      "font-size": "11px", 
                      "font-weight": "500", 
                      "min-width": "18px", 
                      "text-align": "center", 
                      "flex-shrink": "0" 
                    }}>
                      {fr.matches.length}
                    </span>
                  </div>
                  <Show when={expanded().has(fr.file)}>
                    <For each={fr.matches}>
                      {(m) => (
                        <div 
                          onClick={() => openMatch(fr.file, m.line, m.column)} 
                          style={{ 
                            padding: "6px 16px 6px 48px", 
                            cursor: "pointer", 
                            "font-family": "var(--cortex-font-mono)", 
                            "font-size": "12px", 
                            "white-space": "nowrap", 
                            overflow: "hidden", 
                            "text-overflow": "ellipsis", 
                            display: "flex", 
                            "align-items": "center", 
                            gap: "4px",
                            transition: "background 100ms ease",
                          }}
                          onMouseEnter={(e) => { e.currentTarget.style.background = "var(--cortex-bg-hover)"; }}
                          onMouseLeave={(e) => { e.currentTarget.style.background = "transparent"; }}
                        >
                          <span style={{ color: "var(--cortex-text-muted)", "margin-right": "8px", "user-select": "none", "font-size": "11px", "min-width": "28px", "text-align": "right", "flex-shrink": "0" }}>
                            {m.line}
                          </span>
                          <span style={{ color: "var(--cortex-text-secondary)" }}>{m.text.slice(0, m.matchStart)}</span>
                          <span style={{ background: "var(--cortex-search-match)", color: "#fff", "border-radius": "2px", padding: "1px 2px", "font-weight": "600", "border-bottom": "2px solid rgba(255, 167, 38, 0.8)" }}>
                            {m.text.slice(m.matchStart, m.matchEnd)}
                          </span>
                          <span style={{ color: "var(--cortex-text-secondary)" }}>{m.text.slice(m.matchEnd)}</span>
                        </div>
                      )}
                    </For>
                  </Show>
                </div>
              )}
            </For>
          </Show>
        </div>
      </main>

      <footer style={footerStyles}>
        <div style={{ display: "flex", "align-items": "center", gap: "8px" }}>
          <span style={{ "font-size": "12px", color: "var(--cortex-text-muted)" }}>
            <Show when={results().length > 0} fallback="Enter a search query">
              Searched {workspace.folders().length} {workspace.folders().length === 1 ? "folder" : "folders"}
            </Show>
          </span>
        </div>

        <div style={{ display: "flex", "align-items": "center", gap: "8px" }}>
          <button
            onClick={() => { setResults([]); setQuery(""); searchRef?.focus(); }}
            title="Clear"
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
            Clear
          </button>
        </div>
      </footer>

      <style>{`
        @keyframes spin {
          to { transform: rotate(360deg); }
        }
      `}</style>

      <DestructiveActionDialog
        open={showReplaceAllDialog()}
        title="Replace All Matches"
        message={<>Replace <strong>{totalMatches()}</strong> {totalMatches() === 1 ? "occurrence" : "occurrences"} across <strong>{results().length}</strong> {results().length === 1 ? "file" : "files"}?</>}
        detail={replace() ? `Every listed match will be replaced with "${replace()}".` : "Every listed match will be updated."}
        confirmLabel="Replace All"
        onConfirm={() => { void handleReplaceAll(); }}
        onCancel={() => setShowReplaceAllDialog(false)}
      />
    </div>
  );
};

export default CortexSearchFloatingPanel;
