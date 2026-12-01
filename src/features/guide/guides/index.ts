/**
 * 指引注册入口。
 *
 * 只注册「目标 UI 已存在于本 fork」的指引。上游的 sidebar-gestures /
 * theme-longpress / plus-longpress / turn-jump-rail / config-backup-workflow
 * 分别依赖 sidebarTab、presentationMenu、attachMenuController、
 * turnJumpRailController、设置分区参数，这些属于尚未搬运的聊天/侧栏重构，
 * 待对应模块落地后再逐个接回（文件可从上游同名路径恢复）。
 */
import "./android-webview-compatibility";
import "./diary-longpress";
