import { useState } from 'react';
import { Check, Copy, Download } from 'lucide-react';

interface CodeViewerProps {
  title: string;
  subtitle?: string;
  code: string;
  downloadName?: string;
  maxHeightClass?: string;
}

function classifyLineClass(line: string): string {
  const trimmed = line.trimStart();
  if (trimmed.startsWith('//') || trimmed.startsWith('#')) {
    return 'text-slate-500 dark:text-slate-400';
  }
  if (
    trimmed.startsWith('#[') ||
    trimmed.startsWith('use ') ||
    trimmed.startsWith('pub use ') ||
    trimmed.startsWith('[')
  ) {
    return 'text-sky-700 dark:text-sky-300';
  }
  if (
    trimmed.startsWith('pub struct ') ||
    trimmed.startsWith('struct ') ||
    trimmed.startsWith('pub enum ') ||
    trimmed.startsWith('enum ') ||
    trimmed.startsWith('impl ') ||
    trimmed.startsWith('impl<') ||
    trimmed.startsWith('pub fn ') ||
    trimmed.startsWith('fn ') ||
    trimmed.startsWith('pub mod ') ||
    trimmed.startsWith('pub const ') ||
    trimmed.startsWith('const ')
  ) {
    return 'text-orange-800 dark:text-orange-300';
  }
  return 'text-slate-800 dark:text-slate-200';
}

export function CodeViewer({
  title,
  subtitle,
  code,
  downloadName,
  maxHeightClass = 'max-h-[600px]',
}: CodeViewerProps) {
  const [copied, setCopied] = useState(false);
  const lines = code.split('\n');

  const handleCopy = async () => {
    try {
      await navigator.clipboard.writeText(code);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      setCopied(false);
    }
  };

  const handleDownload = () => {
    if (!downloadName) return;
    const blob = new Blob([code], { type: 'text/plain;charset=utf-8' });
    const url = URL.createObjectURL(blob);
    const link = document.createElement('a');
    link.href = url;
    link.download = downloadName;
    document.body.appendChild(link);
    link.click();
    link.remove();
    URL.revokeObjectURL(url);
  };

  return (
    <div className="flex flex-col border border-slate-200 dark:border-slate-800 rounded-lg bg-white dark:bg-slate-900 overflow-hidden">
      <div className="flex items-center justify-between gap-4 border-b border-slate-200 dark:border-slate-800 px-4 py-2.5 bg-slate-50/70 dark:bg-slate-900">
        <div className="min-w-0 flex items-center gap-2 text-xs">
          <span className="font-mono font-medium text-slate-900 dark:text-slate-100 truncate">
            {title}
          </span>
          {subtitle && (
            <>
              <span className="text-slate-300 dark:text-slate-700" aria-hidden="true">
                ·
              </span>
              <span className="text-slate-500 dark:text-slate-400 whitespace-nowrap shrink-0 tabular-nums">
                {subtitle}
              </span>
            </>
          )}
          <span className="text-slate-300 dark:text-slate-700" aria-hidden="true">
            ·
          </span>
          <span className="text-slate-500 dark:text-slate-400 whitespace-nowrap shrink-0 tabular-nums">
            {lines.length} lines
          </span>
        </div>

        <div className="flex items-center gap-2 shrink-0">
          <button
            type="button"
            onClick={handleCopy}
            className="inline-flex items-center gap-1.5 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 px-2.5 py-1 text-xs font-medium text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-700 transition-colors whitespace-nowrap shrink-0 cursor-pointer focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600"
          >
            {copied ? (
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

          {downloadName && (
            <button
              type="button"
              onClick={handleDownload}
              className="inline-flex items-center gap-1.5 rounded-md border border-slate-200 dark:border-slate-700 bg-white dark:bg-slate-800 px-2.5 py-1 text-xs font-medium text-slate-700 dark:text-slate-200 hover:bg-slate-100 dark:hover:bg-slate-700 transition-colors whitespace-nowrap shrink-0 cursor-pointer focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-orange-600"
            >
              <Download className="h-3.5 w-3.5" aria-hidden="true" />
              <span>Save</span>
            </button>
          )}
        </div>
      </div>

      <div className={`overflow-auto ${maxHeightClass}`}>
        <pre className="py-3 text-[12.5px] leading-[1.6] font-mono">
          <code>
            {lines.map((line, index) => (
              <div
                key={index}
                className="flex px-4 hover:bg-slate-50 dark:hover:bg-slate-800/60"
              >
                <span
                  className="select-none w-10 pr-4 text-right text-slate-400 dark:text-slate-600 tabular-nums shrink-0"
                  aria-hidden="true"
                >
                  {index + 1}
                </span>
                <span className={`whitespace-pre ${classifyLineClass(line)}`}>
                  {line.length > 0 ? line : ' '}
                </span>
              </div>
            ))}
          </code>
        </pre>
      </div>
    </div>
  );
}
