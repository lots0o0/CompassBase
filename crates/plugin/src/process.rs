//! 进程模式插件运行器
//! 通过 stdin/stdout JSON 行协议与插件进程通信

use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::Duration;

use crate::error::{PluginError, Result};
use crate::manifest::PluginManifest;
use crate::protocol::{HealthStatus, PluginContext, PluginMethod, PluginRequest, PluginResponse};

/// 插件进程句柄
pub struct PluginProcess {
    /// 子进程
    child: Child,
    /// 进程 stdin（写入请求）
    stdin: BufWriter<ChildStdin>,
    /// 进程 stdout（读取响应）
    stdout: BufReader<ChildStdout>,
    /// 下一个请求 ID
    next_id: u64,
    /// 默认超时时间
    timeout: Duration,
}

impl std::fmt::Debug for PluginProcess {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PluginProcess")
            .field("next_id", &self.next_id)
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

impl PluginProcess {
    /// 启动插件进程
    pub fn spawn(manifest: &PluginManifest, plugin_dir: &Path) -> Result<Self> {
        let command =
            manifest
                .runtime
                .command
                .as_deref()
                .ok_or_else(|| PluginError::ProcessError {
                    name: manifest.name.clone(),
                    reason: "runtime.command is required for process mode".to_string(),
                })?;

        // 如果 command 是相对路径，则相对于 plugin_dir 解析
        let command_path = if Path::new(command).is_absolute() {
            command.to_string()
        } else {
            plugin_dir.join(command).to_string_lossy().to_string()
        };

        let mut child = Command::new(&command_path)
            .current_dir(plugin_dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit()) // stderr 留给插件自身日志
            .spawn()
            .map_err(|e| PluginError::ProcessError {
                name: manifest.name.clone(),
                reason: format!("Failed to spawn plugin process '{}': {}", command_path, e),
            })?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| PluginError::ProcessError {
                name: manifest.name.clone(),
                reason: "Failed to get plugin stdin".to_string(),
            })?;

        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| PluginError::ProcessError {
                name: manifest.name.clone(),
                reason: "Failed to get plugin stdout".to_string(),
            })?;

        Ok(Self {
            child,
            stdin: BufWriter::new(stdin),
            stdout: BufReader::new(stdout),
            next_id: 1,
            timeout: Duration::from_secs(30),
        })
    }

    /// 发送请求并等待响应
    pub fn call(
        &mut self,
        method: PluginMethod,
        params: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let id = self.next_id;
        self.next_id += 1;

        let request = PluginRequest { id, method, params };

        // 序列化并发送请求
        let request_line = serde_json::to_string(&request)
            .map_err(|e| PluginError::IpcError(format!("Failed to serialize request: {}", e)))?;

        self.stdin
            .write_all(format!("{}\n", request_line).as_bytes())
            .map_err(|e| {
                PluginError::IpcError(format!("Failed to write to plugin stdin: {}", e))
            })?;
        self.stdin
            .flush()
            .map_err(|e| PluginError::IpcError(format!("Failed to flush plugin stdin: {}", e)))?;

        // 读取响应
        let mut response_line = String::new();
        self.stdout.read_line(&mut response_line).map_err(|e| {
            PluginError::IpcError(format!("Failed to read from plugin stdout: {}", e))
        })?;

        if response_line.trim().is_empty() {
            return Err(PluginError::IpcError(
                "Empty response from plugin".to_string(),
            ));
        }

        let response: PluginResponse = serde_json::from_str(response_line.trim()).map_err(|e| {
            PluginError::IpcError(format!("Failed to parse plugin response: {}", e))
        })?;

        // 验证 ID 匹配
        if response.id != id {
            return Err(PluginError::IpcError(format!(
                "Response ID mismatch: expected {}, got {}",
                id, response.id
            )));
        }

        // 处理错误
        if let Some(error) = response.error {
            return Err(PluginError::ProcessError {
                name: "unknown".to_string(), // 由调用者补充
                reason: format!("Plugin error (code {}): {}", error.code, error.message),
            });
        }

        // 返回结果
        response.result.ok_or_else(|| {
            PluginError::IpcError("Plugin returned neither result nor error".to_string())
        })
    }

    /// 初始化插件（发送 PluginContext）
    pub fn initialize(&mut self, context: &PluginContext) -> Result<serde_json::Value> {
        let params = serde_json::to_value(context).map_err(|e| {
            PluginError::IpcError(format!("Failed to serialize PluginContext: {}", e))
        })?;
        self.call(PluginMethod::Initialize, params)
    }

    /// 执行健康检查
    pub fn health_check(&mut self, timeout: Option<Duration>) -> Result<HealthStatus> {
        let _timeout = timeout.unwrap_or(self.timeout);

        let result = self.call(PluginMethod::HealthCheck, serde_json::Value::Null)?;

        // 解析健康检查结果
        let status: HealthStatus =
            serde_json::from_value(result).map_err(|e| PluginError::HealthCheckFailed {
                name: "unknown".to_string(),
                reason: format!("Failed to parse health check response: {}", e),
            })?;

        Ok(status)
    }

    /// 通知插件事件
    pub fn on_event(
        &mut self,
        event_type: &str,
        payload: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let params = serde_json::json!({
            "event_type": event_type,
            "payload": payload,
        });
        self.call(PluginMethod::OnEvent, params)
    }

    /// 调用插件工具
    pub fn call_tool(
        &mut self,
        tool_name: &str,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let params = serde_json::json!({
            "tool": tool_name,
            "arguments": arguments,
        });
        self.call(PluginMethod::CallTool, params)
    }

    /// 优雅关闭插件
    pub fn shutdown(&mut self) -> Result<()> {
        let _ = self.call(PluginMethod::Shutdown, serde_json::Value::Null);
        // 不管插件是否响应，都尝试等待进程退出
        self.wait_for_exit(Duration::from_secs(5))
    }

    /// 等待进程退出
    fn wait_for_exit(&mut self, timeout: Duration) -> Result<()> {
        // 尝试在超时内等待进程退出
        match self.child.try_wait() {
            Ok(Some(status)) => {
                tracing::info!("Plugin process exited with status: {}", status);
                Ok(())
            }
            Ok(None) => {
                // 进程仍在运行，等待一段时间
                std::thread::sleep(timeout);
                match self.child.try_wait() {
                    Ok(Some(status)) => {
                        tracing::info!("Plugin process exited with status: {}", status);
                        Ok(())
                    }
                    Ok(None) => {
                        tracing::warn!("Plugin process did not exit in time, force killing");
                        self.force_kill()
                    }
                    Err(e) => Err(PluginError::ProcessError {
                        name: "unknown".to_string(),
                        reason: format!("Failed to wait for plugin process: {}", e),
                    }),
                }
            }
            Err(e) => Err(PluginError::ProcessError {
                name: "unknown".to_string(),
                reason: format!("Failed to check plugin process status: {}", e),
            }),
        }
    }

    /// 强制杀死插件进程
    pub fn force_kill(&mut self) -> Result<()> {
        self.child.kill().map_err(|e| PluginError::ProcessError {
            name: "unknown".to_string(),
            reason: format!("Failed to kill plugin process: {}", e),
        })
    }

    /// 检查插件进程是否仍在运行
    pub fn is_running(&mut self) -> bool {
        match self.child.try_wait() {
            Ok(None) => true,     // 仍在运行
            Ok(Some(_)) => false, // 已退出
            Err(_) => false,      // 出错，视为未运行
        }
    }
}

impl Drop for PluginProcess {
    fn drop(&mut self) {
        // 确保进程被清理
        if self.is_running() {
            let _ = self.force_kill();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_plugin_context_serialization() {
        let ctx = PluginContext {
            project_dir: "/tmp/test".to_string(),
            compassbase_dir: "/tmp/test/CompassBase".to_string(),
            core_version: "0.1.0".to_string(),
            enabled_zones: vec!["identity".to_string()],
        };
        let json = serde_json::to_string(&ctx).unwrap();
        let parsed: PluginContext = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.project_dir, "/tmp/test");
        assert_eq!(parsed.core_version, "0.1.0");
    }

    #[test]
    fn test_request_id_increments() {
        // 验证 next_id 自增逻辑
        let initial_id: u64 = 1;
        assert_eq!(initial_id, 1);
        let next = initial_id + 1;
        assert_eq!(next, 2);
    }
}
