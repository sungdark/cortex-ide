import { Show, JSX, createSignal, For } from "solid-js";
import {
  FigmaPanel,
  FigmaPanelHeader,
  FigmaPanelContent,
  FigmaPanelFooter,
  FigmaPanelSidebar,
  figmaTokens,
} from "./FigmaPanel";

export type MainScreenVariant = "default" | "active" | "code-project" | "open-file" | "navigation" | "config";

interface MainScreenPanelProps {
  variant?: MainScreenVariant;
  class?: string;
  style?: JSX.CSSProperties;
  "data-testid"?: string;
}

const navItems = [
  { id: "explorer", label: "Explorer" },
  { id: "search", label: "Search" },
  { id: "git", label: "Source Control" },
  { id: "debug", label: "Run & Debug" },
  { id: "extensions", label: "Extensions" },
];

const files = [
  { name: "src", type: "folder" },
  { name: "components", type: "folder" },
  { name: "index.tsx", type: "file" },
  { name: "App.tsx", type: "file" },
];

export function MainScreenPanel(props: MainScreenPanelProps) {
  const [activeNav, setActiveNav] = createSignal("explorer");

  const getPanelHeight = () => props.variant === "active" || props.variant === "code-project" ? 929 : 952;
  const isActive = () => props.variant === "active" || props.variant === "code-project";

  const headerActions = () => (
    <Show when={isActive()}>
      <div style={{ display: "flex", gap: "8px", "align-items": "center" }}>
        <button class="px-3 py-1.5 bg-white/5 border border-[#2e2e31] rounded-md text-[#fcfcfc] text-xs cursor-pointer">File</button>
        <button class="px-3 py-1.5 bg-transparent border-none text-white/60 text-xs cursor-pointer">Edit</button>
        <button class="px-3 py-1.5 bg-transparent border-none text-white/60 text-xs cursor-pointer">View</button>
      </div>
    </Show>
  );

  const footerActions = () => (
    <div style={{ display: "flex", gap: "12px", "align-items": "center" }}>
      <span class="text-xs text-white/60">Ready</span>
      <span class="text-xs text-white/60">Ln 1, Col 1</span>
    </div>
  );

  return (
    <FigmaPanel
      variant={isActive() ? "active" : "default"}
      width={1543}
      height={getPanelHeight()}
      class={props.class}
      style={props.style}
      data-testid={props["data-testid"]}
    >
      <FigmaPanelHeader
        variant={isActive() ? "active" : "default"}
        title={isActive() ? "Cortex IDE" : ""}
        actions={headerActions()}
      />

      <div class="flex flex-1 min-h-0">
        <Show when={isActive()}>
          <FigmaPanelSidebar width={48}>
            <For each={navItems}>
              {(item) => (
                <button
                  onClick={() => setActiveNav(item.id)}
                  classList={{
                    "w-12 h-12 flex items-center justify-center border-none cursor-pointer transition-all": true,
                    "bg-[rgba(178,255,34,0.1)] border-b-2 border-[#B2FF22] text-[#B2FF22]": activeNav() === item.id,
                    "bg-transparent border-b-2 border-transparent text-white/60": activeNav() !== item.id,
                  }}
                  title={item.label}
                >
                  <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                    <Show when={item.id === "explorer"}>
                      <path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z" />
                    </Show>
                    <Show when={item.id === "search"}>
                      <circle cx="11" cy="11" r="8" />
                      <line x1="21" y1="21" x2="16.65" y2="16.65" />
                    </Show>
                    <Show when={item.id === "git"}>
                      <line x1="6" y1="3" x2="6" y2="15" />
                      <circle cx="18" cy="6" r="3" />
                      <circle cx="6" cy="18" r="3" />
                      <path d="M18 9a9 9 0 0 1-9 9" />
                    </Show>
                    <Show when={item.id === "debug"}>
                      <path d="m8 2 1.88 1.88M14.12 3.88 16 2M9 7.13v-1a2.39 2.39 0 0 1 2.39-2.39h1.22a2.39 2.39 0 0 1 2.39 2.39v1M12 20v-9M6 13H4m2 4H4m16-4h-2m2 4h-2" />
                    </Show>
                    <Show when={item.id === "extensions"}>
                      <rect x="3" y="3" width="7" height="7" rx="1" />
                      <rect x="14" y="3" width="7" height="7" rx="1" />
                      <rect x="3" y="14" width="7" height="7" rx="1" />
                      <rect x="14" y="14" width="7" height="7" rx="1" />
                    </Show>
                  </svg>
                </button>
              )}
            </For>
          </FigmaPanelSidebar>
        </Show>

        <FigmaPanelContent>
          <Show
            when={isActive()}
            fallback={
              <div class="flex flex-col items-center justify-center h-full gap-4">
                <svg width="64" height="64" viewBox="0 0 24 24" fill="none" stroke={figmaTokens.colors.textSecondary} stroke-width="1.5" style={{ opacity: 0.4 }}>
                  <path d="M14.5 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7.5L14.5 2z" />
                  <polyline points="14 2 14 8 20 8" />
                </svg>
                <span class="text-sm text-white/60">Open a file to start</span>
              </div>
            }
          >
            <div class="flex gap-3 h-full">
              <div class="w-60 py-2 border-r border-[#2e2e31]">
                <div class="text-[11px] font-semibold text-white/60 uppercase tracking-wide px-3 py-2">Explorer</div>
                <For each={files}>
                  {(item) => (
                    <div class="py-1 px-3 pl-6 flex items-center gap-2 text-[#fcfcfc] text-sm cursor-pointer hover:bg-white/5">
                      <span class="opacity-60">{item.type === "folder" ? "📁" : "📄"}</span>
                      {item.name}
                    </div>
                  )}
                </For>
              </div>
              <div class="flex-1 flex flex-col">
                <div class="flex items-center gap-1 p-2 border-b border-[#2e2e31]">
                  <div class="px-3 py-1 bg-white/5 rounded text-xs text-[#fcfcfc]">index.tsx</div>
                </div>
                <div class="flex-1 p-4">
                  <pre class="font-mono text-sm font-extralight text-[#fcfcfc] m-0 whitespace-pre-wrap">
                    <code class="text-[#fcfcfc]">{"  {"}</code>
                    {"\n"}
                    <code class="text-[#B2FF22]">{"  \"name\""}</code>
                    <code class="text-white">:</code>
                    <code class="text-[#FFB7FA]">{" \"cortex-ide\""}</code>
                  </pre>
                </div>
              </div>
            </div>
          </Show>
        </FigmaPanelContent>
      </div>

      <FigmaPanelFooter
        variant={isActive() ? "active" : "default"}
        rightContent={footerActions()}
      />
    </FigmaPanel>
  );
}

export default MainScreenPanel;
