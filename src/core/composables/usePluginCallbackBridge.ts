import { listen } from "@tauri-apps/api/event";
import { useChatHistoryStore } from "../stores/chatHistoryStore";
import { useChatSessionStore } from "../stores/chatSessionStore";
import { useNotificationStore } from "../stores/notification";
import {
  currentConversationIdentity,
  makeConversationIdentity,
  sameConversationIdentity,
} from "../stores/chatStoreIdentity";
import { clearMessageCache } from "../utils/astRenderer";

/** Rust `vcp-plugin-callback` 事件载荷（plugin_callback_service::PluginCallbackOutcome）。 */
export interface PluginCallbackPayload {
  pluginName: string;
  taskId: string;
  success: boolean;
  ownerType?: string | null;
  ownerId?: string | null;
  topicId?: string | null;
  messageId?: string | null;
  content?: string | null;
  blocks?: unknown;
  /** 命中并写回的消息条数；0 表示对话里没有占位符。 */
  matched: number;
}

/**
 * 异步插件回调桥接。
 *
 * 后端已经把占位符替换成工具结果块并落库，这里只负责两件事：
 * 当前会话就地替换消息（避免整页重载），以及明确告诉用户
 * 「回调进没进对话」——没进就是没有占位符，结果只留在通知里。
 */
export function usePluginCallbackBridge() {
  const historyStore = useChatHistoryStore();
  const sessionStore = useChatSessionStore();
  const notificationStore = useNotificationStore();
  let unlisten: (() => void) | null = null;
  let disposed = false;

  const label = (payload: PluginCallbackPayload) =>
    payload.taskId
      ? `${payload.pluginName} · ${payload.taskId}`
      : payload.pluginName;

  /** 回调属于当前会话时原地替换；其他会话切过去会重新读库，无需处理。 */
  const applyLocally = (payload: PluginCallbackPayload) => {
    if (!payload.messageId || !payload.topicId) return;
    const identity = makeConversationIdentity(
      payload.ownerId,
      payload.ownerType,
      payload.topicId,
    );
    if (!identity) return;
    if (
      !sameConversationIdentity(currentConversationIdentity(sessionStore), identity)
    ) {
      return;
    }

    const list = historyStore.currentChatHistory;
    const index = list.findIndex((message) => message.id === payload.messageId);
    if (index === -1) return; // 不在已加载窗口，下次加载自然读到新正文

    clearMessageCache(payload.messageId);
    list[index] = {
      ...list[index],
      content: payload.content ?? list[index].content,
      blocks:
        (payload.blocks as (typeof list)[number]["blocks"]) ??
        list[index].blocks,
    };
  };

  const handle = (payload: PluginCallbackPayload) => {
    if (!payload || typeof payload.pluginName !== "string") return;

    if (payload.matched > 0) {
      applyLocally(payload);
      notificationStore.addNotification({
        id: `plugin_callback_ok_${payload.pluginName}_${payload.taskId}`,
        title: "插件回调已写入对话",
        message: `${label(payload)}\n占位符已替换成结果卡片；卡片右上角点隐藏即可让它不注入上下文。`,
        type: payload.success ? "success" : "error",
        duration: 8000,
      });
      return;
    }

    notificationStore.addNotification({
      id: `plugin_callback_miss_${payload.pluginName}_${payload.taskId}`,
      title: "插件回调未进入对话",
      message: `${label(payload)}\n对话里没有 {{VCP_ASYNC_RESULT::${payload.pluginName}::${payload.taskId}}} 占位符，结果只留在通知里。`,
      type: "warning",
      duration: 12000,
    });
  };

  const start = async () => {
    const stop = await listen<PluginCallbackPayload>(
      "vcp-plugin-callback",
      (event) => handle(event.payload),
    );
    if (disposed) {
      stop();
      return;
    }
    unlisten = stop;
  };

  const stop = () => {
    disposed = true;
    unlisten?.();
    unlisten = null;
  };

  return { start, stop };
}
