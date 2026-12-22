import {
  BatchSummary,
  CompressionConfig,
  FileCategory,
  FileEntry,
  JobProgress,
  JobResult,
  QueueItem,
  SystemCapabilities,
} from "../types";

export const isTauri = (): boolean =>
  typeof window !== "undefined" &&
  ("__TAURI_INTERNALS__" in window || "__TAURI__" in window);

function guessCategoryFromName(name: string): FileCategory {
  const lower = name.toLowerCase();
  if (
    lower.endsWith(".tar.gz") ||
    lower.endsWith(".tar.xz") ||
    lower.endsWith(".tar.zst") ||
    lower.endsWith(".tar.bz2")
  ) {
    return "archive";
  }
  const ext = lower.includes(".") ? lower.split(".").pop() || "" : "";
  if (["mp4", "mkv", "mov", "avi", "webm", "flv", "wmv", "m4v", "mpg", "mpeg", "3gp", "ogv", "ts", "mts"].includes(ext)) return "video";
  if (["png", "jpg", "jpeg", "webp", "avif", "heic", "heif", "jxl", "gif", "bmp", "tif", "tiff", "ico", "tga", "qoi"].includes(ext)) return "image";
  if (["mp3", "wav", "flac", "ogg", "opus", "aac", "m4a", "wma", "aiff", "alac", "ac3"].includes(ext)) return "audio";
  if (ext === "pdf") return "pdf";
  if (["docx", "xlsx", "pptx", "odt", "ods", "odp", "epub", "svg", "json", "xml", "html", "css", "txt", "md", "csv"].includes(ext)) return "document";
  if (["zip", "7z", "zst", "gz", "bz2", "xz", "br", "tar", "tgz", "rar", "iso"].includes(ext)) return "archive";
  return "other";
}

export async function getSystemCapabilities(): Promise<SystemCapabilities> {
  if (isTauri()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<SystemCapabilities>("get_system_capabilities");
  }
  return {
    cpu_count: navigator.hardwareConcurrency || 4,
    os: /Android/i.test(navigator.userAgent) ? "android" : "web",
    is_mobile: /Android|iPhone|iPad|iPod/i.test(navigator.userAgent),
    ffmpeg_available: false,
    ffmpeg_path: null,
    ffprobe_path: null,
    ffmpeg_version: null,
    available_video_encoders: [],
    available_audio_encoders: [],
    available_hw_accels: ["cpu"],
    encoder_flags: {},
  };
}

export async function setCustomFfmpegPath(path: string | null): Promise<SystemCapabilities> {
  if (isTauri()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<SystemCapabilities>("set_custom_ffmpeg_path", { path });
  }
  return getSystemCapabilities();
}

export async function pickFiles(): Promise<FileEntry[]> {
  if (isTauri()) {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const { invoke } = await import("@tauri-apps/api/core");
    const selected = await open({ multiple: true, directory: false });
    if (!selected) return [];
    const paths = Array.isArray(selected) ? selected : [selected];
    return invoke<FileEntry[]>("inspect_files", { paths });
  }

  return new Promise((resolve) => {
    const input = document.createElement("input");
    input.type = "file";
    input.multiple = true;
    input.onchange = () => {
      const files = Array.from(input.files || []);
      resolve(
        files.map((f) => ({
          id: crypto.randomUUID(),
          path: f.name,
          name: f.name,
          extension: f.name.includes(".") ? f.name.split(".").pop()?.toLowerCase() || "" : "",
          size_bytes: f.size,
          category: guessCategoryFromName(f.name),
          browserFile: f,
        })),
      );
    };
    input.click();
  });
}

export async function pickFolderFiles(): Promise<FileEntry[]> {
  if (isTauri()) {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const { invoke } = await import("@tauri-apps/api/core");
    const selected = await open({ multiple: false, directory: true });
    if (!selected || Array.isArray(selected)) return [];
    return invoke<FileEntry[]>("inspect_files", { paths: [selected] });
  }
  return pickFiles();
}

export async function pickOutputFolder(): Promise<string | null> {
  if (isTauri()) {
    const { open } = await import("@tauri-apps/plugin-dialog");
    const selected = await open({ multiple: false, directory: true });
    if (!selected || Array.isArray(selected)) return null;
    return selected;
  }
  return null;
}

export async function inspectPaths(paths: string[]): Promise<FileEntry[]> {
  if (isTauri()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<FileEntry[]>("inspect_files", { paths });
  }
  return [];
}

export async function revealInFolder(path: string): Promise<void> {
  if (isTauri()) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("reveal_in_folder", { path });
  }
}

export async function cancelJob(id: string): Promise<void> {
  if (isTauri()) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("cancel_job", { id });
  }
}

export async function cancelAllJobs(): Promise<void> {
  if (isTauri()) {
    const { invoke } = await import("@tauri-apps/api/core");
    await invoke("cancel_all");
  }
}

export async function subscribeBatchEvents(handlers: {
  onProgress: (p: JobProgress) => void;
  onItemDone: (r: JobResult) => void;
  onBatchDone: (s: BatchSummary) => void;
}): Promise<() => void> {
  if (!isTauri()) return () => {};
  const { listen } = await import("@tauri-apps/api/event");
  const u1 = await listen<JobProgress>("xcompactor:progress", (e) => handlers.onProgress(e.payload));
  const u2 = await listen<JobResult>("xcompactor:item_done", (e) => handlers.onItemDone(e.payload));
  const u3 = await listen<BatchSummary>("xcompactor:batch_done", (e) => handlers.onBatchDone(e.payload));
  return () => {
    u1();
    u2();
    u3();
  };
}

export async function subscribeDragDrop(onPaths: (paths: string[]) => void): Promise<() => void> {
  if (!isTauri()) return () => {};
  const { getCurrentWebview } = await import("@tauri-apps/api/webview");
  const unlisten = await getCurrentWebview().onDragDropEvent((event) => {
    if (event.payload.type === "drop") {
      onPaths(event.payload.paths);
    }
  });
  return unlisten;
}

export async function startBatchCompression(
  items: QueueItem[],
  config: CompressionConfig,
  browserCallbacks?: {
    onProgress: (p: JobProgress) => void;
    onItemDone: (r: JobResult, downloadUrl?: string) => void;
  },
): Promise<BatchSummary> {
  if (isTauri()) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<BatchSummary>("start_batch_compression", {
      items: items.map((i) => ({
        id: i.id,
        path: i.path,
        override_config: i.override_config ?? null,
      })),
      config,
    });
  }

  // Real client-side image compression fallback in browser mode
  const start = performance.now();
  const results: JobResult[] = [];
  for (const item of items) {
    const t0 = performance.now();
    const cfg = item.override_config || config;
    browserCallbacks?.onProgress({
      id: item.id,
      status: "running",
      percent: 30,
      stage: item.category === "image" ? cfg.image.format : "web-preview",
    });

    if (item.category === "image" && item.browserFile) {
      try {
        const compressed = await compressImageInBrowser(item.browserFile, cfg);
        const url = URL.createObjectURL(compressed.blob);
        const saved = item.size_bytes - compressed.blob.size;
        const pct = item.size_bytes > 0 ? Math.round((saved / item.size_bytes) * 1000) / 10 : 0;
        const res: JobResult = {
          id: item.id,
          input_path: item.path,
          output_path: compressed.filename,
          status:
            cfg.keep_smaller_only && compressed.blob.size >= item.size_bytes
              ? "skipped_kept_original"
              : "done",
          original_size: item.size_bytes,
          compressed_size:
            cfg.keep_smaller_only && compressed.blob.size >= item.size_bytes
              ? item.size_bytes
              : compressed.blob.size,
          saved_bytes: Math.max(saved, 0),
          saved_percent: Math.max(pct, 0),
          elapsed_ms: Math.round(performance.now() - t0),
        };
        results.push(res);
        browserCallbacks?.onItemDone(res, url);
        continue;
      } catch (e) {
        const res: JobResult = {
          id: item.id,
          input_path: item.path,
          output_path: null,
          status: "error",
          original_size: item.size_bytes,
          compressed_size: 0,
          saved_bytes: 0,
          saved_percent: 0,
          elapsed_ms: Math.round(performance.now() - t0),
          error: String(e),
        };
        results.push(res);
        browserCallbacks?.onItemDone(res);
        continue;
      }
    }

    await new Promise((r) => setTimeout(r, 200));
    const ratio =
      cfg.preset === "extreme" ? 0.25 : cfg.preset === "high_compression" ? 0.38 : cfg.preset === "lossless" ? 0.88 : 0.52;
    const compSize = Math.round(item.size_bytes * ratio);
    const saved = item.size_bytes - compSize;
    const res: JobResult = {
      id: item.id,
      input_path: item.path,
      output_path: `${item.name}${cfg.output_suffix}`,
      status: "error",
      original_size: item.size_bytes,
      compressed_size: 0,
      saved_bytes: 0,
      saved_percent: 0,
      elapsed_ms: Math.round(performance.now() - t0),
      error: "Baixe o app nativo (.exe / .AppImage / .apk) para compactar este tipo de arquivo.",
    };
    void saved;
    results.push(res);
    browserCallbacks?.onItemDone(res);
  }

  return {
    total_files: results.length,
    succeeded: results.filter((r) => r.status === "done").length,
    skipped: results.filter((r) => r.status === "skipped_kept_original").length,
    failed: results.filter((r) => r.status === "error").length,
    cancelled: 0,
    total_original_size: results.reduce((a, b) => a + b.original_size, 0),
    total_compressed_size: results.reduce((a, b) => a + b.compressed_size, 0),
    total_saved_bytes: results.reduce((a, b) => a + b.saved_bytes, 0),
    total_saved_percent: 0,
    elapsed_ms: Math.round(performance.now() - start),
    results,
  };
}

async function compressImageInBrowser(
  file: File,
  config: CompressionConfig,
): Promise<{ blob: Blob; filename: string }> {
  const bitmap = await createImageBitmap(file);
  let w = bitmap.width;
  let h = bitmap.height;

  if (config.image.resize_mode === "percentage") {
    const scale = Math.max(0.05, Math.min(1, config.image.scale_percent / 100));
    w = Math.max(1, Math.round(w * scale));
    h = Math.max(1, Math.round(h * scale));
  } else if (config.image.resize_mode === "max_dimensions") {
    const ratio = Math.min(1, config.image.max_width / w, config.image.max_height / h);
    w = Math.max(1, Math.round(w * ratio));
    h = Math.max(1, Math.round(h * ratio));
  }

  const fmt = config.image.format === "jpeg" ? "image/jpeg" : config.image.format === "png" ? "image/png" : "image/webp";
  const ext = fmt === "image/jpeg" ? "jpg" : fmt === "image/png" ? "png" : "webp";
  const baseQuality = config.image.lossless
    ? 1
    : Math.max(0.05, Math.min(1, config.image.quality / 100));
  const maxBytes = config.size_limit_enabled
    ? Math.max(0.05, config.max_size_mb) * 1024 * 1024
    : null;

  const attempts = maxBytes
    ? [
        { q: baseQuality, scale: 1 },
        { q: baseQuality * 0.78, scale: 1 },
        { q: baseQuality * 0.58, scale: 1 },
        { q: baseQuality * 0.4, scale: 1 },
        { q: baseQuality * 0.3, scale: 0.75 },
        { q: baseQuality * 0.22, scale: 0.55 },
        { q: 0.12, scale: 0.4 },
        { q: 0.08, scale: 0.25 },
      ]
    : [{ q: baseQuality, scale: 1 }];

  let blob: Blob | null = null;
  for (const attempt of attempts) {
    const cw = Math.max(1, Math.round(w * attempt.scale));
    const ch = Math.max(1, Math.round(h * attempt.scale));
    const canvas = document.createElement("canvas");
    canvas.width = cw;
    canvas.height = ch;
    const ctx = canvas.getContext("2d")!;
    if (config.image.grayscale) {
      ctx.filter = "grayscale(100%)";
    }
    ctx.drawImage(bitmap, 0, 0, cw, ch);
    const q = Math.max(0.05, Math.min(1, attempt.q));
    blob = await new Promise<Blob>((resolve, reject) => {
      canvas.toBlob((b) => (b ? resolve(b) : reject(new Error("Canvas encode failed"))), fmt, q);
    });
    if (!maxBytes || blob.size <= maxBytes) break;
  }

  const stem = file.name.replace(/\.[^.]+$/, "");
  return { blob: blob!, filename: `${stem}${config.output_suffix}.${ext}` };
}
