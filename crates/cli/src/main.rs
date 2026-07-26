//! CompassBase CLI 入口

use clap::{Parser, Subcommand};
use std::path::{Path, PathBuf};

use compassbase_core::{
    audit, backup, check, check::RuleParser, config, config::CompassRc, frontmatter::Zone, init,
    query, status, sync,
};

#[derive(Parser)]
#[command(name = "compassbase")]
#[command(version = "0.0.2-dev")]
#[command(about = "CompassBase — AI Agent Runtime Governance Infrastructure")]
#[command(long_about = "CompassBase 提供规则治理、冲突检测、上下文监控与备份恢复能力")]
struct Cli {
    /// 项目根目录（默认为当前目录）
    #[arg(long, global = true, default_value = ".")]
    project_dir: PathBuf,

    /// 输出为 JSON 格式
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// 初始化 CompassBase 项目
    Init {
        /// 项目名称
        #[arg(long, default_value = "my-project")]
        name: String,
    },

    /// 检查规则冲突
    Check {
        /// 仅检测指定分区
        #[arg(long)]
        zone: Option<String>,

        /// CI 模式（按退出码返回）
        #[arg(long)]
        ci: bool,

        /// 仅检测指定冲突类型
        #[arg(long)]
        r#type: Option<String>,
    },

    /// 查看上下文状态
    Status {
        /// 输出为 JSON
        #[arg(long)]
        json_output: bool,

        /// 输出格式（normal 或 wide）
        #[arg(long, default_value = "normal")]
        format: String,

        /// 持续监控模式（每 N 秒刷新）
        #[arg(long)]
        watch: bool,

        /// Watch 模式刷新间隔（秒）
        #[arg(long, default_value_t = 2)]
        interval: u64,
    },

    /// 手动备份当前会话
    Backup {
        /// 跳过阈值检查
        #[arg(long)]
        force: bool,

        /// 列出历史备份
        #[arg(long)]
        list: bool,
    },

    /// 同步规则到 Agent
    Sync {
        /// 目标 Agent
        #[arg(long)]
        agent: String,

        /// 预览模式（不写入文件）
        #[arg(long)]
        dry_run: bool,
    },

    /// 启动 MCP Server
    Serve {
        /// 传输模式（stdio 或 sse）
        #[arg(long, default_value = "stdio")]
        transport: String,

        /// SSE 模式监听端口
        #[arg(long, default_value_t = 3000)]
        port: u16,
    },

    /// 配置管理
    Config {
        #[command(subcommand)]
        action: ConfigAction,
    },

    /// 插件管理
    Plugin {
        #[command(subcommand)]
        action: PluginAction,
    },

    /// 查看审计记录
    Audit {
        /// 限制返回条数
        #[arg(long, default_value = "20")]
        limit: usize,

        /// 过滤事件类型
        #[arg(long)]
        r#type: Option<String>,

        /// 起始日期（如 2026-07-01）
        #[arg(long)]
        since: Option<String>,
    },

    /// 列出规则（可按分区过滤）
    ListRules {
        /// 仅列出指定分区
        #[arg(long)]
        zone: Option<String>,
    },

    /// 策略打包与分发
    Policy {
        #[command(subcommand)]
        action: PolicyAction,
    },

    /// 处理 statusLine 数据（内部使用）
    StatuslineIngest {
        /// 会话 ID
        #[arg(long)]
        session_id: String,

        /// 项目根目录
        #[arg(long)]
        project_dir: Option<PathBuf>,
    },
}

#[derive(Subcommand)]
enum ConfigAction {
    /// 读取配置项
    Get {
        /// 配置键（如 project.name）
        key: String,
    },

    /// 设置配置项
    Set {
        /// 配置键
        key: String,
        /// 配置值
        value: String,
    },

    /// 查看全部配置
    Show,
}

#[derive(Subcommand)]
enum PluginAction {
    /// 列出所有插件及状态
    List,

    /// 启用指定插件
    Enable {
        /// 插件名称（kebab-case）
        name: String,
    },

    /// 禁用指定插件
    Disable {
        /// 插件名称
        name: String,
    },

    /// 检查插件健康状态
    Health {
        /// 指定插件名称（可选，默认检查所有）
        #[arg(long)]
        name: Option<String>,
    },

    /// 查看插件详细信息
    Info {
        /// 插件名称
        name: String,
    },
}

#[derive(Subcommand)]
enum PolicyAction {
    /// 打包规则为策略包
    Bundle {
        /// 仅打包指定分区（逗号分隔，如 identity,constraints）
        #[arg(long)]
        zones: Option<String>,

        /// 输出文件路径（默认为 policy-bundle.json）
        #[arg(long, default_value = "policy-bundle.json")]
        output: String,
    },

    /// 导入策略包
    Apply {
        /// 策略包文件路径
        bundle_file: String,

        /// 强制覆盖已有文件
        #[arg(long)]
        force: bool,
    },

    /// 对比策略包与当前项目差异
    Diff {
        /// 策略包文件路径
        bundle_file: String,
    },
}

fn main() {
    // 初始化日志 — 必须输出到 stderr，避免污染 MCP stdio 协议的 stdout 通道
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::from_default_env()
                .add_directive("compassbase=info".parse().unwrap()),
        )
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();

    if let Err(e) = run(cli) {
        eprintln!("Error: {}", e);
        std::process::exit(1);
    }
}

fn run(cli: Cli) -> anyhow::Result<()> {
    match cli.command {
        Commands::Init { name } => cmd_init(&cli.project_dir, &name, cli.json),
        Commands::Check { zone, ci, r#type } => {
            cmd_check(&cli.project_dir, zone, ci, r#type, cli.json)
        }
        Commands::Status {
            json_output,
            format,
            watch,
            interval,
        } => cmd_status(
            &cli.project_dir,
            cli.json || json_output,
            &format,
            watch,
            interval,
        ),
        Commands::Backup { force, list } => cmd_backup(&cli.project_dir, force, list, cli.json),
        Commands::Sync { agent, dry_run } => cmd_sync(&cli.project_dir, &agent, dry_run, cli.json),
        Commands::Serve { transport, port } => cmd_serve(&cli.project_dir, &transport, port),
        Commands::Config { action } => cmd_config(&cli.project_dir, action, cli.json),
        Commands::Plugin { action } => cmd_plugin(&cli.project_dir, action, cli.json),
        Commands::Audit {
            limit,
            r#type,
            since,
        } => cmd_audit(&cli.project_dir, limit, r#type, since, cli.json),
        Commands::ListRules { zone } => cmd_list_rules(&cli.project_dir, zone, cli.json),
        Commands::Policy { action } => cmd_policy(&cli.project_dir, action, cli.json),
        Commands::StatuslineIngest {
            session_id,
            project_dir,
        } => cmd_statusline_ingest(&cli.project_dir, session_id, project_dir, cli.json),
    }
}

fn cmd_init(project_dir: &Path, name: &str, json: bool) -> anyhow::Result<()> {
    let output = init::init_project(project_dir, name)?;

    if json {
        println!("{}", serde_json::to_string_pretty(&output)?);
    } else {
        println!("✅ CompassBase 项目 '{}' 初始化成功", output.project.name);
        println!();
        println!("创建的分区：");
        for zone in &output.project.zones {
            let files = if zone.files.is_empty() {
                "（空）".to_string()
            } else {
                zone.files.join(", ")
            };
            println!("  {}/ — {}", zone.path, files);
        }
        println!();
        println!("配置文件：{}", output.project.config_path);
        if output.project.gitignore_updated {
            println!("已更新 .gitignore");
        }
        if !output.project.mcp_configs.is_empty() {
            println!();
            println!("MCP 适配器配置：");
            for config in &output.project.mcp_configs {
                println!("  {}", config);
            }
        }
    }

    Ok(())
}

fn cmd_check(
    project_dir: &Path,
    zone: Option<String>,
    ci: bool,
    check_type: Option<String>,
    json: bool,
) -> anyhow::Result<()> {
    let compassbase_dir = project_dir.join("CompassBase");
    let config = CompassRc::load_from_dir(&compassbase_dir)?;

    // 解析规则文件
    let rule_set = RuleParser::parse_dir(&compassbase_dir)?;

    // 执行检查
    let engine = check::CheckEngine::with_builtin_rules();
    let mut output = engine.check(
        &rule_set,
        &config.project.name,
        &project_dir.to_string_lossy(),
    );

    // 8. statusline 配置互斥校验
    let statusline_errors = config::validate_statusline_config(&config.status.statusline);
    for err in &statusline_errors {
        output.results.push(check::CheckResult {
            rule_id: "statusline-config".to_string(),
            severity: check::Severity::Error,
            check_type: check::CheckType::ReferenceCompleteness,
            message: err.clone(),
            sources: None,
            suggestion: Some(
                "设置对应的 threshold_tokens 值，或将 trigger_mode 改为 percentage".to_string(),
            ),
        });
    }

    // 应用 --zone 过滤：仅保留涉及指定分区的结果
    if let Some(ref zone_filter) = zone {
        output.results.retain(|r| {
            // 检查 sources 中是否包含目标分区
            if let Some(sources) = &r.sources {
                if sources.iter().any(|s| s.zone == *zone_filter) {
                    return true;
                }
            }
            // 检查 rule_id 对应的规则是否属于目标分区
            if let Some(rule) = rule_set.get_by_id(&r.rule_id) {
                return rule.zone.as_dir() == zone_filter.as_str();
            }
            false
        });
    }

    // 应用 --type 过滤：仅保留指定检查类型的结果
    if let Some(ref type_filter) = check_type {
        output
            .results
            .retain(|r| r.check_type.as_str() == type_filter.as_str());
    }

    // 重新计算 summary
    output.summary.errors = output
        .results
        .iter()
        .filter(|r| r.severity == check::Severity::Error)
        .count();
    output.summary.warnings = output
        .results
        .iter()
        .filter(|r| r.severity == check::Severity::Warning)
        .count();
    output.summary.info = output
        .results
        .iter()
        .filter(|r| r.severity == check::Severity::Info)
        .count();

    if json {
        println!("{}", serde_json::to_string_pretty(&output)?);
    } else {
        if output.results.is_empty() {
            println!("✅ 所有规则检查通过，无冲突");
        } else {
            println!("🔍 规则检查结果：");
            println!();
            println!("  总规则数: {}", output.summary.total_rules);
            println!("  ❌ 错误:   {}", output.summary.errors);
            println!("  ⚠️  警告:   {}", output.summary.warnings);
            println!("  ℹ️  信息:   {}", output.summary.info);
            println!();

            for result in &output.results {
                let icon = match result.severity {
                    check::Severity::Error => "❌",
                    check::Severity::Warning => "⚠️ ",
                    check::Severity::Info => "ℹ️ ",
                };
                println!(
                    "{} [{}] {}",
                    icon,
                    result.check_type.as_str(),
                    result.message
                );
                if let Some(sources) = &result.sources {
                    for source in sources {
                        println!("     └─ {}: {}", source.zone, source.file);
                    }
                }
                if let Some(suggestion) = &result.suggestion {
                    println!("     建议: {}", suggestion);
                }
            }
        }

        if let Some(duration) = output.duration_ms {
            println!();
            println!("检查耗时: {}ms", duration);
        }
    }

    // 记录审计
    let audit_entry = audit::create_entry(
        audit::AuditEventType::CheckRun,
        "system",
        &config.project.name,
        serde_json::json!({
            "errors": output.summary.errors,
            "warnings": output.summary.warnings,
            "info": output.summary.info,
            "total_rules": output.summary.total_rules,
        }),
    );
    if let Err(e) = audit::record_audit(project_dir, audit_entry) {
        tracing::warn!("Failed to record audit entry: {}", e);
    }

    // CI 模式退出码
    if ci {
        if output.summary.errors > 0 {
            std::process::exit(2);
        } else if output.summary.warnings > 0 {
            std::process::exit(1);
        }
    }

    Ok(())
}

fn cmd_status(
    project_dir: &Path,
    json: bool,
    format: &str,
    watch: bool,
    interval: u64,
) -> anyhow::Result<()> {
    if watch {
        return cmd_status_watch(project_dir, interval, format);
    }

    let compassbase_dir = project_dir.join("CompassBase");
    let config = CompassRc::load_from_dir(&compassbase_dir)?;

    // 解析规则文件
    let rule_set = RuleParser::parse_dir(&compassbase_dir)?;

    // 计算状态
    let output = status::compute_status(&config, &rule_set, project_dir)?;

    if json {
        println!("{}", serde_json::to_string_pretty(&output)?);
    } else if format == "wide" {
        print_status_wide(&output);
    } else {
        // 状态栏
        if let Some(statusline) = &output.statusline {
            println!("{}", statusline);
        }
        println!();

        // 上下文状态
        println!("📊 上下文状态：");
        if let Some(ref rc) = output.context.real_context {
            // 真实上下文数据（来自 statusLine）
            let model_name = rc.model_display_name.as_deref().unwrap_or("Unknown");
            println!(
                "  估算策略: {} (real-time)",
                output.context.estimation_strategy
            );
            println!("  模型: [{}] {} 窗口", model_name, rc.context_window_size);
            println!(
                "  使用率: {:.1}% ({} / {} tokens)",
                output.context.usage_percent,
                (rc.total_input_tokens + rc.total_output_tokens),
                rc.context_window_size
            );
            println!("  阈值级别: {}", output.context.threshold_level.as_str());
            // 阈值信息
            let sl = &config.status.statusline;
            let backup_display = match sl.backup_trigger_mode {
                config::TriggerMode::Percentage => {
                    format!("{:.0}% (percentage)", sl.backup_threshold * 100.0)
                }
                config::TriggerMode::Absolute => {
                    format!("{} tokens (absolute)", sl.backup_threshold_tokens)
                }
            };
            let compact_display = match sl.compact_trigger_mode {
                config::TriggerMode::Percentage => {
                    format!("{:.0}% (percentage)", sl.compact_threshold * 100.0)
                }
                config::TriggerMode::Absolute => {
                    format!("{} tokens (absolute)", sl.compact_threshold_tokens)
                }
            };
            println!("  备份阈值: {}", backup_display);
            println!(
                "  压缩阈值: {} · auto_compact: {}",
                compact_display,
                if sl.auto_compact { "on" } else { "off" }
            );
            if let Some(ref cu) = rc.current_usage {
                println!("  Token 明细:");
                println!("    输入: {:>8}", cu.input_tokens);
                println!("    输出: {:>8}", cu.output_tokens);
                println!("    缓存创建: {:>8}", cu.cache_creation_input_tokens);
                println!("    缓存读取: {:>8}", cu.cache_read_input_tokens);
            }
        } else {
            // 估算数据
            println!("  估算策略: {}", output.context.estimation_strategy);
            if let Some(tokens) = output.context.estimated_tokens {
                println!("  估算 Token: {}", tokens);
            }
            println!("  使用率: {:.1}%", output.context.usage_percent);
            println!("  阈值级别: {}", output.context.threshold_level.as_str());
        }
        println!();

        // 规则统计
        println!("📋 规则统计：");
        println!("  总计: {}", output.rules.total);
        println!(
            "  identity: {} | workflow: {} | constraints: {} | context: {} | domains: {}",
            output.rules.by_zone.identity,
            output.rules.by_zone.workflow,
            output.rules.by_zone.constraints,
            output.rules.by_zone.context,
            output.rules.by_zone.domains,
        );
        println!();

        // 备份状态
        if let Some(backup) = &output.backup {
            println!("💾 备份状态：");
            println!("  快照数量: {}", backup.snapshot_count);
            if let Some(last) = &backup.last_backup {
                println!("  最近备份: {}", last);
            }
            println!();
        }

        // 健康状态
        println!("🏥 健康状态: {}", output.health.status);
        for check in &output.health.checks {
            let icon = if check.passed { "✅" } else { "❌" };
            println!("  {} {}", icon, check.name);
            if let Some(msg) = &check.message {
                if !check.passed {
                    println!("     {}", msg);
                }
            }
        }
    }

    Ok(())
}

fn cmd_backup(project_dir: &Path, force: bool, list: bool, json: bool) -> anyhow::Result<()> {
    let compassbase_dir = project_dir.join("CompassBase");
    let config = CompassRc::load_from_dir(&compassbase_dir)?;

    if list {
        let snapshots = backup::list_snapshots(&config, project_dir)?;
        if json {
            println!("{}", serde_json::to_string_pretty(&snapshots)?);
        } else if snapshots.is_empty() {
            println!("📭 暂无备份快照");
        } else {
            println!("💾 备份快照列表：");
            for snap in &snapshots {
                println!("  {}", snap);
            }
        }
        return Ok(());
    }

    // 创建手动快照
    let sections = backup::SnapshotSections {
        current_task: backup::CurrentTask {
            description: "手动备份".to_string(),
            progress: None,
        },
        completed_work: vec![],
        key_constraints: vec![],
        decisions: vec![],
        current_state: backup::CurrentState {
            phase: "unknown".to_string(),
            blocked_by: vec![],
            active_rules: None,
            context_usage_percent: None,
        },
        next_actions: vec![],
    };

    let output = backup::create_backup(
        &config,
        project_dir,
        sections,
        force,
        backup::TriggerType::Manual,
    )?;

    if json {
        println!("{}", serde_json::to_string_pretty(&output)?);
    } else {
        println!("💾 快照已创建：{}", output.snapshot.id);
        println!("   路径: {}", output.snapshot.path);
        if let Some(trigger) = &output.snapshot.trigger {
            println!("   触发: {:?}", trigger);
        }
    }

    // 记录审计
    let audit_entry = audit::create_entry(
        audit::AuditEventType::BackupCreated,
        "user",
        &config.project.name,
        serde_json::json!({
            "snapshot_id": output.snapshot.id,
        }),
    );
    if let Err(e) = audit::record_audit(project_dir, audit_entry) {
        tracing::warn!("Failed to record audit entry: {}", e);
    }

    Ok(())
}

fn cmd_sync(project_dir: &Path, agent: &str, dry_run: bool, json: bool) -> anyhow::Result<()> {
    let compassbase_dir = project_dir.join("CompassBase");
    let config = CompassRc::load_from_dir(&compassbase_dir)?;

    // 解析规则文件
    let rule_set = RuleParser::parse_dir(&compassbase_dir)?;

    // 执行同步
    let output = sync::sync_rules(&config, &rule_set, project_dir, agent, dry_run)?;

    if json {
        println!("{}", serde_json::to_string_pretty(&output)?);
    } else {
        if dry_run {
            println!("🔄 [DRY RUN] 同步预览 — Agent: {}", output.agent);
        } else {
            println!("🔄 同步完成 — Agent: {}", output.agent);
        }
        println!();

        for file in &output.generated {
            let status_icon = match file.status {
                sync::FileStatus::Created => "✨",
                sync::FileStatus::Updated => "📝",
                sync::FileStatus::Unchanged => "✅",
                sync::FileStatus::Skipped => "⏭️",
            };
            println!(
                "{} {} ({})",
                status_icon,
                file.target_path,
                file.status.as_str()
            );

            if let Some(count) = file.source_rules {
                println!("   规则数: {}", count);
            }

            if let Some(skipped) = &file.skipped_rules {
                println!("   跳过的规则:");
                for s in skipped {
                    let reason = match s.reason {
                        sync::SkipReason::PrivateZone => "私有区域",
                        sync::SkipReason::AgentFilterExclude => "Agent 过滤排除",
                        sync::SkipReason::ScopeMismatch => "作用范围不匹配",
                    };
                    println!("     - {} ({})", s.rule_id, reason);
                }
            }
        }
    }

    // 记录审计
    let audit_entry = audit::create_entry(
        audit::AuditEventType::SyncExecuted,
        "user",
        &config.project.name,
        serde_json::json!({
            "agent": output.agent,
            "dry_run": output.dry_run,
            "generated_files": output.generated.len(),
        }),
    );
    if let Err(e) = audit::record_audit(project_dir, audit_entry) {
        tracing::warn!("Failed to record audit entry: {}", e);
    }

    Ok(())
}

fn cmd_status_watch(project_dir: &Path, interval: u64, format: &str) -> anyhow::Result<()> {
    loop {
        // 清屏并移动光标到左上角
        print!("\x1B[2J\x1B[1;1H");

        let compassbase_dir = project_dir.join("CompassBase");
        match CompassRc::load_from_dir(&compassbase_dir) {
            Ok(config) => {
                match RuleParser::parse_dir(&compassbase_dir) {
                    Ok(rule_set) => {
                        match status::compute_status(&config, &rule_set, project_dir) {
                            Ok(output) => {
                                if format == "wide" {
                                    print_status_wide(&output);
                                } else {
                                    // 紧凑模式（适合 watch）
                                    if let Some(statusline) = &output.statusline {
                                        println!("{}", statusline);
                                    }
                                    println!();
                                    println!(
                                        "📊 使用率: {:.1}% ({}) | 规则: {} | 健康: {}",
                                        output.context.usage_percent,
                                        output.context.threshold_level.as_str(),
                                        output.rules.total,
                                        output.health.status,
                                    );
                                }
                            }
                            Err(e) => println!("❌ 计算状态失败: {}", e),
                        }
                    }
                    Err(e) => println!("❌ 解析规则失败: {}", e),
                }
            }
            Err(e) => println!("❌ 加载配置失败: {}", e),
        }

        println!();
        println!("⏱️  每 {}s 刷新 | Ctrl+C 退出", interval);

        std::thread::sleep(std::time::Duration::from_secs(interval));
    }
}

/// 打印宽格式状态输出（含 ASCII 图表）
fn print_status_wide(output: &compassbase_core::status::StatusOutput) {
    // 状态栏
    if let Some(statusline) = &output.statusline {
        println!("{}", statusline);
    }
    println!();

    // 上下文使用率条形图
    let usage = output.context.usage_percent;
    let bar_width = 40;
    let filled = ((usage / 100.0) * bar_width as f64).round() as usize;
    let filled = filled.min(bar_width);
    let empty = bar_width - filled;

    let bar_color = match output.context.threshold_level {
        status::ThresholdLevel::Normal => "🟩",
        status::ThresholdLevel::Warn => "🟨",
        status::ThresholdLevel::Compact => "🟧",
        status::ThresholdLevel::Critical => "🟥",
    };

    println!("📊 上下文使用率：");
    println!(
        "  [{}{}] {:.1}%",
        bar_color.repeat(filled),
        "⬜".repeat(empty),
        usage
    );
    if let Some(ref rc) = output.context.real_context {
        let model_name = rc.model_display_name.as_deref().unwrap_or("Unknown");
        println!(
            "  策略: {} (real-time) | 模型: [{}] | 阈值: {}",
            output.context.estimation_strategy,
            model_name,
            output.context.threshold_level.as_str()
        );
        println!(
            "  Token: {} / {} ({:.1}%)",
            rc.total_input_tokens + rc.total_output_tokens,
            rc.context_window_size,
            output.context.usage_percent
        );
        if let Some(ref cu) = rc.current_usage {
            println!(
                "  明细: input={} output={} cache_create={} cache_read={}",
                cu.input_tokens,
                cu.output_tokens,
                cu.cache_creation_input_tokens,
                cu.cache_read_input_tokens
            );
        }
    } else {
        println!(
            "  策略: {} | 阈值: {}",
            output.context.estimation_strategy,
            output.context.threshold_level.as_str()
        );
        if let Some(tokens) = output.context.estimated_tokens {
            println!("  估算 Token: {}", tokens);
        }
        if let Some(threshold) = output.context.threshold_tokens {
            println!("  Token 窗口: {}", threshold);
        }
    }
    println!();

    // 分区分布
    println!("📋 规则分区分布：");
    let zones = [
        ("identity", output.rules.by_zone.identity),
        ("workflow", output.rules.by_zone.workflow),
        ("constraints", output.rules.by_zone.constraints),
        ("context", output.rules.by_zone.context),
        ("domains", output.rules.by_zone.domains),
    ];
    let max_count = zones.iter().map(|(_, c)| *c).max().unwrap_or(1).max(1);
    for (name, count) in &zones {
        let bar_len = if max_count > 0 {
            ((*count as f64 / max_count as f64) * 20.0).round() as usize
        } else {
            0
        };
        println!(
            "  {:12} {} ({})",
            format!("{}:", name),
            "█".repeat(bar_len),
            count
        );
    }
    println!("  {:12}   总计: {}", "", output.rules.total);
    println!();

    // 备份状态
    if let Some(backup) = &output.backup {
        println!("💾 备份：快照 {} 个", backup.snapshot_count);
        if let Some(last) = &backup.last_backup {
            println!("  最近: {}", last);
        }
        println!();
    }

    // 健康检查
    println!("🏥 健康状态: {}", output.health.status);
    for check in &output.health.checks {
        let icon = if check.passed { "✅" } else { "❌" };
        let msg = check.message.as_deref().unwrap_or("");
        println!(
            "  {} {} {}",
            icon,
            check.name,
            if check.passed { "" } else { msg }
        );
    }
}

fn cmd_serve(project_dir: &Path, transport: &str, port: u16) -> anyhow::Result<()> {
    // 按优先级解析项目目录：
    // 1. --project-dir 参数（显式传入，非默认值 "."）
    // 2. COMPASSBASE_PROJECT_DIR 环境变量
    // 3. 当前工作目录（CWD，即 clap 默认值 "."）
    let resolved_dir = if project_dir != Path::new(".") {
        // 用户显式传了 --project-dir
        project_dir.to_path_buf()
    } else if let Ok(env_dir) = std::env::var("COMPASSBASE_PROJECT_DIR") {
        let env_path = PathBuf::from(&env_dir);
        if env_path.is_dir() {
            tracing::info!("Using COMPASSBASE_PROJECT_DIR from env: {}", env_dir);
            env_path
        } else {
            tracing::warn!(
                "COMPASSBASE_PROJECT_DIR={} is not a valid directory, falling back to CWD",
                env_dir
            );
            project_dir.to_path_buf()
        }
    } else {
        project_dir.to_path_buf()
    };

    match transport {
        "sse" => {
            eprintln!(
                "🚀 CompassBase MCP Server starting (SSE/HTTP mode, port {})...",
                port
            );
            compassbase_mcp::run_sse_server(resolved_dir, port)
        }
        _ => {
            eprintln!("🚀 CompassBase MCP Server starting (stdio mode)...");
            compassbase_mcp::run_stdio_server(resolved_dir)
        }
    }
}

fn cmd_config(project_dir: &Path, action: ConfigAction, json: bool) -> anyhow::Result<()> {
    let compassbase_dir = project_dir.join("CompassBase");
    let config = CompassRc::load_from_dir(&compassbase_dir)?;

    match action {
        ConfigAction::Get { key } => {
            let value = get_config_value(&config, &key)?;
            if json {
                let mut map = serde_json::Map::new();
                map.insert(key, serde_json::Value::String(value.clone()));
                println!("{}", serde_json::to_string_pretty(&map)?);
            } else {
                println!("{} = {}", key, value);
            }
        }
        ConfigAction::Set { key, value } => {
            let mut config = config;
            set_config_value(&mut config, &key, &value)?;
            config.save_to_dir(&compassbase_dir)?;
            if json {
                let mut map = serde_json::Map::new();
                map.insert(key, serde_json::Value::String(value));
                println!("{}", serde_json::to_string_pretty(&map)?);
            } else {
                println!("✅ 已设置 {} = {}", key, value);
            }
        }
        ConfigAction::Show => {
            let toml_str = config.to_toml()?;
            if json {
                // 将 TOML 转为 JSON 输出
                let json_value = serde_json::to_value(&config)?;
                println!("{}", serde_json::to_string_pretty(&json_value)?);
            } else {
                println!("{}", toml_str);
            }
        }
    }

    Ok(())
}

fn cmd_plugin(project_dir: &Path, action: PluginAction, json: bool) -> anyhow::Result<()> {
    let compassbase_dir = project_dir.join("CompassBase");
    let config = CompassRc::load_from_dir(&compassbase_dir)?;

    let mut manager = compassbase_plugin::PluginManager::new(project_dir, &config)?;

    match action {
        PluginAction::List => {
            let plugins = manager.list();
            if json {
                println!("{}", serde_json::to_string_pretty(&plugins)?);
            } else if plugins.is_empty() {
                println!("📭 暂无已发现插件");
            } else {
                println!("🔌 插件列表：");
                println!();
                for plugin in &plugins {
                    let state_icon = match plugin.state.as_str() {
                        "enabled" | "idle" | "active" => "✅",
                        "loaded" => "📥",
                        "discovered" => "🔍",
                        "disabled" => "⛔",
                        "unloaded" => "🗑️ ",
                        _ => "❓",
                    };
                    println!(
                        "  {} {} v{} — {}",
                        state_icon, plugin.name, plugin.version, plugin.description
                    );
                    println!(
                        "     状态: {} | 模式: {} | 工具: {:?}",
                        plugin.state, plugin.runtime_mode, plugin.tools
                    );
                }
            }
        }
        PluginAction::Enable { name } => {
            manager.enable(&name)?;

            // 更新 .compassrc 中的 plugins.enabled 列表
            let mut config = config;
            if !config.plugins.enabled.contains(&name) {
                config.plugins.enabled.push(name.clone());
                config.save_to_dir(&compassbase_dir)?;
            }

            if json {
                let mut map = serde_json::Map::new();
                map.insert("enabled".to_string(), serde_json::Value::String(name));
                println!("{}", serde_json::to_string_pretty(&map)?);
            } else {
                println!("✅ 插件 '{}' 已启用", name);
            }
        }
        PluginAction::Disable { name } => {
            manager.disable(&name)?;

            // 更新 .compassrc 中的 plugins.enabled 列表
            let mut config = config;
            config.plugins.enabled.retain(|n| n != &name);
            config.save_to_dir(&compassbase_dir)?;

            if json {
                let mut map = serde_json::Map::new();
                map.insert("disabled".to_string(), serde_json::Value::String(name));
                println!("{}", serde_json::to_string_pretty(&map)?);
            } else {
                println!("⛔ 插件 '{}' 已禁用", name);
            }
        }
        PluginAction::Health { name } => {
            if let Some(plugin_name) = name {
                let status = manager.health_check(&plugin_name)?;
                if json {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&serde_json::json!({
                            "plugin": plugin_name,
                            "status": status.to_string(),
                        }))?
                    );
                } else {
                    println!("🏥 插件 '{}' 健康状态: {}", plugin_name, status);
                }
            } else {
                let results = manager.health_check_all();
                if json {
                    let map: serde_json::Map<String, serde_json::Value> = results
                        .into_iter()
                        .map(|(name, result)| {
                            let value = match result {
                                Ok(status) => serde_json::json!({"status": status.to_string()}),
                                Err(e) => serde_json::json!({"error": e.to_string()}),
                            };
                            (name, value)
                        })
                        .collect();
                    println!("{}", serde_json::to_string_pretty(&map)?);
                } else {
                    println!("🏥 插件健康检查：");
                    for (name, result) in &results {
                        match result {
                            Ok(status) => {
                                let icon = match status {
                                    compassbase_plugin::protocol::HealthStatus::Healthy => "✅",
                                    compassbase_plugin::protocol::HealthStatus::Degraded(_) => {
                                        "⚠️ "
                                    }
                                    compassbase_plugin::protocol::HealthStatus::Unhealthy(_) => {
                                        "❌"
                                    }
                                };
                                println!("  {} {}: {}", icon, name, status);
                            }
                            Err(e) => {
                                println!("  ❌ {}: {}", name, e);
                            }
                        }
                    }
                }
            }
        }
        PluginAction::Info { name } => {
            let info = manager
                .info(&name)
                .ok_or_else(|| anyhow::anyhow!("插件 '{}' 未找到", name))?;
            if json {
                println!("{}", serde_json::to_string_pretty(&info)?);
            } else {
                println!("🔌 插件详情：{}", info.name);
                println!("  版本: {}", info.version);
                println!("  描述: {}", info.description);
                println!("  状态: {}", info.state);
                println!("  模式: {}", info.runtime_mode);
                println!("  能力: {:?}", info.capabilities);
                println!("  工具: {:?}", info.tools);
                if let Some(health) = &info.last_health {
                    println!("  健康: {}", health);
                }
            }
        }
    }

    Ok(())
}

fn cmd_policy(project_dir: &Path, action: PolicyAction, json: bool) -> anyhow::Result<()> {
    let compassbase_dir = project_dir.join("CompassBase");
    let config = CompassRc::load_from_dir(&compassbase_dir)?;
    let rule_set = compassbase_core::check::RuleParser::parse_dir(&compassbase_dir)?;

    match action {
        PolicyAction::Bundle { zones, output } => {
            let zone_list: Option<Vec<String>> =
                zones.map(|s| s.split(',').map(|z| z.trim().to_string()).collect());

            let bundle = compassbase_core::policy::bundle_policy(&config, &rule_set, zone_list)?;
            let output_path = PathBuf::from(&output);
            compassbase_core::policy::save_bundle(&bundle, &output_path)?;

            if json {
                println!("{}", serde_json::to_string_pretty(&bundle)?);
            } else {
                println!("📦 策略包已创建：{}", output);
                println!("   来源项目: {}", bundle.manifest.source_project);
                println!("   包含分区: {}", bundle.manifest.zones.join(", "));
                println!("   规则数量: {}", bundle.manifest.rule_count);
                println!("   校验和: {}", bundle.manifest.checksum);
            }
        }
        PolicyAction::Apply { bundle_file, force } => {
            let bundle_path = PathBuf::from(&bundle_file);
            let bundle = compassbase_core::policy::load_bundle(&bundle_path)?;

            let output =
                compassbase_core::policy::apply_policy(project_dir, &bundle, force, &config)?;

            if json {
                println!("{}", serde_json::to_string_pretty(&output)?);
            } else {
                println!("📦 策略包已应用：{}", bundle.manifest.source_project);
                println!("   新增规则: {}", output.applied_rules);
                println!("   跳过规则: {}", output.skipped_rules);
                println!("   覆盖规则: {}", output.overwritten);
                if !output.details.is_empty() {
                    println!();
                    for detail in &output.details {
                        let icon = match detail.status {
                            compassbase_core::policy::PolicyApplyStatus::Created => "✨",
                            compassbase_core::policy::PolicyApplyStatus::Updated => "📝",
                            compassbase_core::policy::PolicyApplyStatus::SkippedExisting => "⏭️",
                        };
                        println!(
                            "  {} {}/{} ({})",
                            icon,
                            detail.zone,
                            detail.filename,
                            detail.status.as_str()
                        );
                    }
                }
            }
        }
        PolicyAction::Diff { bundle_file } => {
            let bundle_path = PathBuf::from(&bundle_file);
            let bundle = compassbase_core::policy::load_bundle(&bundle_path)?;

            let output = compassbase_core::policy::diff_policy(project_dir, &rule_set, &bundle)?;

            if json {
                println!("{}", serde_json::to_string_pretty(&output)?);
            } else {
                println!("📊 策略对比结果：{}", bundle.manifest.source_project);
                println!();
                if output.only_in_bundle.is_empty() && output.modified.is_empty() {
                    println!("  ✅ 项目与策略包一致（未变化: {}）", output.unchanged);
                } else {
                    if !output.only_in_bundle.is_empty() {
                        println!("  📥 仅在策略包中（{} 条）：", output.only_in_bundle.len());
                        for entry in &output.only_in_bundle {
                            println!("     {}/{}", entry.zone, entry.filename);
                        }
                    }
                    if !output.only_in_project.is_empty() {
                        println!("  📤 仅在项目中（{} 条）：", output.only_in_project.len());
                        for key in &output.only_in_project {
                            println!("     {}", key);
                        }
                    }
                    if !output.modified.is_empty() {
                        println!("  📝 内容已修改（{} 条）：", output.modified.len());
                        for entry in &output.modified {
                            println!("     {}/{}", entry.zone, entry.filename);
                        }
                    }
                    println!("  ✅ 未变化: {} 条", output.unchanged);
                }
            }
        }
    }

    Ok(())
}

fn cmd_list_rules(project_dir: &Path, zone: Option<String>, json: bool) -> anyhow::Result<()> {
    let compassbase_dir = project_dir.join("CompassBase");
    let _config = CompassRc::load_from_dir(&compassbase_dir)?;
    let rule_set = RuleParser::parse_dir(&compassbase_dir)?;

    let zone_filter = zone.as_deref().and_then(Zone::from_str_unchecked);
    let summaries = query::list_rules(&rule_set, zone_filter);

    // 构造含 file 字段的输出（与 client.ts RuleSummary 接口对齐）
    let output: Vec<serde_json::Value> = summaries
        .iter()
        .map(|s| {
            let file = rule_set
                .get_path(&s.id)
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            serde_json::json!({
                "id": s.id,
                "zone": s.zone,
                "priority": s.priority,
                "description": s.description,
                "file": file,
            })
        })
        .collect();

    if json {
        println!("{}", serde_json::to_string_pretty(&output)?);
    } else if output.is_empty() {
        println!("📭 没有找到规则");
    } else {
        println!("📋 规则列表（{} 条）：", output.len());
        println!();
        for rule in &output {
            let desc = rule["description"].as_str().unwrap_or("");
            let desc_suffix = if desc.is_empty() {
                String::new()
            } else {
                format!(" — {}", desc)
            };
            println!(
                "  {} [{}] p{}{}",
                rule["id"], rule["zone"], rule["priority"], desc_suffix
            );
        }
    }

    Ok(())
}

fn cmd_audit(
    project_dir: &Path,
    limit: usize,
    event_type: Option<String>,
    since: Option<String>,
    json: bool,
) -> anyhow::Result<()> {
    let filters = audit::AuditFilters {
        event_type: event_type.and_then(|s| audit::AuditEventType::from_str_unchecked(&s)),
        since,
        limit: Some(limit),
    };

    let entries = audit::query_audit(project_dir, &filters)?;

    if json {
        println!("{}", serde_json::to_string_pretty(&entries)?);
    } else if entries.is_empty() {
        println!("📭 暂无审计记录");
    } else {
        println!("📋 审计记录（最近 {} 条）：", entries.len());
        println!();
        for entry in &entries {
            let icon = match entry.event_type {
                audit::AuditEventType::CheckRun => "🔍",
                audit::AuditEventType::BackupCreated => "💾",
                audit::AuditEventType::SyncExecuted => "🔄",
                audit::AuditEventType::PluginEnabled => "✅",
                audit::AuditEventType::PluginDisabled => "⛔",
                audit::AuditEventType::RuleModified => "📝",
                audit::AuditEventType::PolicyApplied => "📦",
                audit::AuditEventType::ProjectInitialized => "🚀",
                audit::AuditEventType::StatuslineIngested => "📊",
                audit::AuditEventType::PreCompactTriggered => "🛡️",
                audit::AuditEventType::CompactTriggered => "🔴",
            };
            // 截取时间戳前 19 个字符（YYYY-MM-DDTHH:MM:SS）
            let ts_short = if entry.timestamp.len() >= 19 {
                &entry.timestamp[..19]
            } else {
                &entry.timestamp
            };
            println!(
                "  {} {} [{}] {} → {}",
                icon,
                ts_short,
                entry.event_type.as_str(),
                entry.actor,
                entry.project_name
            );
            if let Some(summary) = entry.details.as_object() {
                let parts: Vec<String> = summary
                    .iter()
                    .take(3)
                    .map(|(k, v)| format!("{}={}", k, v))
                    .collect();
                if !parts.is_empty() {
                    println!("     {}", parts.join(", "));
                }
            }
        }
    }

    Ok(())
}

fn get_config_value(config: &CompassRc, key: &str) -> anyhow::Result<String> {
    match key {
        "project.name" => Ok(config.project.name.clone()),
        "project.version" => Ok(config.project.version.clone()),
        "core.language" => Ok(config.core.language.clone()),
        "core.protocol" => Ok(config.core.protocol.clone()),
        "check.strategy" => Ok(config.check.strategy.clone()),
        "status.token_strategy" => Ok(config.status.token_strategy.clone()),
        "status.threshold_warn" => Ok(config.status.threshold_warn.to_string()),
        "status.threshold_compact" => Ok(config.status.threshold_compact.to_string()),
        "status.threshold_critical" => Ok(config.status.threshold_critical.to_string()),
        "status.statusline.enabled" => Ok(config.status.statusline.enabled.to_string()),
        "status.statusline.backup_threshold" => {
            Ok(config.status.statusline.backup_threshold.to_string())
        }
        "status.statusline.backup_trigger_mode" => Ok(config
            .status
            .statusline
            .backup_trigger_mode
            .as_str()
            .to_string()),
        "status.statusline.backup_threshold_tokens" => {
            Ok(config.status.statusline.backup_threshold_tokens.to_string())
        }
        "status.statusline.auto_compact" => Ok(config.status.statusline.auto_compact.to_string()),
        "status.statusline.compact_trigger_mode" => Ok(config
            .status
            .statusline
            .compact_trigger_mode
            .as_str()
            .to_string()),
        "status.statusline.compact_threshold" => {
            Ok(config.status.statusline.compact_threshold.to_string())
        }
        "status.statusline.compact_threshold_tokens" => Ok(config
            .status
            .statusline
            .compact_threshold_tokens
            .to_string()),
        "backup.max_snapshots" => Ok(config.backup.max_snapshots.to_string()),
        _ => Err(anyhow::anyhow!("未知的配置键: {}", key)),
    }
}

fn set_config_value(config: &mut CompassRc, key: &str, value: &str) -> anyhow::Result<()> {
    match key {
        "project.name" => config.project.name = value.to_string(),
        "project.version" => config.project.version = value.to_string(),
        "status.threshold_warn" => config.status.threshold_warn = value.parse()?,
        "status.threshold_compact" => config.status.threshold_compact = value.parse()?,
        "status.threshold_critical" => config.status.threshold_critical = value.parse()?,
        "status.statusline.enabled" => config.status.statusline.enabled = value.parse()?,
        "status.statusline.backup_threshold" => {
            config.status.statusline.backup_threshold = value.parse()?
        }
        "status.statusline.backup_trigger_mode" => {
            config.status.statusline.backup_trigger_mode =
                config::TriggerMode::from_str_unchecked(value).ok_or_else(|| {
                    anyhow::anyhow!(
                        "无效的 trigger_mode: {} (期望 percentage 或 absolute)",
                        value
                    )
                })?;
        }
        "status.statusline.backup_threshold_tokens" => {
            config.status.statusline.backup_threshold_tokens = value.parse()?
        }
        "status.statusline.auto_compact" => {
            config.status.statusline.auto_compact = value.parse()?
        }
        "status.statusline.compact_trigger_mode" => {
            config.status.statusline.compact_trigger_mode =
                config::TriggerMode::from_str_unchecked(value).ok_or_else(|| {
                    anyhow::anyhow!(
                        "无效的 trigger_mode: {} (期望 percentage 或 absolute)",
                        value
                    )
                })?;
        }
        "status.statusline.compact_threshold" => {
            config.status.statusline.compact_threshold = value.parse()?
        }
        "status.statusline.compact_threshold_tokens" => {
            config.status.statusline.compact_threshold_tokens = value.parse()?
        }
        "backup.max_snapshots" => config.backup.max_snapshots = value.parse()?,
        _ => return Err(anyhow::anyhow!("未知的配置键或只读配置: {}", key)),
    }
    Ok(())
}

fn cmd_statusline_ingest(
    default_project_dir: &Path,
    session_id: String,
    project_dir: Option<PathBuf>,
    json: bool,
) -> anyhow::Result<()> {
    let project_dir = project_dir.unwrap_or_else(|| default_project_dir.to_path_buf());
    let compassbase_dir = project_dir.join("CompassBase");
    let config = CompassRc::load_from_dir(&compassbase_dir)?;

    let context_dir = project_dir.join("CompassBase").join("context");
    let cache_file = context_dir.join(format!("statusline-cache-{}.json", session_id));
    let backup_marker_file = context_dir.join(format!(".backup-marker-{}", session_id));
    let compact_marker_file = context_dir.join(format!(".compact-marker-{}", session_id));
    let compact_trigger_file = context_dir.join(format!(".compact-trigger-{}.json", session_id));

    // 读取缓存文件
    if !cache_file.exists() {
        if json {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "status": "no_cache",
                    "session_id": session_id,
                }))?
            );
        }
        return Ok(());
    }

    let cache_content = std::fs::read_to_string(&cache_file)?;
    let cache_json: serde_json::Value = serde_json::from_str(&cache_content)?;

    // 提取上下文数据
    let context_window = cache_json.get("context_window");
    let used_percentage = context_window
        .and_then(|cw| cw.get("used_percentage"))
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let total_input_tokens: u64 = context_window
        .and_then(|cw| cw.get("total_input_tokens"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    let context_window_size: u64 = context_window
        .and_then(|cw| cw.get("context_window_size"))
        .and_then(|v| v.as_u64())
        .unwrap_or(200_000);

    // --- 备份触发（双模式） ---
    let backup_threshold_value: u64 = match config.status.statusline.backup_trigger_mode {
        config::TriggerMode::Percentage => {
            (context_window_size as f64 * config.status.statusline.backup_threshold) as u64
        }
        config::TriggerMode::Absolute => config.status.statusline.backup_threshold_tokens,
    };

    let mut backup_triggered = false;
    if total_input_tokens >= backup_threshold_value && !backup_marker_file.exists() {
        // 触发 PreCompact 备份
        let sections = backup::SnapshotSections {
            current_task: backup::CurrentTask {
                description: format!("Pre-compact 备份 (context {:.1}%)", used_percentage),
                progress: Some(backup::Progress::InProgress),
            },
            completed_work: vec![],
            key_constraints: vec![],
            decisions: vec![],
            current_state: backup::CurrentState {
                phase: "pre-compact".to_string(),
                blocked_by: vec![],
                active_rules: None,
                context_usage_percent: Some(used_percentage),
            },
            next_actions: vec![],
        };

        match backup::create_backup(
            &config,
            &project_dir,
            sections,
            false,
            backup::TriggerType::PreCompact,
        ) {
            Ok(output) => {
                // 写入 marker 文件防止重复备份
                std::fs::write(&backup_marker_file, output.snapshot.id.clone())?;
                backup_triggered = true;

                // 记录审计
                let audit_entry = audit::create_entry(
                    audit::AuditEventType::PreCompactTriggered,
                    "system",
                    &config.project.name,
                    serde_json::json!({
                        "session_id": session_id,
                        "used_percentage": used_percentage,
                        "total_input_tokens": total_input_tokens,
                        "snapshot_id": output.snapshot.id,
                    }),
                );
                if let Err(e) = audit::record_audit(&project_dir, audit_entry) {
                    tracing::warn!("Failed to record audit entry: {}", e);
                }
            }
            Err(e) => {
                tracing::warn!("Pre-compact backup failed: {}", e);
            }
        }
    }

    // --- compact 触发（双模式） ---
    let mut compact_triggered = false;
    if config.status.statusline.auto_compact && !compact_marker_file.exists() {
        let compact_threshold_value: u64 = match config.status.statusline.compact_trigger_mode {
            config::TriggerMode::Percentage => {
                (context_window_size as f64 * config.status.statusline.compact_threshold) as u64
            }
            config::TriggerMode::Absolute => config.status.statusline.compact_threshold_tokens,
        };

        if total_input_tokens >= compact_threshold_value {
            // 写入 compact marker 防止重复触发
            std::fs::write(&compact_marker_file, format!("{}", total_input_tokens))?;

            // 写入 compact trigger 信号文件（供 VSCode 扩展和 shell 脚本读取）
            let trigger_data = serde_json::json!({
                "session_id": session_id,
                "total_input_tokens": total_input_tokens,
                "compact_threshold": compact_threshold_value,
                "trigger_mode": config.status.statusline.compact_trigger_mode.as_str(),
                "used_percentage": used_percentage,
            });
            std::fs::write(
                &compact_trigger_file,
                serde_json::to_string_pretty(&trigger_data)?,
            )?;

            compact_triggered = true;

            // 记录审计
            let audit_entry = audit::create_entry(
                audit::AuditEventType::CompactTriggered,
                "system",
                &config.project.name,
                serde_json::json!({
                    "session_id": session_id,
                    "total_input_tokens": total_input_tokens,
                    "compact_threshold": compact_threshold_value,
                    "used_percentage": used_percentage,
                }),
            );
            if let Err(e) = audit::record_audit(&project_dir, audit_entry) {
                tracing::warn!("Failed to record audit entry: {}", e);
            }

            // CLI 模式：输出 compact 触发信号到 stderr
            eprintln!(
                "COMPACT_TRIGGERED: session={} tokens={} threshold={}",
                session_id, total_input_tokens, compact_threshold_value
            );
        }
    }

    // 记录 statusLine 数据已接收
    let audit_entry = audit::create_entry(
        audit::AuditEventType::StatuslineIngested,
        "system",
        &config.project.name,
        serde_json::json!({
            "session_id": session_id,
            "used_percentage": used_percentage,
            "total_input_tokens": total_input_tokens,
            "backup_triggered": backup_triggered,
            "compact_triggered": compact_triggered,
        }),
    );
    if let Err(e) = audit::record_audit(&project_dir, audit_entry) {
        tracing::warn!("Failed to record audit entry: {}", e);
    }

    // 清理 24h 以上的旧缓存文件
    cleanup_old_statusline_caches(&context_dir);

    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "status": "ingested",
                "session_id": session_id,
                "used_percentage": used_percentage,
                "total_input_tokens": total_input_tokens,
                "backup_triggered": backup_triggered,
                "compact_triggered": compact_triggered,
            }))?
        );
    }

    Ok(())
}

/// 清理超过 24 小时的旧 statusline 缓存文件
fn cleanup_old_statusline_caches(context_dir: &std::path::Path) {
    if !context_dir.exists() {
        return;
    }

    let now = std::time::SystemTime::now();
    let max_age = std::time::Duration::from_secs(24 * 60 * 60); // 24 hours

    let cleanup_patterns = [
        ("statusline-cache-", ".json"),
        (".backup-marker-", ""),
        (".compact-marker-", ""),
        (".compact-trigger-", ".json"),
    ];

    if let Ok(entries) = std::fs::read_dir(context_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let should_clean = cleanup_patterns.iter().any(|(prefix, suffix)| {
                name.starts_with(prefix) && (suffix.is_empty() || name.ends_with(suffix))
            });

            if should_clean {
                if let Ok(metadata) = entry.metadata() {
                    if let Ok(modified) = metadata.modified() {
                        if let Ok(age) = now.duration_since(modified) {
                            if age > max_age {
                                let path = entry.path();
                                if let Err(e) = std::fs::remove_file(&path) {
                                    tracing::warn!(
                                        "Failed to cleanup old file {}: {}",
                                        path.display(),
                                        e
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// 为 FileStatus 添加显示方法 - 已移至 core crate
