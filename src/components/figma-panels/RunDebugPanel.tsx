import { Show, JSX, createSignal, For } from "solid-js";
import {
  FigmaPanel,
  FigmaPanelHeader,
  FigmaPanelContent,
  FigmaPanelFooter,
} from "./FigmaPanel";

export type RunDebugVariant = "default" | "running" | "paused";

interface RunDebugPanelProps {
  variant?: RunDebugVariant;
  class?: string;
  style?: JSX.CSSProperties;
  "data-testid"?: string;
  onDebugStart?: () => void;
  onDebugStop?: () => void;
  onContinue?: () => void;
  onStepOver?: () => void;
  onStepInto?: () => void;
  onStepOut?: () => void;
}

const breakpoints = [
  { file: "src/index.tsx", line: 42, enabled: true },
  { file: "src/App.tsx", line: 18, enabled: true },
  { file: "src/utils/helper.ts", line: 95, enabled: false },
];

const callStack = [
  { name: "renderApp", file: "src/App.tsx", line: 42 },
  { name: "handleClick", file: "src/components/Button.tsx", line: 18 },
  { name: "processEvent", file: "src/events/handler.ts", line: 95 },
];

const variables = [
  { name: "count", value: "42", type: "number" },
  { name: "user", value: "{name: 'John', age: 30}", type: "object" },
  { name: "items", value: "Array(5)", type: "array" },
];

const debugTabs = ["Variables", "Watch", "Call Stack", "Breakpoints"];

export function RunDebugPanel(props: RunDebugPanelProps) {
  const [activeTab, setActiveTab] = createSignal("Variables");
  const [isRunning, setIsRunning] = createSignal(props.variant === "running");

  const variant = () => {
    if (props.variant === "paused") return "paused";
    if (props.variant === "running" || isRunning()) return "running";
    return "default";
  };

  const headerActions = () => (
    <div class="flex gap-2 items-center">
      <Show when={variant() === "default"} fallback={
        <>
          <button
            onClick={props.onDebugStop}
            class="px-2 py-1 bg-red-500/20 border border-red-500/30 rounded text-red-400 text-xs cursor-pointer hover:bg-red-500/30 transition-colors"
          >
            Stop
          </button>
          <button
            onClick={props.onContinue}
            class="px-2 py-1 bg-[#B2FF22]/20 border border-[#B2FF22]/30 rounded text-[#B2FF22] text-xs cursor-pointer hover:bg-[#B2FF22]/30 transition-colors"
          >
            Continue
          </button>
          <div class="flex gap-1 ml-2">
            <button onClick={props.onStepOver} class="p-1.5 bg-white/5 border border-[#2e2e31] rounded hover:bg-white/10 transition-colors" title="Step Over">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M5 12h14M12 5l7 7-7 7" />
              </svg>
            </button>
            <button onClick={props.onStepInto} class="p-1.5 bg-white/5 border border-[#2e2e31] rounded hover:bg-white/10 transition-colors" title="Step Into">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M12 5v14M5 12l7-7 7 7" />
              </svg>
            </button>
            <button onClick={props.onStepOut} class="p-1.5 bg-white/5 border border-[#2e2e31] rounded hover:bg-white/10 transition-colors" title="Step Out">
              <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2">
                <path d="M12 5v14M19 12l-7-7-7 7" />
              </svg>
            </button>
          </div>
        </>
      }>
        <button
          onClick={() => {
            setIsRunning(true);
            props.onDebugStart?.();
          }}
          class="px-3 py-1.5 bg-[#B2FF22] text-black rounded font-medium text-xs cursor-pointer hover:bg-[#A6E600] transition-colors"
        >
          Start Debugging
        </button>
        <button
          class="px-2 py-1.5 bg-transparent border border-[#2e2e31] rounded text-white/60 text-xs cursor-pointer hover:bg-white/5 transition-colors"
        >
          Create launch.json
        </button>
      </Show>
    </div>
  );

  const footerActions = () => (
    <div class="flex gap-3 items-center">
      <Show when={variant() !== "default"}>
        <span
          classList={{
            "px-2 py-0.5 text-xs rounded": true,
            "bg-amber-500/20 text-amber-400": variant() === "paused",
            "bg-green-500/20 text-green-400": variant() !== "paused",
          }}
        >
          {variant() === "paused" ? "Paused" : "Running"}
        </span>
      </Show>
      <span class="text-xs text-white/40">F5 to start</span>
    </div>
  );

  return (
    <FigmaPanel
      variant={variant() === "default" ? "default" : "active"}
      width={1543}
      height={929}
      class={props.class}
      style={props.style}
      data-testid={props["data-testid"]}
    >
      <FigmaPanelHeader
        variant={variant() === "default" ? "default" : "active"}
        title="Run and Debug"
        actions={headerActions()}
      />

      <FigmaPanelContent>
        <Show
          when={variant() !== "default"}
          fallback={
            <div class="flex flex-col items-center justify-center h-full gap-6">
              <svg width="80" height="80" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="1.5" style={{ opacity: 0.3 }}>
                <path d="m8 2 1.88 1.88M14.12 3.88 16 2M9 7.13v-1a2.39 2.39 0 0 1 2.39-2.39h1.22a2.39 2.39 0 0 1 2.39 2.39v1M12 20v-9M6 13H4m2 4H4m16-4h-2m2 4h-2" />
                <circle cx="12" cy="12" r="10" stroke-dasharray="4 2" />
              </svg>
              <div class="text-center">
                <p class="text-white/60 text-sm mb-2">No debug session active</p>
                <p class="text-white/40 text-xs">Press <kbd class="px-1.5 py-0.5 bg-white/10 rounded text-xs">F5</kbd> to start debugging</p>
              </div>
              <div class="mt-4 text-white/40 text-xs">
                <p>Or create a <span class="text-[#B2FF22]">launch.json</span> file to configure debugging</p>
              </div>
            </div>
          }
        >
          <div class="flex flex-col h-full">
            <div class="flex gap-1 p-2 border-b border-[#2e2e31]">
              <For each={debugTabs}>
                {(tab) => (
                  <button
                    onClick={() => setActiveTab(tab)}
                    classList={{
                      "px-3 py-1.5 text-xs rounded transition-colors": true,
                      "bg-[#B2FF22]/20 text-[#B2FF22]": activeTab() === tab,
                      "text-white/60 hover:bg-white/5": activeTab() !== tab,
                    }}
                  >
                    {tab}
                  </button>
                )}
              </For>
            </div>

            <div class="flex-1 overflow-auto p-2">
              <Show when={activeTab() === "Variables"}>
                <div class="space-y-1">
                  <For each={variables}>
                    {(v) => (
                      <div class="flex items-center gap-2 py-1 px-2 rounded hover:bg-white/5">
                        <span class="text-[#B2FF22] text-xs font-mono">{v.name}</span>
                        <span class="text-white/40 text-xs">=</span>
                        <code class="text-[#FFB7FA] text-xs font-mono">{v.value}</code>
                        <span class="ml-auto text-white/30 text-xs">{v.type}</span>
                      </div>
                    )}
                  </For>
                </div>
              </Show>

              <Show when={activeTab() === "Call Stack"}>
                <div class="space-y-1">
                  <For each={callStack}>
                    {(frame, idx) => (
                      <div class="flex items-center gap-2 py-1 px-2 rounded hover:bg-white/5 cursor-pointer">
                        <span class="text-white/40 text-xs w-6">{idx() + 1}</span>
                        <span class="text-[#B2FF22] text-xs font-mono">{frame.name}</span>
                        <span class="text-white/40 text-xs flex-1 truncate">{frame.file}:{frame.line}</span>
                      </div>
                    )}
                  </For>
                </div>
              </Show>

              <Show when={activeTab() === "Breakpoints"}>
                <div class="space-y-1">
                  <For each={breakpoints}>
                    {(bp) => (
                      <div class="flex items-center gap-2 py-1 px-2 rounded hover:bg-white/5">
                        <input
                          type="checkbox"
                          checked={bp.enabled}
                          class="w-3 h-3 accent-[#B2FF22]"
                        />
                        <span class="text-white/60 text-xs flex-1 truncate">{bp.file}:{bp.line}</span>
                        <span class={bp.enabled ? "text-[#B2FF22] text-xs" : "text-white/30 text-xs"}>●</span>
                      </div>
                    )}
                  </For>
                </div>
              </Show>

              <Show when={activeTab() === "Watch"}>
                <div class="flex flex-col items-center justify-center h-32">
                  <p class="text-white/40 text-sm">No watch expressions</p>
                  <button class="mt-2 text-[#B2FF22] text-xs hover:underline">Add expression</button>
                </div>
              </Show>
            </div>
          </div>
        </Show>
      </FigmaPanelContent>

      <FigmaPanelFooter
        variant={variant() === "default" ? "default" : "active"}
        rightContent={footerActions()}
      />
    </FigmaPanel>
  );
}

export default RunDebugPanel;
