import { useMemo, useState } from 'react';
import { ChevronDown, ChevronRight, FileCode2, Folder, FolderOpen, Search, X } from 'lucide-react';
import {
  CRATE_SPECS,
  buildAllVirtualFiles,
  countCrateFiles,
  renderVirtualFileContent,
  type VirtualFileEntry,
} from '../data/crates';
import {
  IMPLEMENTED_FILES,
  getImplementedSliceLabel,
  isImplementedFile,
} from '../data/implementedFiles';
import { CodeViewer } from './CodeViewer';

interface WorkspaceTreeViewProps {
  initialCrate: string;
}

export function WorkspaceTreeView({ initialCrate }: WorkspaceTreeViewProps) {
  const allFiles = useMemo(() => buildAllVirtualFiles(), []);
  const [selectedCrate, setSelectedCrate] = useState<string>(initialCrate);
  const [expandedModules, setExpandedModules] = useState<Record<string, boolean>>({});
  const [searchQuery, setSearchQuery] = useState('');
  const [selectedPath, setSelectedPath] = useState<string>(
    `crates/${initialCrate}/src/lib.rs`,
  );

  const activeSpec = CRATE_SPECS.find((c) => c.name === selectedCrate) ?? CRATE_SPECS[0];

  const searchResults = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    if (!q) return [];
    return allFiles.filter((f) => f.path.toLowerCase().includes(q)).slice(0, 80);
  }, [allFiles, searchQuery]);

  const selectedEntry: VirtualFileEntry = useMemo(() => {
    return (
      allFiles.find((f) => f.path === selectedPath) ?? {
        path: `crates/${activeSpec.name}/src/lib.rs`,
        crateName: activeSpec.name,
        moduleName: null,
        kind: 'lib',
        fileName: 'lib.rs',
      }
    );
  }, [allFiles, selectedPath, activeSpec.name]);

  const implemented = isImplementedFile(selectedEntry.path);
  const fileCode = useMemo(
    () =>
      implemented
        ? IMPLEMENTED_FILES[selectedEntry.path]
        : renderVirtualFileContent(selectedEntry),
    [selectedEntry, implemented],
  );

  const toggleModule = (modName: string) => {
    const key = `${activeSpec.name}::${modName}`;
    setExpandedModules((prev) => ({ ...prev, [key]: !prev[key] }));
  };

  const handleSelectCrate = (name: string) => {
    setSelectedCrate(name);
    setSearchQuery('');
    setSelectedPath(`crates/${name}/src/lib.rs`);
  };

  return (
    <div className="grid grid-cols-1 lg:grid-cols-12 gap-6 items-start">
      <aside className="lg:col-span-3 border border-slate-200 dark:border-slate-800 rounded-lg bg-white dark:bg-slate-900 overflow-hidden">
        <div className="border-b border-slate-200 dark:border-slate-800 p-3">
          <div className="relative">
            <Search
              className="pointer-events-none absolute left-2.5 top-2.5 h-3.5 w-3.5 text-slate-400"
              aria-hidden="true"
            />
            <input
              type="text"
              value={searchQuery}
              onChange={(e) => setSearchQuery(e.target.value)}
              placeholder="Search 1,800 files..."
              aria-label="Search workspace files"
              className="w-full rounded-md border border-slate-200 dark:border-slate-700 bg-slate-50 dark:bg-slate-950 pl-8 pr-7 py-1.5 text-xs font-mono text-slate-900 dark:text-slate-100 placeholder:text-slate-400 focus:outline-none focus:ring-2 focus:ring-orange-600"
            />
            {searchQuery && (
              <button
                type="button"
                onClick={() => setSearchQuery('')}
                aria-label="Clear search"
                className="absolute right-2 top-2 text-slate-400 hover:text-slate-600 dark:hover:text-slate-200 cursor-pointer"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            )}
          </div>
        </div>

        {searchQuery.trim() ? (
          <div className="max-h-[620px] overflow-y-auto py-2">
            <div className="px-3 pb-1.5 text-[11px] font-medium text-slate-500 dark:text-slate-400 tabular-nums">
              {searchResults.length} match{searchResults.length === 1 ? '' : 'es'}
              {searchResults.length === 80 ? ' (showing first 80)' : ''}
            </div>
            {searchResults.length === 0 ? (
              <div className="px-3 py-6 text-center text-xs text-slate-500 dark:text-slate-400">
                No files match &ldquo;{searchQuery}&rdquo;.
              </div>
            ) : (
              <ul>
                {searchResults.map((entry) => {
                  const active = entry.path === selectedEntry.path;
                  return (
                    <li key={entry.path}>
                      <button
                        type="button"
                        onClick={() => {
                          if (entry.crateName !== 'workspace') {
                            setSelectedCrate(entry.crateName);
                          }
                          setSelectedPath(entry.path);
                        }}
                        className={`w-full text-left px-3 py-1.5 text-[11.5px] font-mono truncate cursor-pointer transition-colors ${
                          active
                            ? 'bg-orange-50 text-orange-800 dark:bg-orange-950/60 dark:text-orange-200 font-medium'
                            : 'text-slate-600 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800'
                        }`}
                      >
                        {entry.path}
                      </button>
                    </li>
                  );
                })}
              </ul>
            )}
          </div>
        ) : (
          <div className="max-h-[620px] overflow-y-auto py-1.5">
            <button
              type="button"
              onClick={() => setSelectedPath('Cargo.toml')}
              className={`flex w-full items-center gap-2 px-3 py-1.5 text-xs font-mono cursor-pointer transition-colors ${
                selectedEntry.path === 'Cargo.toml'
                  ? 'bg-orange-50 text-orange-800 dark:bg-orange-950/60 dark:text-orange-200 font-medium'
                  : 'text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800'
              }`}
            >
              <FileCode2 className="h-3.5 w-3.5 shrink-0 text-slate-400" aria-hidden="true" />
              <span className="truncate">Cargo.toml</span>
              <span className="ml-auto text-[11px] text-slate-400 font-sans">workspace</span>
            </button>

            <div className="mt-1 border-t border-slate-100 dark:border-slate-800 pt-1.5">
              {CRATE_SPECS.map((spec) => {
                const isSelectedCrate = spec.name === activeSpec.name;
                return (
                  <div key={spec.name}>
                    <button
                      type="button"
                      onClick={() => handleSelectCrate(spec.name)}
                      className={`flex w-full items-center gap-2 px-3 py-1.5 text-xs font-mono cursor-pointer transition-colors ${
                        isSelectedCrate
                          ? 'text-slate-900 dark:text-slate-100 bg-slate-50 dark:bg-slate-800/70 font-medium'
                          : 'text-slate-600 dark:text-slate-400 hover:bg-slate-50 dark:hover:bg-slate-800/40'
                      }`}
                    >
                      {isSelectedCrate ? (
                        <ChevronDown className="h-3.5 w-3.5 shrink-0 text-slate-400" aria-hidden="true" />
                      ) : (
                        <ChevronRight className="h-3.5 w-3.5 shrink-0 text-slate-400" aria-hidden="true" />
                      )}
                      <span className="truncate">{spec.name}</span>
                      <span className="ml-auto text-[11px] text-slate-400 tabular-nums">
                        {countCrateFiles(spec)}
                      </span>
                    </button>

                    {isSelectedCrate && (
                      <div className="pl-5 py-1 space-y-0.5">
                        {[`crates/${spec.name}/Cargo.toml`, `crates/${spec.name}/src/lib.rs`, `crates/${spec.name}/src/error.rs`].map(
                          (path) => {
                            const label = path.split('/').pop() ?? path;
                            const active = selectedEntry.path === path;
                            return (
                              <button
                                key={path}
                                type="button"
                                onClick={() => setSelectedPath(path)}
                                className={`flex w-full items-center gap-2 px-2.5 py-1 text-[11.5px] font-mono rounded-sm cursor-pointer transition-colors ${
                                  active
                                    ? 'bg-orange-50 text-orange-800 dark:bg-orange-950/60 dark:text-orange-200 font-medium'
                                    : 'text-slate-600 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800'
                                }`}
                              >
                                <FileCode2 className="h-3.5 w-3.5 shrink-0 text-slate-400" aria-hidden="true" />
                                <span className="truncate">{label}</span>
                              </button>
                            );
                          },
                        )}

                        {spec.modules.map((mod) => {
                          const key = `${spec.name}::${mod.name}`;
                          const open = Boolean(expandedModules[key]);
                          const modPath = `crates/${spec.name}/src/${mod.name}/mod.rs`;
                          return (
                            <div key={mod.name}>
                              <button
                                type="button"
                                onClick={() => {
                                  toggleModule(mod.name);
                                  setSelectedPath(modPath);
                                }}
                                className={`flex w-full items-center gap-1.5 px-2.5 py-1 text-[11.5px] font-mono rounded-sm cursor-pointer transition-colors ${
                                  selectedEntry.path === modPath
                                    ? 'bg-orange-50 text-orange-800 dark:bg-orange-950/60 dark:text-orange-200 font-medium'
                                    : 'text-slate-600 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-800'
                                }`}
                              >
                                {open ? (
                                  <FolderOpen className="h-3.5 w-3.5 shrink-0 text-slate-400" aria-hidden="true" />
                                ) : (
                                  <Folder className="h-3.5 w-3.5 shrink-0 text-slate-400" aria-hidden="true" />
                                )}
                                <span className="truncate">{mod.name}/</span>
                                <span className="ml-auto text-[10.5px] text-slate-400 tabular-nums">
                                  {mod.leaves.length + 1}
                                </span>
                              </button>

                              {open && (
                                <div className="pl-5 space-y-0.5 py-0.5">
                                  <button
                                    type="button"
                                    onClick={() => setSelectedPath(modPath)}
                                    className={`flex w-full items-center gap-1.5 px-2 py-0.5 text-[11px] font-mono rounded-sm cursor-pointer ${
                                      selectedEntry.path === modPath
                                        ? 'bg-orange-50 text-orange-800 dark:bg-orange-950/60 dark:text-orange-200 font-medium'
                                        : 'text-slate-500 dark:text-slate-400 hover:text-slate-900 dark:hover:text-slate-100'
                                    }`}
                                  >
                                    <span>mod.rs</span>
                                  </button>
                                  {mod.leaves.map((leaf) => {
                                    const leafPath = `crates/${spec.name}/src/${mod.name}/${leaf}.rs`;
                                    const active = selectedEntry.path === leafPath;
                                    return (
                                      <button
                                        key={leafPath}
                                        type="button"
                                        onClick={() => setSelectedPath(leafPath)}
                                        className={`flex w-full items-center gap-1.5 px-2 py-0.5 text-[11px] font-mono rounded-sm truncate cursor-pointer ${
                                          active
                                            ? 'bg-orange-50 text-orange-800 dark:bg-orange-950/60 dark:text-orange-200 font-medium'
                                            : 'text-slate-500 dark:text-slate-400 hover:text-slate-900 dark:hover:text-slate-100'
                                        }`}
                                      >
                                        <span className="truncate">{leaf}.rs</span>
                                      </button>
                                    );
                                  })}
                                </div>
                              )}
                            </div>
                          );
                        })}
                      </div>
                    )}
                  </div>
                );
              })}
            </div>
          </div>
        )}
      </aside>

      <div className="lg:col-span-9 space-y-5 min-w-0">
        <div className="flex flex-col sm:flex-row sm:items-end sm:justify-between gap-3 border-b border-slate-200 dark:border-slate-800 pb-4">
          <div className="space-y-1 min-w-0">
            <div className="flex items-center gap-2 text-xs text-slate-500 dark:text-slate-400">
              <span>{activeSpec.layer} layer</span>
              <span aria-hidden="true">·</span>
              <span className="tabular-nums">{activeSpec.modules.length} modules</span>
              <span aria-hidden="true">·</span>
              <span className="tabular-nums">{countCrateFiles(activeSpec)} Rust files</span>
            </div>
            <h2 className="text-xl font-semibold font-mono text-slate-900 dark:text-slate-100">
              {activeSpec.name}
            </h2>
            <p className="text-sm text-slate-600 dark:text-slate-300 max-w-[70ch]">
              {activeSpec.description}
            </p>
          </div>
        </div>

        <CodeViewer
          title={selectedEntry.path}
          subtitle={
            getImplementedSliceLabel(selectedEntry.path) ??
            (selectedEntry.kind === 'source'
              ? 'scaffolded module'
              : selectedEntry.kind.replace('_', ' '))
          }
          code={fileCode}
          downloadName={selectedEntry.fileName}
          maxHeightClass="max-h-[580px]"
        />
      </div>
    </div>
  );
}
