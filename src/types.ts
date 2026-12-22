export type FileCategory =
  | "video"
  | "image"
  | "audio"
  | "pdf"
  | "document"
  | "archive"
  | "other";

export type CompressionPreset =
  | "lossless"
  | "visually_lossless"
  | "balanced"
  | "high_compression"
  | "extreme"
  | "custom";

export type VideoContainer = "same" | "mp4" | "mkv" | "webm" | "mov" | "gif" | "avi";
export type VideoCodec = "auto" | "h264" | "h265" | "av1" | "vp9" | "copy" | "gif";
export type HwAccel = "auto" | "cpu" | "nvenc" | "amf" | "qsv" | "vaapi";
export type VideoRateMode = "crf" | "target_size_mb" | "bitrate_kbps" | "lossless";
export type VideoSpeedPreset =
  | "ultrafast"
  | "superfast"
  | "veryfast"
  | "faster"
  | "fast"
  | "medium"
  | "slow"
  | "slower"
  | "veryslow";
export type VideoPixelFormat = "original" | "yuv420p" | "yuv420p10le";
export type VideoResolution =
  | "original"
  | "2160p"
  | "1440p"
  | "1080p"
  | "720p"
  | "480p"
  | "360p"
  | "custom";
export type VideoFps = "original" | "60" | "30" | "24" | "15";
export type VideoAudioCodec = "copy" | "aac" | "opus" | "mp3" | "flac" | "none";

export interface VideoSettings {
  container: VideoContainer;
  codec: VideoCodec;
  hw_accel: HwAccel;
  rate_mode: VideoRateMode;
  crf: number;
  target_size_mb: number;
  bitrate_kbps: number;
  speed_preset: VideoSpeedPreset;
  pixel_format: VideoPixelFormat;
  resolution: VideoResolution;
  custom_width: number | null;
  custom_height: number | null;
  fps: VideoFps;
  audio_codec: VideoAudioCodec;
  audio_bitrate_kbps: number;
  strip_metadata: boolean;
  faststart: boolean;
  two_pass: boolean;
}

export type ImageOutputFormat =
  | "same"
  | "png"
  | "png8"
  | "jpeg"
  | "webp"
  | "avif"
  | "bmp"
  | "tiff"
  | "ico"
  | "qoi";
export type ChromaSubsampling = "444" | "422" | "420";
export type ImageResizeMode = "none" | "percentage" | "max_dimensions";

export interface ImageSettings {
  format: ImageOutputFormat;
  lossless: boolean;
  quality: number;
  oxipng_level: number;
  zopfli: boolean;
  progressive_jpeg: boolean;
  chroma_subsampling: ChromaSubsampling;
  avif_speed: number;
  resize_mode: ImageResizeMode;
  scale_percent: number;
  max_width: number;
  max_height: number;
  grayscale: boolean;
  strip_metadata: boolean;
}

export type AudioOutputFormat = "same" | "opus" | "mp3" | "aac" | "flac" | "ogg" | "wav";
export type AudioChannels = "original" | "mono" | "stereo";
export type AudioSampleRate = "original" | "48000" | "44100" | "24000";

export interface AudioSettings {
  format: AudioOutputFormat;
  bitrate_kbps: number;
  flac_level: number;
  channels: AudioChannels;
  sample_rate: AudioSampleRate;
  strip_metadata: boolean;
}

export type PdfMode = "lossless" | "balanced" | "high" | "extreme" | "custom";

export interface PdfSettings {
  mode: PdfMode;
  image_quality: number;
  max_image_dimension: number;
  grayscale: boolean;
  strip_metadata: boolean;
  recompress_streams: boolean;
}

export interface DocumentSettings {
  recompress_office_media: boolean;
  image_quality: number;
  max_image_dimension: number;
  minify_svg_json: boolean;
  zip_level: number;
}

export type ArchiveFormat =
  | "zst"
  | "sevenz"
  | "zip"
  | "xz"
  | "br"
  | "gz"
  | "bz2"
  | "tar_zst"
  | "tar_xz"
  | "tar_gz";
export type ZipMethod = "deflate" | "bzip2" | "zstd" | "store";
export type ArchiveBundleMode = "individual" | "single_archive";

export interface ArchiveSettings {
  format: ArchiveFormat;
  level: number;
  zip_method: ZipMethod;
  bundle_mode: ArchiveBundleMode;
  bundle_name: string;
  extract_mode: boolean;
}

export interface CompressionConfig {
  preset: CompressionPreset;
  video: VideoSettings;
  image: ImageSettings;
  audio: AudioSettings;
  pdf: PdfSettings;
  document: DocumentSettings;
  archive: ArchiveSettings;
  keep_smaller_only: boolean;
  preserve_structure: boolean;
  overwrite: boolean;
  output_suffix: string;
  output_dir: string | null;
  concurrency: number;
  force_archive_all: boolean;
  size_limit_enabled: boolean;
  max_size_mb: number;
}

export interface MediaProbeInfo {
  duration_secs?: number | null;
  width?: number | null;
  height?: number | null;
  fps?: number | null;
  video_codec?: string | null;
  audio_codec?: string | null;
  bitrate_bps?: number | null;
  format_name?: string | null;
}

export interface FileEntry {
  id: string;
  path: string;
  name: string;
  extension: string;
  size_bytes: number;
  category: FileCategory;
  probe?: MediaProbeInfo | null;
  browserFile?: File;
}

export type JobStatus =
  | "queued"
  | "running"
  | "done"
  | "skipped_kept_original"
  | "cancelled"
  | "error";

export interface QueueItem extends FileEntry {
  status: JobStatus;
  progress: number;
  stage: string;
  speed?: string | null;
  eta_secs?: number | null;
  output_path?: string | null;
  compressed_size?: number | null;
  saved_bytes?: number | null;
  saved_percent?: number | null;
  elapsed_ms?: number | null;
  message?: string | null;
  error?: string | null;
  override_config?: CompressionConfig | null;
  download_url?: string | null;
}

export interface JobProgress {
  id: string;
  status: JobStatus;
  percent: number;
  stage: string;
  speed?: string | null;
  eta_secs?: number | null;
}

export interface JobResult {
  id: string;
  input_path: string;
  output_path?: string | null;
  status: JobStatus;
  original_size: number;
  compressed_size: number;
  saved_bytes: number;
  saved_percent: number;
  elapsed_ms: number;
  message?: string | null;
  error?: string | null;
}

export interface BatchSummary {
  total_files: number;
  succeeded: number;
  skipped: number;
  failed: number;
  cancelled: number;
  total_original_size: number;
  total_compressed_size: number;
  total_saved_bytes: number;
  total_saved_percent: number;
  elapsed_ms: number;
  results: JobResult[];
}

export interface SystemCapabilities {
  cpu_count: number;
  os: string;
  is_mobile: boolean;
  ffmpeg_available: boolean;
  ffmpeg_path?: string | null;
  ffprobe_path?: string | null;
  ffmpeg_version?: string | null;
  available_video_encoders: string[];
  available_audio_encoders: string[];
  available_hw_accels: string[];
  encoder_flags: Record<string, boolean>;
}

export type Lang = "pt" | "en";
export type Theme = "dark" | "light";
