export interface ScanResult {
  files: string[];
  count: number;
}

export interface AutoDetectResult {
  media_files: string[];
  audio_files: string[];
  media_count: number;
  audio_count: number;
  media_folder: string | null;
  audio_folder: string | null;
  draft_folder: string | null;
}

export interface BuildRequest {
  media_files: string[];
  audio_files: string[];
  project_name: string;
  draft_folder: string;
  default_image_duration_s: number;
  audio_volume: number;
  video_speed?: number;
  transition_preset: string;
  transition_duration_s: number;
  filter_preset?: string;
  filter_intensity?: number;
  effect_preset?: string;
}

export interface BuildResult {
  folder: string;
  total_duration_us: number;
  media_count: number;
  audio_count: number;
}

export interface BuildLog {
  message: string;
}

export interface BuildProgress {
  current: number;
  total: number;
}

export interface PresetInfo {
  key: string;
  name: string;
}

export interface QuickCreateLocalRequest {
  paths: string[];
  project_name: string;
  draft_folder: string;
  default_image_duration_s?: number;
  audio_volume?: number;
  video_speed?: number;
  transition_preset?: string;
  transition_duration_s?: number;
  filter_preset?: string;
  filter_intensity?: number;
  effect_preset?: string;
}

export interface QuickCreateProjectFoldersRequest {
  folders: string[];
  draft_folder: string;
  project_name_prefix?: string;
  default_image_duration_s?: number;
  audio_volume?: number;
  video_speed?: number;
  transition_preset?: string;
  transition_duration_s?: number;
  filter_preset?: string;
  filter_intensity?: number;
  effect_preset?: string;
  shared_audio_files?: string[];
}

export interface BatchBuildResult {
  created: BuildResult[];
  skipped: string[];
  created_count: number;
  skipped_count: number;
}
