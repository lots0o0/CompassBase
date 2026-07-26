//! 插件管理器：所有插件操作的 Facade
//! 对齐 plugin-boundary.md §3-5 生命周期管理、健康检查、故障隔离

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use compassbase_core::config::CompassRc;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::discovery;
use crate::error::{PluginError, Result};
use crate::lifecycle::PluginInstance;
use crate::manifest::ToolParam;
use crate::process::PluginProcess;
use crate::protocol::{HealthStatus, PluginContext, PluginEvent};
use crate::query::CoreQueryService;
use crate::state::PluginState;

/// 插件信息（对外暴露）
#[derive(Debug, Clone, Serialize, Deserialize, JsonSchema)]
pub struct PluginInfo {
    /// 插件名称
    pub name: String,
    /// 插件版本
    pub version: String,
    /// 插件描述
    pub description: String,
    /// 当前状态
    pub state: String,
    /// 运行模式
    pub runtime_mode: String,
    /// 能力列表
    pub capabilities: Vec<String>,
    /// 提供的工具列表
    pub tools: Vec<String>,
    /// 上次健康状态
    pub last_health: Option<String>,
}

/// 插件工具信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginToolInfo {
    /// 所属插件名称
    pub plugin_name: String,
    /// 工具名称
    pub tool_name: String,
    /// 工具描述
    pub description: String,
    /// 工具参数
    pub parameters: Vec<ToolParam>,
}

/// 插件管理器
pub struct PluginManager {
    /// 已加载的插件实例
    plugins: HashMap<String, PluginInstance>,
    /// 核心查询服务
    query_service: CoreQueryService,
    /// 插件配置
    config: compassbase_core::config::PluginsConfig,
    /// 项目根目录
    project_dir: PathBuf,
}

impl PluginManager {
    /// 创建新的插件管理器，发现并加载插件
    pub fn new(project_dir: &Path, config: &CompassRc) -> Result<Self> {
        let instances = discovery::load_enabled_plugins(project_dir, config)?;

        let mut plugins = HashMap::new();
        for instance in instances {
            let name = instance.name().to_string();
            plugins.insert(name, instance);
        }

        Ok(Self {
            plugins,
            query_service: CoreQueryService::new(project_dir.to_path_buf()),
            config: config.plugins.clone(),
            project_dir: project_dir.to_path_buf(),
        })
    }

    /// 发现新插件（重新扫描插件目录）
    pub fn discover(&mut self) -> Result<Vec<String>> {
        let compassbase_dir = self.project_dir.join("CompassBase");
        let plugins_dir = match &self.config.plugins_dir {
            Some(dir) => compassbase_dir.join(dir),
            None => compassbase_dir.join("plugins"),
        };

        let new_instances = discovery::discover_plugins(&plugins_dir)?;
        let mut discovered_names = Vec::new();

        for mut instance in new_instances {
            let name = instance.name().to_string();
            if self.plugins.contains_key(&name) {
                continue; // 已存在，跳过
            }

            // Discovered → Loaded
            if let Ok(()) = instance.transition(PluginState::Loaded) {
                self.plugins.insert(name.clone(), instance);
                discovered_names.push(name);
            }
        }

        Ok(discovered_names)
    }

    /// 启用指定插件
    pub fn enable(&mut self, name: &str) -> Result<()> {
        let instance = self
            .plugins
            .get_mut(name)
            .ok_or_else(|| PluginError::NotFound {
                name: name.to_string(),
            })?;

        if instance.state.is_callable() {
            return Err(PluginError::AlreadyEnabled {
                name: name.to_string(),
            });
        }

        // 尝试启动插件进程
        if instance.state == PluginState::Loaded || instance.state == PluginState::Disabled {
            // 启动进程
            let process = PluginProcess::spawn(&instance.manifest, &instance.plugin_dir)?;

            // 发送初始化上下文
            let context = PluginContext {
                project_dir: self.project_dir.to_string_lossy().to_string(),
                compassbase_dir: self
                    .project_dir
                    .join("CompassBase")
                    .to_string_lossy()
                    .to_string(),
                core_version: compassbase_core::OUTPUT_VERSION.to_string(),
                enabled_zones: instance.manifest.permissions.read_zones.clone(),
            };

            // 需要临时借用 process 来初始化
            // 先 transition 到 Enabled，然后设置 process
            instance.transition(PluginState::Enabled)?;

            // 将 process 放入实例中
            // 注意：我们需要在这里用 process 初始化
            let mut process = process;
            match process.initialize(&context) {
                Ok(_) => {
                    instance.process = Some(process);
                    instance.health_failures = 0;
                    tracing::info!("Plugin {} enabled and initialized", name);
                }
                Err(e) => {
                    // 初始化失败，回退状态
                    instance.transition(PluginState::Disabled).ok();
                    tracing::error!("Plugin {} initialization failed: {}", name, e);
                    return Err(e);
                }
            }
        }

        Ok(())
    }

    /// 禁用指定插件
    pub fn disable(&mut self, name: &str) -> Result<()> {
        let instance = self
            .plugins
            .get_mut(name)
            .ok_or_else(|| PluginError::NotFound {
                name: name.to_string(),
            })?;

        if instance.state == PluginState::Disabled || instance.state == PluginState::Unloaded {
            return Ok(()); // 已经是禁用/卸载状态
        }

        // 关闭进程
        if let Some(mut process) = instance.process.take() {
            if let Err(e) = process.shutdown() {
                tracing::warn!("Plugin {} shutdown error: {}", name, e);
                // 强制杀死
                if let Err(e) = process.force_kill() {
                    tracing::error!("Plugin {} force kill error: {}", name, e);
                }
            }
        }

        instance.transition(PluginState::Disabled)?;
        tracing::info!("Plugin {} disabled", name);

        Ok(())
    }

    /// 列出所有插件信息
    pub fn list(&self) -> Vec<PluginInfo> {
        self.plugins
            .values()
            .map(|instance| PluginInfo {
                name: instance.manifest.name.clone(),
                version: instance.manifest.version.clone(),
                description: instance.manifest.description.clone(),
                state: instance.state.to_string(),
                runtime_mode: instance.manifest.runtime.mode.to_string(),
                capabilities: instance
                    .manifest
                    .capabilities
                    .iter()
                    .map(|c| c.name.clone())
                    .collect(),
                tools: instance.tool_names(),
                last_health: None, // TODO: 从 last_health_check 获取
            })
            .collect()
    }

    /// 获取单个插件信息
    pub fn info(&self, name: &str) -> Option<PluginInfo> {
        self.plugins.get(name).map(|instance| PluginInfo {
            name: instance.manifest.name.clone(),
            version: instance.manifest.version.clone(),
            description: instance.manifest.description.clone(),
            state: instance.state.to_string(),
            runtime_mode: instance.manifest.runtime.mode.to_string(),
            capabilities: instance
                .manifest
                .capabilities
                .iter()
                .map(|c| c.name.clone())
                .collect(),
            tools: instance.tool_names(),
            last_health: None,
        })
    }

    /// 对所有已启用插件执行健康检查
    pub fn health_check_all(&mut self) -> HashMap<String, Result<HealthStatus>> {
        let mut results = HashMap::new();

        // 收集需要检查的插件名称
        let names: Vec<String> = self
            .plugins
            .iter()
            .filter(|(_, instance)| instance.state.is_callable())
            .map(|(name, _)| name.clone())
            .collect();

        for name in names {
            let status = self.health_check(&name);
            results.insert(name, status);
        }

        results
    }

    /// 对单个插件执行健康检查
    pub fn health_check(&mut self, name: &str) -> Result<HealthStatus> {
        let instance = self
            .plugins
            .get_mut(name)
            .ok_or_else(|| PluginError::NotFound {
                name: name.to_string(),
            })?;

        if !instance.state.is_callable() {
            return Err(PluginError::NotEnabled {
                name: name.to_string(),
            });
        }

        let process = match instance.process.as_mut() {
            Some(p) => p,
            None => {
                return Err(PluginError::ProcessError {
                    name: name.to_string(),
                    reason: "Plugin process not available".to_string(),
                });
            }
        };

        match process.health_check(None) {
            Ok(status) => {
                instance.record_health_success();
                Ok(status)
            }
            Err(e) => {
                let should_disable = instance.record_health_failure();
                if should_disable {
                    tracing::warn!(
                        "Plugin {} health check failed {} times, auto-disabling",
                        name,
                        crate::lifecycle::max_health_failures()
                    );
                    instance.transition(PluginState::Disabled).ok();
                }
                Err(PluginError::HealthCheckFailed {
                    name: name.to_string(),
                    reason: format!("{}", e),
                })
            }
        }
    }

    /// 调用插件提供的工具
    pub fn call_tool(
        &mut self,
        plugin_name: &str,
        tool_name: &str,
        params: serde_json::Value,
    ) -> Result<serde_json::Value> {
        // 前置检查
        {
            let instance = self
                .plugins
                .get(plugin_name)
                .ok_or_else(|| PluginError::NotFound {
                    name: plugin_name.to_string(),
                })?;

            if !instance.state.is_callable() {
                return Err(PluginError::NotEnabled {
                    name: plugin_name.to_string(),
                });
            }

            // 检查工具是否存在于插件的能力声明中
            let tool_exists = instance
                .manifest
                .capabilities
                .iter()
                .any(|cap| cap.provides.iter().any(|t| t.tool == tool_name));

            if !tool_exists {
                return Err(PluginError::ToolNotFound {
                    plugin_name: plugin_name.to_string(),
                    tool_name: tool_name.to_string(),
                });
            }
        }

        // 状态转换：→ Active
        {
            let instance = self.plugins.get_mut(plugin_name).unwrap();
            if instance.state == PluginState::Enabled || instance.state == PluginState::Idle {
                instance.transition(PluginState::Active).ok();
            }
        }

        // 调用工具
        let result = {
            let instance = self.plugins.get_mut(plugin_name).unwrap();
            let process = match instance.process.as_mut() {
                Some(p) => p,
                None => {
                    return Err(PluginError::ProcessError {
                        name: plugin_name.to_string(),
                        reason: "Plugin process not available".to_string(),
                    });
                }
            };
            process.call_tool(tool_name, params)
        };

        // 状态转换：→ Idle
        {
            let instance = self.plugins.get_mut(plugin_name).unwrap();
            if instance.state == PluginState::Active {
                match &result {
                    Ok(_) => {
                        instance.transition(PluginState::Idle).ok();
                    }
                    Err(_) => {
                        let should_disable = instance.record_health_failure();
                        if should_disable {
                            tracing::warn!(
                                "Plugin {} call failed {} times, auto-disabling",
                                plugin_name,
                                crate::lifecycle::max_health_failures()
                            );
                            instance.transition(PluginState::Disabled).ok();
                        }
                        // 转回 Idle
                        instance.transition(PluginState::Idle).ok();
                    }
                }
            }
        }

        result
    }

    /// 获取所有已启用插件提供的工具列表
    pub fn get_all_tools(&self) -> Vec<PluginToolInfo> {
        let mut tools = Vec::new();

        for instance in self.plugins.values() {
            if !instance.state.is_callable() {
                continue;
            }

            for cap in &instance.manifest.capabilities {
                for tool_def in &cap.provides {
                    tools.push(PluginToolInfo {
                        plugin_name: instance.manifest.name.clone(),
                        tool_name: tool_def.tool.clone(),
                        description: tool_def.description.clone(),
                        parameters: tool_def.parameters.clone(),
                    });
                }
            }
        }

        tools
    }

    /// 向所有订阅了指定事件的插件发送事件
    pub fn emit_event(&mut self, event: &PluginEvent) -> HashMap<String, Result<()>> {
        let mut results = HashMap::new();

        for (name, instance) in self.plugins.iter_mut() {
            if !instance.state.is_callable() {
                continue;
            }

            // 检查插件是否订阅了此事件
            if !instance
                .manifest
                .permissions
                .subscribe_events
                .contains(&event.event_type)
            {
                continue;
            }

            let process = match instance.process.as_mut() {
                Some(p) => p,
                None => continue,
            };

            match process.on_event(&event.event_type, event.payload.clone()) {
                Ok(_) => {
                    results.insert(name.clone(), Ok(()));
                }
                Err(e) => {
                    tracing::warn!("Plugin {} event handler error: {}", name, e);
                    let should_disable = instance.record_health_failure();
                    if should_disable {
                        tracing::warn!("Plugin {} auto-disabling after event failure", name);
                        instance.transition(PluginState::Disabled).ok();
                    }
                    results.insert(name.clone(), Err(e));
                }
            }
        }

        results
    }

    /// 优雅关闭所有插件
    pub fn shutdown_all(&mut self) -> Result<()> {
        let names: Vec<String> = self.plugins.keys().cloned().collect();

        for name in names {
            if let Some(instance) = self.plugins.get_mut(&name) {
                if let Some(mut process) = instance.process.take() {
                    if let Err(e) = process.shutdown() {
                        tracing::warn!("Plugin {} shutdown error: {}", name, e);
                        if let Err(e) = process.force_kill() {
                            tracing::error!("Plugin {} force kill error: {}", name, e);
                        }
                    }
                }
                instance.transition(PluginState::Unloaded).ok();
            }
        }

        Ok(())
    }

    /// 获取查询服务引用
    pub fn query_service(&self) -> &CoreQueryService {
        &self.query_service
    }

    /// 获取项目目录
    pub fn project_dir(&self) -> &PathBuf {
        &self.project_dir
    }
}

impl Drop for PluginManager {
    fn drop(&mut self) {
        // 确保所有插件进程被清理
        let _ = self.shutdown_all();
    }
}
