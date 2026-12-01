import { invoke } from "@tauri-apps/api/core";

// ==================================================================
// Screen
// ==================================================================

export function setKeepScreenOn(): Promise<void> {
  return invoke("plugin:vcp-mobile|set_keep_screen_on");
}

export function clearKeepScreenOn(): Promise<void> {
  return invoke("plugin:vcp-mobile|clear_keep_screen_on");
}

// ==================================================================
// Stream Service
// ==================================================================

export interface StreamIdentity {
  ownerType: string;
  ownerId: string;
  topicId: string;
  messageId: string;
}

export function startStreamService(
  agentName: string,
  identity?: StreamIdentity
): Promise<number | null> {
  return invoke<number | null>("plugin:vcp-mobile|start_streaming_service", {
    agentName,
    identity,
  });
}

export function stopStreamService(
  agentName: string,
  identity?: StreamIdentity,
  expectedGeneration?: number
): Promise<void> {
  return invoke("plugin:vcp-mobile|stop_streaming_service", {
    agentName,
    identity,
    expectedGeneration,
  });
}

// ==================================================================
// Foreground Guardian
// ==================================================================

export function acquireForeground(
  tag: string,
  priority: number,
  label: string,
  screenKeepOn: boolean = false
): Promise<void> {
  return invoke("plugin:vcp-mobile|acquire_foreground", {
    tag,
    priority,
    label,
    screenKeepOn,
  });
}

export function releaseForeground(tag: string): Promise<void> {
  return invoke("plugin:vcp-mobile|release_foreground", { tag });
}

// ==================================================================
// Native File Picker
// ==================================================================

export interface PickedFile {
  path: string;
  name: string;
  mime: string;
  size: number;
  hash: string;
  thumbnailPath?: string;
}

export function pickFile(): Promise<PickedFile> {
  return invoke<PickedFile>("plugin:vcp-mobile|pick_file");
}

export function openFileNative(path: string): Promise<void> {
  return invoke("plugin:vcp-mobile|open_file_native", { path });
}

export function shareFileNative(path: string, title?: string): Promise<void> {
  return invoke("plugin:vcp-mobile|share_file_native", { path, title });
}

export interface ProcessExitDiagnostic {
  timestamp: number;
  processName: string;
  reason: string;
  reasonCode: number;
  status: number;
  importance: number;
  pssKb: number;
  rssKb: number;
  description?: string;
  trace?: string;
}

export interface ProcessExitDiagnosticsResponse {
  supported: boolean;
  entries: ProcessExitDiagnostic[];
}

export function getProcessExitDiagnostics(): Promise<ProcessExitDiagnosticsResponse> {
  return invoke<ProcessExitDiagnosticsResponse>(
    "plugin:vcp-mobile|get_process_exit_diagnostics"
  );
}

/**
 * 附件导出到文件系统的结果。
 *
 * 上游由 Kotlin `saveFileToDownloads`（MediaStore）填充；本 fork 暂由
 * `mail_attachment` 在 Rust 侧归档到应用缓存目录，字段契约保持一致。
 */
export interface DownloadsSaveResult {
  uri: string;
  displayName: string;
  mimeType: string;
  size: number;
}

export interface GallerySaveResult {
  uri: string;
  displayName: string;
  mimeType: string;
  size: number;
}

export function saveImageToGallery(
  sourceUrl: string,
  fileName?: string
): Promise<GallerySaveResult> {
  return invoke<GallerySaveResult>("plugin:vcp-mobile|save_image_to_gallery", {
    sourceUrl,
    fileName,
  });
}

export function saveImageFromPath(
  imagePath: string,
  fileName?: string
): Promise<GallerySaveResult> {
  return invoke<GallerySaveResult>("plugin:vcp-mobile|save_image_from_path", {
    imagePath,
    fileName,
  });
}

export function writeTempFile(
  bytes: Uint8Array,
  fileName: string
): Promise<string> {
  return invoke<string>("plugin:vcp-mobile|write_temp_file", {
    bytes: Array.from(bytes),
    fileName,
  });
}

export interface RootAccessStatus {
  isRoot: boolean;
}

export function checkRootAccess(): Promise<RootAccessStatus> {
  return invoke<RootAccessStatus>("plugin:vcp-mobile|check_root_access");
}

export interface RootCommandResult {
  success: boolean;
  output: string;
}

export function runRootCommand(command: string): Promise<RootCommandResult> {
  return invoke<RootCommandResult>("plugin:vcp-mobile|run_root_command", {
    command,
  });
}

export interface LaunchRootManagerResult {
  success: boolean;
  manager?: string;
  message?: string;
}

export function launchRootManager(): Promise<LaunchRootManagerResult> {
  return invoke<LaunchRootManagerResult>(
    "plugin:vcp-mobile|launch_root_manager"
  );
}
