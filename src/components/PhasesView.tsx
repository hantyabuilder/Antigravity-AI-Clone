import { IMPLEMENTATION_PHASES } from '../data/scaffoldRust';

export function PhasesView() {
  return (
    <div className="space-y-8">
      <div className="space-y-1.5">
        <h1 className="text-2xl font-semibold tracking-tight text-slate-900 dark:text-slate-100">
          Vertical Implementation Slices
        </h1>
        <p className="text-sm text-slate-600 dark:text-slate-300 max-w-[68ch]">
          After Phase 0 scaffolds the workspace and passes{' '}
          <span className="font-mono text-[12.5px]">cargo check --workspace</span>, each slice
          replaces module foundations with full production implementations.
        </p>
      </div>

      <div className="divide-y divide-slate-200 dark:divide-slate-800 border border-slate-200 dark:border-slate-800 rounded-lg bg-white dark:bg-slate-900 overflow-hidden">
        {IMPLEMENTATION_PHASES.map((phase) => {
          const isReady = phase.status === 'ready';
          return (
            <article key={phase.id} className="p-6 space-y-4">
              <div className="flex flex-col sm:flex-row sm:items-baseline sm:justify-between gap-2">
                <div className="space-y-1">
                  <div className="flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400">
                    <span className="font-medium text-slate-700 dark:text-slate-300">
                      {phase.label}
                    </span>
                    <span aria-hidden="true">·</span>
                    <span>{isReady ? 'Implemented' : 'Queued'}</span>
                    <span aria-hidden="true">·</span>
                    <span className="tabular-nums">{phase.fileCount} files</span>
                  </div>
                  <h2 className="text-lg font-semibold text-slate-900 dark:text-slate-100">
                    {phase.title}
                  </h2>
                </div>

                <div className="text-xs font-mono text-slate-500 dark:text-slate-400">
                  {phase.crates.join(' · ')}
                </div>
              </div>

              <p className="text-sm text-slate-600 dark:text-slate-300 max-w-[75ch] leading-relaxed">
                {phase.summary}
              </p>

              <div className="pt-1 space-y-1.5">
                <div className="text-xs font-medium text-slate-500 dark:text-slate-400">
                  Primary batch files
                </div>
                <ul className="grid grid-cols-1 md:grid-cols-2 gap-1.5">
                  {phase.nextFiles.map((file) => (
                    <li
                      key={file}
                      className="font-mono text-xs text-slate-700 dark:text-slate-300 bg-slate-50 dark:bg-slate-950 border border-slate-200/80 dark:border-slate-800 rounded-sm px-2.5 py-1.5 truncate"
                    >
                      {file}
                    </li>
                  ))}
                </ul>
              </div>
            </article>
          );
        })}
      </div>
    </div>
  );
}
