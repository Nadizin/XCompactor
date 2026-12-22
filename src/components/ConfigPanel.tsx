import React, { useState } from "react";
import {
  Archive,
  ChevronDown,
  ChevronUp,
  FileText,
  Film,
  Image as ImageIcon,
  Music,
  SlidersHorizontal,
  Sparkles,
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

const CAT_TABS: { id: FileCategory; icon: React.ReactNode; labelKey: keyof typeof COPY.pt.categories }[] = [
  { id: "video", icon: <Film className="h-4 w-4" />, labelKey: "video" },
  { id: "image", icon: <ImageIcon className="h-4 w-4" />, labelKey: "image" },
  { id: "audio", icon: <Music className="h-4 w-4" />, labelKey: "audio" },
  { id: "pdf", icon: <FileText className="h-4 w-4" />, labelKey: "pdf" },
  { id: "document", icon: <Sparkles className="h-4 w-4" />, labelKey: "document" },
  { id: "archive", icon: <Archive className="h-4 w-4" />, labelKey: "archive" },
];

const TARGET_SIZE_PRESETS = [
  { mb: 8, label: "8 MB (Discord)" },
  { mb: 10, label: "10 MB" },
  { mb: 16, label: "16 MB (WhatsApp)" },
  { mb: 25, label: "25 MB (Email)" },
  { mb: 50, label: "50 MB" },
];

const selectCls =
  "w-full rounded-lg border border-slate-300 dark:border-slate-700/80 bg-white dark:bg-slate-900/90 px-3 py-2 text-sm text-slate-900 dark:text-slate-100 outline-none focus:border-cyan-500 transition";
const labelCls = "block text-xs font-medium text-slate-600 dark:text-slate-400 mb-1.5";
const toggleRowCls =
  "flex items-center justify-between gap-3 py-2 text-sm text-slate-700 dark:text-slate-300 cursor-pointer select-none";

function Toggle({
  checked,
  onChange,
  label,
}: {
  checked: boolean;
  onChange: (v: boolean) => void;
  label: string;
}) {
  return (
    <label className={toggleRowCls}>
      <span>{label}</span>
      <button
        type="button"
        role="switch"
        aria-checked={checked}
        onClick={() => onChange(!checked)}
        className={`relative inline-flex h-6 w-11 shrink-0 rounded-full transition-colors ${
          checked ? "bg-cyan-500" : "bg-slate-300 dark:bg-slate-700"
        }`}
      >
        <span
          className={`inline-block h-5 w-5 transform rounded-full bg-white shadow transition-transform mt-0.5 ${
            checked ? "translate-x-5.5" : "translate-x-0.5"
          }`}
        />
      </button>
    </label>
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
  const [showAdvanced, setShowAdvanced] = useState(false);

  const patch = (updater: (c: CompressionConfig) => CompressionConfig) => {
    const next = updater({ ...config, preset: "custom" });
    onChange(next);
  };

  return (
    <div className="flex flex-col gap-4">
      {/* Category selector */}
      <div className="flex gap-1.5 overflow-x-auto no-scrollbar pb-1">
        {CAT_TABS.map((tab) => {
          const active = activeCategory === tab.id;
          return (
            <button
              key={tab.id}
              type="button"
              onClick={() => onCategoryChange(tab.id)}
              className={`flex items-center gap-1.5 whitespace-nowrap rounded-lg px-3 py-2 text-xs font-medium transition min-h-[38px] ${
                active
                  ? "bg-cyan-500/15 text-cyan-600 dark:text-cyan-300 border border-cyan-500/40"
                  : "bg-slate-100 dark:bg-slate-800/60 text-slate-600 dark:text-slate-400 border border-transparent hover:bg-slate-200 dark:hover:bg-slate-800"
              }`}
            >
              {tab.icon}
              <span>{t.categories[tab.labelKey]}</span>
            </button>
          );
        })}
      </div>

      {/* Category controls */}
      <div className={compact ? "space-y-3" : "space-y-4"}>
        {activeCategory === "video" && (
          <>
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className={labelCls}>{lang === "pt" ? "Formato" : "Container"}</label>
                <select
                  className={selectCls}
                  value={config.video.container}
                  onChange={(e) =>
                    patch((c) => ({ ...c, video: { ...c.video, container: e.target.value as VideoContainer } }))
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
                <label className={labelCls}>Codec</label>
                <select
                  className={selectCls}
                  value={config.video.codec}
                  onChange={(e) =>
                    patch((c) => ({ ...c, video: { ...c.video, codec: e.target.value as VideoCodec } }))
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
                <label className={labelCls}>{lang === "pt" ? "Controle de taxa" : "Rate control"}</label>
                <select
                  className={selectCls}
                  value={config.video.rate_mode}
                  onChange={(e) =>
                    patch((c) => ({ ...c, video: { ...c.video, rate_mode: e.target.value as VideoRateMode } }))
                  }
                >
                  <option value="crf">{lang === "pt" ? "Qualidade (CRF)" : "Quality (CRF)"}</option>
                  <option value="target_size_mb">{lang === "pt" ? "Tamanho alvo (MB)" : "Target size (MB)"}</option>
                  <option value="bitrate_kbps">Bitrate (kbps)</option>
                  <option value="lossless">{lang === "pt" ? "Sem perda (Lossless)" : "Lossless"}</option>
                </select>
              </div>
              <div>
                <label className={labelCls}>{lang === "pt" ? "Resolução" : "Resolution"}</label>
                <select
                  className={selectCls}
                  value={config.video.resolution}
                  onChange={(e) =>
                    patch((c) => ({ ...c, video: { ...c.video, resolution: e.target.value as VideoResolution } }))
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
                <div className="flex justify-between text-xs mb-1">
                  <span className="text-slate-600 dark:text-slate-400">
                    CRF {config.video.crf} ({config.video.crf <= 18 ? (lang === "pt" ? "alta" : "high") : config.video.crf <= 28 ? (lang === "pt" ? "equilibrada" : "balanced") : (lang === "pt" ? "agressiva" : "aggressive")})
                  </span>
                  <span className="text-slate-400">0 = lossless · 51 = mín</span>
                </div>
                <input
                  type="range"
                  min={0}
                  max={51}
                  value={config.video.crf}
                  onChange={(e) =>
                    patch((c) => ({ ...c, video: { ...c.video, crf: Number(e.target.value) } }))
                  }
                  className="w-full"
                />
              </div>
            )}

            {config.video.rate_mode === "target_size_mb" && (
              <div className="space-y-2">
                <label className={labelCls}>{lang === "pt" ? "Limite em MB" : "Target MB"}</label>
                <div className="flex gap-2">
                  <input
                    type="number"
                    min={0.5}
                    step={0.5}
                    className={selectCls}
                    value={config.video.target_size_mb}
                    onChange={(e) =>
                      patch((c) => ({
                        ...c,
                        video: { ...c.video, target_size_mb: Math.max(0.2, Number(e.target.value) || 8) },
                      }))
                    }
                  />
                </div>
                <div className="flex flex-wrap gap-1.5">
                  {TARGET_SIZE_PRESETS.map((p) => (
                    <button
                      key={p.mb}
                      type="button"
                      onClick={() =>
                        patch((c) => ({
                          ...c,
                          video: { ...c.video, rate_mode: "target_size_mb", target_size_mb: p.mb, two_pass: true },
                        }))
                      }
                      className={`rounded-md px-2.5 py-1 text-xs font-medium border transition ${
                        config.video.target_size_mb === p.mb
                          ? "border-cyan-500 bg-cyan-500/15 text-cyan-600 dark:text-cyan-300"
                          : "border-slate-300 dark:border-slate-700 text-slate-600 dark:text-slate-400 hover:border-slate-400"
                      }`}
                    >
                      {p.label}
                    </button>
                  ))}
                </div>
              </div>
            )}

            {config.video.rate_mode === "bitrate_kbps" && (
              <div>
                <label className={labelCls}>Bitrate (kbps)</label>
                <input
                  type="number"
                  min={100}
                  max={50000}
                  step={100}
                  className={selectCls}
                  value={config.video.bitrate_kbps}
                  onChange={(e) =>
                    patch((c) => ({
                      ...c,
                      video: { ...c.video, bitrate_kbps: Math.max(100, Number(e.target.value) || 1500) },
                    }))
                  }
                />
              </div>
            )}

            {config.video.resolution === "custom" && (
              <div className="grid grid-cols-2 gap-3">
                <div>
                  <label className={labelCls}>{lang === "pt" ? "Largura máx" : "Max width"}</label>
                  <input
                    type="number"
                    className={selectCls}
                    placeholder="1280"
                    value={config.video.custom_width ?? ""}
                    onChange={(e) =>
                      patch((c) => ({
                        ...c,
                        video: { ...c.video, custom_width: e.target.value ? Number(e.target.value) : null },
                      }))
                    }
                  />
                </div>
                <div>
                  <label className={labelCls}>{lang === "pt" ? "Altura máx" : "Max height"}</label>
                  <input
                    type="number"
                    className={selectCls}
                    placeholder="720"
                    value={config.video.custom_height ?? ""}
                    onChange={(e) =>
                      patch((c) => ({
                        ...c,
                        video: { ...c.video, custom_height: e.target.value ? Number(e.target.value) : null },
                      }))
                    }
                  />
                </div>
              </div>
            )}

            {/* Advanced accordion */}
            <button
              type="button"
              onClick={() => setShowAdvanced((v) => !v)}
              className="flex w-full items-center justify-between rounded-lg bg-slate-100 dark:bg-slate-800/60 px-3 py-2 text-xs font-medium text-slate-700 dark:text-slate-300"
            >
              <span className="flex items-center gap-1.5">
                <SlidersHorizontal className="h-3.5 w-3.5" />
                {t.advanced}
              </span>
              {showAdvanced ? <ChevronUp className="h-4 w-4" /> : <ChevronDown className="h-4 w-4" />}
            </button>

            {showAdvanced && (
              <div className="space-y-3 rounded-lg border border-slate-200 dark:border-slate-800 p-3">
                <div className="grid grid-cols-2 gap-3">
                  <div>
                    <label className={labelCls}>{lang === "pt" ? "Aceleração GPU" : "HW accel"}</label>
                    <select
                      className={selectCls}
                      value={config.video.hw_accel}
                      onChange={(e) =>
                        patch((c) => ({ ...c, video: { ...c.video, hw_accel: e.target.value as HwAccel } }))
                      }
                    >
                      <option value="auto">Auto</option>
                      <option value="cpu">CPU (melhor qualidade)</option>
                      <option value="nvenc" disabled={!availableHwAccels.includes("nvenc")}>NVIDIA NVENC</option>
                      <option value="amf" disabled={!availableHwAccels.includes("amf")}>AMD AMF</option>
                      <option value="qsv" disabled={!availableHwAccels.includes("qsv")}>Intel QSV</option>
                      <option value="vaapi" disabled={!availableHwAccels.includes("vaapi")}>VAAPI (Linux)</option>
                    </select>
                  </div>
                  <div>
                    <label className={labelCls}>{lang === "pt" ? "Velocidade / Esforço" : "Speed preset"}</label>
                    <select
                      className={selectCls}
                      value={config.video.speed_preset}
                      onChange={(e) =>
                        patch((c) => ({ ...c, video: { ...c.video, speed_preset: e.target.value as VideoSpeedPreset } }))
                      }
                    >
                      {["ultrafast", "superfast", "veryfast", "faster", "fast", "medium", "slow", "slower", "veryslow"].map((p) => (
                        <option key={p} value={p}>{p}</option>
                      ))}
                    </select>
                  </div>
                </div>
                <div className="grid grid-cols-2 gap-3">
                  <div>
                    <label className={labelCls}>FPS</label>
                    <select
                      className={selectCls}
                      value={config.video.fps}
                      onChange={(e) =>
                        patch((c) => ({ ...c, video: { ...c.video, fps: e.target.value as VideoFps } }))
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
                    <label className={labelCls}>Pixel Format</label>
                    <select
                      className={selectCls}
                      value={config.video.pixel_format}
                      onChange={(e) =>
                        patch((c) => ({ ...c, video: { ...c.video, pixel_format: e.target.value as VideoPixelFormat } }))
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
                    <label className={labelCls}>{lang === "pt" ? "Codec de áudio" : "Audio codec"}</label>
                    <select
                      className={selectCls}
                      value={config.video.audio_codec}
                      onChange={(e) =>
                        patch((c) => ({ ...c, video: { ...c.video, audio_codec: e.target.value as VideoAudioCodec } }))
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
                    <label className={labelCls}>Audio kbps</label>
                    <input
                      type="number"
                      min={24}
                      max={512}
                      step={16}
                      className={selectCls}
                      value={config.video.audio_bitrate_kbps}
                      onChange={(e) =>
                        patch((c) => ({
                          ...c,
                          video: { ...c.video, audio_bitrate_kbps: Number(e.target.value) || 96 },
                        }))
                      }
                    />
                  </div>
                </div>
                <div className="divide-y divide-slate-200 dark:divide-slate-800">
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
                    onChange={(v) => patch((c) => ({ ...c, video: { ...c.video, strip_metadata: v } }))}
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
                <label className={labelCls}>{lang === "pt" ? "Formato de saída" : "Output format"}</label>
                <select
                  className={selectCls}
                  value={config.image.format}
                  onChange={(e) =>
                    patch((c) => ({ ...c, image: { ...c.image, format: e.target.value as ImageOutputFormat } }))
                  }
                >
                  <option value="same">{lang === "pt" ? "Mesmo" : "Same"}</option>
                  <option value="webp">WebP</option>
                  <option value="avif">AVIF (ultra compacto)</option>
                  <option value="jpeg">JPEG</option>
                  <option value="png">PNG</option>
                  <option value="png8">PNG-8 (quantizado)</option>
                  <option value="qoi">QOI</option>
                  <option value="tiff">TIFF</option>
                  <option value="bmp">BMP</option>
                  <option value="ico">ICO</option>
                </select>
              </div>
              <div className="flex items-end pb-1">
                <Toggle
                  checked={config.image.lossless}
                  onChange={(v) => patch((c) => ({ ...c, image: { ...c.image, lossless: v } }))}
                  label="Lossless"
                />
              </div>
            </div>

            {!config.image.lossless && (
              <div>
                <div className="flex justify-between text-xs mb-1">
                  <span className="text-slate-600 dark:text-slate-400">
                    {lang === "pt" ? "Qualidade" : "Quality"}: {config.image.quality}%
                  </span>
                </div>
                <input
                  type="range"
                  min={5}
                  max={100}
                  value={config.image.quality}
                  onChange={(e) =>
                    patch((c) => ({ ...c, image: { ...c.image, quality: Number(e.target.value) } }))
                  }
                  className="w-full"
                />
              </div>
            )}

            <button
              type="button"
              onClick={() => setShowAdvanced((v) => !v)}
              className="flex w-full items-center justify-between rounded-lg bg-slate-100 dark:bg-slate-800/60 px-3 py-2 text-xs font-medium text-slate-700 dark:text-slate-300"
            >
              <span className="flex items-center gap-1.5">
                <SlidersHorizontal className="h-3.5 w-3.5" />
                {t.advanced}
              </span>
              {showAdvanced ? <ChevronUp className="h-4 w-4" /> : <ChevronDown className="h-4 w-4" />}
            </button>

            {showAdvanced && (
              <div className="space-y-3 rounded-lg border border-slate-200 dark:border-slate-800 p-3">
                <div className="grid grid-cols-2 gap-3">
                  <div>
                    <label className={labelCls}>Oxipng (0-6)</label>
                    <input
                      type="number"
                      min={0}
                      max={6}
                      className={selectCls}
                      value={config.image.oxipng_level}
                      onChange={(e) =>
                        patch((c) => ({ ...c, image: { ...c.image, oxipng_level: Number(e.target.value) } }))
                      }
                    />
                  </div>
                  <div>
                    <label className={labelCls}>AVIF Speed (1-10)</label>
                    <input
                      type="number"
                      min={1}
                      max={10}
                      className={selectCls}
                      value={config.image.avif_speed}
                      onChange={(e) =>
                        patch((c) => ({ ...c, image: { ...c.image, avif_speed: Number(e.target.value) } }))
                      }
                    />
                  </div>
                </div>
                <div>
                  <label className={labelCls}>{lang === "pt" ? "Redimensionar" : "Resize"}</label>
                  <select
                    className={selectCls}
                    value={config.image.resize_mode}
                    onChange={(e) =>
                      patch((c) => ({ ...c, image: { ...c.image, resize_mode: e.target.value as any } }))
                    }
                  >
                    <option value="none">{lang === "pt" ? "Manter original" : "Keep original"}</option>
                    <option value="percentage">{lang === "pt" ? "Porcentagem" : "Percentage"}</option>
                    <option value="max_dimensions">{lang === "pt" ? "Dimensão máxima" : "Max dimensions"}</option>
                  </select>
                </div>
                {config.image.resize_mode === "percentage" && (
                  <div>
                    <div className="text-xs text-slate-500 mb-1">{config.image.scale_percent}%</div>
                    <input
                      type="range"
                      min={10}
                      max={100}
                      value={config.image.scale_percent}
                      onChange={(e) =>
                        patch((c) => ({ ...c, image: { ...c.image, scale_percent: Number(e.target.value) } }))
                      }
                      className="w-full"
                    />
                  </div>
                )}
                {config.image.resize_mode === "max_dimensions" && (
                  <div className="grid grid-cols-2 gap-3">
                    <input
                      type="number"
                      className={selectCls}
                      value={config.image.max_width}
                      onChange={(e) =>
                        patch((c) => ({ ...c, image: { ...c.image, max_width: Number(e.target.value) || 1920 } }))
                      }
                    />
                    <input
                      type="number"
                      className={selectCls}
                      value={config.image.max_height}
                      onChange={(e) =>
                        patch((c) => ({ ...c, image: { ...c.image, max_height: Number(e.target.value) || 1080 } }))
                      }
                    />
                  </div>
                )}
                <div className="divide-y divide-slate-200 dark:divide-slate-800">
                  <Toggle
                    checked={config.image.zopfli}
                    onChange={(v) => patch((c) => ({ ...c, image: { ...c.image, zopfli: v } }))}
                    label="Zopfli (PNG extra, mais lento)"
                  />
                  <Toggle
                    checked={config.image.progressive_jpeg}
                    onChange={(v) => patch((c) => ({ ...c, image: { ...c.image, progressive_jpeg: v } }))}
                    label="JPEG progressivo"
                  />
                  <Toggle
                    checked={config.image.grayscale}
                    onChange={(v) => patch((c) => ({ ...c, image: { ...c.image, grayscale: v } }))}
                    label={lang === "pt" ? "Escala de cinza" : "Grayscale"}
                  />
                  <Toggle
                    checked={config.image.strip_metadata}
                    onChange={(v) => patch((c) => ({ ...c, image: { ...c.image, strip_metadata: v } }))}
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
                <label className={labelCls}>{lang === "pt" ? "Formato" : "Format"}</label>
                <select
                  className={selectCls}
                  value={config.audio.format}
                  onChange={(e) =>
                    patch((c) => ({ ...c, audio: { ...c.audio, format: e.target.value as AudioOutputFormat } }))
                  }
                >
                  <option value="same">{lang === "pt" ? "Mesmo" : "Same"}</option>
                  <option value="opus">Opus (melhor compressão)</option>
                  <option value="mp3">MP3</option>
                  <option value="aac">AAC (M4A)</option>
                  <option value="flac">FLAC (sem perda)</option>
                  <option value="ogg">OGG Vorbis</option>
                  <option value="wav">WAV</option>
                </select>
              </div>
              <div>
                <label className={labelCls}>Bitrate (kbps)</label>
                <input
                  type="number"
                  min={16}
                  max={512}
                  step={16}
                  className={selectCls}
                  value={config.audio.bitrate_kbps}
                  onChange={(e) =>
                    patch((c) => ({ ...c, audio: { ...c.audio, bitrate_kbps: Number(e.target.value) || 96 } }))
                  }
                />
              </div>
            </div>
            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className={labelCls}>{lang === "pt" ? "Canais" : "Channels"}</label>
                <select
                  className={selectCls}
                  value={config.audio.channels}
                  onChange={(e) =>
                    patch((c) => ({ ...c, audio: { ...c.audio, channels: e.target.value as any } }))
                  }
                >
                  <option value="original">Original</option>
                  <option value="mono">Mono</option>
                  <option value="stereo">Stereo</option>
                </select>
              </div>
              <div>
                <label className={labelCls}>Sample Rate</label>
                <select
                  className={selectCls}
                  value={config.audio.sample_rate}
                  onChange={(e) =>
                    patch((c) => ({ ...c, audio: { ...c.audio, sample_rate: e.target.value as any } }))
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
              <label className={labelCls}>{lang === "pt" ? "Modo PDF" : "PDF Mode"}</label>
              <select
                className={selectCls}
                value={config.pdf.mode}
                onChange={(e) =>
                  patch((c) => ({ ...c, pdf: { ...c.pdf, mode: e.target.value as PdfMode } }))
                }
              >
                <option value="lossless">{lang === "pt" ? "Sem perda (limpeza + streams)" : "Lossless (streams)"}</option>
                <option value="balanced">{lang === "pt" ? "Equilibrado (72%)" : "Balanced (72%)"}</option>
                <option value="high">{lang === "pt" ? "Alta compressão (52%)" : "High (52%)"}</option>
                <option value="extreme">{lang === "pt" ? "Agressivo (30% P&B)" : "Extreme (30% gray)"}</option>
                <option value="custom">{lang === "pt" ? "Personalizado" : "Custom"}</option>
              </select>
            </div>
            {config.pdf.mode !== "lossless" && (
              <>
                <div>
                  <div className="text-xs text-slate-500 mb-1">
                    {lang === "pt" ? "Qualidade das imagens" : "Image quality"}: {config.pdf.image_quality}%
                  </div>
                  <input
                    type="range"
                    min={15}
                    max={95}
                    value={config.pdf.image_quality}
                    onChange={(e) =>
                      patch((c) => ({ ...c, pdf: { ...c.pdf, mode: "custom", image_quality: Number(e.target.value) } }))
                    }
                    className="w-full"
                  />
                </div>
                <div>
                  <label className={labelCls}>{lang === "pt" ? "Dimensão máx. imagem (px)" : "Max image dim (px)"}</label>
                  <input
                    type="number"
                    min={400}
                    max={3600}
                    step={100}
                    className={selectCls}
                    value={config.pdf.max_image_dimension}
                    onChange={(e) =>
                      patch((c) => ({ ...c, pdf: { ...c.pdf, mode: "custom", max_image_dimension: Number(e.target.value) || 1600 } }))
                    }
                  />
                </div>
              </>
            )}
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
        )}

        {activeCategory === "document" && (
          <div className="space-y-3">
            <Toggle
              checked={config.document.recompress_office_media}
              onChange={(v) => patch((c) => ({ ...c, document: { ...c.document, recompress_office_media: v } }))}
              label={lang === "pt" ? "Recomprimir imagens internas (DOCX/PPTX/XLSX/EPUB)" : "Recompress embedded media"}
            />
            <Toggle
              checked={config.document.minify_svg_json}
              onChange={(v) => patch((c) => ({ ...c, document: { ...c.document, minify_svg_json: v } }))}
              label={lang === "pt" ? "Minificar SVG e JSON" : "Minify SVG and JSON"}
            />
            <div>
              <div className="text-xs text-slate-500 mb-1">
                {lang === "pt" ? "Qualidade das imagens" : "Image quality"}: {config.document.image_quality}%
              </div>
              <input
                type="range"
                min={20}
                max={95}
                value={config.document.image_quality}
                onChange={(e) =>
                  patch((c) => ({ ...c, document: { ...c.document, image_quality: Number(e.target.value) } }))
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
                <label className={labelCls}>{lang === "pt" ? "Algoritmo" : "Format"}</label>
                <select
                  className={selectCls}
                  value={config.archive.format}
                  onChange={(e) =>
                    patch((c) => ({ ...c, archive: { ...c.archive, format: e.target.value as ArchiveFormat } }))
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
                <label className={labelCls}>{lang === "pt" ? "Nível" : "Level"} ({config.archive.level})</label>
                <input
                  type="range"
                  min={1}
                  max={config.archive.format === "zst" || config.archive.format === "tar_zst" ? 22 : config.archive.format === "br" ? 11 : 9}
                  value={config.archive.level}
                  onChange={(e) =>
                    patch((c) => ({ ...c, archive: { ...c.archive, level: Number(e.target.value) } }))
                  }
                  className="w-full mt-2"
                />
              </div>
            </div>
            {config.archive.format === "zip" && (
              <div>
                <label className={labelCls}>{lang === "pt" ? "Método ZIP" : "ZIP method"}</label>
                <select
                  className={selectCls}
                  value={config.archive.zip_method}
                  onChange={(e) =>
                    patch((c) => ({ ...c, archive: { ...c.archive, zip_method: e.target.value as ZipMethod } }))
                  }
                >
                  <option value="zstd">Zstd (moderno)</option>
                  <option value="deflate">Deflate (compatível)</option>
                  <option value="bzip2">BZip2</option>
                  <option value="store">Store (sem compressão)</option>
                </select>
              </div>
            )}
            <Toggle
              checked={config.force_archive_all}
              onChange={(v) => patch((c) => ({ ...c, force_archive_all: v }))}
              label={t.forceArchiveAll}
            />
            {config.force_archive_all && (
              <div className="grid grid-cols-2 gap-3">
                <select
                  className={selectCls}
                  value={config.archive.bundle_mode}
                  onChange={(e) =>
                    patch((c) => ({ ...c, archive: { ...c.archive, bundle_mode: e.target.value as any } }))
                  }
                >
                  <option value="individual">{lang === "pt" ? "Um por arquivo" : "One per file"}</option>
                  <option value="single_archive">{lang === "pt" ? "Pacote único" : "Single bundle"}</option>
                </select>
                {config.archive.bundle_mode === "single_archive" && (
                  <input
                    className={selectCls}
                    placeholder="xcompactor-bundle"
                    value={config.archive.bundle_name}
                    onChange={(e) =>
                      patch((c) => ({ ...c, archive: { ...c.archive, bundle_name: e.target.value } }))
                    }
                  />
                )}
              </div>
            )}
            <Toggle
              checked={config.archive.extract_mode}
              onChange={(v) => patch((c) => ({ ...c, archive: { ...c.archive, extract_mode: v } }))}
              label={t.extractMode}
            />
          </div>
        )}
      </div>
    </div>
  );
};
