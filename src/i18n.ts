import { CompressionConfig, CompressionPreset } from "./types";

export function formatBytes(bytes: number | null | undefined): string {
  if (bytes === null || bytes === undefined || !Number.isFinite(bytes)) return "—";
  const abs = Math.abs(bytes);
  if (abs === 0) return "0 B";
  const units = ["B", "KB", "MB", "GB", "TB"];
  const idx = Math.min(Math.floor(Math.log(abs) / Math.log(1024)), units.length - 1);
  const val = bytes / Math.pow(1024, idx);
  return `${val >= 100 || idx === 0 ? val.toFixed(0) : val.toFixed(1)} ${units[idx]}`;
}

export function formatDuration(secs: number | null | undefined): string {
  if (!secs || !Number.isFinite(secs)) return "";
  const total = Math.round(secs);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  if (h > 0) return `${h}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  return `${m}:${String(s).padStart(2, "0")}`;
}

export function defaultConfig(): CompressionConfig {
  return {
    preset: "balanced",
    video: {
      container: "mp4",
      codec: "h265",
      hw_accel: "auto",
      rate_mode: "crf",
      crf: 26,
      target_size_mb: 10,
      bitrate_kbps: 2500,
      speed_preset: "medium",
      pixel_format: "yuv420p",
      resolution: "original",
      custom_width: null,
      custom_height: null,
      fps: "original",
      audio_codec: "aac",
      audio_bitrate_kbps: 128,
      strip_metadata: true,
      faststart: true,
      two_pass: false,
    },
    image: {
      format: "webp",
      lossless: false,
      quality: 80,
      oxipng_level: 3,
      zopfli: false,
      progressive_jpeg: true,
      chroma_subsampling: "420",
      avif_speed: 6,
      resize_mode: "none",
      scale_percent: 100,
      max_width: 1920,
      max_height: 1080,
      grayscale: false,
      strip_metadata: true,
    },
    audio: {
      format: "opus",
      bitrate_kbps: 128,
      flac_level: 8,
      channels: "original",
      sample_rate: "original",
      strip_metadata: true,
    },
    pdf: {
      mode: "balanced",
      image_quality: 70,
      max_image_dimension: 1600,
      grayscale: false,
      strip_metadata: true,
      recompress_streams: true,
    },
    document: {
      recompress_office_media: true,
      image_quality: 75,
      max_image_dimension: 1600,
      minify_svg_json: true,
      zip_level: 9,
    },
    archive: {
      format: "zst",
      level: 9,
      zip_method: "zstd",
      bundle_mode: "individual",
      bundle_name: "xcompactor-bundle",
      extract_mode: false,
    },
    keep_smaller_only: true,
    preserve_structure: false,
    overwrite: false,
    output_suffix: "_xc",
    output_dir: null,
    concurrency: 0,
    force_archive_all: false,
  };
}

export function presetToConfig(preset: CompressionPreset, current: CompressionConfig): CompressionConfig {
  const base = defaultConfig();
  base.output_dir = current.output_dir;
  base.output_suffix = current.output_suffix;
  base.concurrency = current.concurrency;
  base.overwrite = current.overwrite;
  base.force_archive_all = current.force_archive_all;
  base.preset = preset;

  if (preset === "lossless") {
    base.video = { ...base.video, container: "mkv", codec: "h264", hw_accel: "cpu", rate_mode: "lossless", crf: 0, speed_preset: "slow", pixel_format: "original", audio_codec: "copy", strip_metadata: false };
    base.image = { ...base.image, format: "same", lossless: true, quality: 100, oxipng_level: 4, chroma_subsampling: "444", strip_metadata: false };
    base.audio = { ...base.audio, format: "flac", flac_level: 8, strip_metadata: false };
    base.pdf = { ...base.pdf, mode: "lossless", image_quality: 100, max_image_dimension: 3000, strip_metadata: false };
    base.document = { ...base.document, recompress_office_media: false, zip_level: 9 };
    base.archive = { ...base.archive, format: "zst", level: 15 };
  } else if (preset === "visually_lossless") {
    base.video = { ...base.video, container: "mp4", codec: "h265", crf: 20, speed_preset: "slow", pixel_format: "yuv420p10le", audio_bitrate_kbps: 192, strip_metadata: false };
    base.image = { ...base.image, format: "webp", quality: 92, oxipng_level: 4, chroma_subsampling: "444", strip_metadata: false };
    base.audio = { ...base.audio, format: "opus", bitrate_kbps: 192, strip_metadata: false };
    base.pdf = { ...base.pdf, mode: "balanced", image_quality: 88, max_image_dimension: 2400, strip_metadata: false };
    base.archive = { ...base.archive, format: "zst", level: 12 };
  } else if (preset === "high_compression") {
    base.video = { ...base.video, container: "mp4", codec: "h265", crf: 30, speed_preset: "slow", resolution: "1080p", audio_codec: "opus", audio_bitrate_kbps: 96 };
    base.image = { ...base.image, format: "avif", quality: 62, oxipng_level: 5, resize_mode: "max_dimensions", max_width: 1920, max_height: 1920 };
    base.audio = { ...base.audio, format: "opus", bitrate_kbps: 80 };
    base.pdf = { ...base.pdf, mode: "high", image_quality: 52, max_image_dimension: 1200 };
    base.document = { ...base.document, image_quality: 58, max_image_dimension: 1280 };
    base.archive = { ...base.archive, format: "sevenz", level: 9 };
  } else if (preset === "extreme") {
    base.video = { ...base.video, container: "mkv", codec: "av1", crf: 38, speed_preset: "medium", resolution: "720p", fps: "30", audio_codec: "opus", audio_bitrate_kbps: 48 };
    base.image = { ...base.image, format: "avif", quality: 38, oxipng_level: 6, zopfli: true, avif_speed: 4, resize_mode: "max_dimensions", max_width: 1280, max_height: 1280 };
    base.audio = { ...base.audio, format: "opus", bitrate_kbps: 32, channels: "mono", sample_rate: "24000" };
    base.pdf = { ...base.pdf, mode: "extreme", image_quality: 30, max_image_dimension: 850, grayscale: true };
    base.document = { ...base.document, image_quality: 35, max_image_dimension: 960 };
    base.archive = { ...base.archive, format: "sevenz", level: 9 };
  } else if (preset === "target_size") {
    base.video = { ...base.video, container: "mp4", codec: "h264", rate_mode: "target_size_mb", target_size_mb: 10, resolution: "720p", audio_bitrate_kbps: 96, two_pass: true };
    base.keep_smaller_only = false;
  } else if (preset === "custom") {
    return { ...current, preset: "custom" };
  }
  return base;
}

export const COPY = {
  pt: {
    appName: "XCompactor",
    subtitle: "Compactador universal rápido para vídeo, imagem, áudio, PDF e arquivos",
    addFiles: "Adicionar arquivos",
    addFolder: "Pasta",
    dropTitle: "Solte seus arquivos aqui",
    dropHint: "Vídeos, imagens, áudios, PDFs, Office, SVG, JSON ou qualquer arquivo em lote",
    compressAll: "Compactar tudo",
    compressCount: (n: number) => `Compactar (${n})`,
    cancelAll: "Cancelar lote",
    clearDone: "Limpar concluídos",
    clearAll: "Limpar fila",
    searchPlaceholder: "Filtrar arquivos...",
    emptyQueue: "Nenhum arquivo na fila",
    emptyQueueSub: "Selecione vários arquivos ou arraste para cá para começar.",
    presetsLabel: "Modo de compressão",
    presets: {
      lossless: { name: "Sem perda", desc: "Zero perda de qualidade" },
      visually_lossless: { name: "Visual intacto", desc: "Quase idêntico ao original" },
      balanced: { name: "Equilibrado", desc: "Boa redução e nitidez" },
      high_compression: { name: "Alta", desc: "Arquivos bem menores" },
      extreme: { name: "Agressivo", desc: "Redução máxima" },
      target_size: { name: "Tamanho alvo", desc: "Limite exato em MB" },
      custom: { name: "Manual", desc: "Ajuste fino por parâmetro" },
    },
    tabs: {
      queue: "Fila",
      modes: "Modos",
      history: "Histórico",
      settings: "Ajustes",
    },
    categories: {
      all: "Todos",
      video: "Vídeo",
      image: "Imagem",
      audio: "Áudio",
      pdf: "PDF",
      document: "Docs",
      archive: "Arquivos",
      other: "Outros",
    },
    advanced: "Controles avançados",
    outputFolder: "Pasta de saída",
    sameAsInput: "Mesma pasta do arquivo",
    chooseFolder: "Escolher",
    keepSmaller: "Manter original se não diminuir",
    overwrite: "Sobrescrever arquivo existente",
    forceArchiveAll: "Empacotar tudo como arquivo (.zst/.7z/.zip)",
    extractMode: "Modo extração (descompactar)",
    saved: "Economia",
    totalBefore: "Original",
    totalAfter: "Compactado",
    ready: "Pronto",
    running: "Processando",
    done: "Concluído",
    skipped: "Original mantido",
    cancelled: "Cancelado",
    error: "Erro",
    openFolder: "Abrir pasta",
    download: "Baixar",
    itemOverride: "Ajuste individual",
    resetOverride: "Usar padrão global",
    applyClose: "Aplicar",
    historyEmpty: "Nenhuma compressão concluída nesta sessão",
    ffmpegFound: "FFmpeg detectado",
    ffmpegMissing: "FFmpeg não encontrado (vídeo/áudio requerem FFmpeg)",
    browserModeBadge: "Modo Web (preview + imagens reais)",
    workersLabel: "Threads simultâneas",
    autoLabel: "Auto",
    suffixLabel: "Sufixo de saída",
  },
  en: {
    appName: "XCompactor",
    subtitle: "Fast universal compressor for video, image, audio, PDF and archives",
    addFiles: "Add files",
    addFolder: "Folder",
    dropTitle: "Drop your files here",
    dropHint: "Videos, images, audio, PDFs, Office, SVG, JSON or any batch of files",
    compressAll: "Compress all",
    compressCount: (n: number) => `Compress (${n})`,
    cancelAll: "Cancel batch",
    clearDone: "Clear done",
    clearAll: "Clear queue",
    searchPlaceholder: "Filter files...",
    emptyQueue: "Queue is empty",
    emptyQueueSub: "Select multiple files or drag them here to start.",
    presetsLabel: "Compression mode",
    presets: {
      lossless: { name: "Lossless", desc: "Zero quality loss" },
      visually_lossless: { name: "Near-lossless", desc: "Almost identical" },
      balanced: { name: "Balanced", desc: "Good savings & clarity" },
      high_compression: { name: "High", desc: "Much smaller files" },
      extreme: { name: "Aggressive", desc: "Maximum reduction" },
      target_size: { name: "Target size", desc: "Exact MB limit" },
      custom: { name: "Custom", desc: "Fine manual tuning" },
    },
    tabs: {
      queue: "Queue",
      modes: "Modes",
      history: "History",
      settings: "Settings",
    },
    categories: {
      all: "All",
      video: "Video",
      image: "Image",
      audio: "Audio",
      pdf: "PDF",
      document: "Docs",
      archive: "Archives",
      other: "Other",
    },
    advanced: "Advanced controls",
    outputFolder: "Output folder",
    sameAsInput: "Same folder as input",
    chooseFolder: "Browse",
    keepSmaller: "Keep original if not smaller",
    overwrite: "Overwrite existing file",
    forceArchiveAll: "Pack everything into archive (.zst/.7z/.zip)",
    extractMode: "Extract mode (decompress)",
    saved: "Saved",
    totalBefore: "Original",
    totalAfter: "Compressed",
    ready: "Ready",
    running: "Processing",
    done: "Done",
    skipped: "Kept original",
    cancelled: "Cancelled",
    error: "Error",
    openFolder: "Open folder",
    download: "Download",
    itemOverride: "Per-file override",
    resetOverride: "Use global config",
    applyClose: "Apply",
    historyEmpty: "No completed jobs in this session",
    ffmpegFound: "FFmpeg detected",
    ffmpegMissing: "FFmpeg not found (video/audio need FFmpeg)",
    browserModeBadge: "Web Mode (preview + real images)",
    workersLabel: "Parallel workers",
    autoLabel: "Auto",
    suffixLabel: "Output suffix",
  },
};

export function getDemoQueueItems(): import("./types").QueueItem[] {
  return [
    {
      id: "demo-1",
      path: "C:/Videos/gameplay_match_4k.mp4",
      name: "gameplay_match_4k.mp4",
      extension: "mp4",
      size_bytes: 184_549_376,
      category: "video",
      probe: { duration_secs: 142, width: 3840, height: 2160, fps: 60, video_codec: "h264" },
      status: "done",
      progress: 100,
      stage: "libx265",
      compressed_size: 42_991_616,
      saved_bytes: 141_557_760,
      saved_percent: 76.7,
      elapsed_ms: 18400,
      output_path: "C:/Videos/gameplay_match_4k_xc.mp4",
    },
    {
      id: "demo-2",
      path: "C:/Photos/banner_raw_render.png",
      name: "banner_raw_render.png",
      extension: "png",
      size_bytes: 14_680_064,
      category: "image",
      status: "done",
      progress: 100,
      stage: "avif",
      compressed_size: 1_992_294,
      saved_bytes: 12_687_770,
      saved_percent: 86.4,
      elapsed_ms: 620,
      output_path: "C:/Photos/banner_raw_render_xc.avif",
    },
    {
      id: "demo-3",
      path: "C:/Docs/relatorio_anual_2026.pdf",
      name: "relatorio_anual_2026.pdf",
      extension: "pdf",
      size_bytes: 28_311_552,
      category: "pdf",
      status: "done",
      progress: 100,
      stage: "DCTDecode",
      compressed_size: 6_815_744,
      saved_bytes: 21_495_808,
      saved_percent: 75.9,
      elapsed_ms: 910,
      output_path: "C:/Docs/relatorio_anual_2026_xc.pdf",
    },
    {
      id: "demo-4",
      path: "C:/Audio/podcast_ep12_master.wav",
      name: "podcast_ep12_master.wav",
      extension: "wav",
      size_bytes: 96_468_992,
      category: "audio",
      probe: { duration_secs: 540, audio_codec: "pcm_s16le" },
      status: "running",
      progress: 64,
      stage: "Audio (opus)",
      speed: "14.2x",
      eta_secs: 13,
    },
    {
      id: "demo-5",
      path: "C:/Backups/projeto_assets_bundle.tar",
      name: "projeto_assets_bundle.tar",
      extension: "tar",
      size_bytes: 245_366_784,
      category: "archive",
      status: "queued",
      progress: 0,
      stage: "",
    },
  ];
}
