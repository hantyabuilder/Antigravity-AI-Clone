import { useState } from 'react';
import { ArrowRight, Check, Copy } from 'lucide-react';
import {
  CRATE_SPECS,
  TOTAL_LEAF_FILES,
  TOTAL_MOD_FILES,
  TOTAL_RUST_FILES,
  WORKSPACE_DEPENDENCIES,
  countCrateFiles,
  type CrateSpec,
} from '../data/crates';

interface OverviewViewProps {
  onOpenCrate: (crateName: string) => void;
  onOpenGenerator: () => void;
}

const LAYERS: Array<'All' | CrateSpec['layer']> = [
  'All',
  'Foundation',
  'Intelligence',
  'Runtime',
  'Interface',
];

const GRAPH_NODES: Array<{ id: string; x: number; y: number; layer: CrateSpec['layer'] }> = [
  // Layer 0: Foundation (y=290)
  { id: 'editor_core', x: 110, y: 290, layer: 'Foundation' },
  { id: 'security_sandbox', x: 320, y: 290, layer: 'Foundation' },
  { id: 'git_vcs_engine', x: 530, y: 290, layer: 'Foundation' },
  { id: 'telemetry_replay', x: 740, y: 290, layer: 'Foundation' },
  // Layer 1: Intelligence (y=195)
  { id: 'codebase_intelligence', x: 110, y: 195, layer: 'Intelligence' },
  { id: 'lsp_client', x: 320, y: 195, layer: 'Intelligence' },
  { id: 'mcp_ecosystem', x: 530, y: 195, layer: 'Intelligence' },
  { id: 'llm_router', x: 740, y: 195, layer: 'Intelligence' },
  // Layer 2: Runtime (y=105)
  { id: 'browser_subagent', x: 185, y: 105, layer: 'Runtime' },
  { id: 'terminal_pty', x: 425, y: 105, layer: 'Runtime' },
  { id: 'agent_orchestrator', x: 665, y: 105, layer: 'Runtime' },
  // Layer 3: Interface (y=32)
  { id: 'gpui_shell', x: 425, y: 32, layer: 'Interface' },
];

export function OverviewView({ onOpenCrate, onOpenGenerator }: OverviewViewProps) {
  const [layerFilter, setLayerFilter] = useState<'All' | CrateSpec['layer']>('All');
  const [selectedNode, setSelectedNode] = useState<string>('agent_orchestrator');
  const [copiedCmd, setCopiedCmd] = useState(false);

  const quickCommand =
    'rustc --edition 2024 scaffold_antigravity.rs -o scaffold_antigravity && ./scaffold_antigravity --out ./antigravity-standalone --manifest';

  const filteredCrates =
    layerFilter === 'All'
      ? CRATE_SPECS
      : CRATE_SPECS.filter((c) => c.layer === layerFilter);

  const nodeMap = new Map(GRAPH_NODES.map((n) => [n.id, n]));

  const handleCopyCommand = async () => {
    try {
      await navigator.clipboard.writeText(quickCommand);
      setCopiedCmd(true);
      window.setTimeout(() => setCopiedCmd(false), 1800);
    } catch {
      setCopiedCmd(false);
    }
  };

  return (
    <div className="space-y-10">
      <section className="grid grid-cols-1 lg:grid-cols-12 gap-8 items-start">
        <div className="lg:col-span-7 space-y-5">
          <div className="space-y-2.5">
            <p className="text-xs font-medium text-orange-700 dark:text-orange-400">
              Phase 0 · Pure-Rust Cargo Workspace Scaffold
            </p>
            <h1 className="text-3xl sm:text-4xl font-semibold tracking-tight text-slate-900 dark:text-slate-100 leading-[1.15]">
              Antigravity Standalone Architecture &amp; Generator
            </h1>
          </div>
          <p className="text-base text-slate-600 dark:text-slate-300 leading-relaxed max-w-[65ch]">
            A standalone, zero-dependency Rust 2024 scaffold program that materializes all 12 domain
            crates, Cargo manifests, module hierarchies, and {TOTAL_RUST_FILES.toLocaleString()}{' '}
            compilable source files without Electron, VS Code, or Node.js runtime dependencies.
          </p>

          <div className="flex flex-wrap items-center gap-3 pt-1">
            <button
              type="button"
              onClick={onOpenGenerator}
              className="inline-flex items-center gap-2 rounded-md bg-orange-600 px-4 py-2 text-sm font-medium text-white hover:bg-orange-500 transition-colors cursor-pointer whitespace-nowrap shrink-0 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600 focus-visible:ring-offset-2 dark:focus-visible:ring-offset-slate-950"
            >
              <span>Inspect scaffold_antigravity.rs</span>
              <ArrowRight className="h-4 w-4" aria-hidden="true" />
            </button>
            <button
              type="button"
              onClick={() => onOpenCrate('editor_core')}
              className="inline-flex items-center gap-2 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-900 px-4 py-2 text-sm font-medium text-slate-700 dark:text-slate-200 hover:bg-slate-50 dark:hover:bg-slate-800 transition-colors cursor-pointer whitespace-nowrap shrink-0 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600"
            >
              <span>Browse 1,800 files</span>
            </button>
          </div>
        </div>

        <div className="lg:col-span-5 border border-slate-200 dark:border-slate-800 rounded-lg bg-white dark:bg-slate-900 p-5 space-y-4">
          <div className="flex items-center justify-between gap-2">
            <h2 className="text-sm font-semibold text-slate-900 dark:text-slate-100">
              Compile &amp; Run Locally
            </h2>
            <button
              type="button"
              onClick={handleCopyCommand}
              className="inline-flex items-center gap-1.5 text-xs font-medium text-slate-600 dark:text-slate-300 hover:text-slate-900 dark:hover:text-white cursor-pointer whitespace-nowrap shrink-0"
            >
              {copiedCmd ? (
                <>
                  <Check className="h-3.5 w-3.5 text-emerald-600 dark:text-emerald-400" aria-hidden="true" />
                  <span>Copied</span>
                </>
              ) : (
                <>
                  <Copy className="h-3.5 w-3.5" aria-hidden="true" />
                  <span>Copy command</span>
                </>
              )}
            </button>
          </div>
          <pre className="overflow-x-auto rounded-md border border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-slate-950 p-3.5 text-xs font-mono text-slate-800 dark:text-slate-200 leading-relaxed">
            <code>{quickCommand}</code>
          </pre>
          <p className="text-xs text-slate-500 dark:text-slate-400 leading-relaxed">
            Uses only the Rust standard library. Runs topology verification assertions before
            writing files to disk.
          </p>
        </div>
      </section>

      <section className="grid grid-cols-2 lg:grid-cols-4 border border-slate-200 dark:border-slate-800 rounded-lg bg-white dark:bg-slate-900 divide-y lg:divide-y-0 lg:divide-x divide-slate-200 dark:divide-slate-800">
        <div className="p-5">
          <div className="text-xs text-slate-500 dark:text-slate-400">Domain Crates</div>
          <div className="mt-1 text-2xl font-semibold text-slate-900 dark:text-slate-100 tabular-nums">
            {CRATE_SPECS.length}
          </div>
          <div className="mt-1 text-xs text-slate-500 dark:text-slate-400">
            Four architectural layers
          </div>
        </div>
        <div className="p-5">
          <div className="text-xs text-slate-500 dark:text-slate-400">Rust Source Files</div>
          <div className="mt-1 text-2xl font-semibold text-slate-900 dark:text-slate-100 tabular-nums">
            {TOTAL_RUST_FILES.toLocaleString()}
          </div>
          <div className="mt-1 text-xs text-slate-500 dark:text-slate-400 tabular-nums">
            {TOTAL_MOD_FILES} mod.rs · {TOTAL_LEAF_FILES.toLocaleString()} leaf modules
          </div>
        </div>
        <div className="p-5">
          <div className="text-xs text-slate-500 dark:text-slate-400">Rust Edition</div>
          <div className="mt-1 text-2xl font-semibold text-slate-900 dark:text-slate-100 tabular-nums">
            2024
          </div>
          <div className="mt-1 text-xs text-slate-500 dark:text-slate-400">
            Cargo resolver v3 · MSRV 1.85
          </div>
        </div>
        <div className="p-5">
          <div className="text-xs text-slate-500 dark:text-slate-400">External JS Runtime</div>
          <div className="mt-1 text-2xl font-semibold text-slate-900 dark:text-slate-100 tabular-nums">
            0
          </div>
          <div className="mt-1 text-xs text-slate-500 dark:text-slate-400">
            No Electron or Node.js required
          </div>
        </div>
      </section>

      <section className="space-y-4">
        <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4">
          <div>
            <h2 className="text-lg font-semibold text-slate-900 dark:text-slate-100">
              12-Crate Workspace Inventory
            </h2>
            <p className="text-sm text-slate-500 dark:text-slate-400">
              Select any crate row to inspect its module tree and generated Rust source files.
            </p>
          </div>

          <div
            className="inline-flex items-center gap-1 rounded-md bg-slate-100 dark:bg-slate-800 p-1 self-start"
            role="tablist"
            aria-label="Filter crates by layer"
          >
            {LAYERS.map((layer) => {
              const active = layerFilter === layer;
              return (
                <button
                  key={layer}
                  type="button"
                  role="tab"
                  aria-selected={active}
                  onClick={() => setLayerFilter(layer)}
                  className={`px-3 py-1.5 text-xs font-medium rounded-sm transition-colors whitespace-nowrap shrink-0 cursor-pointer ${
                    active
                      ? 'bg-white dark:bg-slate-950 text-slate-900 dark:text-slate-100 shadow-xs'
                      : 'text-slate-600 dark:text-slate-400 hover:text-slate-900 dark:hover:text-slate-200'
                  }`}
                >
                  {layer}
                </button>
              );
            })}
          </div>
        </div>

        <div className="border border-slate-200 dark:border-slate-800 rounded-lg bg-white dark:bg-slate-900 overflow-x-auto">
          <table className="w-full text-left border-collapse min-w-[760px]">
            <thead>
              <tr className="border-b border-slate-200 dark:border-slate-800 text-xs font-medium text-slate-500 dark:text-slate-400">
                <th className="py-3 pl-5 pr-4">Crate</th>
                <th className="py-3 px-4">Layer</th>
                <th className="py-3 px-4">Primary Responsibility</th>
                <th className="py-3 px-4 text-right">Modules</th>
                <th className="py-3 pl-4 pr-5 text-right">Source Files</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-slate-100 dark:divide-slate-800/80 text-sm">
              {filteredCrates.map((spec) => {
                const count = countCrateFiles(spec);
                return (
                  <tr
                    key={spec.name}
                    onClick={() => onOpenCrate(spec.name)}
                    className="group hover:bg-slate-50 dark:hover:bg-slate-800/50 cursor-pointer transition-colors"
                  >
                    <td className="py-3 pl-5 pr-4 font-mono text-[13px] font-medium text-slate-900 dark:text-slate-100 group-hover:text-orange-700 dark:group-hover:text-orange-400 whitespace-nowrap">
                      {spec.name}
                    </td>
                    <td className="py-3 px-4 text-xs text-slate-500 dark:text-slate-400 whitespace-nowrap">
                      {spec.layer}
                    </td>
                    <td className="py-3 px-4 text-[13px] text-slate-600 dark:text-slate-300 max-w-md truncate">
                      {spec.description}
                    </td>
                    <td className="py-3 px-4 text-right font-mono text-[13px] text-slate-600 dark:text-slate-300 tabular-nums">
                      {spec.modules.length}
                    </td>
                    <td className="py-3 pl-4 pr-5 text-right font-mono text-[13px] font-medium text-slate-900 dark:text-slate-100 tabular-nums">
                      {count}
                    </td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      </section>

      <section className="space-y-4">
        <div className="flex flex-col sm:flex-row sm:items-center sm:justify-between gap-2">
          <div>
            <h2 className="text-lg font-semibold text-slate-900 dark:text-slate-100">
              Internal Crate Dependency Graph
            </h2>
            <p className="text-sm text-slate-500 dark:text-slate-400">
              Click any crate node to highlight its direct internal dependency edges.
            </p>
          </div>
          <div className="text-xs text-slate-500 dark:text-slate-400 font-mono">
            Focused: <span className="text-slate-900 dark:text-slate-100 font-medium">{selectedNode}</span>
          </div>
        </div>

        <div className="border border-slate-200 dark:border-slate-800 rounded-lg bg-white dark:bg-slate-900 p-4 overflow-x-auto">
          <svg
            viewBox="0 0 850 330"
            className="w-full min-w-[680px] h-auto"
            role="img"
            aria-label="Internal workspace crate dependency graph"
          >
            <defs>
              <marker
                id="dep-arrow"
                viewBox="0 0 10 10"
                refX="8"
                refY="5"
                markerWidth="6"
                markerHeight="6"
                orient="auto-start-reverse"
              >
                <path d="M 0 1 L 10 5 L 0 9 z" className="fill-slate-300 dark:fill-slate-700" />
              </marker>
              <marker
                id="dep-arrow-active"
                viewBox="0 0 10 10"
                refX="8"
                refY="5"
                markerWidth="6"
                markerHeight="6"
                orient="auto-start-reverse"
              >
                <path d="M 0 1 L 10 5 L 0 9 z" className="fill-orange-600 dark:fill-orange-500" />
              </marker>
            </defs>

            {WORKSPACE_DEPENDENCIES.map((edge) => {
              const from = nodeMap.get(edge.from);
              const to = nodeMap.get(edge.to);
              if (!from || !to) return null;
              const isHighlighted = edge.from === selectedNode || edge.to === selectedNode;
              const y1 = from.y + 18;
              const y2 = to.y - 20;
              return (
                <line
                  key={`${edge.from}->${edge.to}`}
                  x1={from.x}
                  y1={y1}
                  x2={to.x}
                  y2={y2}
                  strokeWidth={isHighlighted ? 2 : 1}
                  className={
                    isHighlighted
                      ? 'stroke-orange-600 dark:stroke-orange-500'
                      : 'stroke-slate-200 dark:stroke-slate-800'
                  }
                  markerEnd={isHighlighted ? 'url(#dep-arrow-active)' : 'url(#dep-arrow)'}
                />
              );
            })}

            {GRAPH_NODES.map((node) => {
              const isSelected = node.id === selectedNode;
              const isConnected = WORKSPACE_DEPENDENCIES.some(
                (e) =>
                  (e.from === selectedNode && e.to === node.id) ||
                  (e.to === selectedNode && e.from === node.id),
              );
              const width = 166;
              const height = 34;
              return (
                <g
                  key={node.id}
                  transform={`translate(${node.x - width / 2}, ${node.y - height / 2})`}
                  onClick={() => setSelectedNode(node.id)}
                  className="cursor-pointer"
                >
                  <rect
                    width={width}
                    height={height}
                    rx={6}
                    strokeWidth={isSelected ? 1.5 : 1}
                    className={
                      isSelected
                        ? 'fill-orange-50 stroke-orange-600 dark:fill-orange-950/60 dark:stroke-orange-500'
                        : isConnected
                          ? 'fill-slate-50 stroke-slate-400 dark:fill-slate-800 dark:stroke-slate-500'
                          : 'fill-white stroke-slate-200 dark:fill-slate-900 dark:stroke-slate-700'
                    }
                  />
                  <text
                    x={width / 2}
                    y={height / 2 + 4}
                    textAnchor="middle"
                    className={`text-[11px] font-mono ${
                      isSelected
                        ? 'fill-orange-800 dark:fill-orange-200 font-semibold'
                        : 'fill-slate-700 dark:fill-slate-200 font-medium'
                    }`}
                  >
                    {node.id}
                  </text>
                </g>
              );
            })}
          </svg>
        </div>
      </section>
    </div>
  );
}
