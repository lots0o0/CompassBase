//! IPC 协议类型定义
//! 进程模式下的 JSON over stdin/stdout 通信协议

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Core → Plugin 请求
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginRequest {
    /// 请求 ID，用于匹配响应
    pub id: u64,
    /// 方法名
    pub method: PluginMethod,
    /// 方法参数
    pub params: serde_json::Value,
}

/// 插件方法
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginMethod {
    /// 初始化插件
    Initialize,
    /// 健康检查
    HealthCheck,
    /// 事件通知
    OnEvent,
    /// 调用工具
    CallTool,
    /// 关闭插件
    Shutdown,
}

/// Plugin → Core 响应
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginResponse {
    /// 对应请求的 ID
    pub id: u64,
    /// 成功结果
    pub result: Option<serde_json::Value>,
    /// 错误信息
    pub error: Option<PluginRpcError>,
}

/// 插件 RPC 错误
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginRpcError {
    /// 错误码
    pub code: i32,
    /// 错误消息
    pub message: String,
}

/// 初始化时发送给插件的上下文
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginContext {
    /// 项目根目录
    pub project_dir: String,
    /// CompassBase 目录
    pub compassbase_dir: String,
    /// Core 版本
    pub core_version: String,
    /// 启用的分区列表
    pub enabled_zones: Vec<String>,
}

/// 事件类型
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum PluginEventType {
    /// init 执行后
    OnInit,
    /// check 命令完成后
    OnCheckComplete,
    /// 规则文件变更后
    OnFileChange,
    /// status 查询时
    OnStatusQuery,
    /// backup 完成后
    OnBackupComplete,
    /// compact 前
    OnPreCompact,
    /// Agent 会话开始
    OnSessionStart,
    /// statusLine 数据已接收
    OnStatuslineUpdate,
}

/// 事件数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginEvent {
    /// 事件类型
    pub event_type: String,
    /// 事件载荷
    pub payload: serde_json::Value,
}

/// 工具调用请求参数
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallToolParams {
    /// 工具名称
    pub tool: String,
    /// 工具参数
    pub arguments: serde_json::Value,
}

/// 健康检查结果
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    /// 健康
    Healthy,
    /// 降级运行
    Degraded(String),
    /// 不健康
    Unhealthy(String),
}

impl std::fmt::Display for HealthStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HealthStatus::Healthy => write!(f, "healthy"),
            HealthStatus::Degraded(msg) => write!(f, "degraded: {}", msg),
            HealthStatus::Unhealthy(msg) => write!(f, "unhealthy: {}", msg),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn test_request_serialization() {
        let request = PluginRequest {
            id: 1,
            method: PluginMethod::Initialize,
            params: json!({"project_dir": "/tmp/project"}),
        };
        let json = serde_json::to_string(&request).unwrap();
        let parsed: PluginRequest = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.id, 1);
        assert_eq!(parsed.method, PluginMethod::Initialize);
    }

    #[test]
    fn test_response_success() {
        let response = PluginResponse {
            id: 1,
            result: Some(json!({"status": "ok"})),
            error: None,
        };
        let json = serde_json::to_string(&response).unwrap();
        let parsed: PluginResponse = serde_json::from_str(&json).unwrap();
        assert!(parsed.result.is_some());
        assert!(parsed.error.is_none());
    }

    #[test]
    fn test_response_error() {
        let response = PluginResponse {
            id: 2,
            result: None,
            error: Some(PluginRpcError {
                code: -1,
                message: "tool not found".to_string(),
            }),
        };
        let json = serde_json::to_string(&response).unwrap();
        let parsed: PluginResponse = serde_json::from_str(&json).unwrap();
        assert!(parsed.result.is_none());
        assert!(parsed.error.is_some());
        assert_eq!(parsed.error.unwrap().code, -1);
    }

    #[test]
    fn test_plugin_context() {
        let ctx = PluginContext {
            project_dir: "/tmp/project".to_string(),
            compassbase_dir: "/tmp/project/CompassBase".to_string(),
            core_version: "0.1.0".to_string(),
            enabled_zones: vec!["identity".to_string(), "constraints".to_string()],
        };
        let json = serde_json::to_string(&ctx).unwrap();
        let parsed: PluginContext = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.enabled_zones.len(), 2);
    }

    #[test]
    fn test_call_tool_params() {
        let params = CallToolParams {
            tool: "graph_query".to_string(),
            arguments: json!({"symbol": "main"}),
        };
        let json = serde_json::to_string(&params).unwrap();
        let parsed: CallToolParams = serde_json::from_str(&json).unwrap();
        assert_eq!(parsed.tool, "graph_query");
    }

    #[test]
    fn test_health_status_display() {
        assert_eq!(HealthStatus::Healthy.to_string(), "healthy");
        assert_eq!(
            HealthStatus::Degraded("slow".to_string()).to_string(),
            "degraded: slow"
        );
        assert_eq!(
            HealthStatus::Unhealthy("crashed".to_string()).to_string(),
            "unhealthy: crashed"
        );
    }

    #[test]
    fn test_method_serialization() {
        assert_eq!(
            serde_json::to_string(&PluginMethod::Initialize).unwrap(),
            "\"initialize\""
        );
        assert_eq!(
            serde_json::to_string(&PluginMethod::CallTool).unwrap(),
            "\"call_tool\""
        );
        assert_eq!(
            serde_json::to_string(&PluginMethod::Shutdown).unwrap(),
            "\"shutdown\""
        );
    }
}
