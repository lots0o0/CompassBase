//! CompassBase MCP Server 实现
//! 使用 rmcp 宏驱动模式注册 8 个工具（6 核心 + 2 插件）

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use rmcp::handler::server::wrapper::Json;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::tool;
use rmcp::tool_router;

use compassbase_core::check::{CheckEngine, RuleParser};
use compassbase_core::config::CompassRc;
use compassbase_core::query;
use compassbase_plugin::PluginManager;

use crate::error::{core_error_to_mcp, plugin_error_to_mcp};
use crate::tools::*;

/// CompassBase MCP Server
///
/// 持有项目根目录，通过 rmcp 宏驱动模式暴露 8 个工具：
/// - compassbase_check: 规则冲突检测
/// - compassbase_status: 上下文状态查询
/// - compassbase_backup: 快照创建/列表
/// - compassbase_sync: 规则同步到 Agent
/// - compassbase_list_rules: 列出规则
/// - compassbase_get_rule: 获取单条规则详情
/// - compassbase_plugin_list: 列出插件及状态
/// - compassbase_plugin_call: 调用插件工具
#[derive(Clone)]
pub struct CompassBaseServer {
    /// 项目根目录（CompassBase/ 的父目录）
    pub project_dir: PathBuf,
    /// 插件管理器（Arc<Mutex> 以支持 Clone 用于 SSE 模式）
    pub plugin_manager: Arc<Mutex<PluginManager>>,
}

#[tool_router(server_handler)]
impl CompassBaseServer {
    /// 解析 project_dir 参数，默认使用 server 启动时设定的目录
    fn resolve_project_dir(&self, project_dir: Option<&str>) -> PathBuf {
        match project_dir {
            Some(dir) => PathBuf::from(dir),
            None => self.project_dir.clone(),
        }
    }

    #[tool(
        name = "compassbase_check",
        description = "Run rule conflict detection for a CompassBase project"
    )]
    async fn compassbase_check(
        &self,
        Parameters(params): Parameters<CheckParams>,
    ) -> Result<Json<compassbase_core::check::CheckOutput>, rmcp::ErrorData> {
        let project_dir = self.resolve_project_dir(params.project_dir.as_deref());
        let compassbase_dir = project_dir.join("CompassBase");

        let config = CompassRc::load_from_dir(&compassbase_dir).map_err(core_error_to_mcp)?;
        let rule_set = RuleParser::parse_dir(&compassbase_dir).map_err(core_error_to_mcp)?;

        let engine = CheckEngine::with_builtin_rules();
        let output = engine.check(
            &rule_set,
            &config.project.name,
            &project_dir.to_string_lossy(),
        );

        Ok(Json(output))
    }

    #[tool(
        name = "compassbase_status",
        description = "Get context status and health for a CompassBase project"
    )]
    async fn compassbase_status(
        &self,
        Parameters(params): Parameters<StatusParams>,
    ) -> Result<Json<compassbase_core::status::StatusOutput>, rmcp::ErrorData> {
        let project_dir = self.resolve_project_dir(params.project_dir.as_deref());
        let compassbase_dir = project_dir.join("CompassBase");

        let config = CompassRc::load_from_dir(&compassbase_dir).map_err(core_error_to_mcp)?;
        let rule_set = RuleParser::parse_dir(&compassbase_dir).map_err(core_error_to_mcp)?;

        let output = compassbase_core::status::compute_status(&config, &rule_set, &project_dir)
            .map_err(core_error_to_mcp)?;

        Ok(Json(output))
    }

    #[tool(
        name = "compassbase_backup",
        description = "Create a snapshot or list snapshots for a CompassBase project"
    )]
    async fn compassbase_backup(
        &self,
        Parameters(params): Parameters<BackupParams>,
    ) -> Result<Json<BackupOutput>, rmcp::ErrorData> {
        let project_dir = self.resolve_project_dir(params.project_dir.as_deref());
        let compassbase_dir = project_dir.join("CompassBase");

        let config = CompassRc::load_from_dir(&compassbase_dir).map_err(core_error_to_mcp)?;

        let action = params.action.as_deref().unwrap_or("create");

        match action {
            "list" => {
                let snapshots = compassbase_core::backup::list_snapshots(&config, &project_dir)
                    .map_err(core_error_to_mcp)?;
                let list_output = BackupListOutput {
                    version: compassbase_core::OUTPUT_VERSION.to_string(),
                    snapshots,
                };
                let value = serde_json::to_value(&list_output).map_err(|e| {
                    rmcp::ErrorData::internal_error(format!("Serialization error: {}", e), None)
                })?;
                Ok(Json(BackupOutput {
                    action: "list".to_string(),
                    result: value,
                }))
            }
            _ => {
                // "create" or default
                let force = params.force.unwrap_or(false);
                let sections = compassbase_core::backup::SnapshotSections {
                    current_task: compassbase_core::backup::CurrentTask {
                        description: "MCP tool triggered backup".to_string(),
                        progress: None,
                    },
                    completed_work: vec![],
                    key_constraints: vec![],
                    decisions: vec![],
                    current_state: compassbase_core::backup::CurrentState {
                        phase: "unknown".to_string(),
                        blocked_by: vec![],
                        active_rules: None,
                        context_usage_percent: None,
                    },
                    next_actions: vec![],
                };
                let output = compassbase_core::backup::create_backup(
                    &config,
                    &project_dir,
                    sections,
                    force,
                    compassbase_core::backup::TriggerType::Manual,
                )
                .map_err(core_error_to_mcp)?;
                let value = serde_json::to_value(&output).map_err(|e| {
                    rmcp::ErrorData::internal_error(format!("Serialization error: {}", e), None)
                })?;
                Ok(Json(BackupOutput {
                    action: "create".to_string(),
                    result: value,
                }))
            }
        }
    }

    #[tool(
        name = "compassbase_sync",
        description = "Sync CompassBase rules to a target agent"
    )]
    async fn compassbase_sync(
        &self,
        Parameters(params): Parameters<SyncParams>,
    ) -> Result<Json<compassbase_core::sync::SyncOutput>, rmcp::ErrorData> {
        let project_dir = self.resolve_project_dir(params.project_dir.as_deref());
        let compassbase_dir = project_dir.join("CompassBase");

        let config = CompassRc::load_from_dir(&compassbase_dir).map_err(core_error_to_mcp)?;
        let rule_set = RuleParser::parse_dir(&compassbase_dir).map_err(core_error_to_mcp)?;

        let dry_run = params.dry_run.unwrap_or(false);
        let output = compassbase_core::sync::sync_rules(
            &config,
            &rule_set,
            &project_dir,
            &params.agent,
            dry_run,
        )
        .map_err(core_error_to_mcp)?;

        Ok(Json(output))
    }

    #[tool(
        name = "compassbase_list_rules",
        description = "List all rules in a CompassBase project, optionally filtered by zone"
    )]
    async fn compassbase_list_rules(
        &self,
        Parameters(params): Parameters<ListRulesParams>,
    ) -> Result<Json<ListRulesOutput>, rmcp::ErrorData> {
        let project_dir = self.resolve_project_dir(params.project_dir.as_deref());
        let compassbase_dir = project_dir.join("CompassBase");

        let _config = CompassRc::load_from_dir(&compassbase_dir).map_err(core_error_to_mcp)?;
        let rule_set = RuleParser::parse_dir(&compassbase_dir).map_err(core_error_to_mcp)?;

        let zone = params
            .zone
            .as_deref()
            .and_then(compassbase_core::frontmatter::Zone::from_str_unchecked);

        let rules = query::list_rules(&rule_set, zone);
        Ok(Json(ListRulesOutput { rules }))
    }

    #[tool(
        name = "compassbase_get_rule",
        description = "Get a single rule by ID with full details"
    )]
    async fn compassbase_get_rule(
        &self,
        Parameters(params): Parameters<GetRuleParams>,
    ) -> Result<Json<query::RuleDetail>, rmcp::ErrorData> {
        let project_dir = self.resolve_project_dir(params.project_dir.as_deref());
        let compassbase_dir = project_dir.join("CompassBase");

        let _config = CompassRc::load_from_dir(&compassbase_dir).map_err(core_error_to_mcp)?;
        let rule_set = RuleParser::parse_dir(&compassbase_dir).map_err(core_error_to_mcp)?;

        let detail = query::get_rule(&rule_set, &params.rule_id).map_err(core_error_to_mcp)?;

        Ok(Json(detail))
    }

    #[tool(
        name = "compassbase_plugin_list",
        description = "List all plugins and their states"
    )]
    async fn compassbase_plugin_list(
        &self,
        Parameters(_params): Parameters<PluginListParams>,
    ) -> Result<Json<PluginListOutput>, rmcp::ErrorData> {
        let manager = self.plugin_manager.lock().map_err(|e| {
            rmcp::ErrorData::internal_error(format!("Plugin manager lock error: {}", e), None)
        })?;
        let plugins = manager.list();
        Ok(Json(PluginListOutput { plugins }))
    }

    #[tool(
        name = "compassbase_plugin_call",
        description = "Call a plugin-provided tool"
    )]
    async fn compassbase_plugin_call(
        &self,
        Parameters(params): Parameters<PluginCallParams>,
    ) -> Result<Json<PluginCallOutput>, rmcp::ErrorData> {
        let mut manager = self.plugin_manager.lock().map_err(|e| {
            rmcp::ErrorData::internal_error(format!("Plugin manager lock error: {}", e), None)
        })?;

        let tool_params = params.params.unwrap_or(serde_json::Value::Null);
        let result = manager
            .call_tool(&params.plugin_name, &params.tool_name, tool_params)
            .map_err(plugin_error_to_mcp)?;

        Ok(Json(PluginCallOutput {
            success: true,
            result,
        }))
    }

    #[tool(
        name = "compassbase_audit",
        description = "Query audit log for a CompassBase project"
    )]
    async fn compassbase_audit(
        &self,
        Parameters(params): Parameters<AuditParams>,
    ) -> Result<Json<AuditOutput>, rmcp::ErrorData> {
        let project_dir = self.resolve_project_dir(params.project_dir.as_deref());

        let filters = compassbase_core::audit::AuditFilters {
            event_type: params
                .event_type
                .as_deref()
                .and_then(compassbase_core::audit::AuditEventType::from_str_unchecked),
            since: params.since,
            limit: params.limit,
        };

        let entries = compassbase_core::audit::query_audit(&project_dir, &filters)
            .map_err(core_error_to_mcp)?;

        Ok(Json(AuditOutput { entries }))
    }

    #[tool(
        name = "compassbase_statusline_ingest",
        description = "Process statusLine data for a session, checking thresholds and triggering backup/compact as needed"
    )]
    async fn compassbase_statusline_ingest(
        &self,
        Parameters(params): Parameters<StatuslineIngestParams>,
    ) -> Result<Json<StatuslineIngestOutput>, rmcp::ErrorData> {
        let project_dir = self.resolve_project_dir(params.project_dir.as_deref());
        let compassbase_dir = project_dir.join("CompassBase");

        let config = CompassRc::load_from_dir(&compassbase_dir).map_err(core_error_to_mcp)?;

        let context_dir = project_dir.join("CompassBase").join("context");
        let cache_file = context_dir.join(format!("statusline-cache-{}.json", params.session_id));

        if !cache_file.exists() {
            return Ok(Json(StatuslineIngestOutput {
                status: "no_cache".to_string(),
                session_id: params.session_id,
                used_percentage: None,
                total_input_tokens: None,
                backup_triggered: None,
                compact_triggered: None,
            }));
        }

        let cache_content = std::fs::read_to_string(&cache_file).map_err(|e| {
            rmcp::ErrorData::internal_error(format!("Failed to read cache: {}", e), None)
        })?;
        let cache_json: serde_json::Value = serde_json::from_str(&cache_content).map_err(|e| {
            rmcp::ErrorData::internal_error(format!("Failed to parse cache: {}", e), None)
        })?;

        let cw = cache_json.get("context_window");
        let used_percentage = cw
            .and_then(|v| v.get("used_percentage"))
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        let total_input_tokens: u64 = cw
            .and_then(|v| v.get("total_input_tokens"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let context_window_size: u64 = cw
            .and_then(|v| v.get("context_window_size"))
            .and_then(|v| v.as_u64())
            .unwrap_or(200_000);

        // Check backup threshold
        let backup_threshold_value: u64 = match config.status.statusline.backup_trigger_mode {
            compassbase_core::config::TriggerMode::Percentage => {
                (context_window_size as f64 * config.status.statusline.backup_threshold) as u64
            }
            compassbase_core::config::TriggerMode::Absolute => {
                config.status.statusline.backup_threshold_tokens
            }
        };

        let backup_marker_file = context_dir.join(format!(".backup-marker-{}", params.session_id));
        let mut backup_triggered = false;

        if total_input_tokens >= backup_threshold_value && !backup_marker_file.exists() {
            let sections = compassbase_core::backup::SnapshotSections {
                current_task: compassbase_core::backup::CurrentTask {
                    description: format!("Pre-compact 备份 (context {:.1}%)", used_percentage),
                    progress: Some(compassbase_core::backup::Progress::InProgress),
                },
                completed_work: vec![],
                key_constraints: vec![],
                decisions: vec![],
                current_state: compassbase_core::backup::CurrentState {
                    phase: "pre-compact".to_string(),
                    blocked_by: vec![],
                    active_rules: None,
                    context_usage_percent: Some(used_percentage),
                },
                next_actions: vec![],
            };

            if let Ok(output) = compassbase_core::backup::create_backup(
                &config,
                &project_dir,
                sections,
                false,
                compassbase_core::backup::TriggerType::PreCompact,
            ) {
                let _ = std::fs::write(&backup_marker_file, output.snapshot.id.clone());
                backup_triggered = true;
            }
        }

        // Check compact threshold
        let mut compact_triggered = false;
        if config.status.statusline.auto_compact {
            let compact_threshold_value: u64 = match config.status.statusline.compact_trigger_mode {
                compassbase_core::config::TriggerMode::Percentage => {
                    (context_window_size as f64 * config.status.statusline.compact_threshold) as u64
                }
                compassbase_core::config::TriggerMode::Absolute => {
                    config.status.statusline.compact_threshold_tokens
                }
            };

            let compact_marker_file =
                context_dir.join(format!(".compact-marker-{}", params.session_id));
            if total_input_tokens >= compact_threshold_value && !compact_marker_file.exists() {
                compact_triggered = true;
                let _ = std::fs::write(&compact_marker_file, format!("{}", total_input_tokens));
            }
        }

        Ok(Json(StatuslineIngestOutput {
            status: "ingested".to_string(),
            session_id: params.session_id,
            used_percentage: Some(used_percentage),
            total_input_tokens: Some(total_input_tokens),
            backup_triggered: Some(backup_triggered),
            compact_triggered: Some(compact_triggered),
        }))
    }

    #[tool(
        name = "compassbase_check_compact",
        description = "Check if context compaction is recommended based on current usage thresholds"
    )]
    async fn compassbase_check_compact(
        &self,
        Parameters(params): Parameters<CheckCompactParams>,
    ) -> Result<Json<CheckCompactOutput>, rmcp::ErrorData> {
        let project_dir = self.resolve_project_dir(params.project_dir.as_deref());
        let compassbase_dir = project_dir.join("CompassBase");

        let config = CompassRc::load_from_dir(&compassbase_dir).map_err(core_error_to_mcp)?;

        // Read latest statusline cache
        let context_cache = compassbase_core::status::read_statusline_cache(&project_dir);

        let (current_usage, compact_threshold, compact_recommended) =
            if let Some(cache) = context_cache {
                if let Some(real) = compassbase_core::status::parse_statusline_data(&cache) {
                    let compact_threshold_value: u64 =
                        match config.status.statusline.compact_trigger_mode {
                            compassbase_core::config::TriggerMode::Percentage => {
                                (real.context_window_size as f64
                                    * config.status.statusline.compact_threshold)
                                    as u64
                            }
                            compassbase_core::config::TriggerMode::Absolute => {
                                config.status.statusline.compact_threshold_tokens
                            }
                        };
                    (
                        Some(real.total_input_tokens),
                        compact_threshold_value,
                        real.total_input_tokens >= compact_threshold_value,
                    )
                } else {
                    (None, 0u64, false)
                }
            } else {
                (None, 0u64, false)
            };

        Ok(Json(CheckCompactOutput {
            compact_recommended,
            compact_threshold,
            current_usage,
            trigger_mode: config
                .status
                .statusline
                .compact_trigger_mode
                .as_str()
                .to_string(),
            auto_compact: config.status.statusline.auto_compact,
        }))
    }
}

/// 启动 MCP Server（stdio 模式）
///
/// 此函数创建 tokio runtime 并阻塞运行 MCP Server。
/// 用于 CLI 的 `serve` 子命令。
pub fn run_stdio_server(project_dir: PathBuf) -> anyhow::Result<()> {
    let rt = tokio::runtime::Runtime::new()?;

    // 尝试加载插件管理器（如果项目已初始化）
    let plugin_manager = {
        let compassbase_dir = project_dir.join("CompassBase");
        match CompassRc::load_from_dir(&compassbase_dir) {
            Ok(config) => {
                match PluginManager::new(&project_dir, &config) {
                    Ok(manager) => {
                        tracing::info!("Plugin manager initialized");
                        manager
                    }
                    Err(e) => {
                        tracing::warn!(
                            "Plugin manager initialization failed (plugins disabled): {}",
                            e
                        );
                        // 创建空的 PluginManager
                        let empty_config = CompassRc::default_for_project("unknown");
                        PluginManager::new(&project_dir, &empty_config)?
                    }
                }
            }
            Err(_) => {
                // 项目未初始化，创建空管理器
                tracing::info!("Project not initialized, plugin manager running empty");
                let empty_config = CompassRc::default_for_project("unknown");
                PluginManager::new(&project_dir, &empty_config)?
            }
        }
    };

    rt.block_on(async {
        let server = CompassBaseServer {
            project_dir,
            plugin_manager: Arc::new(Mutex::new(plugin_manager)),
        };
        let transport = rmcp::transport::io::stdio();

        tracing::info!("CompassBase MCP Server starting (stdio mode)");

        let running = rmcp::service::serve_server(server, transport)
            .await
            .map_err(|e| anyhow::anyhow!("MCP server error: {}", e))?;

        // 持有 RunningService 直到客户端断开连接
        // rmcp 2.2: drop RunningService 会触发 DropGuard 取消服务循环
        running
            .waiting()
            .await
            .map_err(|e| anyhow::anyhow!("MCP server exited: {}", e))?;

        Ok(())
    })
}

/// 启动 MCP Server（SSE / Streamable HTTP 模式）
///
/// 此函数创建 tokio runtime 并阻塞运行 MCP Server，监听指定端口。
/// 使用 rmcp 的 StreamableHttpService + axum 提供 HTTP 传输。
/// 用于 CLI 的 `serve --transport sse --port 3000` 子命令。
pub fn run_sse_server(project_dir: PathBuf, port: u16) -> anyhow::Result<()> {
    let rt = tokio::runtime::Runtime::new()?;

    // 尝试加载插件管理器（如果项目已初始化）
    let plugin_manager = {
        let compassbase_dir = project_dir.join("CompassBase");
        match CompassRc::load_from_dir(&compassbase_dir) {
            Ok(config) => match PluginManager::new(&project_dir, &config) {
                Ok(manager) => {
                    tracing::info!("Plugin manager initialized");
                    manager
                }
                Err(e) => {
                    tracing::warn!(
                        "Plugin manager initialization failed (plugins disabled): {}",
                        e
                    );
                    let empty_config = CompassRc::default_for_project("unknown");
                    PluginManager::new(&project_dir, &empty_config)?
                }
            },
            Err(_) => {
                tracing::info!("Project not initialized, plugin manager running empty");
                let empty_config = CompassRc::default_for_project("unknown");
                PluginManager::new(&project_dir, &empty_config)?
            }
        }
    };

    rt.block_on(async move {
        use rmcp::transport::streamable_http_server::{
            StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
        };

        let server = CompassBaseServer {
            project_dir,
            plugin_manager: Arc::new(Mutex::new(plugin_manager)),
        };

        let config = StreamableHttpServerConfig::default().with_stateful_mode(true);

        let service = StreamableHttpService::new(
            move || Ok(server.clone()),
            std::sync::Arc::new(LocalSessionManager::default()),
            config,
        );

        let app = axum::Router::new().nest_service("/mcp", service);

        let listener = tokio::net::TcpListener::bind(format!("127.0.0.1:{}", port))
            .await
            .map_err(|e| anyhow::anyhow!("Failed to bind port {}: {}", port, e))?;

        tracing::info!(
            "CompassBase MCP Server starting (SSE/HTTP mode on port {})",
            port
        );
        eprintln!(
            "🚀 CompassBase MCP Server listening on http://127.0.0.1:{}/mcp",
            port
        );

        axum::serve(listener, app)
            .await
            .map_err(|e| anyhow::anyhow!("MCP server error: {}", e))?;

        Ok(())
    })
}
