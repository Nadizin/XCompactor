import React from "react";
import {
  AlertCircle,
  Archive,
  CheckCircle2,
  Clock,
  Download,
  File,
  FileCode2,
  FileText,
  Film,
  FolderOpen,
  Image as ImageIcon,
  Loader2,
  Music,
  RotateCcw,
  SlidersHorizontal,
  X,
} from "lucide-react";
import { FileCategory, Lang, QueueItem } from "../types";
import { COPY, formatBytes, formatDuration } from "../i18n";

export function categoryIcon(cat: FileCategory, cls = "h-4 w-4") {
  switch (cat) {
    case "video":
      return <Film className={`${cls} text-[var(--fg-muted)]`} />;
    case "image":
      return <ImageIcon className={`${cls} text-[var(--fg-muted)]`} />;
    case "audio":
      return <Music className={`${cls} text-[var(--fg-muted)]`} />;
    case "pdf":
      return <FileText className={`${cls} text-[var(--fg-muted)]`} />;
    case "document":
      return <FileCode2 className={`${cls} text-[var(--fg-muted)]`} />;
    case "archive":
      return <Archive className={`${cls} text-[var(--fg-muted)]`} />;
    default:
      return <File className={`${cls} text-[var(--fg-muted)]`} />;
  }
}

interface QueueCardProps {
  item: QueueItem;
  lang: Lang;
  targetHint?: string;
  onRemove: (id: string) => void;
  onOpenOverride: (item: QueueItem) => void;
  onReveal: (path: string) => void;
  onCancel: (id: string) => void;
  onRetry?: (id: string) => void;
}

export const QueueCard: React.FC<QueueCardProps> = ({
  item,
  lang,
  targetHint,
  onRemove,
  onOpenOverride,
  onReveal,
  onCancel,
  onRetry,
}) => {
  const t = COPY[lang];
  const isDone = item.status === "done";
  const isRunning = item.status === "running";
  const isQueued = item.status === "queued";
  const isError = item.status === "error";
  const isSkipped = item.status === "skipped_kept_original";

  const keptRatio =
    isDone && item.size_bytes > 0 && item.compressed_size !== null && item.compressed_size !== undefined
      ? Math.max(0.03, Math.min(1, item.compressed_size / item.size_bytes))
      : 1;
  const keptPct = Math.round(keptRatio * 100);
  const progressRatio = Math.max(0.02, Math.min(1, item.progress / 100));

  return (
    <div className="px-3.5 py-3 transition-colors hover:bg-[var(--surface-hover)]/50 md:px-4 md:py-3.5">
      <div className="flex items-start gap-2.5 md:gap-3">
        {/* Compact monochrome type glyph + format code */}
        <div className="flex w-9 shrink-0 flex-col items-center gap-1 pt-0.5 md:w-10">
          {categoryIcon(item.category)}
          <span className="max-w-full truncate font-mono text-[10px] uppercase leading-none text-[var(--fg-subtle)]">
            {item.extension || item.category.slice(0, 3)}
          </span>
        </div>

        {/* Main content stack */}
        <div className="min-w-0 flex-1">
          {/* Row 1: full-width filename + compact icon buttons only (no % stealing title width) */}
          <div className="flex items-center justify-between gap-2">
            <div
              className="min-w-0 flex-1 truncate text-sm font-medium text-[var(--fg)]"
              title={item.name}
            >
              {item.name}
            </div>

            <div className="flex shrink-0 items-center gap-0.5">
              {isRunning ? (
                <button
                  type="button"
                  onClick={() => onCancel(item.id)}
                  aria-label={`${t.cancelItem}: ${item.name}`}
                  title={t.cancelItem}
                  className="flex h-9 w-9 items-center justify-center rounded-lg text-[var(--fg-muted)] transition-colors hover:bg-[var(--danger-soft)] hover:text-[var(--danger)] active:bg-[var(--danger-soft)] md:h-8 md:w-8"
                >
                  <X className="h-4 w-4" />
                </button>
              ) : (
                <>
                  <button
                    type="button"
                    onClick={() => onOpenOverride(item)}
                    aria-label={`${t.itemOverride}: ${item.name}`}
                    title={t.itemOverride}
                    className={`flex h-9 w-9 items-center justify-center rounded-lg transition-colors active:bg-[var(--surface-hover)] md:h-8 md:w-8 ${
                      item.override_config
                        ? "bg-[var(--accent-soft)] text-[var(--accent)]"
                        : "text-[var(--fg-muted)] hover:bg-[var(--surface-hover)] hover:text-[var(--fg)]"
                    }`}
                  >
                    <SlidersHorizontal className="h-4 w-4" />
                  </button>
                  <button
                    type="button"
                    onClick={() => onRemove(item.id)}
                    aria-label={`${t.removeItem}: ${item.name}`}
                    title={t.removeItem}
                    className="flex h-9 w-9 items-center justify-center rounded-lg text-[var(--fg-muted)] transition-colors hover:bg-[var(--danger-soft)] hover:text-[var(--danger)] active:bg-[var(--danger-soft)] md:h-8 md:w-8"
                  >
                    <X className="h-4 w-4" />
                  </button>
                </>
              )}
            </div>
          </div>

          {/* Row 2: technical readout with inline savings delta & nowrap units */}
          <div className="mt-0.5 flex flex-wrap items-center gap-x-2.5 gap-y-1 text-xs text-[var(--fg-muted)]">
            <span className="whitespace-nowrap font-mono tabular-nums">
              {formatBytes(item.size_bytes)}
              {isDone &&
                item.compressed_size !== undefined &&
                item.compressed_size !== null && (
                  <>
                    <span className="mx-1 text-[var(--fg-subtle)]">&rarr;</span>
                    <span className="font-semibold text-[var(--saved)]">
                      {formatBytes(item.compressed_size)}
                    </span>
                  </>
                )}
            </span>

            {isDone && item.saved_percent !== null && item.saved_percent !== undefined && (
              <span
                className={`whitespace-nowrap font-mono text-xs font-semibold tabular-nums ${
                  item.saved_percent > 0 ? "text-[var(--saved)]" : "text-[var(--fg-muted)]"
                }`}
              >
                {item.saved_percent > 0 ? `-${item.saved_percent}%` : `${item.saved_percent}%`}
              </span>
            )}

            {item.probe?.width && item.probe?.height && (
              <span className="whitespace-nowrap font-mono tabular-nums text-[var(--fg-subtle)]">
                {item.probe.width}x{item.probe.height}
              </span>
            )}

            {item.probe?.duration_secs && (
              <span className="whitespace-nowrap font-mono tabular-nums text-[var(--fg-subtle)]">
                {formatDuration(item.probe.duration_secs)}
              </span>
            )}

            {(item.stage || (isQueued && targetHint)) && (
              <span className="rounded border border-[var(--border)] px-1.5 py-0.5 font-mono text-[11px] leading-none text-[var(--fg-subtle)]">
                {item.stage || targetHint}
              </span>
            )}

            {item.override_config && (
              <span className="text-[11px] font-medium text-[var(--accent)]">
                {t.itemOverride}
              </span>
            )}
          </div>

          {/* Signature: labeled size-ratio comparison bar (distinct from active progress bar) */}
          {isDone && (
            <div className="mt-2.5 flex flex-col gap-1.5">
              <div className="flex items-center gap-2.5">
                <div
                  className="relative flex h-2 flex-1 overflow-hidden rounded-sm border border-[var(--border-subtle)] bg-[var(--surface-raised)]"
                  aria-label={t.ofOriginal(keptPct)}
                >
                  <div
                    className="h-full w-full origin-left bg-[var(--saved-bar)]"
                    style={{ transform: `scaleX(${keptRatio})` }}
                  />
                </div>
                <span className="shrink-0 whitespace-nowrap font-mono text-[11px] tabular-nums text-[var(--fg-subtle)]">
                  {t.ofOriginal(keptPct)}
                </span>
              </div>

              <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs">
                <span className="flex items-center gap-1 font-medium text-[var(--saved)]">
                  <CheckCircle2 className="h-3.5 w-3.5" />
                  {t.done}
                </span>
                {item.message && (
                  <span className="flex items-center gap-1 text-[11px] text-[var(--fg-muted)]">
                    <AlertCircle className="h-3 w-3" />
                    {item.message}
                  </span>
                )}
                {item.output_path && !item.download_url && (
                  <button
                    type="button"
                    onClick={() => onReveal(item.output_path!)}
                    className="flex min-h-[28px] items-center gap-1 text-[var(--fg-muted)] transition-colors hover:text-[var(--accent)]"
                  >
                    <FolderOpen className="h-3.5 w-3.5" />
                    {t.openFolder}
                  </button>
                )}
                {item.download_url && (
                  <a
                    href={item.download_url}
                    download={item.output_path || item.name}
                    className="flex min-h-[28px] items-center gap-1 font-medium text-[var(--accent)] transition-colors hover:text-[var(--accent-hover)]"
                  >
                    <Download className="h-3.5 w-3.5" />
                    {t.download}
                  </a>
                )}
              </div>
            </div>
          )}

          {/* Running progress bar */}
          {isRunning && (
            <div className="mt-2.5">
              <div className="h-1.5 w-full overflow-hidden rounded-full bg-[var(--surface-raised)]">
                <div
                  className="h-full w-full origin-left rounded-full bg-[var(--accent)] transition-transform duration-150"
                  style={{ transform: `scaleX(${progressRatio})` }}
                />
              </div>
              <div className="mt-1 flex items-center justify-between text-xs text-[var(--fg-muted)]">
                <span className="flex items-center gap-1.5 font-mono tabular-nums">
                  <Loader2 className="h-3.5 w-3.5 animate-spin text-[var(--accent)]" />
                  {item.progress.toFixed(0)}%
                  {item.speed ? <span className="text-[var(--fg-subtle)]">{item.speed}</span> : null}
                </span>
                {item.eta_secs ? (
                  <span className="font-mono tabular-nums text-[var(--fg-subtle)]">
                    ETA {Math.round(item.eta_secs)}s
                  </span>
                ) : null}
              </div>
            </div>
          )}

          {/* Explicit queued status */}
          {isQueued && (
            <div className="mt-1.5 flex items-center gap-1.5 text-xs text-[var(--fg-subtle)]">
              <Clock className="h-3 w-3" />
              <span>{t.ready}</span>
            </div>
          )}

          {isSkipped && (
            <div className="mt-1.5 text-xs text-[var(--warn)]">{item.message || t.skipped}</div>
          )}

          {isError && (
            <div className="mt-2 flex flex-wrap items-center justify-between gap-2 text-xs">
              <span className="flex min-w-0 items-center gap-1.5 text-[var(--danger)]">
                <AlertCircle className="h-3.5 w-3.5 shrink-0" />
                <span className="break-words">{item.error || t.error}</span>
              </span>
              {onRetry && (
                <button
                  type="button"
                  onClick={() => onRetry(item.id)}
                  className="flex min-h-[32px] shrink-0 items-center gap-1 rounded-md border border-[var(--border)] px-2.5 py-1 text-xs font-medium text-[var(--fg)] transition-colors hover:bg-[var(--surface-hover)]"
                >
                  <RotateCcw className="h-3 w-3" />
                  {t.retry}
                </button>
              )}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
