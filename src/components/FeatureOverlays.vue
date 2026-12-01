<script setup lang="ts">
/**
 * FeatureOverlays.vue
 *
 * 职责：作为所有全局业务 Feature 视图的统一挂载点。
 *
 * 架构说明：
 * 1. Settings/Agent/Group 设置页保持常驻 DOM（isMounted），以保留组件本地状态（表单草稿等）
 *    和确保 SlidePage 的 leave 动画正常完成。
 * 2. SyncSessionView 使用 v-if 按需渲染，因其状态完全由 syncSessionStore 管理，
 *    且已纳入 OverlayStore pageStack 统一管控。
 *
 * 注意：此组件内的视图通过 SlidePage 管理滑入/滑出动画，
 * 物理上它们会渲染在 GlobalOverlayManager 提供的容器中。
 */
import { ref, watch, onMounted, defineAsyncComponent } from "vue";
import { useOverlayStore } from "../core/stores/overlay";
import { useSettingsStore } from "../core/stores/settings";
import SlidePage from "./ui/SlidePage.vue";
import ToolInteractionOverlay from "../features/distributed/ToolInteractionOverlay.vue";
import TarvenSettingsView from "../features/chat/components/TarvenSettings.vue";

// 相对低频的设置页按需懒加载：用户首次打开时才下载 chunk，SlidePage 动画天然遮盖加载延迟
const AgentSettingsView = defineAsyncComponent(
  () => import("../features/agent/AgentSettingsView.vue"),
);
const GroupSettingsView = defineAsyncComponent(
  () => import("../features/agent/GroupSettingsView.vue"),
);

// 其余页面同样按需异步加载，状态由 Store 完全托管
const SyncSessionView = defineAsyncComponent(
  () => import("../features/sync/SyncSessionView.vue"),
);
const RebuildSessionView = defineAsyncComponent(
  () => import("../features/settings/components/RebuildSessionView.vue"),
);
const DistributedView = defineAsyncComponent(
  () => import("../features/distributed/DistributedView.vue"),
);
const SettingsView = defineAsyncComponent(
  () => import("../features/settings/SettingsView.vue"),
);
const DailyNoteView = defineAsyncComponent(
  () => import("../features/dailynote/DailyNoteView.vue"),
);
const RagObserverView = defineAsyncComponent(
  () => import("../features/rag/RagObserver.vue"),
);
const GlobalSearchView = defineAsyncComponent(
  () => import("../features/globalsearch/GlobalSearchView.vue"),
);
const LogCenterView = defineAsyncComponent(
  () => import("../features/logcenter/LogCenterView.vue"),
);
// 「更多」页族：日记中心 / 邮箱 / 任务中心 / Agent 管理 / 指引中心
const DiaryCenterView = defineAsyncComponent(
  () => import("../features/diary/DiaryCenterView.vue"),
);
const MailListView = defineAsyncComponent(
  () => import("../features/mail/MailListView.vue"),
);
const TaskCenterView = defineAsyncComponent(
  () => import("../features/taskcenter/TaskCenterView.vue"),
);
const AgentMgrView = defineAsyncComponent(
  () => import("../features/agentmgr/AgentMgrView.vue"),
);
const GuideCenterSection = defineAsyncComponent(
  () => import("../features/guide/components/GuideCenterSection.vue"),
);

const overlayStore = useOverlayStore();
const settingsStore = useSettingsStore();
const isMounted = ref(false);
const logCenterMounted = ref(false);

watch(
  () => overlayStore.isLogCenterOpen,
  (open) => {
    if (open) logCenterMounted.value = true;
  },
  { immediate: true },
);

onMounted(() => {
  isMounted.value = true;
});
</script>

<template>
  <div v-if="isMounted">
    <SettingsView
      :is-open="overlayStore.isSettingsOpen"
      :z-index="overlayStore.getPageZIndex('settings')"
      @close="overlayStore.closeSettings()"
    />

    <AgentSettingsView
      :is-open="overlayStore.isAgentSettingsOpen"
      :id="overlayStore.agentSettingsId"
      :z-index="overlayStore.getPageZIndex('agentSettings')"
      @close="overlayStore.closeAgentSettings()"
    />

    <GroupSettingsView
      :is-open="overlayStore.isGroupSettingsOpen"
      :id="overlayStore.groupSettingsId"
      :z-index="overlayStore.getPageZIndex('groupSettings')"
      @close="overlayStore.closeGroupSettings()"
    />

    <TarvenSettingsView
      :is-open="overlayStore.isTarvenSettingsOpen"
      :z-index="overlayStore.getPageZIndex('tarvenSettings')"
      @close="overlayStore.closeTarvenSettings()"
    />

    <SyncSessionView
      v-if="overlayStore.isSyncSessionOpen"
      :z-index="overlayStore.getPageZIndex('syncSession')"
    />
    <RebuildSessionView
      v-if="overlayStore.isRebuildSessionOpen"
      :z-index="overlayStore.getPageZIndex('rebuildSession')"
    />

    <DistributedView
      :is-open="overlayStore.isDistributedOpen"
      :z-index="overlayStore.getPageZIndex('distributed')"
      @close="overlayStore.closeDistributed()"
    />

    <DailyNoteView
      :is-open="overlayStore.isDailyNoteOpen"
      :z-index="overlayStore.getPageZIndex('dailyNote')"
      @close="overlayStore.closeDailyNote()"
    />

    <RagObserverView
      :is-open="overlayStore.isRagObserverOpen"
      :z-index="overlayStore.getPageZIndex('ragObserver')"
      @close="overlayStore.closeRagObserver()"
    />

    <GlobalSearchView
      :is-open="overlayStore.isGlobalSearchOpen"
      :z-index="overlayStore.getPageZIndex('globalSearch')"
      @close="overlayStore.closeGlobalSearch()"
    />

    <LogCenterView
      v-if="logCenterMounted"
      :is-open="overlayStore.isLogCenterOpen"
      :is-active="overlayStore.isLogCenterActive"
      :z-index="overlayStore.getPageZIndex('logCenter')"
      @close="overlayStore.closeLogCenter()"
    />

    <DiaryCenterView
      :is-open="overlayStore.isDiaryCenterOpen"
      :z-index="overlayStore.getPageZIndex('diaryCenter')"
      @close="overlayStore.closeDiaryCenter()"
    />

    <MailListView
      :is-open="overlayStore.isMailOpen"
      :z-index="overlayStore.getPageZIndex('mail')"
      @close="overlayStore.closeMail()"
    />

    <TaskCenterView
      :is-open="overlayStore.isTaskCenterOpen"
      :z-index="overlayStore.getPageZIndex('taskCenter')"
      @close="overlayStore.closeTaskCenter()"
    />

    <AgentMgrView
      :is-open="overlayStore.isAgentMgrOpen"
      :z-index="overlayStore.getPageZIndex('agentMgr')"
      @close="overlayStore.closeAgentMgr()"
    />

    <!-- 指引中心是设置内子页，用独立页面栈承载以便从「更多」直达 -->
    <SlidePage
      :is-open="overlayStore.isGuideCenterOpen"
      :z-index="overlayStore.getPageZIndex('guideCenter')"
    >
      <div class="h-full w-full overflow-y-auto bg-primary-bg px-4 py-4">
        <div class="flex items-center gap-2 mb-4">
          <button
            class="w-9 h-9 flex items-center justify-center text-primary-text opacity-70 active:scale-90 transition-all"
            @click="overlayStore.closeGuideCenter()"
          >
            <svg
              width="20"
              height="20"
              viewBox="0 0 24 24"
              fill="none"
              stroke="currentColor"
              stroke-width="2.2"
              stroke-linecap="round"
              stroke-linejoin="round"
            >
              <path d="M15 18l-6-6 6-6" />
            </svg>
          </button>
          <span class="text-base font-semibold text-primary-text"
            >帮助与指引</span
          >
        </div>
        <GuideCenterSection />
      </div>
    </SlidePage>

    <!-- 仅当用户已启用分布式计算时才挂载事件监听器，避免常驻不必要的后台监听 -->
    <ToolInteractionOverlay v-if="settingsStore.settings?.distributedEnabled" />
  </div>
</template>
