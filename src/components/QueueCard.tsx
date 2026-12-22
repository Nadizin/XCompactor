import React from "react";
import {
  Archive,
  CheckCircle2,
  Download,
  File,
  FileText,
  Film,
  FolderOpen,
  Image as ImageIcon,
  Loader2,
  Music,
  SlidersHorizontal,
  X,
  AlertCircle,
} from "lucide-react";
import { FileCategory, Lang, QueueItem } from "../types";
import { COPY, formatBytes, formatDuration } from "../i18n";

export function categoryIcon(cat: FileCategory, cls = "h-5 w-5") {
  switch (cat) {
    case "video":
      return <Film className={`${cls} text-cyan-400`} />;
    case "image":
      return <ImageIcon className={`${cls} text-indigo-400`} />;
    case "audio":
      return <Music className={`${cls} text-violet-400`} />;
    case "pdf":
      return <FileText className={`${cls} text-rose-400`} />;
    case "document":
      return <FileText className={`${cls} text-amber-400`} />;
    case "archive":
      return <Archive className={`${cls} text-emerald-400`} />;
    default:
      return <File className={`${cls} text-slate-400`} />;
  }
}

export function categoryBadgeClass(cat: FileCategory) {
  switch (cat) {
    case "video":
      return "bg-cyan-500/12 border-cyan-500/25";
    case "image":
      return "bg-indigo-500/12 border-indigo-500/25";
    case "audio":
      return "bg-violet-500/12 border-violet-500/25";
    case "pdf":
      return "bg-rose-500/12 border-rose-500/25";
    case "document":
      return "bg-amber-500/12 border-amber-500/25";
    case "archive":
      return "bg-emerald-500/12 border-emerald-500/25";
    default:
      return "bg-slate-500/12 border-slate-500/25";
  }
}

interface QueueCardProps {
  item: QueueItem;
  lang: Lang;
  onRemove: (id: string) => void;
  onOpenOverride: (item: QueueItem) => void;
  onReveal: (path: string) => void;
  onCancel: (id: string) => void;
}

export const QueueCard: React.FC<QueueCardProps> = ({
  item,
  lang,
  onRemove,
  onOpenOverride,
  onReveal,
  onCancel,
}) => {
  const t = COPY[lang];
  const isDone = item.status === "done";
  const isRunning = item.status === "running";
  const isError = item.status === "error";
  const isSkipped = item.status === "skipped_kept_original";

  return (
    <div className="group rounded-xl border border-slate-200 dark:border-slate-800/90 bg-white dark:bg-[#111622] p-3.5 transition hover:border-slate-300 dark:hover:border-slate-700">
      <div className="flex items-start gap-3">
        {/* Icon */}
        <div
          className={`flex h-11 w-11 shrink-0 items-center justify-center rounded-xl border ${categoryBadgeClass(item.category)}`}
        >
          {categoryIcon(item.category)}
        </div>

        {/* Content */}
        <div className="min-w-0 flex-1">
          <div className="flex items-center justify-between gap-2">
            <div className="truncate text-sm font-medium text-slate-900 dark:text-slate-100">
              {item.name}
            </div>
            <div className="flex shrink-0 items-center gap-1">
              {isDone && item.saved_percent !== null && item.saved_percent !== undefined && (
                <span
                  className={`rounded-md px-2 py-0.5 text-xs font-semibold ${
                    item.saved_percent > 0
                      ? "bg-emerald-500/15 text-emerald-600 dark:text-emerald-400"
                      : "bg-slate-200 dark:bg-slate-800 text-slate-600 dark:text-slate-300"
                  }`}
                >
                  {item.saved_percent > 0 ? `-${item.saved_percent}%` : `${item.saved_percent}%`}
                </span>
              )}
              {isRunning && (
                <button
                  type="button"
                  onClick={() => onCancel(item.id)}
                  className="rounded-lg p-1.5 text-slate-400 hover:bg-rose-500/15 hover:text-rose-400 min-w-[32px] min-h-[32px] flex items-center justify-center"
                  title="Cancel"
                >
                  <X className="h-4 w-4" />
                </button>
              )}
              {!isRunning && (
                <>
                  <button
                    type="button"
                    onClick={() => onOpenOverride(item)}
                    className={`rounded-lg p-1.5 min-w-[32px] min-h-[32px] flex items-center justify-center transition ${
                      item.override_config
                        ? "bg-cyan-500/15 text-cyan-500"
                        : "text-slate-400 hover:bg-slate-100 dark:hover:bg-slate-800 hover:text-slate-200"
                    }`}
                    title={t.itemOverride}
                  >
                    <SlidersHorizontal className="h-4 w-4" />
                  </button>
                  <button
                    type="button"
                    onClick={() => onRemove(item.id)}
                    className="rounded-lg p-1.5 text-slate-400 hover:bg-slate-100 dark:hover:bg-slate-800 hover:text-rose-400 min-w-[32px] min-h-[32px] flex items-center justify-center"
                    title="Remove"
                  >
                    <X className="h-4 w-4" />
                  </button>
                </>
              )}
            </div>
          </div>

          {/* Meta row */}
          <div className="mt-1 flex flex-wrap items-center gap-x-2.5 gap-y-0.5 text-xs text-slate-500 dark:text-slate-400">
            <span>{formatBytes(item.size_bytes)}</span>
            {isDone && item.compressed_size !== undefined && item.compressed_size !== null && (
              <>
                <span>→</span>
                <span className="font-medium text-emerald-600 dark:text-emerald-400">
                  {formatBytes(item.compressed_size)}
                </span>
              </>
            )}
            {item.probe?.width && item.probe?.height && (
              <span>
                {item.probe.width}×{item.probe.height}
              </span>
            )}
            {item.probe?.duration_secs && <span>{formatDuration(item.probe.duration_secs)}</span>}
            {item.stage && (
              <span className="rounded bg-slate-100 dark:bg-slate-800/80 px-1.5 py-0.5 text-[11px] font-mono">
                {item.stage}
              </span>
            )}
            {item.override_config && (
              <span className="text-cyan-500 font-medium">{t.itemOverride}</span>
            )}
          </div>

          {/* Progress or status */}
          {isRunning && (
            <div className="mt-2.5">
              <div className="h-1.5 w-full overflow-hidden rounded-full bg-slate-200 dark:bg-slate-800">
                <div
                  className="h-full rounded-full bg-gradient-to-r from-cyan-500 to-indigo-500 transition-all duration-200"
                  style={{ width: `${Math.max(4, Math.min(100, item.progress))}%` }}
                />
              </div>
              <div className="mt-1 flex items-center justify-between text-[11px] text-slate-500 dark:text-slate-400">
                <span className="flex items-center gap-1">
                  <Loader2 className="h-3 w-3 animate-spin text-cyan-400" />
                  {item.progress.toFixed(0)}%
                  {item.speed ? ` · ${item.speed}` : ""}
                </span>
                {item.eta_secs ? <span>ETA {Math.round(item.eta_secs)}s</span> : null}
              </div>
            </div>
          )}

          {isDone && (
            <div className="mt-2 flex items-center gap-3 text-xs">
              <span className="flex items-center gap-1 text-emerald-600 dark:text-emerald-400">
                <CheckCircle2 className="h-3.5 w-3.5" />
                {t.done}
              </span>
              {item.output_path && !item.download_url && (
                <button
                  type="button"
                  onClick={() => onReveal(item.output_path!)}
                  className="flex items-center gap-1 text-slate-500 hover:text-cyan-400 transition"
                >
                  <FolderOpen className="h-3.5 w-3.5" />
                  {t.openFolder}
                </button>
              )}
              {item.download_url && (
                <a
                  href={item.download_url}
                  download={item.output_path || item.name}
                  className="flex items-center gap-1 text-cyan-500 hover:text-cyan-400 transition"
                >
                  <Download className="h-3.5 w-3.5" />
                  {t.download}
                </a>
              )}
            </div>
          )}

          {isSkipped && (
            <div className="mt-1.5 text-xs text-amber-500">{item.message || t.skipped}</div>
          )}

          {isError && (
            <div className="mt-1.5 flex items-center gap-1 text-xs text-rose-500">
              <AlertCircle className="h-3.5 w-3.5 shrink-0" />
              <span className="truncate">{item.error || t.error}</span>
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
