//! 异步插件回调落地。
//!
//! VCPToolBox 的异步插件在任务完成后 POST `/plugin-callback/:plugin/:task`，
//! 服务端只把结果写进 `VCPAsyncResults`，再通过 VCPLog 通道广播一条
//! `plugin_callback_notification`。客户端此前只把它当通知渲染，对话里的
//! `{{VCP_ASYNC_RESULT::plugin::task}}` 占位符永远停在原文。
//!
//! 这里把回调写回消息正文：占位符原地替换成工具结果块，于是
//! - 渲染层直接显示成可折叠的结果卡片；
//! - `[HIDDEN]` 机制天然复用 —— 用户点隐藏即不注入上下文，点显示即恢复注入。

use serde::Serialize;
use serde_json::Value;
use sqlx::Row;
use tauri::{AppHandle, Emitter, Manager};

use crate::vcp_modules::chat::message_service::update_existing_message_content_for_pool;
use crate::vcp_modules::persistence::message_content_storage::decode_message_content;
use crate::vcp_modules::topic_types::{MessageKey, TopicKey};

/// 前端事件名：回调已写回，或确认对话里没有占位符。
pub const PLUGIN_CALLBACK_EVENT: &str = "vcp-plugin-callback";

/// 一次回调最多回溯的消息条数。回调总跟着发起它的对话，
/// 400 条足够覆盖迟到回调，又不会把整表解码一遍。
const SCAN_LIMIT: i64 = 400;

/// 重复回调串行落地，避免同一占位符被并发替换两次。
static APPLY_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginCallback {
    pub plugin_name: String,
    pub task_id: String,
    pub success: bool,
    pub body: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginCallbackOutcome {
    pub plugin_name: String,
    pub task_id: String,
    pub success: bool,
    pub owner_type: Option<String>,
    pub owner_id: Option<String>,
    pub topic_id: Option<String>,
    pub message_id: Option<String>,
    pub content: Option<String>,
    pub blocks: Option<Value>,
    /// 命中并写回的消息条数；0 表示对话里没有占位符。
    pub matched: usize,
}

/// 从 VCPLog payload 里识别异步插件回调；不是回调就返回 `None`。
pub fn extract_plugin_callback(payload: &Value) -> Option<PluginCallback> {
    // 普通工具日志同样可能带 request_id，不能当成异步回调。
    if matches!(
        payload.get("type").and_then(Value::as_str),
        Some("vcp_log") | Some("vcp-log-message") | Some("raw_text")
    ) {
        return None;
    }
    let data = callback_object(payload, 0)?;
    let plugin_name = pick_str(
        data,
        &[
            "pluginName",
            "PLUGIN_NAME_FOR_CALLBACK",
            "plugin_name",
            "tool_name",
        ],
    )?;
    // AgentMessage 有自己的通知与消息路径，这里不重复接管。
    if is_agent_message_plugin(&plugin_name) {
        return None;
    }
    let task_id = pick_str(
        data,
        &["taskId", "task_id", "TaskId", "requestId", "request_id"],
    )?;
    let success = !matches!(
        pick_str(data, &["status"])
            .map(|value| value.to_ascii_lowercase())
            .as_deref(),
        Some("failed") | Some("fail") | Some("error") | Some("timeout")
    );
    Some(PluginCallback {
        plugin_name,
        task_id,
        success,
        body: callback_body(data),
    })
}

/// 深度优先找第一个同时带插件名与任务 ID 的对象；分布式转发会多包一层 `callbackData`。
fn callback_object(value: &Value, depth: usize) -> Option<&Value> {
    if depth > 5 {
        return None;
    }
    let Some(object) = value.as_object() else {
        return None;
    };
    let has_name = [
        "pluginName",
        "PLUGIN_NAME_FOR_CALLBACK",
        "plugin_name",
        "tool_name",
    ]
    .iter()
    .any(|key| object.get(*key).and_then(Value::as_str).is_some());
    let has_task = [
        "taskId",
        "task_id",
        "TaskId",
        "requestId",
        "request_id",
    ]
    .iter()
    .any(|key| object.get(*key).and_then(Value::as_str).is_some());
    if has_name && has_task {
        return Some(value);
    }
    for key in [
        "data",
        "callbackData",
        "result",
        "payload",
        "original_plugin_output",
    ] {
        if let Some(nested) = object.get(key) {
            if let Some(found) = callback_object(nested, depth + 1) {
                return Some(found);
            }
        }
    }
    None
}

/// AgentMessage 系列的插件名可能带前缀/后缀，按字母数字归一化后判断。
fn is_agent_message_plugin(name: &str) -> bool {
    let normalized: String = name
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .flat_map(|c| c.to_lowercase())
        .collect();
    normalized.starts_with("agentmessage") || normalized.starts_with("mobileagentmessage")
}

fn pick_str<'a>(value: &'a Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|key| {
        value
            .get(*key)
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(ToOwned::to_owned)
    })
}

/// 回调正文：优先人读字段，最后才退回剔除标识字段后的 JSON。
fn callback_body(data: &Value) -> String {
    for key in ["message", "originalContent"] {
        if let Some(text) = pick_str(data, &[key]) {
            return text;
        }
    }
    for key in ["result", "original_plugin_output", "callbackData", "payload"] {
        if let Some(nested) = data.get(key) {
            if let Some(text) = nested
                .as_str()
                .map(str::trim)
                .filter(|text| !text.is_empty())
            {
                return text.to_string();
            }
            if let Some(text) = pick_str(nested, &["message", "originalContent"]) {
                return text;
            }
        }
    }
    let mut clone = data.clone();
    if let Some(object) = clone.as_object_mut() {
        for key in [
            "pluginName",
            "PLUGIN_NAME_FOR_CALLBACK",
            "plugin_name",
            "taskId",
            "task_id",
            "TaskId",
            "requestId",
            "request_id",
            "status",
        ] {
            object.remove(key);
        }
    }
    serde_json::to_string_pretty(&clone).unwrap_or_else(|_| data.to_string())
}

/// 占位符可能被 2/3/4 层花括号包裹（服务端三种都兼容），这里全部生成。
fn placeholder_variants(callback: &PluginCallback) -> Vec<String> {
    let inner = format!(
        "VCP_ASYNC_RESULT::{}::{}",
        callback.plugin_name, callback.task_id
    );
    (2..=4)
        .map(|depth| format!("{}{}{}", "{".repeat(depth), inner, "}".repeat(depth)))
        .collect()
}

fn build_result_block(callback: &PluginCallback) -> String {
    let status = if callback.success {
        "✅ 成功"
    } else {
        "❌ 失败"
    };
    format!(
        "[[VCP调用结果信息汇总:\n- 工具名称: {}（异步回调）\n- 执行状态: {}\n- 返回内容: {}\nVCP调用结果结束]]",
        callback.plugin_name, status, callback.body
    )
}

/// 把回调写回所有命中占位符的消息，并广播结果。
pub async fn apply_plugin_callback<R: tauri::Runtime>(
    app: &AppHandle<R>,
    callback: &PluginCallback,
) -> PluginCallbackOutcome {
    let mut outcome = PluginCallbackOutcome {
        plugin_name: callback.plugin_name.clone(),
        task_id: callback.task_id.clone(),
        success: callback.success,
        owner_type: None,
        owner_id: None,
        topic_id: None,
        message_id: None,
        content: None,
        blocks: None,
        matched: 0,
    };

    let Some(db) = app.try_state::<crate::vcp_modules::db_manager::DbState>() else {
        log::warn!("[PluginCallback] 数据库尚未就绪，回调未落地: {}", callback.plugin_name);
        return outcome;
    };

    let _guard = APPLY_LOCK.lock().await;

    let rows = match sqlx::query(
        "SELECT owner_type, owner_id, topic_id, msg_id, content
         FROM messages
         WHERE deleted_at IS NULL
         ORDER BY timestamp DESC
         LIMIT ?",
    )
    .bind(SCAN_LIMIT)
    .fetch_all(&db.pool)
    .await
    {
        Ok(rows) => rows,
        Err(error) => {
            log::warn!("[PluginCallback] 扫描待替换消息失败: {error}");
            return outcome;
        }
    };

    let variants = placeholder_variants(callback);
    let block = build_result_block(callback);

    for row in rows {
        let content = match decode_message_content(&row, "content") {
            Ok(content) => content,
            Err(_) => continue,
        };
        let Some(placeholder) = variants
            .iter()
            .find(|variant| content.contains(variant.as_str()))
        else {
            continue;
        };

        let owner_type: String = match row.try_get("owner_type") {
            Ok(value) => value,
            Err(_) => continue,
        };
        let owner_id: String = match row.try_get("owner_id") {
            Ok(value) => value,
            Err(_) => continue,
        };
        let topic_id: String = match row.try_get("topic_id") {
            Ok(value) => value,
            Err(_) => continue,
        };
        let msg_id: String = match row.try_get("msg_id") {
            Ok(value) => value,
            Err(_) => continue,
        };

        let next_content = content.replace(placeholder.as_str(), &block);
        let key = MessageKey::new(TopicKey::new(&owner_type, &owner_id, &topic_id), &msg_id);

        match update_existing_message_content_for_pool(
            &db.pool,
            &key,
            next_content.clone(),
            None,
            false,
        )
        .await
        {
            Ok(blocks) => {
                log::info!(
                    "[PluginCallback] 已写回 {}::{} → {}/{}/{}",
                    callback.plugin_name,
                    callback.task_id,
                    owner_id,
                    topic_id,
                    msg_id
                );
                outcome.matched += 1;
                if outcome.message_id.is_none() {
                    outcome.owner_type = Some(owner_type);
                    outcome.owner_id = Some(owner_id);
                    outcome.topic_id = Some(topic_id);
                    outcome.message_id = Some(msg_id);
                    outcome.content = Some(next_content);
                    outcome.blocks = serde_json::to_value(&blocks).ok();
                }
            }
            Err(error) => {
                log::warn!(
                    "[PluginCallback] 写回消息 {}/{}/{} 失败: {error}",
                    owner_id,
                    topic_id,
                    msg_id
                );
            }
        }
    }

    if outcome.matched == 0 {
        log::info!(
            "[PluginCallback] {}::{} 未找到占位符，回调只留在通知里。",
            callback.plugin_name,
            callback.task_id
        );
    }

    let _ = app.emit(PLUGIN_CALLBACK_EVENT, &outcome);
    outcome
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extracts_local_callback_notification() {
        let payload = json!({
            "type": "plugin_callback_notification",
            "data": {
                "pluginName": "Wan2.1VideoGen",
                "taskId": "abc-123",
                "status": "Succeed",
                "message": "视频已生成"
            }
        });
        let callback = extract_plugin_callback(&payload).expect("应识别为回调");
        assert_eq!(callback.plugin_name, "Wan2.1VideoGen");
        assert_eq!(callback.task_id, "abc-123");
        assert!(callback.success);
        assert_eq!(callback.body, "视频已生成");
    }

    #[test]
    fn extracts_distributed_callback_with_request_id() {
        let payload = json!({
            "type": "plugin_callback_notification",
            "data": {
                "callbackData": {
                    "PLUGIN_NAME_FOR_CALLBACK": "SunoMusicGen",
                    "requestId": "req-9",
                    "status": "Failed",
                    "result": { "message": "积分不足" }
                }
            }
        });
        let callback = extract_plugin_callback(&payload).expect("应识别为回调");
        assert_eq!(callback.task_id, "req-9");
        assert!(!callback.success);
        assert_eq!(callback.body, "积分不足");
    }

    #[test]
    fn ignores_plain_tool_log_without_task_id() {
        let payload = json!({
            "type": "vcp_log",
            "data": { "tool_name": "WebSearch", "status": "success", "content": "结果" }
        });
        assert!(extract_plugin_callback(&payload).is_none());
    }

    #[test]
    fn ignores_tool_log_even_with_request_id() {
        let payload = json!({
            "type": "vcp_log",
            "data": { "tool_name": "MimoDubbing", "request_id": "req-1", "status": "Running" }
        });
        assert!(extract_plugin_callback(&payload).is_none());
    }

    #[test]
    fn ignores_agent_message_callback() {
        let payload = json!({
            "type": "plugin_callback_notification",
            "data": { "pluginName": "AgentMessage", "taskId": "abc", "status": "Succeed" }
        });
        assert!(extract_plugin_callback(&payload).is_none());
    }

    #[test]
    fn placeholder_variants_cover_brace_depths() {
        let callback = PluginCallback {
            plugin_name: "Demo".into(),
            task_id: "t1".into(),
            success: true,
            body: "ok".into(),
        };
        let variants = placeholder_variants(&callback);
        assert_eq!(variants[0], "{{VCP_ASYNC_RESULT::Demo::t1}}");
        assert_eq!(variants[1], "{{{VCP_ASYNC_RESULT::Demo::t1}}}");
        assert_eq!(variants[2], "{{{{VCP_ASYNC_RESULT::Demo::t1}}}}");
    }

    #[test]
    fn result_block_stays_parseable_as_tool_result() {
        let callback = PluginCallback {
            plugin_name: "Demo".into(),
            task_id: "t1".into(),
            success: false,
            body: "第一行\n第二行".into(),
        };
        let block = build_result_block(&callback);
        assert!(block.starts_with("[[VCP调用结果信息汇总:"));
        assert!(block.ends_with("VCP调用结果结束]]"));
        assert!(block.contains("- 工具名称: Demo（异步回调）"));
        assert!(block.contains("- 执行状态: ❌ 失败"));
    }
}
