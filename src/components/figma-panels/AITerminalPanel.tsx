import { Show, JSX, createSignal, For } from "solid-js";
import {
  FigmaPanel,
  FigmaPanelHeader,
  FigmaPanelContent,
  FigmaPanelFooter,
} from "./FigmaPanel";

export type AITerminalVariant = "default" | "history" | "navigation" | "add-file" | "add-file-alt";

interface AITerminalPanelProps {
  variant?: AITerminalVariant;
  class?: string;
  style?: JSX.CSSProperties;
  "data-testid"?: string;
}

const recentCommands = [
  { text: "npm run dev", time: "2 mins ago" },
  { text: "git status", time: "5 mins ago" },
  { text: "cargo build", time: "10 mins ago" },
];

const contextFiles = [
  { name: "src/App.tsx", type: "tsx" },
  { name: "src/index.tsx", type: "tsx" },
  { name: "package.json", type: "json" },
];

export function AITerminalPanel(props: AITerminalPanelProps) {
  const [inputValue, setInputValue] = createSignal("");
  const [showHistory] = createSignal(props.variant === "history");

  const getPanelHeight = () => {
    switch (props.variant) {
      case "history":
        return 944;
      default:
        return 920;
    }
  };

  const headerActions = () => (
    <div class="flex gap-2 items-center">
      <button class="px-2 py-1 bg-white/5 border border-[#2e2e31] rounded text-[#fcfcfc] text-xs cursor-pointer hover:bg-white/10 transition-colors">
        Clear
      </button>
      <button class="px-2 py-1 bg-transparent border border-[#2e2e31] rounded text-white/60 text-xs cursor-pointer hover:bg-white/5 transition-colors">
        History
      </button>
    </div>
  );

  const footerActions = () => (
    <div class="flex gap-3 items-center">
      <span class="text-xs text-white/40">AI Terminal v2.0</span>
      <span class="text-xs text-[#B2FF22]">Ready</span>
    </div>
  );

  return (
    <FigmaPanel
      variant="active"
      width={1543}
      height={getPanelHeight()}
      class={props.class}
      style={props.style}
      data-testid={props["data-testid"]}
    >
      <FigmaPanelHeader
        variant="active"
        title="AI Terminal"
        actions={headerActions()}
      />

      <FigmaPanelContent>
        <Show
          when={props.variant === "history" || showHistory()}
          fallback={
            <div class="flex flex-col h-full">
              <div class="flex-1 p-4 overflow-auto">
                <div class="text-white/60 text-sm font-mono leading-relaxed">
                  <Show when={props.variant === "default"} fallback={
                    <>
                      <p class="text-[#B2FF22]">{"$ "}</p>
                      <p class="mt-2 text-white/40">No commands yet. Start typing to interact with the terminal.</p>
                    </>
                  }>
                    <p class="text-[#B2FF22]">{"$ npm run dev"}</p>
                    <p class="text-[#8EFF96] mt-1">{"  Starting development server..."}</p>
                    <p class="text-white/40 mt-1">{"  ✓ Compiled successfully!"}</p>
                  </Show>
                </div>
              </div>

              <Show when={props.variant === "add-file" || props.variant === "add-file-alt"}>
                <div class="border-t border-[#2e2e31] p-4">
                  <div class="text-xs text-white/60 uppercase tracking-wider mb-2">Context Files</div>
                  <div class="space-y-1">
                    <For each={contextFiles}>
                      {(file) => (
                        <div class="flex items-center gap-2 py-1.5 px-2 rounded bg-white/5 hover:bg-white/10 cursor-pointer transition-colors">
                          <span class="text-sm">{file.type === "tsx" ? "⚛️" : "📋"}</span>
                          <span class="text-sm text-[#fcfcfc]">{file.name}</span>
                          <span class="ml-auto text-xs text-[#B2FF22] cursor-pointer hover:underline">Add</span>
                        </div>
                      )}
                    </For>
                  </div>
                </div>
              </Show>
            </div>
          }
        >
          <div class="flex flex-col h-full">
            <div class="flex-1 overflow-auto">
              <div class="text-xs text-white/60 uppercase tracking-wider px-4 pt-2">Recent Commands</div>
              <For each={recentCommands}>
                {(cmd) => (
                  <div class="px-4 py-2 hover:bg-white/5 cursor-pointer transition-colors flex items-center gap-3">
                    <span class="text-[#B2FF22] font-mono text-sm">{"$ "}</span>
                    <span class="text-[#fcfcfc] text-sm font-mono flex-1">{cmd.text}</span>
                    <span class="text-white/40 text-xs">{cmd.time}</span>
                  </div>
                )}
              </For>
            </div>
            <div class="p-4 border-t border-[#2e2e31]">
              <input
                type="text"
                value={inputValue()}
                onInput={(e) => setInputValue(e.currentTarget.value)}
                placeholder="Type a command..."
                class="w-full px-3 py-2 bg-white/5 border border-[#2e2e31] rounded-lg text-[#fcfcfc] text-sm placeholder:text-white/30 focus:outline-none focus:border-[#B2FF22] transition-colors"
              />
            </div>
          </div>
        </Show>
      </FigmaPanelContent>

      <FigmaPanelFooter
        variant="active"
        rightContent={footerActions()}
      />
    </FigmaPanel>
  );
}

export default AITerminalPanel;
