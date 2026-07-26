//! CompassBase MCP Server — Protocol Layer (Phase 2 + Phase 4)
//!
//! 对齐架构文档 §9.3：协议接入与客户端适配
//! 8 个 MCP 工具：check, status, backup, sync, list_rules, get_rule, plugin_list, plugin_call
//! 传输层：stdio（Phase 2）+ SSE/Streamable HTTP（Phase 4）

pub mod error;
pub mod server;
pub mod tools;

pub use server::{CompassBaseServer, run_sse_server, run_stdio_server};
