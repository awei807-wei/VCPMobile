//! 任务调度中心（VCP Task Assistant）：远程调度 VCPToolBox 的 Agent 自动任务。
//!
//! 上游契约：`/admin_api/task-assistant/*` 与 `/admin_api/agent-assistant/delegations/*`。
//! 详见 `plan/vcpmobile-more-tools-research/02-任务调度中心-上游契约与移植方案.md`。

pub mod task_service;
