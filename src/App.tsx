import React, { useEffect, useId, useMemo, useRef, useState } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  Clock,
  FolderOpen,
  Globe,
  History,
  Layers,
  Moon,
  Play,
  Plus,
  Search,
  Settings,
  Sliders,
  Square,
  Sun,
  Trash2,
  Undo2,
  Upload,
  X,
} from "lucide-react";
import {
  CompressionConfig,
  CompressionPreset,
  FileCategory,
  Lang,
  QueueItem,
  SystemCapabilities,
  Theme,
} from "./types";
import {
  COPY,
  defaultConfig,
  formatBytes,
  getDemoQueueItems,
  presetToConfig,
} from "./i18n";
import {
  cancelAllJobs,
  cancelJob,
  getSystemCapabilities,
  inspectPaths,
  isTauri,
  pickFiles,
  pickFolderFiles,
  pickOutputFolder,
  revealInFolder,
  setCustomFfmpegPath,
  startBatchCompression,
  subscribeBatchEvents,
  subscribeDragDrop,
} from "./services/backend";
import { ConfigPanel } from "./components/ConfigPanel";
import { QueueCard } from "./components/QueueCard";

const PRESET_LIST: CompressionPreset[] = [
  "lossless",
  "visually_lossless",
  "balanced",
  "high_compression",
  "extreme",
  "custom",
];

type MobileTab = "queue" | "modes" | "history" | "settings";

export function App() {
  const isDemo = useMemo(() => {
    const params = new URLSearchParams(window.location.search);
    return params.get("demo") === "1";
  }, []);

  const [lang, setLang] = useState<Lang>("pt");
  const [theme, setTheme] = useState<Theme>("dark");
  const [config, setConfig] = useState<CompressionConfig>(() => defaultConfig());
  const [activeCategory, setActiveCategory] = useState<FileCategory>("video");
  const [queue, setQueue] = useState<QueueItem[]>(() => (isDemo ? getDemoQueueItems() : []));
  const [history, setHistory] = useState<QueueItem[]>([]);
  const [filterCat, setFilterCat] = useState<FileCategory | "all">("all");
  const [search, setSearch] = useState("");
  const [isProcessing, setIsProcessing] = useState(false);
  const [isDragging, setIsDragging] = useState(false);
  const [mobileTab, setMobileTab] = useState<MobileTab>("queue");
  const [overrideItem, setOverrideItem] = useState<QueueItem | null>(null);
  const [overrideDraft, setOverrideDraft] = useState<CompressionConfig | null>(null);
  const [showSettingsModal, setShowSettingsModal] = useState(false);
  const [caps, setCaps] = useState<SystemCapabilities | null>(null);
  const [ffmpegInput, setFfmpegInput] = useState("");
  const [undoSnapshot, setUndoSnapshot] = useState<QueueItem[] | null>(null);
  const undoTimerRef = useRef<number | null>(null);
  const uid = useId();

  const t = COPY[lang];
  const runningInTauri = isTauri();

  // Sync theme class and browser theme-color
  useEffect(() => {
    const html = document.documentElement;
    const meta = document.querySelector('meta[name="theme-color"]');
    if (theme === "dark") {
      html.classList.add("dark");
      html.classList.remove("light");
      meta?.setAttribute("content", "#0C0F14");
    } else {
      html.classList.remove("dark");
      html.classList.add("light");
      meta?.setAttribute("content", "#F4F6F8");
    }
  }, [theme]);

  // Escape closes dialogs
  useEffect(() => {
    if (!overrideItem && !showSettingsModal) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        setOverrideItem(null);
        setOverrideDraft(null);
        setShowSettingsModal(false);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [overrideItem, showSettingsModal]);

  // Clear undo timer on unmount
  useEffect(() => {
    return () => {
      if (undoTimerRef.current) window.clearTimeout(undoTimerRef.current);
    };
  }, []);

  // Load capabilities and native listeners
  useEffect(() => {
    getSystemCapabilities().then((c) => {
      setCaps(c);
      if (c.ffmpeg_path) setFfmpegInput(c.ffmpeg_path);
    });

    let unsubEvents: (() => void) | undefined;
    let unsubDrop: (() => void) | undefined;

    subscribeBatchEvents({
      onProgress: (p) => {
        setQueue((prev) =>
          prev.map((item) =>
            item.id === p.id
              ? {
                  ...item,
                  status: p.status,
                  progress: p.percent,
                  stage: p.stage,
                  speed: p.speed,
                  eta_secs: p.eta_secs,
                }
              : item,
          ),
        );
      },
      onItemDone: (r) => {
        setQueue((prev) => {
          const updated = prev.map((item) =>
            item.id === r.id
              ? {
                  ...item,
                  status: r.status,
                  progress: r.status === "done" ? 100 : item.progress,
                  output_path: r.output_path,
                  compressed_size: r.compressed_size,
                  saved_bytes: r.saved_bytes,
                  saved_percent: r.saved_percent,
                  elapsed_ms: r.elapsed_ms,
                  message: r.message,
                  error: r.error,
                }
              : item,
          );
          const doneItem = updated.find((i) => i.id === r.id);
          if (doneItem) {
            setHistory((h) => [doneItem, ...h].slice(0, 100));
          }
          return updated;
        });
      },
      onBatchDone: () => {
        setIsProcessing(false);
      },
    }).then((fn) => {
      unsubEvents = fn;
    });

    subscribeDragDrop(async (paths) => {
      const entries = await inspectPaths(paths);
      if (entries.length > 0) {
        addEntries(entries);
      }
    }).then((fn) => {
      unsubDrop = fn;
    });

    return () => {
      unsubEvents?.();
      unsubDrop?.();
    };
  }, []);

  const addEntries = (entries: import("./types").FileEntry[]) => {
    setQueue((prev) => {
      const existing = new Set(prev.map((i) => i.path + ":" + i.size_bytes));
      const newItems: QueueItem[] = entries
        .filter((e) => !existing.has(e.path + ":" + e.size_bytes))
        .map((e) => ({
          ...e,
          status: "queued",
          progress: 0,
          stage: "",
        }));
      if (newItems.length > 0) {
        const firstCat = newItems[0].category;
        if (firstCat !== "other") {
          setActiveCategory(firstCat);
        }
      }
      return [...prev, ...newItems];
    });
    setMobileTab("queue");
  };

  const handleAddFiles = async () => {
    const entries = await pickFiles();
    if (entries.length > 0) addEntries(entries);
  };

  const handleAddFolder = async () => {
    const entries = await pickFolderFiles();
    if (entries.length > 0) addEntries(entries);
  };

  const handleSelectPreset = (preset: CompressionPreset) => {
    setConfig((prev) => presetToConfig(preset, prev));
  };

  const runCompression = async (targets: QueueItem[]) => {
    if (targets.length === 0) return;

    setIsProcessing(true);
    setQueue((prev) =>
      prev.map((i) =>
        targets.some((x) => x.id === i.id)
          ? { ...i, status: "running", progress: 2, stage: "...", error: null }
          : i,
      ),
    );

    try {
      await startBatchCompression(targets, config, {
        onProgress: (p) => {
          setQueue((prev) =>
            prev.map((item) =>
              item.id === p.id
                ? { ...item, status: p.status, progress: p.percent, stage: p.stage }
                : item,
            ),
          );
        },
        onItemDone: (r, downloadUrl) => {
          setQueue((prev) => {
            const next = prev.map((item) =>
              item.id === r.id
                ? {
                    ...item,
                    status: r.status,
                    progress: r.status === "done" ? 100 : item.progress,
                    output_path: r.output_path,
                    compressed_size: r.compressed_size,
                    saved_bytes: r.saved_bytes,
                    saved_percent: r.saved_percent,
                    elapsed_ms: r.elapsed_ms,
                    message: r.message,
                    error: r.error,
                    download_url: downloadUrl ?? null,
                  }
                : item,
            );
            const doneItem = next.find((i) => i.id === r.id);
            if (doneItem) setHistory((h) => [doneItem, ...h].slice(0, 100));
            return next;
          });
        },
      });
    } finally {
      setIsProcessing(false);
    }
  };

  const handleStartBatch = async () => {
    const targets = queue.filter(
      (i) => i.status === "queued" || i.status === "error" || i.status === "cancelled",
    );
    await runCompression(targets);
  };

  const handleRetryItem = async (id: string) => {
    const target = queue.find((i) => i.id === id);
    if (!target || isProcessing) return;
    await runCompression([target]);
  };

  const handleClearQueueWithUndo = () => {
    if (queue.length === 0) return;
    if (undoTimerRef.current) window.clearTimeout(undoTimerRef.current);
    setUndoSnapshot(queue);
    setQueue([]);
    undoTimerRef.current = window.setTimeout(() => {
      setUndoSnapshot(null);
      undoTimerRef.current = null;
    }, 6000);
  };

  const handleUndoClear = () => {
    if (!undoSnapshot) return;
    if (undoTimerRef.current) {
      window.clearTimeout(undoTimerRef.current);
      undoTimerRef.current = null;
    }
    setQueue(undoSnapshot);
    setUndoSnapshot(null);
  };

  const handleCancelAll = async () => {
    await cancelAllJobs();
    setIsProcessing(false);
  };

  const handleCancelItem = async (id: string) => {
    await cancelJob(id);
  };

  const handleOpenOverride = (item: QueueItem) => {
    setOverrideItem(item);
    setOverrideDraft(item.override_config ? { ...item.override_config } : { ...config });
    if (item.category !== "other") {
      setActiveCategory(item.category);
    }
  };

  const handleApplyOverride = () => {
    if (!overrideItem || !overrideDraft) return;
    setQueue((prev) =>
      prev.map((i) => (i.id === overrideItem.id ? { ...i, override_config: overrideDraft } : i)),
    );
    setOverrideItem(null);
    setOverrideDraft(null);
  };

  const handleResetOverride = () => {
    if (!overrideItem) return;
    setQueue((prev) =>
      prev.map((i) => (i.id === overrideItem.id ? { ...i, override_config: null } : i)),
    );
    setOverrideItem(null);
    setOverrideDraft(null);
  };

  const handleChooseOutputDir = async () => {
    const dir = await pickOutputFolder();
    if (dir) setConfig((c) => ({ ...c, output_dir: dir }));
  };

  const handleSaveFfmpeg = async () => {
    const next = await setCustomFfmpegPath(ffmpegInput || null);
    setCaps(next);
  };

  const filteredQueue = useMemo(() => {
    return queue.filter((i) => {
      if (filterCat !== "all" && i.category !== filterCat) return false;
      if (search.trim() && !i.name.toLowerCase().includes(search.trim().toLowerCase())) {
        return false;
      }
      return true;
    });
  }, [queue, filterCat, search]);

  const stats = useMemo(() => {
    const queuedCount = queue.filter(
      (i) => i.status === "queued" || i.status === "error" || i.status === "cancelled",
    ).length;
    const doneItems = queue.filter((i) => i.status === "done");
    const totalOrig = doneItems.reduce((a, b) => a + b.size_bytes, 0);
    const totalComp = doneItems.reduce((a, b) => a + (b.compressed_size ?? b.size_bytes), 0);
    const saved = Math.max(0, totalOrig - totalComp);
    const savedPct = totalOrig > 0 ? Math.round((saved / totalOrig) * 1000) / 10 : 0;
    const totalQueueSize = queue.reduce((a, b) => a + b.size_bytes, 0);
    const avgProgress =
      queue.length > 0
        ? Math.round(
            queue.reduce((a, b) => a + (b.status === "done" ? 100 : b.progress), 0) / queue.length,
          )
        : 0;
    return {
      queuedCount,
      doneCount: doneItems.length,
      totalOrig,
      totalComp,
      saved,
      savedPct,
      totalQueueSize,
      avgProgress,
    };
  }, [queue]);

  // Browser drag fallback
  const onDragOver = (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(true);
  };
  const onDragLeave = () => setIsDragging(false);
  const onDrop = (e: React.DragEvent) => {
    e.preventDefault();
    setIsDragging(false);
    if (!runningInTauri && e.dataTransfer.files.length > 0) {
      const entries = Array.from(e.dataTransfer.files).map((f) => ({
        id: crypto.randomUUID(),
        path: f.name,
        name: f.name,
        extension: f.name.includes(".") ? f.name.split(".").pop()?.toLowerCase() || "" : "",
        size_bytes: f.size,
        category: (f.type.startsWith("image/")
          ? "image"
          : f.type.startsWith("video/")
            ? "video"
            : f.type.startsWith("audio/")
              ? "audio"
              : f.type === "application/pdf"
                ? "pdf"
                : "other") as FileCategory,
        browserFile: f,
      }));
      addEntries(entries);
    }
  };

  const fieldCls =
    "w-full rounded-lg border border-[var(--border)] bg-[var(--bg)] px-3 py-2 text-base md:text-sm text-[var(--fg)] transition-colors hover:border-[var(--fg-subtle)]";

  const renderSettingsContent = () => (
    <div className="space-y-4">
      <div>
        <div className="mb-1.5 block text-xs font-medium text-[var(--fg-muted)]">
          {t.outputFolder}
        </div>
        <div className="flex gap-2">
          <div className="flex-1 truncate rounded-lg border border-[var(--border)] bg-[var(--bg)] px-3 py-2 text-xs text-[var(--fg-muted)]">
            {config.output_dir || t.sameAsInput}
          </div>
          {runningInTauri && (
            <button
              type="button"
              onClick={handleChooseOutputDir}
              className="rounded-lg border border-[var(--border)] bg-[var(--surface-raised)] px-3 py-2 text-xs font-medium text-[var(--fg)] transition-colors hover:bg-[var(--surface-hover)]"
            >
              {t.chooseFolder}
            </button>
          )}
        </div>
      </div>

      <div className="grid grid-cols-2 gap-3">
        <div>
          <label
            htmlFor={`${uid}-suffix`}
            className="mb-1.5 block text-xs font-medium text-[var(--fg-muted)]"
          >
            {t.suffixLabel}
          </label>
          <input
            id={`${uid}-suffix`}
            className={`${fieldCls} font-mono`}
            value={config.output_suffix}
            onChange={(e) => setConfig((c) => ({ ...c, output_suffix: e.target.value }))}
          />
        </div>
        <div>
          <label
            htmlFor={`${uid}-workers`}
            className="mb-1.5 block text-xs font-medium text-[var(--fg-muted)]"
          >
            {t.workersLabel}
          </label>
          <select
            id={`${uid}-workers`}
            className={fieldCls}
            value={config.concurrency}
            onChange={(e) => setConfig((c) => ({ ...c, concurrency: Number(e.target.value) }))}
          >
            <option value={0}>
              {t.autoLabel} ({caps?.cpu_count ?? 4} cores)
            </option>
            <option value={1}>1</option>
            <option value={2}>2</option>
            <option value={4}>4</option>
            <option value={6}>6</option>
            <option value={8}>8</option>
          </select>
        </div>
      </div>

      <div className="divide-y divide-[var(--border-subtle)]">
        <label className="flex cursor-pointer items-center justify-between py-2 text-sm text-[var(--fg)]">
          <span>{t.keepSmaller}</span>
          <input
            type="checkbox"
            checked={config.keep_smaller_only}
            onChange={(e) => setConfig((c) => ({ ...c, keep_smaller_only: e.target.checked }))}
            className="h-4 w-4 accent-[var(--accent)]"
          />
        </label>

        <label className="flex cursor-pointer items-center justify-between py-2 text-sm text-[var(--fg)]">
          <span>{t.overwrite}</span>
          <input
            type="checkbox"
            checked={config.overwrite}
            onChange={(e) => setConfig((c) => ({ ...c, overwrite: e.target.checked }))}
            className="h-4 w-4 accent-[var(--accent)]"
          />
        </label>
      </div>

      {runningInTauri && (
        <div className="space-y-2 rounded-lg border border-[var(--border)] bg-[var(--bg)] p-3">
          <div className="flex items-center gap-2 text-xs font-medium">
            {caps?.ffmpeg_available ? (
              <CheckCircle2 className="h-4 w-4 shrink-0 text-[var(--saved)]" />
            ) : (
              <AlertTriangle className="h-4 w-4 shrink-0 text-[var(--warn)]" />
            )}
            <span className="text-[var(--fg)]">
              {caps?.ffmpeg_available ? t.ffmpegFound : t.ffmpegMissing}
            </span>
          </div>
          {caps?.available_hw_accels && caps.available_hw_accels.length > 0 && (
            <div className="flex flex-wrap gap-1.5">
              {caps.available_hw_accels.map((hw) => (
                <span
                  key={hw}
                  className="rounded border border-[var(--border)] bg-[var(--surface-raised)] px-2 py-0.5 font-mono text-[11px] uppercase text-[var(--fg-muted)]"
                >
                  {hw}
                </span>
              ))}
            </div>
          )}
          <div className="pt-1">
            <label
              htmlFor={`${uid}-ffmpeg`}
              className="mb-1 block text-xs font-medium text-[var(--fg-muted)]"
            >
              {t.ffmpegPathLabel}
            </label>
            <div className="flex gap-2">
              <input
                id={`${uid}-ffmpeg`}
                aria-label={t.ffmpegPathLabel}
                className="flex-1 rounded-lg border border-[var(--border)] bg-[var(--surface)] px-2.5 py-1.5 font-mono text-base md:text-xs text-[var(--fg)]"
                placeholder="C:\ffmpeg\bin\ffmpeg.exe"
                value={ffmpegInput}
                onChange={(e) => setFfmpegInput(e.target.value)}
              />
              <button
                type="button"
                onClick={handleSaveFfmpeg}
                className="rounded-lg bg-[var(--accent)] px-3 py-1.5 text-xs font-semibold text-[var(--accent-fg)] transition-colors hover:bg-[var(--accent-hover)]"
              >
                OK
              </button>
            </div>
          </div>
        </div>
      )}

      <div className="flex items-center justify-between border-t border-[var(--border-subtle)] pt-3">
        <span className="font-mono text-xs text-[var(--fg-subtle)]">
          XCompactor v1.2.0 · @Nadizin
        </span>
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => setLang(lang === "pt" ? "en" : "pt")}
            aria-label={t.toggleLanguage}
            className="flex min-h-[36px] items-center gap-1 rounded-lg border border-[var(--border)] px-2.5 py-1.5 text-xs font-medium text-[var(--fg)] transition-colors hover:bg-[var(--surface-hover)]"
          >
            <Globe className="h-3.5 w-3.5" />
            {lang === "pt" ? "PT-BR" : "EN"}
          </button>
          <button
            type="button"
            onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
            aria-label={t.toggleTheme}
            className="flex h-9 w-9 items-center justify-center rounded-lg border border-[var(--border)] text-[var(--fg)] transition-colors hover:bg-[var(--surface-hover)]"
          >
            {theme === "dark" ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
          </button>
        </div>
      </div>
    </div>
  );

  const hasFilters = filterCat !== "all" || search.trim().length > 0;

  return (
    <div
      className="flex h-full flex-col bg-[var(--bg)] text-[var(--fg)]"
      onDragOver={onDragOver}
      onDragLeave={onDragLeave}
      onDrop={onDrop}
    >
      {/* Top Header (opaque solid bar, minimal chrome) */}
      <header
        className="shrink-0 border-b border-[var(--border)] bg-[var(--surface)]"
        style={{ paddingTop: "var(--safe-top)" }}
      >
        <div className="mx-auto flex h-13 w-full max-w-[1680px] items-center justify-between px-4 md:px-6">
          <div className="flex min-w-0 items-center gap-2.5">
            <img src="/icon.svg" alt="XCompactor" className="h-7 w-7 shrink-0 rounded-md" />
            <h1 className="truncate text-sm font-semibold tracking-tight md:text-base">
              {t.appName}
            </h1>
            {isDemo ? (
              <span className="hidden rounded border border-[var(--border)] bg-[var(--surface-raised)] px-2 py-0.5 text-[11px] font-medium text-[var(--fg-muted)] sm:inline-flex">
                {t.samplePreviewBadge}
              </span>
            ) : (
              !runningInTauri && (
                <span className="hidden rounded border border-[var(--border)] bg-[var(--surface-raised)] px-2 py-0.5 text-[11px] font-medium text-[var(--fg-muted)] sm:inline-flex">
                  {t.browserModeBadge}
                </span>
              )
            )}
          </div>

          <div className="flex items-center gap-1 md:gap-1.5">
            <button
              type="button"
              onClick={() => setLang(lang === "pt" ? "en" : "pt")}
              aria-label={t.toggleLanguage}
              className="hidden min-h-[36px] items-center gap-1.5 rounded-lg px-2.5 py-1.5 text-xs font-medium text-[var(--fg-muted)] transition-colors hover:bg-[var(--surface-hover)] hover:text-[var(--fg)] md:flex"
            >
              <Globe className="h-4 w-4" />
              {lang.toUpperCase()}
            </button>

            <button
              type="button"
              onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
              aria-label={t.toggleTheme}
              className="flex h-10 w-10 items-center justify-center rounded-lg text-[var(--fg-muted)] transition-colors hover:bg-[var(--surface-hover)] hover:text-[var(--fg)] md:h-9 md:w-9"
            >
              {theme === "dark" ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
            </button>

            <button
              type="button"
              onClick={() => setShowSettingsModal(true)}
              aria-label={t.tabs.settings}
              className="hidden h-9 w-9 items-center justify-center rounded-lg text-[var(--fg-muted)] transition-colors hover:bg-[var(--surface-hover)] hover:text-[var(--fg)] md:flex"
            >
              <Settings className="h-4 w-4" />
            </button>
          </div>
        </div>
      </header>

      {/* Preset strip with right-edge scroll fade mask on narrow viewports */}
      <div
        className={`relative shrink-0 border-b border-[var(--border)] bg-[var(--surface)] ${
          mobileTab === "history" || mobileTab === "settings" ? "hidden lg:block" : ""
        }`}
      >
        <div className="mx-auto flex w-full max-w-[1680px] items-center gap-1.5 overflow-x-auto px-4 py-2 pr-10 no-scrollbar md:px-6 lg:pr-6">
          <span className="mr-1.5 hidden shrink-0 text-xs font-medium text-[var(--fg-subtle)] lg:inline">
            {t.presetsLabel}
          </span>
          {PRESET_LIST.map((preset) => {
            const active = config.preset === preset;
            const info = t.presets[preset];
            return (
              <button
                key={preset}
                type="button"
                aria-pressed={active}
                onClick={() => handleSelectPreset(preset)}
                className={`min-h-[40px] shrink-0 rounded-lg border px-3 py-1.5 text-left transition-colors ${
                  active
                    ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]"
                    : "border-transparent bg-transparent text-[var(--fg-muted)] hover:bg-[var(--surface-hover)] hover:text-[var(--fg)]"
                }`}
              >
                <div className="text-xs font-semibold leading-tight">{info.name}</div>
                <div className="mt-0.5 hidden text-[11px] text-[var(--fg-subtle)] xl:block leading-tight">
                  {info.desc}
                </div>
              </button>
            );
          })}
        </div>
        <div
          aria-hidden="true"
          className="pointer-events-none absolute right-0 top-0 bottom-0 w-10 bg-gradient-to-l from-[var(--surface)] to-transparent lg:hidden"
        />
      </div>

      {/* Main Workspace */}
      <main className="mx-auto flex min-h-0 w-full max-w-[1680px] flex-1 overflow-hidden">
        {/* Left: Queue Workbench */}
        <section
          className={`flex min-w-0 flex-1 flex-col overflow-hidden ${
            mobileTab !== "queue" ? "hidden lg:flex" : "flex"
          }`}
        >
          {/* Queue Toolbar (secondary actions stay quiet so Compress stays the single primary action) */}
          <div className="flex flex-wrap items-center justify-between gap-2 px-4 pt-3 pb-2 md:px-6">
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={handleAddFiles}
                className="flex min-h-[42px] items-center gap-1.5 rounded-lg border border-[var(--border)] bg-[var(--surface)] px-3.5 py-2 text-xs font-medium text-[var(--fg)] transition-colors hover:bg-[var(--surface-hover)] active:bg-[var(--surface-hover)] md:min-h-[38px] md:text-sm"
              >
                <Plus className="h-4 w-4 text-[var(--accent)]" />
                <span>{t.addFiles}</span>
              </button>
              {runningInTauri && (
                <button
                  type="button"
                  onClick={handleAddFolder}
                  className="hidden min-h-[38px] items-center gap-1.5 rounded-lg border border-[var(--border)] bg-[var(--surface)] px-3 py-2 text-xs font-medium text-[var(--fg-muted)] transition-colors hover:bg-[var(--surface-hover)] hover:text-[var(--fg)] sm:flex md:text-sm"
                >
                  <FolderOpen className="h-4 w-4" />
                  <span>{t.addFolder}</span>
                </button>
              )}
            </div>

            <div className="flex items-center gap-1.5">
              <div className="relative hidden sm:block">
                <Search className="pointer-events-none absolute left-2.5 top-1/2 h-3.5 w-3.5 -translate-y-1/2 text-[var(--fg-subtle)]" />
                <input
                  value={search}
                  onChange={(e) => setSearch(e.target.value)}
                  aria-label={t.searchLabel}
                  placeholder={t.searchPlaceholder}
                  className="w-48 rounded-lg border border-[var(--border)] bg-[var(--surface)] py-1.5 pl-8 pr-3 text-base text-[var(--fg)] placeholder:text-[var(--fg-subtle)] md:text-xs"
                />
              </div>
              {queue.length > 0 && (
                <button
                  type="button"
                  onClick={() =>
                    setQueue((prev) =>
                      prev.filter((i) => i.status === "running" || i.status === "queued"),
                    )
                  }
                  aria-label={t.clearDone}
                  title={t.clearDone}
                  className="flex h-10 w-10 items-center justify-center rounded-lg text-[var(--fg-muted)] transition-colors hover:bg-[var(--surface-hover)] hover:text-[var(--fg)] md:h-8 md:w-8"
                >
                  <CheckCircle2 className="h-4 w-4" />
                </button>
              )}
              {queue.length > 0 && !isProcessing && (
                <button
                  type="button"
                  onClick={handleClearQueueWithUndo}
                  aria-label={t.clearAll}
                  title={t.clearAll}
                  className="flex h-10 w-10 items-center justify-center rounded-lg text-[var(--fg-muted)] transition-colors hover:bg-[var(--danger-soft)] hover:text-[var(--danger)] md:h-8 md:w-8"
                >
                  <Trash2 className="h-4 w-4" />
                </button>
              )}
            </div>
          </div>

          {/* Category filter row with right-edge fade */}
          {queue.length > 0 && (
            <div className="relative px-4 pb-2 md:px-6">
              <div className="flex items-center gap-1 overflow-x-auto pr-8 no-scrollbar lg:pr-0">
                {(["all", "video", "image", "audio", "pdf", "document", "archive"] as const).map(
                  (cat) => {
                    const count =
                      cat === "all" ? queue.length : queue.filter((i) => i.category === cat).length;
                    if (cat !== "all" && count === 0) return null;
                    const active = filterCat === cat;
                    return (
                      <button
                        key={cat}
                        type="button"
                        aria-pressed={active}
                        onClick={() => setFilterCat(cat)}
                        className={`min-h-[32px] shrink-0 rounded-md px-2.5 py-1 text-xs font-medium transition-colors ${
                          active
                            ? "bg-[var(--fg)] text-[var(--bg)]"
                            : "text-[var(--fg-muted)] hover:bg-[var(--surface-hover)] hover:text-[var(--fg)]"
                        }`}
                      >
                        {t.categories[cat]}{" "}
                        <span className="font-mono tabular-nums opacity-75">({count})</span>
                      </button>
                    );
                  },
                )}
              </div>
              <div
                aria-hidden="true"
                className="pointer-events-none absolute right-4 top-0 bottom-2 w-8 bg-gradient-to-l from-[var(--bg)] to-transparent lg:hidden md:right-6"
              />
            </div>
          )}

          {/* Queue list or Dropzone */}
          <div className="flex-1 overflow-y-auto px-4 pb-4 md:px-6 md:pb-6">
            {queue.length === 0 ? (
              <button
                type="button"
                onClick={handleAddFiles}
                className={`mt-2 flex h-[64%] min-h-[280px] w-full flex-col items-center justify-center rounded-xl border border-dashed p-8 text-center transition-colors ${
                  isDragging
                    ? "border-[var(--accent)] bg-[var(--accent-soft)]"
                    : "border-[var(--border)] bg-[var(--surface)] hover:border-[var(--accent-border)] hover:bg-[var(--surface-raised)]"
                }`}
              >
                <div className="mb-3 flex h-12 w-12 items-center justify-center rounded-lg border border-[var(--border)] bg-[var(--surface-raised)]">
                  <Upload className="h-5 w-5 text-[var(--accent)]" />
                </div>
                <span className="text-sm font-semibold text-[var(--fg)]">{t.dropTitle}</span>
                <span className="mt-1.5 max-w-sm text-xs text-[var(--fg-muted)]">
                  {t.dropHint}
                </span>
                <span className="mt-4 font-mono text-[11px] text-[var(--fg-subtle)]">
                  MP4 / MKV / WebM / PNG / JPG / WebP / AVIF / PDF / DOCX / ZST / 7Z / ZIP
                </span>
              </button>
            ) : filteredQueue.length === 0 && hasFilters ? (
              <div className="flex h-48 flex-col items-center justify-center rounded-xl border border-[var(--border)] bg-[var(--surface)] p-6 text-center">
                <p className="text-sm text-[var(--fg-muted)]">{t.noFilterMatches}</p>
                <button
                  type="button"
                  onClick={() => {
                    setFilterCat("all");
                    setSearch("");
                  }}
                  className="mt-3 rounded-lg border border-[var(--border)] px-3 py-1.5 text-xs font-medium text-[var(--fg)] transition-colors hover:bg-[var(--surface-hover)]"
                >
                  {t.clearFilters}
                </button>
              </div>
            ) : (
              <div className="overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--surface)] divide-y divide-[var(--border-subtle)]">
                {filteredQueue.map((item) => {
                  const effectiveCfg = item.override_config ?? config;
                  const baseHint = effectiveCfg.force_archive_all
                    ? effectiveCfg.archive.format
                    : item.category === "video"
                      ? effectiveCfg.video.codec
                      : item.category === "image"
                        ? effectiveCfg.image.format
                        : item.category === "audio"
                          ? effectiveCfg.audio.format
                          : item.category === "pdf"
                            ? effectiveCfg.pdf.mode
                            : item.category === "archive" || item.category === "other"
                              ? effectiveCfg.archive.format
                              : undefined;
                  const targetHint = effectiveCfg.size_limit_enabled
                    ? `${baseHint ? `${baseHint} · ` : ""}≤ ${effectiveCfg.max_size_mb} MB`
                    : baseHint;
                  return (
                    <QueueCard
                      key={item.id}
                      item={item}
                      lang={lang}
                      targetHint={targetHint}
                      onRemove={(id) => setQueue((prev) => prev.filter((i) => i.id !== id))}
                      onOpenOverride={handleOpenOverride}
                      onReveal={revealInFolder}
                      onCancel={handleCancelItem}
                      onRetry={handleRetryItem}
                    />
                  );
                })}
              </div>
            )}
          </div>

          {/* Undo Snackbar (in-flow right above action bar when queue is cleared) */}
          {undoSnapshot && (
            <div
              role="status"
              aria-live="polite"
              className="mx-4 mb-2 flex items-center justify-between gap-3 rounded-lg border border-[var(--border)] bg-[var(--surface-raised)] px-3.5 py-2.5 text-xs text-[var(--fg)] md:mx-6"
            >
              <span>{t.queueCleared(undoSnapshot.length)}</span>
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={handleUndoClear}
                  className="flex min-h-[32px] items-center gap-1 rounded-md bg-[var(--accent)] px-2.5 py-1 font-semibold text-[var(--accent-fg)] transition-colors hover:bg-[var(--accent-hover)]"
                >
                  <Undo2 className="h-3.5 w-3.5" />
                  {t.undo}
                </button>
                <button
                  type="button"
                  aria-label={t.close}
                  onClick={() => setUndoSnapshot(null)}
                  className="flex h-8 w-8 items-center justify-center rounded-md text-[var(--fg-muted)] hover:bg-[var(--surface-hover)]"
                >
                  <X className="h-3.5 w-3.5" />
                </button>
              </div>
            </div>
          )}

          {/* Docked bottom action bar (shared desktop + mobile, never overlaps last row) */}
          <div className="flex shrink-0 flex-wrap items-center justify-between gap-x-3 gap-y-2 border-t border-[var(--border)] bg-[var(--surface)] px-4 py-3 md:px-6">
            <div className="flex min-w-0 flex-wrap items-center gap-x-4 gap-y-1 text-xs md:gap-x-6">
              <div className="min-w-0">
                <div className="text-[11px] text-[var(--fg-subtle)]">
                  {stats.doneCount > 0 && stats.doneCount < queue.length
                    ? t.totalBeforeDone
                    : t.totalBefore}
                </div>
                <div className="whitespace-nowrap font-mono text-sm font-semibold tabular-nums text-[var(--fg)]">
                  {formatBytes(stats.doneCount > 0 ? stats.totalOrig : stats.totalQueueSize)}
                </div>
              </div>
              {stats.doneCount > 0 && (
                <>
                  <div className="hidden sm:block">
                    <div className="text-[11px] text-[var(--fg-subtle)]">{t.totalAfter}</div>
                    <div className="font-mono text-sm font-semibold tabular-nums text-[var(--saved)]">
                      {formatBytes(stats.totalComp)}
                    </div>
                  </div>
                  <div>
                    <div className="text-[11px] text-[var(--fg-subtle)]">{t.saved}</div>
                    <div className="font-mono text-sm font-semibold tabular-nums text-[var(--saved)]">
                      -{stats.savedPct}%{" "}
                      <span className="hidden text-xs font-normal text-[var(--fg-muted)] sm:inline">
                        ({formatBytes(stats.saved)})
                      </span>
                    </div>
                  </div>
                </>
              )}
              {isProcessing && (
                <div className="hidden items-center gap-2 text-[var(--accent)] lg:flex">
                  <div className="h-1.5 w-28 overflow-hidden rounded-full bg-[var(--surface-raised)]">
                    <div
                      className="h-full w-full origin-left bg-[var(--accent)] transition-transform duration-150"
                      style={{ transform: `scaleX(${Math.max(0.02, stats.avgProgress / 100)})` }}
                    />
                  </div>
                  <span className="font-mono tabular-nums">{stats.avgProgress}%</span>
                </div>
              )}
            </div>

            <div className="shrink-0">
              {isProcessing ? (
                <button
                  type="button"
                  onClick={handleCancelAll}
                  className="flex min-h-[44px] items-center gap-2 rounded-lg bg-[var(--danger)] px-5 py-2.5 text-sm font-semibold text-white transition-colors hover:bg-[var(--danger-hover)] md:min-h-[40px]"
                >
                  <Square className="h-3.5 w-3.5 fill-current" />
                  {t.cancelAll}
                </button>
              ) : (
                <button
                  type="button"
                  disabled={stats.queuedCount === 0}
                  onClick={handleStartBatch}
                  className="flex min-h-[44px] items-center gap-2 rounded-lg bg-[var(--accent)] px-5 py-2.5 text-sm font-semibold text-[var(--accent-fg)] transition-colors hover:bg-[var(--accent-hover)] disabled:cursor-not-allowed disabled:opacity-40 md:min-h-[40px] md:px-6"
                >
                  <Play className="h-3.5 w-3.5 fill-current" />
                  {stats.queuedCount > 0 ? t.compressCount(stats.queuedCount) : t.compressAll}
                </button>
              )}
            </div>
          </div>
        </section>

        {/* Right Inspector Sidebar (Desktop >= 1024px so 768px tablets stay roomy) */}
        <aside className="hidden w-[360px] shrink-0 flex-col border-l border-[var(--border)] bg-[var(--surface)] lg:flex xl:w-[384px]">
          <div className="flex items-center justify-between border-b border-[var(--border-subtle)] px-4 py-3">
            <div className="flex items-center gap-2 text-sm font-semibold text-[var(--fg)]">
              <Sliders className="h-4 w-4 text-[var(--accent)]" />
              <span>{t.presets[config.preset].name}</span>
            </div>
            <span className="font-mono text-[11px] text-[var(--fg-muted)]">
              {caps?.ffmpeg_available
                ? t.engineFfmpeg
                : runningInTauri
                  ? t.engineRust
                  : t.engineWeb}
            </span>
          </div>
          <div className="flex-1 overflow-y-auto p-4">
            <ConfigPanel
              config={config}
              onChange={setConfig}
              activeCategory={activeCategory}
              onCategoryChange={setActiveCategory}
              lang={lang}
              availableHwAccels={caps?.available_hw_accels}
            />
          </div>
        </aside>

        {/* Mobile/Tablet Tabs: Modes */}
        {mobileTab === "modes" && (
          <section className="flex-1 overflow-y-auto p-4 lg:hidden">
            <div className="rounded-xl border border-[var(--border)] bg-[var(--surface)] p-4">
              <ConfigPanel
                config={config}
                onChange={setConfig}
                activeCategory={activeCategory}
                onCategoryChange={setActiveCategory}
                lang={lang}
                availableHwAccels={caps?.available_hw_accels}
                compact
              />
            </div>
          </section>
        )}

        {/* Mobile/Tablet Tabs: History */}
        {mobileTab === "history" && (
          <section className="flex-1 overflow-y-auto p-4 lg:hidden">
            {history.length === 0 ? (
              <div className="flex h-64 flex-col items-center justify-center text-center text-[var(--fg-muted)]">
                <Clock className="mb-2 h-7 w-7 opacity-60" />
                <p className="text-sm">{t.historyEmpty}</p>
              </div>
            ) : (
              <div className="overflow-hidden rounded-xl border border-[var(--border)] bg-[var(--surface)] divide-y divide-[var(--border-subtle)]">
                {history.map((item) => (
                  <QueueCard
                    key={`${item.id}-${item.elapsed_ms}`}
                    item={item}
                    lang={lang}
                    onRemove={(id) => setHistory((h) => h.filter((i) => i.id !== id))}
                    onOpenOverride={handleOpenOverride}
                    onReveal={revealInFolder}
                    onCancel={() => {}}
                    onRetry={handleRetryItem}
                  />
                ))}
              </div>
            )}
          </section>
        )}

        {/* Mobile/Tablet Tabs: Settings */}
        {mobileTab === "settings" && (
          <section className="flex-1 overflow-y-auto p-4 lg:hidden">
            <div className="rounded-xl border border-[var(--border)] bg-[var(--surface)] p-4">
              {renderSettingsContent()}
            </div>
          </section>
        )}
      </main>

      {/* Mobile/Tablet Bottom Navigation (in-flow footer so nothing overlaps scrolled content) */}
      <nav
        aria-label={lang === "pt" ? "Navegação principal" : "Primary navigation"}
        className="flex shrink-0 items-center justify-around border-t border-[var(--border)] bg-[var(--surface)] lg:hidden"
        style={{
          height: "calc(60px + var(--safe-bottom))",
          paddingBottom: "var(--safe-bottom)",
        }}
      >
        {(
          [
            { id: "queue", icon: <Layers className="h-5 w-5" />, label: t.tabs.queue },
            { id: "modes", icon: <Sliders className="h-5 w-5" />, label: t.tabs.modes },
            { id: "history", icon: <History className="h-5 w-5" />, label: t.tabs.history },
            { id: "settings", icon: <Settings className="h-5 w-5" />, label: t.tabs.settings },
          ] as const
        ).map((tab) => {
          const active = mobileTab === tab.id;
          return (
            <button
              key={tab.id}
              type="button"
              aria-current={active ? "page" : undefined}
              onClick={() => setMobileTab(tab.id)}
              className={`flex h-full min-w-[48px] flex-1 flex-col items-center justify-center gap-0.5 transition-colors ${
                active ? "text-[var(--accent)]" : "text-[var(--fg-muted)]"
              }`}
            >
              {tab.icon}
              <span className="text-[11px] font-medium">{tab.label}</span>
            </button>
          );
        })}
      </nav>

      {/* Per-file Override Dialog / Bottom Sheet */}
      {overrideItem && overrideDraft && (
        <div className="fixed inset-0 z-50 flex items-end justify-center md:items-center md:p-4">
          <button
            type="button"
            tabIndex={-1}
            aria-label={t.close}
            onClick={() => {
              setOverrideItem(null);
              setOverrideDraft(null);
            }}
            className="fixed inset-0 bg-black/60"
          />
          <div
            role="dialog"
            aria-modal="true"
            aria-label={t.itemOverride}
            className="relative z-10 flex max-h-[88vh] w-full flex-col rounded-t-2xl border border-[var(--border)] bg-[var(--surface)] shadow-xl md:max-w-md md:rounded-xl"
          >
            <div className="flex items-center justify-between border-b border-[var(--border-subtle)] px-4 py-3">
              <div className="min-w-0">
                <div className="text-sm font-semibold text-[var(--fg)]">{t.itemOverride}</div>
                <div className="truncate font-mono text-xs text-[var(--fg-muted)]">
                  {overrideItem.name}
                </div>
              </div>
              <button
                type="button"
                aria-label={t.close}
                onClick={() => {
                  setOverrideItem(null);
                  setOverrideDraft(null);
                }}
                className="flex h-9 w-9 items-center justify-center rounded-lg text-[var(--fg-muted)] hover:bg-[var(--surface-hover)]"
              >
                <X className="h-4 w-4" />
              </button>
            </div>
            <div className="flex-1 overflow-y-auto p-4">
              <ConfigPanel
                config={overrideDraft}
                onChange={setOverrideDraft}
                activeCategory={
                  overrideItem.category === "other" ? "archive" : overrideItem.category
                }
                onCategoryChange={setActiveCategory}
                lang={lang}
                availableHwAccels={caps?.available_hw_accels}
                compact
              />
            </div>
            <div className="flex items-center justify-between gap-2 border-t border-[var(--border-subtle)] px-4 py-3">
              <button
                type="button"
                onClick={handleResetOverride}
                className="min-h-[40px] rounded-lg px-2 text-xs font-medium text-[var(--fg-muted)] transition-colors hover:text-[var(--fg)]"
              >
                {t.resetOverride}
              </button>
              <button
                type="button"
                onClick={handleApplyOverride}
                className="min-h-[40px] rounded-lg bg-[var(--accent)] px-5 py-2 text-xs font-semibold text-[var(--accent-fg)] transition-colors hover:bg-[var(--accent-hover)]"
              >
                {t.applyClose}
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Desktop Settings Dialog */}
      {showSettingsModal && (
        <div className="fixed inset-0 z-50 flex items-center justify-center p-4">
          <button
            type="button"
            tabIndex={-1}
            aria-label={t.close}
            onClick={() => setShowSettingsModal(false)}
            className="fixed inset-0 bg-black/60"
          />
          <div
            role="dialog"
            aria-modal="true"
            aria-label={t.tabs.settings}
            className="relative z-10 w-full max-w-md rounded-xl border border-[var(--border)] bg-[var(--surface)] shadow-xl"
          >
            <div className="flex items-center justify-between border-b border-[var(--border-subtle)] px-5 py-3.5">
              <h2 className="text-sm font-semibold text-[var(--fg)]">{t.tabs.settings}</h2>
              <button
                type="button"
                aria-label={t.close}
                onClick={() => setShowSettingsModal(false)}
                className="flex h-9 w-9 items-center justify-center rounded-lg text-[var(--fg-muted)] hover:bg-[var(--surface-hover)]"
              >
                <X className="h-4 w-4" />
              </button>
            </div>
            <div className="p-5">{renderSettingsContent()}</div>
          </div>
        </div>
      )}
    </div>
  );
}

export default App;
