import { useMemo, useState } from 'react';
import { Check, Copy, Download } from 'lucide-react';
import { CRATE_SPECS } from '../data/crates';
import { CodeViewer } from './CodeViewer';

interface GeneratorViewProps {
  scaffoldSource: string;
  onDownloadScaffold: () => void;
}

export function GeneratorView({ scaffoldSource, onDownloadScaffold }: GeneratorViewProps) {
  const [outDir, setOutDir] = useState('./antigravity-standalone');
  const [dryRun, setDryRun] = useState(false);
  const [force, setForce] = useState(false);
  const [manifest, setManifest] = useState(true);
  const [crateFilter, setCrateFilter] = useState('');
  const [copiedCmd, setCopiedCmd] = useState(false);

  const builtCommand = useMemo(() => {
    const parts = ['./scaffold_antigravity'];
    if (outDir.trim()) {
      parts.push(`--out ${outDir.trim()}`);
    }
    if (crateFilter) {
      parts.push(`--crate ${crateFilter}`);
    }
    if (dryRun) {
      parts.push('--dry-run');
    }
    if (force) {
      parts.push('--force');
    }
    if (manifest) {
      parts.push('--manifest');
    }
    return `rustc --edition 2024 scaffold_antigravity.rs -o scaffold_antigravity && ${parts.join(' ')}`;
  }, [outDir, crateFilter, dryRun, force, manifest]);

  const handleCopyCommand = async () => {
    try {
      await navigator.clipboard.writeText(builtCommand);
      setCopiedCmd(true);
      window.setTimeout(() => setCopiedCmd(false), 1800);
    } catch {
      setCopiedCmd(false);
    }
  };

  return (
    <div className="space-y-8">
      <div className="flex flex-col sm:flex-row sm:items-end sm:justify-between gap-4">
        <div className="space-y-1.5">
          <h1 className="text-2xl font-semibold tracking-tight text-slate-900 dark:text-slate-100">
            Phase 0 Scaffold Generator
          </h1>
          <p className="text-sm text-slate-600 dark:text-slate-300 max-w-[68ch]">
            Configure CLI flags below, download the standalone Rust 2024 source file, and run it
            with <span className="font-mono text-[12.5px]">rustc</span> to generate all 12 crates
            and 1,800 verified source files locally.
          </p>
        </div>

        <button
          type="button"
          onClick={onDownloadScaffold}
          className="inline-flex items-center gap-2 rounded-md bg-orange-600 px-4 py-2 text-sm font-medium text-white hover:bg-orange-500 transition-colors whitespace-nowrap shrink-0 cursor-pointer self-start"
        >
          <Download className="h-4 w-4" aria-hidden="true" />
          <span>Download scaffold_antigravity.rs</span>
        </button>
      </div>

      <section className="border border-slate-200 dark:border-slate-800 rounded-lg bg-white dark:bg-slate-900 p-5 space-y-5">
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4">
          <label className="block space-y-1.5 md:col-span-2">
            <span className="text-xs font-medium text-slate-700 dark:text-slate-300">
              Output Directory (--out)
            </span>
            <input
              type="text"
              value={outDir}
              onChange={(e) => setOutDir(e.target.value)}
              className="w-full rounded-md border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-950 px-3 py-2 text-xs font-mono text-slate-900 dark:text-slate-100 focus:outline-none focus:ring-2 focus:ring-orange-600"
            />
          </label>

          <label className="block space-y-1.5 md:col-span-2">
            <span className="text-xs font-medium text-slate-700 dark:text-slate-300">
              Optional Crate Filter (--crate)
            </span>
            <select
              value={crateFilter}
              onChange={(e) => setCrateFilter(e.target.value)}
              className="w-full rounded-md border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-950 px-3 py-2 text-xs font-mono text-slate-900 dark:text-slate-100 focus:outline-none focus:ring-2 focus:ring-orange-600"
            >
              <option value="">All 12 crates (1,800 files)</option>
              {CRATE_SPECS.map((c) => (
                <option key={c.name} value={c.name}>
                  {c.name} ({c.targetFiles} files)
                </option>
              ))}
            </select>
          </label>
        </div>

        <div className="flex flex-wrap items-center gap-6 pt-1 text-sm text-slate-700 dark:text-slate-300">
          <label className="inline-flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={dryRun}
              onChange={(e) => setDryRun(e.target.checked)}
              className="h-4 w-4 rounded border-slate-300 text-orange-600 focus:ring-orange-600"
            />
            <span className="font-mono text-xs">--dry-run</span>
          </label>

          <label className="inline-flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={force}
              onChange={(e) => setForce(e.target.checked)}
              className="h-4 w-4 rounded border-slate-300 text-orange-600 focus:ring-orange-600"
            />
            <span className="font-mono text-xs">--force</span>
          </label>

          <label className="inline-flex items-center gap-2 cursor-pointer">
            <input
              type="checkbox"
              checked={manifest}
              onChange={(e) => setManifest(e.target.checked)}
              className="h-4 w-4 rounded border-slate-300 text-orange-600 focus:ring-orange-600"
            />
            <span className="font-mono text-xs">--manifest</span>
          </label>
        </div>

        <div className="flex items-center gap-3 rounded-md border border-slate-200 dark:border-slate-800 bg-slate-50 dark:bg-slate-950 px-4 py-3">
          <code className="flex-1 text-xs font-mono text-slate-800 dark:text-slate-200 overflow-x-auto whitespace-nowrap">
            {builtCommand}
          </code>
          <button
            type="button"
            onClick={handleCopyCommand}
            className="inline-flex items-center gap-1.5 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 px-3 py-1.5 text-xs font-medium text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-700 transition-colors shrink-0 cursor-pointer"
          >
            {copiedCmd ? (
              <>
                <Check className="h-3.5 w-3.5 text-emerald-600 dark:text-emerald-400" aria-hidden="true" />
                <span>Copied</span>
              </>
            ) : (
              <>
                <Copy className="h-3.5 w-3.5" aria-hidden="true" />
                <span>Copy</span>
              </>
            )}
          </button>
        </div>
      </section>

      <CodeViewer
        title="scaffold_antigravity.rs"
        subtitle="Rust 2024 · std-only"
        code={scaffoldSource}
        downloadName="scaffold_antigravity.rs"
        maxHeightClass="max-h-[640px]"
      />
    </div>
  );
}
