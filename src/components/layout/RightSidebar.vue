<script setup lang="ts">
import { computed, watch, ref } from "vue";
import {
  X,
  Trash2,
  Bug,
  RefreshCw,
  BookOpen,
  Sparkles,
  FileText,
  NotebookPen,
  Mail,
  ListChecks,
  Bot,
  Compass,
} from "lucide-vue-next";
import { useNotificationStore } from "../../core/stores/notification";
import { useNotificationProcessor } from "../../core/composables/useNotificationProcessor";
import { useSidebarSwipe } from "../../core/composables/useSidebarSwipe";
import NotificationStatusBar from "../../features/notification/NotificationStatusBar.vue";
import NotificationList from "../../features/notification/NotificationList.vue";
import { useOverlayStore } from "../../core/stores/overlay";
import { useChatStreamStore } from "../../core/stores/chatStreamStore";
import { useConnectionProfilesStore } from "../../core/stores/connectionProfiles";

const props = defineProps<{ isOpen: boolean }>();

const emit = defineEmits<{
  close: [];
}>();

const store = useNotificationStore();
const { processPayload } = useNotificationProcessor();
const overlayStore = useOverlayStore();
const chatStreamStore = useChatStreamStore();
const connectionProfilesStore = useConnectionProfilesStore();

const openDistributedView = () => {
  overlayStore.openDistributed();
};

const connectionSwitchTitle = computed(() => {
  if (chatStreamStore.hasActiveStreams) return "输出中不可切换";
  if (connectionProfilesStore.hasFloatingAssistantGenerating)
    return "划词助手输出中不可切换";
  if (connectionProfilesStore.hasModelRefreshInFlight)
    return "模型刷新中不可切换";
  if (connectionProfilesStore.switching) return "正在切换线路";
  if (connectionProfilesStore.hasActiveSyncSession)
    return "切换前将先停止当前同步";
  return `切换到${connectionProfilesStore.targetProfileName}`;
});

const switchConnectionProfile = () => {
  connectionProfilesStore.switchToTarget().catch(() => {});
};

const openDailyNoteView = () => {
  overlayStore.openDailyNote();
  emit("close");
};

const openRagObserverView = () => {
  overlayStore.openRagObserver();
  emit("close");
};

const openLogCenterView = () => {
  overlayStore.openLogCenter();
  emit("close");
};

const openDiaryCenterView = () => {
  overlayStore.openDiaryCenter();
  emit("close");
};

const openMailView = () => {
  overlayStore.openMail();
  emit("close");
};

const openTaskCenterView = () => {
  overlayStore.openTaskCenter();
  emit("close");
};

const openAgentMgrView = () => {
  overlayStore.openAgentMgr();
  emit("close");
};

const openGuideCenterView = () => {
  overlayStore.openGuideCenter();
  emit("close");
};

const sidebarRef = ref<HTMLElement | null>(null);
useSidebarSwipe(sidebarRef, { type: "right" });

const triggerDebugNotifications = () => {
  const randomSuffix = () => Math.random().toString(36).substring(2, 5);

  // 调试 payload 必须与后端真实消息结构一致，统一走 processPayload 引擎
  const debugPayloads = [
    // 1. DailyNote 创建成功 (vcp_log)
    {
      type: "vcp_log",
      data: {
        tool_name: "DailyNote",
        status: "success",
        content: JSON.stringify({
          MaidName: "[Nova]Nova",
          timestamp: "2026-05-26T21:49:09.295+08:00",
          original_plugin_output: {
            status: "success",
            message: "日记已成功创建。",
          },
        }),
      },
    },
    // 2. DailyNote 更新成功 (vcp_log)
    {
      type: "vcp_log",
      data: {
        tool_name: "DailyNote",
        status: "success",
        content: JSON.stringify({
          MaidName: "[Nova]Nova",
          timestamp: "2026-05-26T22:05:18.122+08:00",
          original_plugin_output: {
            status: "success",
            message: "日记已成功更新。",
          },
        }),
      },
    },
    // 3. 普通工具成功 (vcp_log)
    {
      type: "vcp_log",
      data: {
        tool_name: "PowerShellExecutor",
        status: "success",
        source: "VCPLog",
        content: JSON.stringify({
          MaidName: "艾米莉亚",
          timestamp: "2026-05-26T21:38:00",
          original_plugin_output: {
            status: "success",
            stdout:
              "G:\\VCPMobile\\src\\components\\ui> ls\n\n    Directory: G:\\VCPMobile\\src\\components\\ui\n\nMode                 LastWriteTime         Length Name\n----                 -------------         ------ ----\n-a----        2026/05/26     21:38           1520 ToastItem.vue\n",
          },
        }),
      },
    },
    // 4. 工具错误 (vcp_log)
    {
      type: "vcp_log",
      data: {
        tool_name: "AdbBridge",
        status: "error",
        source: "VCPLog",
        content:
          '执行错误: {"plugin_error": "device \'emulator-5554\' not found."}',
      },
    },
    // 5. DistPluginManager 消息 (vcp_log)
    {
      type: "vcp_log",
      data: {
        source: "DistPluginManager",
        content:
          "已成功同步 3 个分布式计算节点状态，物理核心 CPU 综合占用率 14%。",
      },
    },
    // 6. 视频生成状态
    {
      type: "video_generation_status",
      data: {
        status: "Succeed",
        timestamp: "2026-05-26T21:38:00",
        original_plugin_output: {
          message:
            "视频已生成，URL: https://cdn.vcpchat.com/generations/vid_77189b.mp4",
        },
      },
    },
    // 7. 工具审核请求（duration=0，含 actions）
    {
      type: "tool_approval_request",
      data: {
        requestId: "debug_req_" + randomSuffix(),
        toolName: "PowerShellExecutor",
        maid: "艾米莉亚",
        args: { command: "cargo check --workspace" },
        timestamp: "2026-05-26 21:38:00",
      },
    },
    // 8. 连接确认（默认回退逻辑）
    {
      type: "connection_ack",
      message: "VCPLog 连接成功！",
    },
  ];

  debugPayloads.forEach((payload) => {
    const processed = processPayload(payload);
    if (processed && !processed.silent) {
      store.addNotification(processed);
    }
  });
};

watch(
  () => props.isOpen,
  (isOpen) => {
    store.isDrawerOpen = isOpen;

    if (isOpen) {
      store.markAllRead();
    }
  },
  { immediate: true },
);
</script>

<template>
  <aside
    ref="sidebarRef"
    class="vcp-drawer vcp-drawer-right pt-safe flex flex-col"
    :class="{ 'is-open': props.isOpen }"
  >
    <div
      class="vcp-notification-header px-5 py-4 flex justify-between items-center shrink-0"
    >
      <div class="flex items-center gap-2">
        <h3
          class="font-black text-[11px] uppercase tracking-[0.2em] opacity-70 text-primary-text"
        >
          Notifications
        </h3>
        <span
          v-if="store.unreadCount > 0"
          class="vcp-notification-badge px-1.5 py-0.5 text-[9px] font-black rounded-full animate-pulse"
        >
          {{ store.unreadCount }}
        </span>
      </div>
      <div class="flex items-center -mr-2">
        <button
          @click="triggerDebugNotifications"
          class="w-10 h-10 flex items-center justify-center opacity-40 hover:opacity-100 hover:text-amber-500 transition-all text-primary-text active:scale-90"
          title="Push debug notifications"
        >
          <Bug :size="16" />
        </button>
        <button
          @click="store.clearHistory"
          class="w-10 h-10 flex items-center justify-center opacity-40 hover:opacity-100 hover:text-red-400 transition-all text-primary-text active:scale-90"
          title="Clear all"
        >
          <Trash2 :size="16" />
        </button>
        <button
          @click="emit('close')"
          class="w-10 h-10 flex items-center justify-center opacity-40 hover:opacity-100 transition-opacity text-primary-text active:scale-90"
          title="Close"
        >
          <X :size="20" />
        </button>
      </div>
    </div>

    <NotificationStatusBar />

    <NotificationList :items="store.historyList" />

    <!-- 底部：工具按钮 2x2 网格区 -->
    <div
      class="vcp-notification-footer p-4 shrink-0 pb-[calc(var(--vcp-safe-bottom,16px)+8px)]"
    >
      <div class="grid grid-cols-2 gap-2">
        <button
          class="col-span-1 py-3 px-4 rounded-full transition-all text-white flex items-center justify-center gap-2 hover:opacity-90 active:scale-95 shadow-md border border-black/5 dark:border-white/5"
          style="background-color: var(--highlight-text)"
          @click="openDistributedView"
        >
          <svg
            width="15"
            height="15"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            stroke-width="2"
            stroke-linecap="round"
            stroke-linejoin="round"
          >
            <polygon points="12 2 2 7 12 12 22 7 12 2"></polygon>
            <polyline points="2 17 12 22 22 17"></polyline>
            <polyline points="2 12 12 17 22 12"></polyline>
          </svg>
          <span class="font-bold text-[11px] leading-none">插件中心</span>
        </button>

        <button
          class="col-span-1 min-h-[42px] py-3 px-3 rounded-full transition-all flex items-center justify-center gap-2 shadow-sm border border-black/5 dark:border-white/5 text-primary-text bg-black/5 dark:bg-white/10 active:scale-95 disabled:opacity-35 disabled:active:scale-100 disabled:cursor-not-allowed"
          :title="connectionSwitchTitle"
          :disabled="!connectionProfilesStore.canSwitch"
          @click="switchConnectionProfile"
        >
          <RefreshCw
            :size="14"
            class="shrink-0"
            :class="{ 'animate-spin': connectionProfilesStore.switching }"
          />
          <span class="font-bold text-[11px] leading-none truncate">
            {{
              connectionProfilesStore.switching
                ? "正在切换线路"
                : connectionProfilesStore.hasActiveSyncSession
                  ? "停止同步并切换"
                  : `线路：${connectionProfilesStore.activeProfileName}`
            }}
          </span>
        </button>
        <button
          class="col-span-1 py-3 px-4 rounded-full transition-all text-primary-text flex items-center justify-center gap-2 hover:opacity-90 active:scale-95 shadow-md border border-black/5 dark:border-white/5 bg-black/5 dark:bg-white/5"
          @click="openDailyNoteView"
        >
          <BookOpen :size="15" />
          <span class="font-bold text-[11px] leading-none">日记</span>
        </button>
        <button
          class="col-span-1 py-3 px-4 rounded-full transition-all text-white flex items-center justify-center gap-2 hover:opacity-90 active:scale-95 shadow-md border border-black/5 dark:border-white/5 bg-[#2c3e50]"
          @click="openRagObserverView"
        >
          <Sparkles :size="14" class="text-blue-300" />
          <span class="font-bold text-[11px] leading-none">灵视中心</span>
        </button>
        <button
          type="button"
          class="col-span-2 py-3 px-4 rounded-full transition-all text-primary-text flex items-center justify-center gap-2 active:scale-95 border border-black/5 dark:border-white/5 bg-black/5 dark:bg-white/5"
          @click="openLogCenterView"
        >
          <FileText :size="15" />
          <span class="font-bold text-[11px] leading-none"
            >日志中心 · 只读</span
          >
        </button>

        <!-- 更多：日记中心 / 邮箱 / 任务中心 / Agent 管理 / 帮助指引 -->
        <button
          type="button"
          class="col-span-1 py-3 px-3 rounded-full transition-all text-primary-text flex items-center justify-center gap-2 active:scale-95 border border-black/5 dark:border-white/5 bg-black/5 dark:bg-white/5"
          @click="openDiaryCenterView"
        >
          <NotebookPen :size="15" />
          <span class="font-bold text-[11px] leading-none">日记中心</span>
        </button>
        <button
          type="button"
          class="col-span-1 py-3 px-3 rounded-full transition-all text-primary-text flex items-center justify-center gap-2 active:scale-95 border border-black/5 dark:border-white/5 bg-black/5 dark:bg-white/5"
          @click="openMailView"
        >
          <Mail :size="15" />
          <span class="font-bold text-[11px] leading-none">邮箱</span>
        </button>
        <button
          type="button"
          class="col-span-1 py-3 px-3 rounded-full transition-all text-primary-text flex items-center justify-center gap-2 active:scale-95 border border-black/5 dark:border-white/5 bg-black/5 dark:bg-white/5"
          @click="openTaskCenterView"
        >
          <ListChecks :size="15" />
          <span class="font-bold text-[11px] leading-none">任务中心</span>
        </button>
        <button
          type="button"
          class="col-span-1 py-3 px-3 rounded-full transition-all text-primary-text flex items-center justify-center gap-2 active:scale-95 border border-black/5 dark:border-white/5 bg-black/5 dark:bg-white/5"
          @click="openAgentMgrView"
        >
          <Bot :size="15" />
          <span class="font-bold text-[11px] leading-none">Agent 管理</span>
        </button>
        <button
          type="button"
          class="col-span-2 py-3 px-4 rounded-full transition-all text-primary-text flex items-center justify-center gap-2 active:scale-95 border border-black/5 dark:border-white/5 bg-black/5 dark:bg-white/5"
          @click="openGuideCenterView"
        >
          <Compass :size="15" />
          <span class="font-bold text-[11px] leading-none">帮助与指引</span>
        </button>
      </div>
    </div>
  </aside>
</template>

<style scoped>
.vcp-drawer {
  position: absolute;
  top: 0;
  bottom: 0;
  width: 82vw;
  max-width: 340px;
  color: var(--primary-text);
  background-color: color-mix(
    in srgb,
    var(--notification-bg, var(--secondary-bg)) 97%,
    transparent
  );
  box-shadow:
    -16px 0 36px rgb(0 0 0 / 16%),
    inset 1px 0 0
      color-mix(
        in srgb,
        var(--notification-border, var(--border-color)) 18%,
        transparent
      );
  transition:
    transform 0.4s cubic-bezier(0.16, 1, 0.3, 1),
    background-color 0.35s ease,
    border-color 0.35s ease;
  z-index: var(--layer-drawer);
}

.vcp-drawer-right {
  right: 0;
  transform: translateX(100%);
  border-left: 1px solid
    color-mix(
      in srgb,
      var(--notification-border, var(--border-color)) 48%,
      transparent
    );
}

.vcp-drawer-right.is-open {
  transform: translateX(0);
}

.vcp-notification-header,
.vcp-notification-footer {
  background-color: color-mix(
    in srgb,
    var(--notification-header-bg, var(--secondary-bg)) 94%,
    transparent
  );
}

.vcp-notification-header {
  border-bottom: 1px solid
    color-mix(
      in srgb,
      var(--notification-border, var(--border-color)) 35%,
      transparent
    );
}

.vcp-notification-footer {
  border-top: 1px solid
    color-mix(
      in srgb,
      var(--notification-border, var(--border-color)) 35%,
      transparent
    );
  box-shadow: 0 -10px 24px rgb(0 0 0 / 6%);
}

.vcp-notification-badge {
  color: var(--text-on-accent, #fff);
  background-color: var(--notification-border, var(--highlight-text));
  box-shadow: 0 0 12px
    color-mix(
      in srgb,
      var(--notification-border, var(--highlight-text)) 42%,
      transparent
    );
}

@media (min-width: 768px) {
  .vcp-drawer {
    position: relative;
    transform: translateX(0) !important;
    width: 300px;
    max-width: 300px;
  }

  .vcp-drawer-right {
    transition: none;
  }
}
</style>
