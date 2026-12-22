import React, { useId, useState } from "react";
import {
  Archive,
  ChevronDown,
  ChevronUp,
  FileCode2,
  FileText,
  Film,
  Gauge,
  Image as ImageIcon,
  Music,
  SlidersHorizontal,
} from "lucide-react";
import {
  ArchiveFormat,
  AudioOutputFormat,
  CompressionConfig,
  FileCategory,
  HwAccel,
  ImageOutputFormat,
  Lang,
  PdfMode,
  VideoAudioCodec,
  VideoCodec,
  VideoContainer,
  VideoFps,
  VideoPixelFormat,
  VideoRateMode,
  VideoResolution,
  VideoSpeedPreset,
  ZipMethod,
} from "../types";
import { COPY } from "../i18n";

interface ConfigPanelProps {
  config: CompressionConfig;
  onChange: (next: CompressionConfig) => void;
  activeCategory: FileCategory;
  onCategoryChange: (cat: FileCategory) => void;
  lang: Lang;
  availableHwAccels?: string[];
  compact?: boolean;
}

const CAT_TABS: {
  id: FileCategory;
  icon: React.ReactNode;
  labelKey: keyof typeof COPY.pt.categories;
}[] = [
  { id: "video", icon: <Film className="h-3.5 w-3.5 shrink-0" />, labelKey: "video" },
  { id: "image", icon: <ImageIcon className="h-3.5 w-3.5 shrink-0" />, labelKey: "image" },
  { id: "audio", icon: <Music className="h-3.5 w-3.5 shrink-0" />, labelKey: "audio" },
  { id: "pdf", icon: <FileText className="h-3.5 w-3.5 shrink-0" />, labelKey: "pdf" },
  { id: "document", icon: <FileCode2 className="h-3.5 w-3.5 shrink-0" />, labelKey: "document" },
  { id: "archive", icon: <Archive className="h-3.5 w-3.5 shrink-0" />, labelKey: "archive" },
];

const SIZE_LIMIT_PRESETS = [
  { mb: 8, label: "8 MB Discord" },
  { mb: 10, label: "10 MB" },
  { mb: 16, label: "16 MB WhatsApp" },
  { mb: 25, label: "25 MB Email" },
  { mb: 50, label: "50 MB" },
];

const selectCls =
  "w-full rounded-lg border border-[var(--border)] bg-[var(--bg)] px-3 py-2 text-base md:text-sm text-[var(--fg)] transition-colors hover:border-[var(--fg-subtle)]";
const labelCls = "block text-xs font-medium text-[var(--fg-muted)] mb-1.5";

function Toggle({
  checked,
  onChange,
  label,
}: {
  checked: boolean;
  onChange: (v: boolean) => void;
  label: string;
}) {
  const id = useId();
  return (
    <div className="flex items-center justify-between gap-3 py-2 text-sm text-[var(--fg)]">
      <label htmlFor={id} className="cursor-pointer select-none">
        {label}
      </label>
      <button
        id={id}
        type="button"
        role="switch"
        aria-checked={checked}
        onClick={() => onChange(!checked)}
        className={`relative inline-flex h-6 w-11 shrink-0 items-center rounded-full border transition-colors ${
          checked
            ? "border-[var(--accent)] bg-[var(--accent)]"
            : "border-[var(--border)] bg-[var(--surface-raised)]"
        }`}
      >
        <span
          className={`inline-block h-4 w-4 rounded-full shadow transition-transform ${
            checked
              ? "translate-x-5.5 bg-[var(--accent-fg)]"
              : "translate-x-0.5 bg-[var(--fg-muted)]"
          }`}
        />
      </button>
    </div>
  );
}

export const ConfigPanel: React.FC<ConfigPanelProps> = ({
  config,
  onChange,
  activeCategory,
  onCategoryChange,
  lang,
  availableHwAccels = ["cpu"],
  compact = false,
}) => {
  const t = COPY[lang];
  const uid = useId();
  const [showAdvanced, setShowAdvanced] = useState(false);

  const patch = (updater: (c: CompressionConfig) => CompressionConfig) => {
    const next = updater({ ...config, preset: "custom" });
    onChange(next);
  };

  return (
    <div className="flex flex-col gap-4">
      {/* 3x2 grid keeps all 6 categories visible with no hidden horizontal overflow */}
      <div
        className="grid grid-cols-3 gap-1.5"
        role="tablist"
        aria-label={lang === "pt" ? "Categoria de compressão" : "Compression category"}
      >
        {CAT_TABS.map((tab) => {
          const active = activeCategory === tab.id;
          return (
            <button
              key={tab.id}
              type="button"
              role="tab"
              aria-selected={active}
              onClick={() => onCategoryChange(tab.id)}
              className={`flex min-h-[40px] items-center justify-center gap-1.5 rounded-lg border px-2 py-2 text-xs font-medium transition-colors ${
                active
                  ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]"
                  : "border-[var(--border-subtle)] bg-[var(--surface-raised)] text-[var(--fg-muted)] hover:border-[var(--border)] hover:text-[var(--fg)]"
              }`}
            >
              {tab.icon}
              <span className="truncate">{t.categories[tab.labelKey]}</span>
            </button>
          );
        })}
      </div>

      {/* Global max file size limit: a parameter, not a separate mode/tab */}
      <div
        className={`rounded-lg border p-3 transition-colors ${
          config.size_limit_enabled
            ? "border-[var(--accent-border)] bg-[var(--accent-soft)]"
            : "border-[var(--border-subtle)] bg-[var(--surface-raised)]"
        }`}
      >
        <div className="flex items-start justify-between gap-3">
          <label
            htmlFor={`${uid}-size-limit`}
            className="flex cursor-pointer select-none items-start gap-2"
          >
            <input
              id={`${uid}-size-limit`}
              type="checkbox"
              checked={config.size_limit_enabled}
              onChange={(e) =>
                patch((c) => ({ ...c, size_limit_enabled: e.target.checked }))
              }
              className="mt-0.5 h-4 w-4 shrink-0 accent-[var(--accent)]"
            />
            <span>
              <span className="flex items-center gap-1.5 text-xs font-semibold text-[var(--fg)]">
                <Gauge className="h-3.5 w-3.5 text-[var(--accent)]" />
                {t.maxSizeTitle}
              </span>
              <span className="mt-0.5 block text-[11px] leading-snug text-[var(--fg-subtle)]">
                {t.maxSizeHint}
              </span>
            </span>
          </label>
        </div>

        {config.size_limit_enabled && (
          <div className="mt-3 space-y-2">
            <div className="relative">
              <input
                id={`${uid}-max-size`}
                type="number"
                min={0.1}
                step={0.5}
                inputMode="decimal"
                aria-label={`${t.maxSizeTitle} (${t.maxSizeUnit})`}
                className={`${selectCls} pr-12 font-mono tabular-nums`}
                value={config.max_size_mb}
                onChange={(e) =>
                  patch((c) => ({
                    ...c,
                    max_size_mb: Math.max(0.1, Number(e.target.value) || 1),
                  }))
                }
              />
              <span className="pointer-events-none absolute right-3 top-1/2 -translate-y-1/2 text-xs font-medium text-[var(--fg-subtle)]">
                {t.maxSizeUnit}
              </span>
            </div>
            <div className="flex flex-wrap gap-1.5">
              {SIZE_LIMIT_PRESETS.map((p) => (
                <button
                  key={p.mb}
                  type="button"
                  onClick={() =>
                    patch((c) => ({
                      ...c,
                      size_limit_enabled: true,
                      max_size_mb: p.mb,
                    }))
                  }
                  className={`rounded-md border px-2.5 py-1.5 font-mono text-xs font-medium transition-colors ${
                    config.max_size_mb === p.mb
                      ? "border-[var(--accent-border)] bg-[var(--accent-soft)] text-[var(--accent)]"
                      : "border-[var(--border)] bg-[var(--surface)] text-[var(--fg-muted)] hover:text-[var(--fg)]"
                  }`}
                >
                  {p.label}
                </button>
              ))}
            </div>
          </div>
        )}
      </div>

      {/* Category controls */}
      <div className={compact ? "space-y-3" : "space-y-4"}>
        {activeCategory === "video" && (
          <>
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label htmlFor={`${uid}-v-container`} className={labelCls}>
                  {lang === "pt" ? "Formato" : "Container"}
                </label>
                <select
                  id={`${uid}-v-container`}
                  className={selectCls}
                  value={config.video.container}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      video: { ...c.video, container: e.target.value as VideoContainer },
                    }))
                  }
                >
                  <option value="same">{lang === "pt" ? "Mesmo" : "Same"}</option>
                  <option value="mp4">MP4</option>
                  <option value="mkv">MKV</option>
                  <option value="webm">WebM</option>
                  <option value="mov">MOV</option>
                  <option value="avi">AVI</option>
                  <option value="gif">GIF</option>
                </select>
              </div>
              <div>
                <label htmlFor={`${uid}-v-codec`} className={labelCls}>
                  Codec
                </label>
                <select
                  id={`${uid}-v-codec`}
                  className={selectCls}
                  value={config.video.codec}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      video: { ...c.video, codec: e.target.value as VideoCodec },
                    }))
                  }
                >
                  <option value="auto">Auto (H.264)</option>
                  <option value="h264">H.264 (AVC)</option>
                  <option value="h265">H.265 (HEVC)</option>
                  <option value="av1">AV1 (SVT-AV1)</option>
                  <option value="vp9">VP9</option>
                  <option value="copy">{lang === "pt" ? "Copiar (Remux)" : "Copy (Remux)"}</option>
                  <option value="gif">GIF (palette)</option>
                </select>
              </div>
            </div>

            <div className="grid grid-cols-2 gap-3">
              <div>
                <label htmlFor={`${uid}-v-rate`} className={labelCls}>
                  {lang === "pt" ? "Controle de taxa" : "Rate control"}
                </label>
                <select
                  id={`${uid}-v-rate`}
                  className={selectCls}
                  value={config.video.rate_mode}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      video: { ...c.video, rate_mode: e.target.value as VideoRateMode },
                    }))
                  }
                >
                  <option value="crf">{lang === "pt" ? "Qualidade (CRF)" : "Quality (CRF)"}</option>
                  <option value="bitrate_kbps">Bitrate (kbps)</option>
                  <option value="lossless">{lang === "pt" ? "Sem perda" : "Lossless"}</option>
                </select>
              </div>
              <div>
                <label htmlFor={`${uid}-v-res`} className={labelCls}>
                  {lang === "pt" ? "Resolução" : "Resolution"}
                </label>
                <select
                  id={`${uid}-v-res`}
                  className={selectCls}
                  value={config.video.resolution}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      video: { ...c.video, resolution: e.target.value as VideoResolution },
                    }))
                  }
                >
                  <option value="original">Original</option>
                  <option value="2160p">4K (2160p)</option>
                  <option value="1440p">1440p</option>
                  <option value="1080p">1080p</option>
                  <option value="720p">720p</option>
                  <option value="480p">480p</option>
                  <option value="360p">360p</option>
                  <option value="custom">{lang === "pt" ? "Personalizada" : "Custom"}</option>
                </select>
              </div>
            </div>

            {config.video.rate_mode === "crf" && config.video.codec !== "copy" && (
              <div>
                <div className="mb-1 flex items-center justify-between text-xs">
                  <label htmlFor={`${uid}-v-crf`} className="font-medium text-[var(--fg-muted)]">
                    CRF{" "}
                    <span className="font-mono tabular-nums text-[var(--fg)]">
                      {config.video.crf}
                    </span>
                  </label>
                  <span className="text-[var(--fg-subtle)]">{t.crfScaleHint}</span>
                </div>
                <input
                  id={`${uid}-v-crf`}
                  type="range"
                  min={0}
                  max={51}
                  value={config.video.crf}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      video: { ...c.video, crf: Number(e.target.value) },
                    }))
                  }
                  className="w-full"
                />
              </div>
            )}

            {config.video.rate_mode === "bitrate_kbps" && (
              <div>
                <label htmlFor={`${uid}-v-kbps`} className={labelCls}>
                  Bitrate (kbps)
                </label>
                <input
                  id={`${uid}-v-kbps`}
                  type="number"
                  min={100}
                  max={50000}
                  step={100}
                  className={`${selectCls} font-mono tabular-nums`}
                  value={config.video.bitrate_kbps}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      video: {
                        ...c.video,
                        bitrate_kbps: Math.max(100, Number(e.target.value) || 1500),
                      },
                    }))
                  }
                />
              </div>
            )}

            {config.video.resolution === "custom" && (
              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label htmlFor={`${uid}-v-cw`} className={labelCls}>
                    {t.maxWidth}
                  </label>
                  <input
                    id={`${uid}-v-cw`}
                    type="number"
                    className={`${selectCls} font-mono tabular-nums`}
                    placeholder="1280"
                    value={config.video.custom_width ?? ""}
                    onChange={(e) =>
                      patch((c) => ({
                        ...c,
                        video: {
                          ...c.video,
                          custom_width: e.target.value ? Number(e.target.value) : null,
                        },
                      }))
                    }
                  />
                </div>
                <div>
                  <label htmlFor={`${uid}-v-ch`} className={labelCls}>
                    {t.maxHeight}
                  </label>
                  <input
                    id={`${uid}-v-ch`}
                    type="number"
                    className={`${selectCls} font-mono tabular-nums`}
                    placeholder="720"
                    value={config.video.custom_height ?? ""}
                    onChange={(e) =>
                      patch((c) => ({
                        ...c,
                        video: {
                          ...c.video,
                          custom_height: e.target.value ? Number(e.target.value) : null,
                        },
                      }))
                    }
                  />
                </div>
              </div>
            )}

            <button
              type="button"
              aria-expanded={showAdvanced}
              onClick={() => setShowAdvanced((v) => !v)}
              className="flex min-h-[40px] w-full items-center justify-between rounded-lg border border-[var(--border-subtle)] bg-[var(--surface-raised)] px-3 py-2 text-xs font-medium text-[var(--fg-muted)] transition-colors hover:border-[var(--border)] hover:text-[var(--fg)]"
            >
              <span className="flex items-center gap-1.5">
                <SlidersHorizontal className="h-3.5 w-3.5" />
                {t.advanced}
              </span>
              {showAdvanced ? <ChevronUp className="h-4 w-4" /> : <ChevronDown className="h-4 w-4" />}
            </button>

            {showAdvanced && (
              <div className="space-y-3 border-t border-[var(--border-subtle)] pt-3">
                <div className="grid grid-cols-2 gap-3">
                  <div>
                    <label htmlFor={`${uid}-v-hw`} className={labelCls}>
                      {lang === "pt" ? "Aceleração GPU" : "HW accel"}
                    </label>
                    <select
                      id={`${uid}-v-hw`}
                      className={selectCls}
                      value={config.video.hw_accel}
                      onChange={(e) =>
                        patch((c) => ({
                          ...c,
                          video: { ...c.video, hw_accel: e.target.value as HwAccel },
                        }))
                      }
                    >
                      <option value="auto">Auto</option>
                      <option value="cpu">CPU</option>
                      <option value="nvenc" disabled={!availableHwAccels.includes("nvenc")}>
                        NVIDIA NVENC
                      </option>
                      <option value="amf" disabled={!availableHwAccels.includes("amf")}>
                        AMD AMF
                      </option>
                      <option value="qsv" disabled={!availableHwAccels.includes("qsv")}>
                        Intel QSV
                      </option>
                      <option value="vaapi" disabled={!availableHwAccels.includes("vaapi")}>
                        VAAPI (Linux)
                      </option>
                    </select>
                  </div>
                  <div>
                    <label htmlFor={`${uid}-v-speed`} className={labelCls}>
                      {lang === "pt" ? "Velocidade" : "Speed preset"}
                    </label>
                    <select
                      id={`${uid}-v-speed`}
                      className={selectCls}
                      value={config.video.speed_preset}
                      onChange={(e) =>
                        patch((c) => ({
                          ...c,
                          video: {
                            ...c.video,
                            speed_preset: e.target.value as VideoSpeedPreset,
                          },
                        }))
                      }
                    >
                      {[
                        "ultrafast",
                        "superfast",
                        "veryfast",
                        "faster",
                        "fast",
                        "medium",
                        "slow",
                        "slower",
                        "veryslow",
                      ].map((p) => (
                        <option key={p} value={p}>
                          {p}
                        </option>
                      ))}
                    </select>
                  </div>
                </div>
                <div className="grid grid-cols-2 gap-3">
                  <div>
                    <label htmlFor={`${uid}-v-fps`} className={labelCls}>
                      FPS
                    </label>
                    <select
                      id={`${uid}-v-fps`}
                      className={selectCls}
                      value={config.video.fps}
                      onChange={(e) =>
                        patch((c) => ({
                          ...c,
                          video: { ...c.video, fps: e.target.value as VideoFps },
                        }))
                      }
                    >
                      <option value="original">Original</option>
                      <option value="60">60 fps</option>
                      <option value="30">30 fps</option>
                      <option value="24">24 fps</option>
                      <option value="15">15 fps</option>
                    </select>
                  </div>
                  <div>
                    <label htmlFor={`${uid}-v-pix`} className={labelCls}>
                      Pixel format
                    </label>
                    <select
                      id={`${uid}-v-pix`}
                      className={selectCls}
                      value={config.video.pixel_format}
                      onChange={(e) =>
                        patch((c) => ({
                          ...c,
                          video: {
                            ...c.video,
                            pixel_format: e.target.value as VideoPixelFormat,
                          },
                        }))
                      }
                    >
                      <option value="original">Original</option>
                      <option value="yuv420p">8-bit (yuv420p)</option>
                      <option value="yuv420p10le">10-bit (yuv420p10le)</option>
                    </select>
                  </div>
                </div>
                <div className="grid grid-cols-2 gap-3">
                  <div>
                    <label htmlFor={`${uid}-v-acodec`} className={labelCls}>
                      {lang === "pt" ? "Codec de áudio" : "Audio codec"}
                    </label>
                    <select
                      id={`${uid}-v-acodec`}
                      className={selectCls}
                      value={config.video.audio_codec}
                      onChange={(e) =>
                        patch((c) => ({
                          ...c,
                          video: {
                            ...c.video,
                            audio_codec: e.target.value as VideoAudioCodec,
                          },
                        }))
                      }
                    >
                      <option value="copy">{lang === "pt" ? "Copiar" : "Copy"}</option>
                      <option value="aac">AAC</option>
                      <option value="opus">Opus</option>
                      <option value="mp3">MP3</option>
                      <option value="flac">FLAC</option>
                      <option value="none">{lang === "pt" ? "Remover áudio" : "Mute"}</option>
                    </select>
                  </div>
                  <div>
                    <label htmlFor={`${uid}-v-akbps`} className={labelCls}>
                      Audio kbps
                    </label>
                    <input
                      id={`${uid}-v-akbps`}
                      type="number"
                      min={24}
                      max={512}
                      step={16}
                      className={`${selectCls} font-mono tabular-nums`}
                      value={config.video.audio_bitrate_kbps}
                      onChange={(e) =>
                        patch((c) => ({
                          ...c,
                          video: {
                            ...c.video,
                            audio_bitrate_kbps: Number(e.target.value) || 96,
                          },
                        }))
                      }
                    />
                  </div>
                </div>
                <div className="divide-y divide-[var(--border-subtle)]">
                  <Toggle
                    checked={config.video.two_pass}
                    onChange={(v) => patch((c) => ({ ...c, video: { ...c.video, two_pass: v } }))}
                    label={lang === "pt" ? "Encoding em 2 passagens (2-pass)" : "Two-pass encoding"}
                  />
                  <Toggle
                    checked={config.video.faststart}
                    onChange={(v) => patch((c) => ({ ...c, video: { ...c.video, faststart: v } }))}
                    label="Faststart (streaming web MP4)"
                  />
                  <Toggle
                    checked={config.video.strip_metadata}
                    onChange={(v) =>
                      patch((c) => ({ ...c, video: { ...c.video, strip_metadata: v } }))
                    }
                    label={lang === "pt" ? "Remover metadados" : "Strip metadata"}
                  />
                </div>
              </div>
            )}
          </>
        )}

        {activeCategory === "image" && (
          <>
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label htmlFor={`${uid}-i-fmt`} className={labelCls}>
                  {lang === "pt" ? "Formato de saída" : "Output format"}
                </label>
                <select
                  id={`${uid}-i-fmt`}
                  className={selectCls}
                  value={config.image.format}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      image: { ...c.image, format: e.target.value as ImageOutputFormat },
                    }))
                  }
                >
                  <option value="same">{lang === "pt" ? "Mesmo" : "Same"}</option>
                  <option value="webp">WebP</option>
                  <option value="avif">AVIF</option>
                  <option value="jpeg">JPEG</option>
                  <option value="png">PNG</option>
                  <option value="png8">PNG-8 (quantizado)</option>
                  <option value="qoi">QOI</option>
                  <option value="tiff">TIFF</option>
                  <option value="bmp">BMP</option>
                  <option value="ico">ICO</option>
                </select>
              </div>
              <div className="flex items-end">
                <Toggle
                  checked={config.image.lossless}
                  onChange={(v) => patch((c) => ({ ...c, image: { ...c.image, lossless: v } }))}
                  label="Lossless"
                />
              </div>
            </div>

            {!config.image.lossless && (
              <div>
                <div className="mb-1 flex justify-between text-xs">
                  <label htmlFor={`${uid}-i-q`} className="font-medium text-[var(--fg-muted)]">
                    {lang === "pt" ? "Qualidade" : "Quality"}:{" "}
                    <span className="font-mono tabular-nums text-[var(--fg)]">
                      {config.image.quality}%
                    </span>
                  </label>
                </div>
                <input
                  id={`${uid}-i-q`}
                  type="range"
                  min={5}
                  max={100}
                  value={config.image.quality}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      image: { ...c.image, quality: Number(e.target.value) },
                    }))
                  }
                  className="w-full"
                />
              </div>
            )}

            <button
              type="button"
              aria-expanded={showAdvanced}
              onClick={() => setShowAdvanced((v) => !v)}
              className="flex min-h-[40px] w-full items-center justify-between rounded-lg border border-[var(--border-subtle)] bg-[var(--surface-raised)] px-3 py-2 text-xs font-medium text-[var(--fg-muted)] transition-colors hover:border-[var(--border)] hover:text-[var(--fg)]"
            >
              <span className="flex items-center gap-1.5">
                <SlidersHorizontal className="h-3.5 w-3.5" />
                {t.advanced}
              </span>
              {showAdvanced ? <ChevronUp className="h-4 w-4" /> : <ChevronDown className="h-4 w-4" />}
            </button>

            {showAdvanced && (
              <div className="space-y-3 border-t border-[var(--border-subtle)] pt-3">
                <div className="grid grid-cols-2 gap-3">
                  <div>
                    <label htmlFor={`${uid}-i-oxipng`} className={labelCls}>
                      Oxipng (0-6)
                    </label>
                    <input
                      id={`${uid}-i-oxipng`}
                      type="number"
                      min={0}
                      max={6}
                      className={`${selectCls} font-mono tabular-nums`}
                      value={config.image.oxipng_level}
                      onChange={(e) =>
                        patch((c) => ({
                          ...c,
                          image: { ...c.image, oxipng_level: Number(e.target.value) },
                        }))
                      }
                    />
                  </div>
                  <div>
                    <label htmlFor={`${uid}-i-avif`} className={labelCls}>
                      AVIF speed (1-10)
                    </label>
                    <input
                      id={`${uid}-i-avif`}
                      type="number"
                      min={1}
                      max={10}
                      className={`${selectCls} font-mono tabular-nums`}
                      value={config.image.avif_speed}
                      onChange={(e) =>
                        patch((c) => ({
                          ...c,
                          image: { ...c.image, avif_speed: Number(e.target.value) },
                        }))
                      }
                    />
                  </div>
                </div>
                <div>
                  <label htmlFor={`${uid}-i-resize`} className={labelCls}>
                    {lang === "pt" ? "Redimensionar" : "Resize"}
                  </label>
                  <select
                    id={`${uid}-i-resize`}
                    className={selectCls}
                    value={config.image.resize_mode}
                    onChange={(e) =>
                      patch((c) => ({
                        ...c,
                        image: {
                          ...c.image,
                          resize_mode: e.target.value as CompressionConfig["image"]["resize_mode"],
                        },
                      }))
                    }
                  >
                    <option value="none">{lang === "pt" ? "Manter original" : "Keep original"}</option>
                    <option value="percentage">{lang === "pt" ? "Porcentagem" : "Percentage"}</option>
                    <option value="max_dimensions">
                      {lang === "pt" ? "Dimensão máxima" : "Max dimensions"}
                    </option>
                  </select>
                </div>
                {config.image.resize_mode === "percentage" && (
                  <div>
                    <label htmlFor={`${uid}-i-scale`} className={labelCls}>
                      <span className="font-mono tabular-nums">{config.image.scale_percent}%</span>
                    </label>
                    <input
                      id={`${uid}-i-scale`}
                      type="range"
                      min={10}
                      max={100}
                      value={config.image.scale_percent}
                      onChange={(e) =>
                        patch((c) => ({
                          ...c,
                          image: { ...c.image, scale_percent: Number(e.target.value) },
                        }))
                      }
                      className="w-full"
                    />
                  </div>
                )}
                {config.image.resize_mode === "max_dimensions" && (
                  <div className="grid grid-cols-2 gap-3">
                    <div>
                      <label htmlFor={`${uid}-i-mw`} className={labelCls}>
                        {t.maxWidth}
                      </label>
                      <input
                        id={`${uid}-i-mw`}
                        type="number"
                        className={`${selectCls} font-mono tabular-nums`}
                        value={config.image.max_width}
                        onChange={(e) =>
                          patch((c) => ({
                            ...c,
                            image: { ...c.image, max_width: Number(e.target.value) || 1920 },
                          }))
                        }
                      />
                    </div>
                    <div>
                      <label htmlFor={`${uid}-i-mh`} className={labelCls}>
                        {t.maxHeight}
                      </label>
                      <input
                        id={`${uid}-i-mh`}
                        type="number"
                        className={`${selectCls} font-mono tabular-nums`}
                        value={config.image.max_height}
                        onChange={(e) =>
                          patch((c) => ({
                            ...c,
                            image: { ...c.image, max_height: Number(e.target.value) || 1080 },
                          }))
                        }
                      />
                    </div>
                  </div>
                )}
                <div className="divide-y divide-[var(--border-subtle)]">
                  <Toggle
                    checked={config.image.zopfli}
                    onChange={(v) => patch((c) => ({ ...c, image: { ...c.image, zopfli: v } }))}
                    label="Zopfli (PNG extra, mais lento)"
                  />
                  <Toggle
                    checked={config.image.progressive_jpeg}
                    onChange={(v) =>
                      patch((c) => ({ ...c, image: { ...c.image, progressive_jpeg: v } }))
                    }
                    label="JPEG progressivo"
                  />
                  <Toggle
                    checked={config.image.grayscale}
                    onChange={(v) => patch((c) => ({ ...c, image: { ...c.image, grayscale: v } }))}
                    label={lang === "pt" ? "Escala de cinza" : "Grayscale"}
                  />
                  <Toggle
                    checked={config.image.strip_metadata}
                    onChange={(v) =>
                      patch((c) => ({ ...c, image: { ...c.image, strip_metadata: v } }))
                    }
                    label={lang === "pt" ? "Remover EXIF/metadados" : "Strip EXIF/metadata"}
                  />
                </div>
              </div>
            )}
          </>
        )}

        {activeCategory === "audio" && (
          <div className="space-y-3">
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label htmlFor={`${uid}-a-fmt`} className={labelCls}>
                  {lang === "pt" ? "Formato" : "Format"}
                </label>
                <select
                  id={`${uid}-a-fmt`}
                  className={selectCls}
                  value={config.audio.format}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      audio: { ...c.audio, format: e.target.value as AudioOutputFormat },
                    }))
                  }
                >
                  <option value="same">{lang === "pt" ? "Mesmo" : "Same"}</option>
                  <option value="opus">Opus</option>
                  <option value="mp3">MP3</option>
                  <option value="aac">AAC (M4A)</option>
                  <option value="flac">FLAC (lossless)</option>
                  <option value="ogg">OGG Vorbis</option>
                  <option value="wav">WAV</option>
                </select>
              </div>
              <div>
                <label htmlFor={`${uid}-a-kbps`} className={labelCls}>
                  Bitrate (kbps)
                </label>
                <input
                  id={`${uid}-a-kbps`}
                  type="number"
                  min={16}
                  max={512}
                  step={16}
                  className={`${selectCls} font-mono tabular-nums`}
                  value={config.audio.bitrate_kbps}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      audio: { ...c.audio, bitrate_kbps: Number(e.target.value) || 96 },
                    }))
                  }
                />
              </div>
            </div>
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label htmlFor={`${uid}-a-ch`} className={labelCls}>
                  {lang === "pt" ? "Canais" : "Channels"}
                </label>
                <select
                  id={`${uid}-a-ch`}
                  className={selectCls}
                  value={config.audio.channels}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      audio: {
                        ...c.audio,
                        channels: e.target.value as CompressionConfig["audio"]["channels"],
                      },
                    }))
                  }
                >
                  <option value="original">Original</option>
                  <option value="mono">Mono</option>
                  <option value="stereo">Stereo</option>
                </select>
              </div>
              <div>
                <label htmlFor={`${uid}-a-sr`} className={labelCls}>
                  Sample rate
                </label>
                <select
                  id={`${uid}-a-sr`}
                  className={selectCls}
                  value={config.audio.sample_rate}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      audio: {
                        ...c.audio,
                        sample_rate: e.target.value as CompressionConfig["audio"]["sample_rate"],
                      },
                    }))
                  }
                >
                  <option value="original">Original</option>
                  <option value="48000">48 kHz</option>
                  <option value="44100">44.1 kHz</option>
                  <option value="24000">24 kHz</option>
                </select>
              </div>
            </div>
          </div>
        )}

        {activeCategory === "pdf" && (
          <div className="space-y-3">
            <div>
              <label htmlFor={`${uid}-p-mode`} className={labelCls}>
                {lang === "pt" ? "Modo PDF" : "PDF mode"}
              </label>
              <select
                id={`${uid}-p-mode`}
                className={selectCls}
                value={config.pdf.mode}
                onChange={(e) =>
                  patch((c) => ({ ...c, pdf: { ...c.pdf, mode: e.target.value as PdfMode } }))
                }
              >
                <option value="lossless">
                  {lang === "pt" ? "Sem perda (streams)" : "Lossless (streams)"}
                </option>
                <option value="balanced">{lang === "pt" ? "Equilibrado (72%)" : "Balanced (72%)"}</option>
                <option value="high">{lang === "pt" ? "Alta (52%)" : "High (52%)"}</option>
                <option value="extreme">{lang === "pt" ? "Agressivo (30% P&B)" : "Extreme (30% gray)"}</option>
                <option value="custom">{lang === "pt" ? "Manual" : "Custom"}</option>
              </select>
            </div>
            {config.pdf.mode !== "lossless" && (
              <>
                <div>
                  <label htmlFor={`${uid}-p-q`} className={labelCls}>
                    {lang === "pt" ? "Qualidade das imagens" : "Image quality"}:{" "}
                    <span className="font-mono tabular-nums text-[var(--fg)]">
                      {config.pdf.image_quality}%
                    </span>
                  </label>
                  <input
                    id={`${uid}-p-q`}
                    type="range"
                    min={15}
                    max={95}
                    value={config.pdf.image_quality}
                    onChange={(e) =>
                      patch((c) => ({
                        ...c,
                        pdf: { ...c.pdf, mode: "custom", image_quality: Number(e.target.value) },
                      }))
                    }
                    className="w-full"
                  />
                </div>
                <div>
                  <label htmlFor={`${uid}-p-dim`} className={labelCls}>
                    {lang === "pt" ? "Dimensão máx. imagem (px)" : "Max image dim (px)"}
                  </label>
                  <input
                    id={`${uid}-p-dim`}
                    type="number"
                    min={400}
                    max={3600}
                    step={100}
                    className={`${selectCls} font-mono tabular-nums`}
                    value={config.pdf.max_image_dimension}
                    onChange={(e) =>
                      patch((c) => ({
                        ...c,
                        pdf: {
                          ...c.pdf,
                          mode: "custom",
                          max_image_dimension: Number(e.target.value) || 1600,
                        },
                      }))
                    }
                  />
                </div>
              </>
            )}
            <div className="divide-y divide-[var(--border-subtle)]">
              <Toggle
                checked={config.pdf.grayscale}
                onChange={(v) => patch((c) => ({ ...c, pdf: { ...c.pdf, grayscale: v } }))}
                label={lang === "pt" ? "Converter imagens para P&B" : "Grayscale images"}
              />
              <Toggle
                checked={config.pdf.strip_metadata}
                onChange={(v) => patch((c) => ({ ...c, pdf: { ...c.pdf, strip_metadata: v } }))}
                label={lang === "pt" ? "Remover metadados do PDF" : "Strip PDF metadata"}
              />
            </div>
          </div>
        )}

        {activeCategory === "document" && (
          <div className="space-y-3">
            <div className="divide-y divide-[var(--border-subtle)]">
              <Toggle
                checked={config.document.recompress_office_media}
                onChange={(v) =>
                  patch((c) => ({
                    ...c,
                    document: { ...c.document, recompress_office_media: v },
                  }))
                }
                label={
                  lang === "pt"
                    ? "Recomprimir imagens internas (DOCX/PPTX/XLSX/EPUB)"
                    : "Recompress embedded media"
                }
              />
              <Toggle
                checked={config.document.minify_svg_json}
                onChange={(v) =>
                  patch((c) => ({ ...c, document: { ...c.document, minify_svg_json: v } }))
                }
                label={lang === "pt" ? "Minificar SVG e JSON" : "Minify SVG and JSON"}
              />
            </div>
            <div>
              <label htmlFor={`${uid}-d-q`} className={labelCls}>
                {lang === "pt" ? "Qualidade das imagens" : "Image quality"}:{" "}
                <span className="font-mono tabular-nums text-[var(--fg)]">
                  {config.document.image_quality}%
                </span>
              </label>
              <input
                id={`${uid}-d-q`}
                type="range"
                min={20}
                max={95}
                value={config.document.image_quality}
                onChange={(e) =>
                  patch((c) => ({
                    ...c,
                    document: { ...c.document, image_quality: Number(e.target.value) },
                  }))
                }
                className="w-full"
              />
            </div>
          </div>
        )}

        {activeCategory === "archive" && (
          <div className="space-y-3">
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label htmlFor={`${uid}-ar-fmt`} className={labelCls}>
                  {lang === "pt" ? "Algoritmo" : "Format"}
                </label>
                <select
                  id={`${uid}-ar-fmt`}
                  className={selectCls}
                  value={config.archive.format}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      archive: { ...c.archive, format: e.target.value as ArchiveFormat },
                    }))
                  }
                >
                  <option value="zst">Zstandard (.zst)</option>
                  <option value="sevenz">7-Zip LZMA2 (.7z)</option>
                  <option value="zip">ZIP (.zip)</option>
                  <option value="xz">XZ / LZMA (.xz)</option>
                  <option value="br">Brotli (.br)</option>
                  <option value="gz">Gzip (.gz)</option>
                  <option value="bz2">BZip2 (.bz2)</option>
                  <option value="tar_zst">TAR + Zstd (.tar.zst)</option>
                  <option value="tar_xz">TAR + XZ (.tar.xz)</option>
                  <option value="tar_gz">TAR + Gzip (.tar.gz)</option>
                </select>
              </div>
              <div>
                <label htmlFor={`${uid}-ar-lv`} className={labelCls}>
                  {lang === "pt" ? "Nível" : "Level"}{" "}
                  <span className="font-mono tabular-nums text-[var(--fg)]">
                    {config.archive.level}
                  </span>
                </label>
                <input
                  id={`${uid}-ar-lv`}
                  type="range"
                  min={1}
                  max={
                    config.archive.format === "zst" || config.archive.format === "tar_zst"
                      ? 22
                      : config.archive.format === "br"
                        ? 11
                        : 9
                  }
                  value={config.archive.level}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      archive: { ...c.archive, level: Number(e.target.value) },
                    }))
                  }
                  className="mt-2.5 w-full"
                />
              </div>
            </div>
            {config.archive.format === "zip" && (
              <div>
                <label htmlFor={`${uid}-ar-zm`} className={labelCls}>
                  {lang === "pt" ? "Método ZIP" : "ZIP method"}
                </label>
                <select
                  id={`${uid}-ar-zm`}
                  className={selectCls}
                  value={config.archive.zip_method}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      archive: { ...c.archive, zip_method: e.target.value as ZipMethod },
                    }))
                  }
                >
                  <option value="zstd">Zstd</option>
                  <option value="deflate">Deflate</option>
                  <option value="bzip2">BZip2</option>
                  <option value="store">Store</option>
                </select>
              </div>
            )}
            <div className="divide-y divide-[var(--border-subtle)]">
              <Toggle
                checked={config.force_archive_all}
                onChange={(v) => patch((c) => ({ ...c, force_archive_all: v }))}
                label={t.forceArchiveAll}
              />
              <Toggle
                checked={config.archive.extract_mode}
                onChange={(v) =>
                  patch((c) => ({ ...c, archive: { ...c.archive, extract_mode: v } }))
                }
                label={t.extractMode}
              />
            </div>
            {config.force_archive_all && (
              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label htmlFor={`${uid}-ar-bm`} className={labelCls}>
                    {lang === "pt" ? "Saída" : "Output"}
                  </label>
                  <select
                    id={`${uid}-ar-bm`}
                    className={selectCls}
                    value={config.archive.bundle_mode}
                    onChange={(e) =>
                      patch((c) => ({
                        ...c,
                        archive: {
                          ...c.archive,
                          bundle_mode: e.target.value as CompressionConfig["archive"]["bundle_mode"],
                        },
                      }))
                    }
                  >
                    <option value="individual">
                      {lang === "pt" ? "Um por arquivo" : "One per file"}
                    </option>
                    <option value="single_archive">
                      {lang === "pt" ? "Pacote único" : "Single bundle"}
                    </option>
                  </select>
                </div>
                {config.archive.bundle_mode === "single_archive" && (
                  <div>
                    <label htmlFor={`${uid}-ar-bn`} className={labelCls}>
                      {t.bundleName}
                    </label>
                    <input
                      id={`${uid}-ar-bn`}
                      className={selectCls}
                      placeholder="xcompactor-bundle"
                      value={config.archive.bundle_name}
                      onChange={(e) =>
                        patch((c) => ({
                          ...c,
                          archive: { ...c.archive, bundle_name: e.target.value },
                        }))
                      }
                    />
                  </div>
                )}
              </div>
            )}
          </div>
        )}
      </div>

      {/* Live summary of active category rules (fills inspector purposefully with real values) */}
      <div className="mt-1 border-t border-[var(--border-subtle)] pt-3">
        <div className="mb-2 text-xs font-medium text-[var(--fg-subtle)]">{t.activeSummary}</div>
        <dl className="space-y-1.5 text-xs">
          {activeCategory === "video" && (
            <>
              <div className="flex justify-between gap-2">
                <dt className="text-[var(--fg-subtle)]">{lang === "pt" ? "Saída" : "Output"}</dt>
                <dd className="font-mono text-[var(--fg)] uppercase">
                  {config.video.container} / {config.video.codec}
                </dd>
              </div>
              <div className="flex justify-between gap-2">
                <dt className="text-[var(--fg-subtle)]">{lang === "pt" ? "Taxa" : "Rate"}</dt>
                <dd className="font-mono tabular-nums text-[var(--fg)]">
                  {config.video.rate_mode === "crf"
                    ? `CRF ${config.video.crf}`
                    : config.video.rate_mode === "target_size_mb"
                      ? `${config.video.target_size_mb} MB${config.video.two_pass ? " (2-pass)" : ""}`
                      : config.video.rate_mode === "bitrate_kbps"
                        ? `${config.video.bitrate_kbps} kbps`
                        : "lossless"}
                </dd>
              </div>
              <div className="flex justify-between gap-2">
                <dt className="text-[var(--fg-subtle)]">{lang === "pt" ? "Áudio" : "Audio"}</dt>
                <dd className="font-mono tabular-nums text-[var(--fg)]">
                  {config.video.audio_codec === "none"
                    ? "muted"
                    : config.video.audio_codec === "copy"
                      ? "copy"
                      : `${config.video.audio_codec} ${config.video.audio_bitrate_kbps}k`}
                </dd>
              </div>
            </>
          )}
          {activeCategory === "image" && (
            <>
              <div className="flex justify-between gap-2">
                <dt className="text-[var(--fg-subtle)]">{lang === "pt" ? "Saída" : "Output"}</dt>
                <dd className="font-mono text-[var(--fg)] uppercase">{config.image.format}</dd>
              </div>
              <div className="flex justify-between gap-2">
                <dt className="text-[var(--fg-subtle)]">{lang === "pt" ? "Qualidade" : "Quality"}</dt>
                <dd className="font-mono tabular-nums text-[var(--fg)]">
                  {config.image.lossless ? "lossless" : `${config.image.quality}%`}
                </dd>
              </div>
            </>
          )}
          {activeCategory === "audio" && (
            <div className="flex justify-between gap-2">
              <dt className="text-[var(--fg-subtle)]">{lang === "pt" ? "Saída" : "Output"}</dt>
              <dd className="font-mono tabular-nums text-[var(--fg)]">
                {config.audio.format} {config.audio.bitrate_kbps}k
              </dd>
            </div>
          )}
          {activeCategory === "pdf" && (
            <div className="flex justify-between gap-2">
              <dt className="text-[var(--fg-subtle)]">{lang === "pt" ? "Modo" : "Mode"}</dt>
              <dd className="font-mono text-[var(--fg)]">
                {config.pdf.mode} ({config.pdf.image_quality}%)
              </dd>
            </div>
          )}
          {activeCategory === "document" && (
            <div className="flex justify-between gap-2">
              <dt className="text-[var(--fg-subtle)]">{lang === "pt" ? "Imagens" : "Images"}</dt>
              <dd className="font-mono tabular-nums text-[var(--fg)]">
                {config.document.recompress_office_media
                  ? `${config.document.image_quality}%`
                  : "off"}
              </dd>
            </div>
          )}
          {activeCategory === "archive" && (
            <div className="flex justify-between gap-2">
              <dt className="text-[var(--fg-subtle)]">{lang === "pt" ? "Formato" : "Format"}</dt>
              <dd className="font-mono tabular-nums text-[var(--fg)]">
                {config.archive.format} (L{config.archive.level})
              </dd>
            </div>
          )}
          <div className="flex justify-between gap-2">
            <dt className="text-[var(--fg-subtle)]">{lang === "pt" ? "Limite" : "Size cap"}</dt>
            <dd
              className={`font-mono tabular-nums ${
                config.size_limit_enabled ? "text-[var(--accent)]" : "text-[var(--fg-muted)]"
              }`}
            >
              {config.size_limit_enabled
                ? `≤ ${config.max_size_mb} ${t.maxSizeUnit}`
                : t.maxSizeOff}
            </dd>
          </div>
          <div className="flex justify-between gap-2">
            <dt className="text-[var(--fg-subtle)]">{t.suffixLabel}</dt>
            <dd className="font-mono text-[var(--fg)]">
              {config.overwrite ? (lang === "pt" ? "sobrescrever" : "overwrite") : config.output_suffix}
            </dd>
          </div>
          <div className="flex justify-between gap-2">
            <dt className="text-[var(--fg-subtle)]">{lang === "pt" ? "Proteção" : "Guard"}</dt>
            <dd className="text-[var(--fg)]">
              {config.keep_smaller_only
                ? lang === "pt"
                  ? "mantém menor"
                  : "keep smaller"
                : lang === "pt"
                  ? "sempre salvar"
                  : "always save"}
            </dd>
          </div>
        </dl>
      </div>
    </div>
  );
};
