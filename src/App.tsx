import { useEffect, useMemo, useState } from 'react';
import { Moon, Sun } from 'lucide-react';
import { TopBar, type ActiveTab } from './components/TopBar';
import { OverviewView } from './components/OverviewView';
import { WorkspaceTreeView } from './components/WorkspaceTreeView';
import { GeneratorView } from './components/GeneratorView';
import { PhasesView } from './components/PhasesView';
import { TOTAL_RUST_FILES } from './data/crates';
import { generateScaffoldRustSource } from './data/scaffoldRust';

export default function App() {
  const [activeTab, setActiveTab] = useState<ActiveTab>('overview');
  const [focusedCrate, setFocusedCrate] = useState<string>('llm_router');
  const [darkMode, setDarkMode] = useState<boolean>(false);

  const scaffoldSource = useMemo(() => generateScaffoldRustSource(), []);

  useEffect(() => {
    const root = document.documentElement;
    if (darkMode) {
      root.classList.add('dark');
    } else {
      root.classList.remove('dark');
    }
  }, [darkMode]);

  const handleDownloadScaffold = () => {
    const blob = new Blob([scaffoldSource], { type: 'text/x-rust;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = 'scaffold_antigravity.rs';
    document.body.appendChild(link);
    link.click();
    link.remove();
    URL.revokeObjectURL(url);
  };

  const handleOpenCrate = (crateName: string) => {
    setFocusedCrate(crateName);
    setActiveTab('tree');
  };

  return (
    <div className="min-h-screen flex flex-col bg-slate-50 text-slate-900 dark:bg-slate-950 dark:text-slate-100 transition-colors">
      <TopBar
        activeTab={activeTab}
        onSelectTab={setActiveTab}
        onDownloadScaffold={handleDownloadScaffold}
      />

      {/* Mobile navigation strip below sticky header */}
      <nav
        className="md:hidden flex items-center gap-1 overflow-x-auto border-b border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-950 px-4 py-2"
        aria-label="Mobile navigation"
      >
        {(
          [
            { id: 'overview', label: 'Overview' },
            { id: 'tree', label: 'Tree' },
            { id: 'generator', label: 'Generator' },
            { id: 'phases', label: 'Phases' },
          ] as Array<{ id: ActiveTab; label: string }>
        ).map((item) => (
          <button
            key={item.id}
            type="button"
            onClick={() => setActiveTab(item.id)}
            className={`px-3 py-1.5 text-xs font-medium rounded-md whitespace-nowrap shrink-0 ${
              activeTab === item.id
                ? 'bg-slate-900 text-white dark:bg-orange-600'
                : 'text-slate-600 dark:text-slate-400'
            }`}
          >
            {item.label}
          </button>
        ))}
      </nav>

      <main className="flex-1 mx-auto w-full max-w-[1440px] px-6 py-8">
        {activeTab === 'overview' && (
          <OverviewView
            onOpenCrate={handleOpenCrate}
            onOpenGenerator={() => setActiveTab('generator')}
          />
        )}
        {activeTab === 'tree' && (
          <WorkspaceTreeView key={focusedCrate} initialCrate={focusedCrate} />
        )}
        {activeTab === 'generator' && (
          <GeneratorView
            scaffoldSource={scaffoldSource}
            onDownloadScaffold={handleDownloadScaffold}
          />
        )}
        {activeTab === 'phases' && <PhasesView />}
      </main>

      <footer className="border-t border-slate-200 dark:border-slate-800 bg-white dark:bg-slate-950">
        <div className="mx-auto flex max-w-[1440px] items-center justify-between gap-4 px-6 py-4 text-xs text-slate-500 dark:text-slate-400">
          <div className="tabular-nums">
            Antigravity Standalone · 12 crates · {TOTAL_RUST_FILES.toLocaleString()} Rust 2024 source files
          </div>

          <button
            type="button"
            onClick={() => setDarkMode((prev) => !prev)}
            className="inline-flex items-center gap-1.5 rounded-md border border-slate-200 dark:border-slate-800 px-2.5 py-1.5 text-xs font-medium text-slate-700 dark:text-slate-300 hover:bg-slate-50 dark:hover:bg-slate-900 transition-colors cursor-pointer whitespace-nowrap shrink-0"
          >
            {darkMode ? (
              <>
                <Sun className="h-3.5 w-3.5" aria-hidden="true" />
                <span>Light theme</span>
              </>
            ) : (
              <>
                <Moon className="h-3.5 w-3.5" aria-hidden="true" />
                <span>Dark theme</span>
              </>
            )}
          </button>
        </div>
      </footer>
    </div>
  );
}
