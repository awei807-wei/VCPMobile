import { isTauri } from "@tauri-apps/api/core";

/**
 * 平台身份判定。
 *
 * 不引入 `@tauri-apps/plugin-os`：本 fork 已有大量 `navigator.userAgent`
 * 判定（useAudioRecorder / attachmentStore / useUpdateDownloader 等），
 * 保持单一真源、零新增依赖。浏览器预览下 isTauri() 为假，一律返回 false，
 * 不会伪装成移动端。
 */
const userAgent =
  typeof navigator === "undefined" ? "" : navigator.userAgent.toLowerCase();

const native = isTauri();

export const isAndroid = native && userAgent.includes("android");
export const isIOS =
  native &&
  (userAgent.includes("iphone") ||
    userAgent.includes("ipad") ||
    userAgent.includes("ipod"));

/** `"android" | "ios" | null`，与上游 `nativePlatform` 语义一致。 */
export const nativePlatform: "android" | "ios" | null = isAndroid
  ? "android"
  : isIOS
    ? "ios"
    : null;
