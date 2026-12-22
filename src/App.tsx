import React, { useEffect, useMemo, useState } from "react";
import {
  CheckCircle2,
  Clock,
  FolderOpen,
  Globe,
  HardDrive,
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
  "target_size",
  "custom",
];

type MobileTab = "queue" | "modes" | "history" | "settings";

export function App() {
  const [lang, setLang] = useState<Lang>("pt");
  const [theme, setTheme] = useState<Theme>("dark");
  const [config, setConfig] = useState<CompressionConfig>(() => defaultConfig());
  const [activeCategory, setActiveCategory] = useState<FileCategory>("video");
  const [queue, setQueue] = useState<QueueItem[]>(() => {
    const params = new URLSearchParams(window.location.search);
    return params.get("demo") === "1" ? getDemoQueueItems() : [];
  });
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

  const t = COPY[lang];
  const runningInTauri = isTauri();

  // Sync theme class
  useEffect(() => {
    const html = document.documentElement;
    if (theme === "dark") {
      html.classList.add("dark");
      html.classList.remove("light");
    } else {
      html.classList.remove("dark");
      html.classList.add("light");
    }
  }, [theme]);

  // Load capabilities and listeners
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

  const handleStartBatch = async () => {
    const targets = queue.filter((i) => i.status === "queued" || i.status === "error" || i.status === "cancelled");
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

  // Filtered queue
  const filteredQueue = useMemo(() => {
    return queue.filter((i) => {
      if (filterCat !== "all" && i.category !== filterCat) return false;
      if (search.trim() && !i.name.toLowerCase().includes(search.trim().toLowerCase())) return false;
      return true;
    });
  }, [queue, filterCat, search]);

  // Stats
  const stats = useMemo(() => {
    const queuedCount = queue.filter((i) => i.status === "queued" || i.status === "error" || i.status === "cancelled").length;
    const runningCount = queue.filter((i) => i.status === "running").length;
    const doneItems = queue.filter((i) => i.status === "done");
    const totalOrig = doneItems.reduce((a, b) => a + b.size_bytes, 0);
    const totalComp = doneItems.reduce((a, b) => a + (b.compressed_size ?? b.size_bytes), 0);
    const saved = Math.max(0, totalOrig - totalComp);
    const savedPct = totalOrig > 0 ? Math.round((saved / totalOrig) * 1000) / 10 : 0;
    const totalQueueSize = queue.reduce((a, b) => a + b.size_bytes, 0);
    const avgProgress =
      queue.length > 0
        ? Math.round(queue.reduce((a, b) => a + (b.status === "done" ? 100 : b.progress), 0) / queue.length)
        : 0;
    return { queuedCount, runningCount, doneCount: doneItems.length, totalOrig, totalComp, saved, savedPct, totalQueueSize, avgProgress };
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

  const renderSettingsContent = () => (
    <div className="space-y-4">
      <div>
        <label className="block text-xs font-medium text-slate-600 dark:text-slate-400 mb-1.5">
          {t.outputFolder}
        </label>
        <div className="flex gap-2">
          <div className="flex-1 truncate rounded-lg border border-slate-300 dark:border-slate-700 bg-slate-50 dark:bg-slate-900 px-3 py-2 text-xs text-slate-700 dark:text-slate-300">
            {config.output_dir || t.sameAsInput}
          </div>
          {runningInTauri && (
            <button
              type="button"
              onClick={handleChooseOutputDir}
              className="rounded-lg bg-slate-200 dark:bg-slate-800 px-3 py-2 text-xs font-medium hover:bg-slate-300 dark:hover:bg-slate-700 transition"
            >
              {t.chooseFolder}
            </button>
          )}
        </div>
      </div>

      <div className="grid grid-cols-2 gap-3">
        <div>
          <label className="block text-xs font-medium text-slate-600 dark:text-slate-400 mb-1.5">
            {t.suffixLabel}
          </label>
          <input
            className="w-full rounded-lg border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 px-3 py-2 text-sm outline-none focus:border-cyan-500"
            value={config.output_suffix}
            onChange={(e) => setConfig((c) => ({ ...c, output_suffix: e.target.value }))}
          />
        </div>
        <div>
          <label className="block text-xs font-medium text-slate-600 dark:text-slate-400 mb-1.5">
            {t.workersLabel}
          </label>
          <select
            className="w-full rounded-lg border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 px-3 py-2 text-sm outline-none focus:border-cyan-500"
            value={config.concurrency}
            onChange={(e) => setConfig((c) => ({ ...c, concurrency: Number(e.target.value) }))}
          >
            <option value={0}>{t.autoLabel} ({caps?.cpu_count ?? 4} cores)</option>
            <option value={1}>1</option>
            <option value={2}>2</option>
            <option value={4}>4</option>
            <option value={6}>6</option>
            <option value={8}>8</option>
          </select>
        </div>
      </div>

      <label className="flex items-center justify-between text-sm py-1.5 cursor-pointer">
        <span>{t.keepSmaller}</span>
        <input
          type="checkbox"
          checked={config.keep_smaller_only}
          onChange={(e) => setConfig((c) => ({ ...c, keep_smaller_only: e.target.checked }))}
          className="h-4 w-4 accent-cyan-500"
        />
      </label>

      <label className="flex items-center justify-between text-sm py-1.5 cursor-pointer">
        <span>{t.overwrite}</span>
        <input
          type="checkbox"
          checked={config.overwrite}
          onChange={(e) => setConfig((c) => ({ ...c, overwrite: e.target.checked }))}
          className="h-4 w-4 accent-cyan-500"
        />
      </label>

      {runningInTauri && (
        <div className="rounded-xl border border-slate-200 dark:border-slate-800 p-3 space-y-2">
          <div className="flex items-center gap-2 text-xs font-medium">
            <span
              className={`h-2 w-2 rounded-full ${caps?.ffmpeg_available ? "bg-emerald-500" : "bg-amber-500"}`}
            />
            {caps?.ffmpeg_available ? t.ffmpegFound : t.ffmpegMissing}
          </div>
          {caps?.available_hw_accels && caps.available_hw_accels.length > 0 && (
            <div className="flex flex-wrap gap-1.5">
              {caps.available_hw_accels.map((hw) => (
                <span
                  key={hw}
                  className="rounded bg-slate-100 dark:bg-slate-800 px-2 py-0.5 text-[11px] font-mono uppercase text-slate-600 dark:text-slate-300"
                >
                  {hw}
                </span>
              ))}
            </div>
          )}
          <div className="flex gap-2 pt-1">
            <input
              className="flex-1 rounded-lg border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 px-2.5 py-1.5 text-xs outline-none focus:border-cyan-500"
              placeholder="C:\ffmpeg\bin\ffmpeg.exe"
              value={ffmpegInput}
              onChange={(e) => setFfmpegInput(e.target.value)}
            />
            <button
              type="button"
              onClick={handleSaveFfmpeg}
              className="rounded-lg bg-cyan-600 px-3 py-1.5 text-xs font-medium text-white hover:bg-cyan-500"
            >
              OK
            </button>
          </div>
        </div>
      )}

      <div className="flex items-center justify-between pt-2 border-t border-slate-200 dark:border-slate-800">
        <span className="text-xs text-slate-500">XCompactor v1.0.0 · @Nadizin</span>
        <div className="flex items-center gap-2">
          <button
            type="button"
            onClick={() => setLang(lang === "pt" ? "en" : "pt")}
            className="flex items-center gap-1 rounded-lg border border-slate-300 dark:border-slate-700 px-2.5 py-1.5 text-xs font-medium"
          >
            <Globe className="h-3.5 w-3.5" />
            {lang === "pt" ? "PT-BR" : "EN"}
          </button>
          <button
            type="button"
            onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
            className="rounded-lg border border-slate-300 dark:border-slate-700 p-1.5"
          >
            {theme === "dark" ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
          </button>
        </div>
      </div>
    </div>
  );

  return (
    <div
      className="flex h-full flex-col bg-slate-50 dark:bg-[#0B0E14] text-slate-900 dark:text-slate-100"
      onDragOver={onDragOver}
      onDragLeave={onDragLeave}
      onDrop={onDrop}
    >
      {/* Top Header */}
      <header
        className="flex shrink-0 items-center justify-between border-b border-slate-200 dark:border-slate-800/80 bg-white/90 dark:bg-[#0E131D]/90 backdrop-blur px-4 md:px-6 h-14"
        style={{ paddingTop: "var(--safe-top)" }}
      >
        <div className="flex items-center gap-2.5 min-w-0">
          <img src="/icon.svg" alt="XCompactor" className="h-8 w-8 rounded-lg shrink-0" />
          <div className="min-w-0">
            <div className="flex items-center gap-2">
              <h1 className="text-sm md:text-base font-semibold tracking-tight truncate">
                {t.appName}
              </h1>
              {!runningInTauri && (
                <span className="hidden sm:inline-flex rounded-full bg-cyan-500/15 border border-cyan-500/30 px-2 py-0.5 text-[10px] font-medium text-cyan-600 dark:text-cyan-300">
                  {t.browserModeBadge}
                </span>
              )}
            </div>
          </div>
        </div>

        <div className="flex items-center gap-1.5 md:gap-2">
          {/* Desktop savings pill */}
          {stats.saved > 0 && (
            <div className="hidden lg:flex items-center gap-2 rounded-full bg-emerald-500/12 border border-emerald-500/25 px-3 py-1 text-xs font-medium text-emerald-600 dark:text-emerald-400">
              <HardDrive className="h-3.5 w-3.5" />
              <span>
                -{formatBytes(stats.saved)} ({stats.savedPct}%)
              </span>
            </div>
          )}

          <button
            type="button"
            onClick={() => setLang(lang === "pt" ? "en" : "pt")}
            className="hidden md:flex items-center gap-1 rounded-lg px-2.5 py-1.5 text-xs font-medium text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition"
            title="Language"
          >
            <Globe className="h-4 w-4" />
            {lang.toUpperCase()}
          </button>

          <button
            type="button"
            onClick={() => setTheme(theme === "dark" ? "light" : "dark")}
            className="rounded-lg p-2 text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition"
            title="Theme"
          >
            {theme === "dark" ? <Sun className="h-4 w-4" /> : <Moon className="h-4 w-4" />}
          </button>

          <button
            type="button"
            onClick={() => setShowSettingsModal(true)}
            className="hidden md:flex rounded-lg p-2 text-slate-600 dark:text-slate-300 hover:bg-slate-100 dark:hover:bg-slate-800 transition"
            title={t.tabs.settings}
          >
            <Settings className="h-4 w-4" />
          </button>
        </div>
      </header>

      {/* Preset strip (Desktop & Mobile Modes/Queue) */}
      <div className={`shrink-0 border-b border-slate-200 dark:border-slate-800/70 bg-white dark:bg-[#0D121B] px-4 md:px-6 py-2.5 ${mobileTab === "history" || mobileTab === "settings" ? "hidden md:block" : ""}`}>
        <div className="flex items-center gap-2 overflow-x-auto no-scrollbar">
          <span className="hidden lg:inline text-xs font-medium text-slate-500 mr-1 shrink-0">
            {t.presetsLabel}:
          </span>
          {PRESET_LIST.map((preset) => {
            const active = config.preset === preset;
            const info = t.presets[preset];
            return (
              <button
                key={preset}
                type="button"
                onClick={() => handleSelectPreset(preset)}
                className={`shrink-0 rounded-lg px-3 py-1.5 text-left transition border min-h-[38px] ${
                  active
                    ? "bg-gradient-to-r from-cyan-500/20 to-indigo-500/20 border-cyan-500/50 text-cyan-700 dark:text-cyan-200"
                    : "bg-slate-100 dark:bg-slate-800/50 border-transparent text-slate-600 dark:text-slate-400 hover:bg-slate-200 dark:hover:bg-slate-800"
                }`}
              >
                <div className="text-xs font-semibold leading-tight">{info.name}</div>
                <div className="hidden xl:block text-[10px] opacity-75 leading-tight mt-0.5">
                  {info.desc}
                </div>
              </button>
            );
          })}
        </div>
      </div>

      {/* Main Content Area */}
      <main className="flex min-h-0 flex-1 overflow-hidden">
        {/* Left: Queue Column (Always on desktop, tab-controlled on mobile) */}
        <section
          className={`flex min-w-0 flex-1 flex-col overflow-hidden ${
            mobileTab !== "queue" ? "hidden md:flex" : "flex"
          }`}
        >
          {/* Queue Toolbar */}
          <div className="flex flex-wrap items-center justify-between gap-2 px-4 md:px-6 pt-3.5 pb-2">
            <div className="flex items-center gap-2">
              <button
                type="button"
                onClick={handleAddFiles}
                className="flex items-center gap-1.5 rounded-lg bg-gradient-to-r from-cyan-600 to-indigo-600 hover:from-cyan-500 hover:to-indigo-500 px-3.5 py-2 text-xs md:text-sm font-medium text-white shadow-sm transition min-h-[38px]"
              >
                <Plus className="h-4 w-4" />
                <span>{t.addFiles}</span>
              </button>
              {runningInTauri && (
                <button
                  type="button"
                  onClick={handleAddFolder}
                  className="hidden sm:flex items-center gap-1.5 rounded-lg border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 px-3 py-2 text-xs md:text-sm font-medium hover:bg-slate-100 dark:hover:bg-slate-800 transition min-h-[38px]"
                >
                  <FolderOpen className="h-4 w-4" />
                  <span>{t.addFolder}</span>
                </button>
              )}
            </div>

            <div className="flex items-center gap-2">
              <div className="relative hidden sm:block">
                <Search className="absolute left-2.5 top-1/2 -translate-y-1/2 h-3.5 w-3.5 text-slate-400" />
                <input
                  value={search}
                  onChange={(e) => setSearch(e.target.value)}
                  placeholder={t.searchPlaceholder}
                  className="rounded-lg border border-slate-300 dark:border-slate-700 bg-white dark:bg-slate-900 pl-8 pr-3 py-1.5 text-xs outline-none focus:border-cyan-500 w-44"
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
                  className="rounded-lg p-2 text-slate-400 hover:bg-slate-200 dark:hover:bg-slate-800 hover:text-slate-200"
                  title={t.clearDone}
                >
                  <CheckCircle2 className="h-4 w-4" />
                </button>
              )}
              {queue.length > 0 && !isProcessing && (
                <button
                  type="button"
                  onClick={() => setQueue([])}
                  className="rounded-lg p-2 text-slate-400 hover:bg-rose-500/15 hover:text-rose-400"
                  title={t.clearAll}
                >
                  <Trash2 className="h-4 w-4" />
                </button>
              )}
            </div>
          </div>

          {/* Category filter chips */}
          {queue.length > 0 && (
            <div className="flex items-center gap-1.5 overflow-x-auto no-scrollbar px-4 md:px-6 pb-2">
              {(["all", "video", "image", "audio", "pdf", "document", "archive"] as const).map((cat) => {
                const count =
                  cat === "all" ? queue.length : queue.filter((i) => i.category === cat).length;
                if (cat !== "all" && count === 0) return null;
                const active = filterCat === cat;
                return (
                  <button
                    key={cat}
                    type="button"
                    onClick={() => setFilterCat(cat)}
                    className={`shrink-0 rounded-full px-2.5 py-1 text-[11px] font-medium transition ${
                      active
                        ? "bg-slate-900 dark:bg-slate-100 text-white dark:text-slate-900"
                        : "bg-slate-200/70 dark:bg-slate-800/70 text-slate-600 dark:text-slate-400 hover:bg-slate-300 dark:hover:bg-slate-700"
                    }`}
                  >
                    {t.categories[cat]} ({count})
                  </button>
                );
              })}
            </div>
          )}

          {/* Queue list or Dropzone */}
          <div className="flex-1 overflow-y-auto px-4 md:px-6 pb-28 md:pb-6">
            {queue.length === 0 ? (
              <div
                onClick={handleAddFiles}
                className={`mt-4 flex h-[62%] min-h-[280px] cursor-pointer flex-col items-center justify-center rounded-2xl border-2 border-dashed p-8 text-center transition ${
                  isDragging
                    ? "border-cyan-400 bg-cyan-500/10"
                    : "border-slate-300 dark:border-slate-800 hover:border-cyan-500/50 hover:bg-slate-100/70 dark:hover:bg-slate-900/40"
                }`}
              >
                <div className="mb-4 flex h-16 w-16 items-center justify-center rounded-2xl bg-gradient-to-br from-cyan-500/20 to-indigo-500/20 border border-cyan-500/30">
                  <Upload className="h-7 w-7 text-cyan-500" />
                </div>
                <h2 className="text-base font-semibold">{t.dropTitle}</h2>
                <p className="mt-1.5 max-w-sm text-xs md:text-sm text-slate-500 dark:text-slate-400">
                  {t.dropHint}
                </p>
                <div className="mt-5 flex flex-wrap justify-center gap-1.5">
                  {["MP4", "MKV", "MOV", "WebM", "PNG", "JPG", "WebP", "AVIF", "PDF", "DOCX", "ZST", "7Z", "ZIP"].map(
                    (ext) => (
                      <span
                        key={ext}
                        className="rounded-md bg-slate-200/80 dark:bg-slate-800/80 px-2 py-0.5 text-[10px] font-mono text-slate-600 dark:text-slate-400"
                      >
                        {ext}
                      </span>
                    ),
                  )}
                </div>
              </div>
            ) : (
              <div className="space-y-2.5 pt-1">
                {filteredQueue.map((item) => (
                  <QueueCard
                    key={item.id}
                    item={item}
                    lang={lang}
                    onRemove={(id) => setQueue((prev) => prev.filter((i) => i.id !== id))}
                    onOpenOverride={handleOpenOverride}
                    onReveal={revealInFolder}
                    onCancel={handleCancelItem}
                  />
                ))}
              </div>
            )}
          </div>

          {/* Desktop bottom summary & action bar */}
          <div className="hidden md:flex shrink-0 items-center justify-between gap-4 border-t border-slate-200 dark:border-slate-800/80 bg-white dark:bg-[#0E131D] px-6 py-3.5">
            <div className="flex items-center gap-5 text-xs">
              <div>
                <div className="text-slate-500">{t.totalBefore}</div>
                <div className="font-semibold text-sm">
                  {formatBytes(stats.doneCount > 0 ? stats.totalOrig : stats.totalQueueSize)}
                </div>
              </div>
              {stats.doneCount > 0 && (
                <>
                  <div>
                    <div className="text-slate-500">{t.totalAfter}</div>
                    <div className="font-semibold text-sm text-emerald-500">
                      {formatBytes(stats.totalComp)}
                    </div>
                  </div>
                  <div>
                    <div className="text-slate-500">{t.saved}</div>
                    <div className="font-semibold text-sm text-emerald-500">
                      -{stats.savedPct}% ({formatBytes(stats.saved)})
                    </div>
                  </div>
                </>
              )}
              {isProcessing && (
                <div className="flex items-center gap-2 text-cyan-400">
                  <div className="h-1.5 w-28 overflow-hidden rounded-full bg-slate-800">
                    <div
                      className="h-full bg-gradient-to-r from-cyan-500 to-indigo-500 transition-all"
                      style={{ width: `${stats.avgProgress}%` }}
                    />
                  </div>
                  <span className="font-mono">{stats.avgProgress}%</span>
                </div>
              )}
            </div>

            <div className="flex items-center gap-2">
              {isProcessing ? (
                <button
                  type="button"
                  onClick={handleCancelAll}
                  className="flex items-center gap-2 rounded-xl bg-rose-600 hover:bg-rose-500 px-5 py-2.5 text-sm font-semibold text-white transition"
                >
                  <Square className="h-4 w-4 fill-current" />
                  {t.cancelAll}
                </button>
              ) : (
                <button
                  type="button"
                  disabled={stats.queuedCount === 0}
                  onClick={handleStartBatch}
                  className="flex items-center gap-2 rounded-xl bg-gradient-to-r from-cyan-500 to-indigo-500 hover:from-cyan-400 hover:to-indigo-400 disabled:opacity-40 disabled:cursor-not-allowed px-6 py-2.5 text-sm font-semibold text-white shadow-lg shadow-cyan-500/20 transition"
                >
                  <Play className="h-4 w-4 fill-current" />
                  {stats.queuedCount > 0 ? t.compressCount(stats.queuedCount) : t.compressAll}
                </button>
              )}
            </div>
          </div>
        </section>

        {/* Right Inspector Sidebar (Desktop) */}
        <aside className="hidden md:flex w-[340px] lg:w-[370px] shrink-0 flex-col border-l border-slate-200 dark:border-slate-800/80 bg-white dark:bg-[#0F141F]">
          <div className="flex items-center justify-between border-b border-slate-200 dark:border-slate-800/80 px-4 py-3">
            <div className="flex items-center gap-2 text-sm font-semibold">
              <Sliders className="h-4 w-4 text-cyan-500" />
              <span>{t.presets[config.preset].name}</span>
            </div>
            <span className="text-[11px] text-slate-500">
              {caps?.ffmpeg_available ? "FFmpeg OK" : runningInTauri ? "Core Rust" : "Web"}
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

        {/* Mobile Tabs: Modes */}
        {mobileTab === "modes" && (
          <section className="flex-1 overflow-y-auto p-4 pb-28 md:hidden">
            <div className="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#111622] p-4">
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

        {/* Mobile Tabs: History */}
        {mobileTab === "history" && (
          <section className="flex-1 overflow-y-auto p-4 pb-28 md:hidden">
            {history.length === 0 ? (
              <div className="flex h-64 flex-col items-center justify-center text-center text-slate-500">
                <Clock className="h-8 w-8 mb-2 opacity-50" />
                <p className="text-sm">{t.historyEmpty}</p>
              </div>
            ) : (
              <div className="space-y-2.5">
                {history.map((item) => (
                  <QueueCard
                    key={`${item.id}-${item.elapsed_ms}`}
                    item={item}
                    lang={lang}
                    onRemove={(id) => setHistory((h) => h.filter((i) => i.id !== id))}
                    onOpenOverride={handleOpenOverride}
                    onReveal={revealInFolder}
                    onCancel={() => {}}
                  />
                ))}
              </div>
            )}
          </section>
        )}

        {/* Mobile Tabs: Settings */}
        {mobileTab === "settings" && (
          <section className="flex-1 overflow-y-auto p-4 pb-28 md:hidden">
            <div className="rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#111622] p-4">
              {renderSettingsContent()}
            </div>
          </section>
        )}
      </main>

      {/* Mobile Floating Action Bar + Button */}
      <div
        className="fixed left-0 right-0 z-20 flex flex-col gap-2 px-4 md:hidden"
        style={{ bottom: "calc(64px + var(--safe-bottom) + 10px)" }}
      >
        {(isProcessing || (mobileTab === "queue" && stats.queuedCount > 0)) && (
          <div className="flex items-center justify-between gap-3 rounded-2xl border border-slate-200 dark:border-slate-700/80 bg-white/95 dark:bg-[#121826]/95 backdrop-blur px-4 py-2.5 shadow-xl">
            <div className="min-w-0">
              <div className="text-xs font-semibold">
                {isProcessing
                  ? `${t.running} ${stats.avgProgress}%`
                  : `${stats.queuedCount} ${lang === "pt" ? "na fila" : "queued"}`}
              </div>
              <div className="text-[11px] text-slate-500">
                {stats.saved > 0
                  ? `${t.saved}: -${formatBytes(stats.saved)} (${stats.savedPct}%)`
                  : formatBytes(stats.totalQueueSize)}
              </div>
            </div>
            {isProcessing ? (
              <button
                type="button"
                onClick={handleCancelAll}
                className="flex items-center gap-1.5 rounded-xl bg-rose-600 px-4 py-2.5 text-xs font-semibold text-white min-h-[42px]"
              >
                <Square className="h-3.5 w-3.5 fill-current" />
                {lang === "pt" ? "Parar" : "Stop"}
              </button>
            ) : (
              <button
                type="button"
                onClick={handleStartBatch}
                className="flex items-center gap-1.5 rounded-xl bg-gradient-to-r from-cyan-500 to-indigo-500 px-4 py-2.5 text-xs font-semibold text-white min-h-[42px]"
              >
                <Play className="h-3.5 w-3.5 fill-current" />
                {lang === "pt" ? "Compactar" : "Compress"}
              </button>
            )}
          </div>
        )}
      </div>

      {/* Mobile Bottom Navigation */}
      <nav
        className="fixed bottom-0 left-0 right-0 z-30 flex items-center justify-around border-t border-slate-200 dark:border-slate-800 bg-white/95 dark:bg-[#0D121B]/95 backdrop-blur md:hidden"
        style={{
          height: "calc(64px + var(--safe-bottom))",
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
              onClick={() => setMobileTab(tab.id)}
              className={`flex flex-col items-center justify-center gap-1 flex-1 h-full transition ${
                active ? "text-cyan-500" : "text-slate-500 dark:text-slate-400"
              }`}
            >
              {tab.icon}
              <span className="text-[11px] font-medium">{tab.label}</span>
            </button>
          );
        })}
      </nav>

      {/* Per-file Override Modal / Bottom Sheet */}
      {overrideItem && overrideDraft && (
        <div className="fixed inset-0 z-50 flex items-end md:items-center justify-center bg-black/60 backdrop-blur-sm">
          <div className="w-full md:max-w-md max-h-[88vh] flex flex-col rounded-t-2xl md:rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#111622] shadow-2xl">
            <div className="flex items-center justify-between border-b border-slate-200 dark:border-slate-800 px-4 py-3">
              <div className="min-w-0">
                <div className="text-sm font-semibold">{t.itemOverride}</div>
                <div className="truncate text-xs text-slate-500">{overrideItem.name}</div>
              </div>
              <button
                type="button"
                onClick={() => {
                  setOverrideItem(null);
                  setOverrideDraft(null);
                }}
                className="rounded-lg p-1.5 text-slate-400 hover:bg-slate-800"
              >
                <X className="h-4 w-4" />
              </button>
            </div>
            <div className="flex-1 overflow-y-auto p-4">
              <ConfigPanel
                config={overrideDraft}
                onChange={setOverrideDraft}
                activeCategory={overrideItem.category === "other" ? "archive" : overrideItem.category}
                onCategoryChange={setActiveCategory}
                lang={lang}
                availableHwAccels={caps?.available_hw_accels}
                compact
              />
            </div>
            <div className="flex items-center justify-between gap-2 border-t border-slate-200 dark:border-slate-800 px-4 py-3">
              <button
                type="button"
                onClick={handleResetOverride}
                className="text-xs font-medium text-slate-500 hover:text-slate-300"
              >
                {t.resetOverride}
              </button>
              <button
                type="button"
                onClick={handleApplyOverride}
                className="rounded-lg bg-cyan-600 hover:bg-cyan-500 px-5 py-2 text-xs font-semibold text-white"
              >
                {t.applyClose}
              </button>
            </div>
          </div>
        </div>
      )}

      {/* Desktop Settings Modal */}
      {showSettingsModal && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/60 backdrop-blur-sm p-4">
          <div className="w-full max-w-md rounded-2xl border border-slate-200 dark:border-slate-800 bg-white dark:bg-[#111622] shadow-2xl">
            <div className="flex items-center justify-between border-b border-slate-200 dark:border-slate-800 px-5 py-3.5">
              <h2 className="text-sm font-semibold">{t.tabs.settings}</h2>
              <button
                type="button"
                onClick={() => setShowSettingsModal(false)}
                className="rounded-lg p-1.5 text-slate-400 hover:bg-slate-800"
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
