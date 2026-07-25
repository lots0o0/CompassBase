//! CompassBase VS Code Extension — CLI 通信层
//! 通过 child_process 调用 compassbase CLI 并解析 JSON 输出

import * as vscode from 'vscode';
import { execFile } from 'child_process';

/** 获取 compassbase 二进制路径 */
function getBinaryPath(): string {
  const config = vscode.workspace.getConfiguration('compassbase');
  return config.get<string>('path', 'compassbase');
}

/** 获取项目根目录 */
function getProjectDir(): string | undefined {
  return vscode.workspace.workspaceFolders?.[0]?.uri.fsPath;
}

/** 执行 compassbase 命令并返回 JSON 结果 */
export async function execCommand<T>(args: string[]): Promise<T> {
  const binary = getBinaryPath();
  const projectDir = getProjectDir();

  const allArgs = ['--project-dir', projectDir || '.', '--json', ...args];

  return new Promise((resolve, reject) => {
    execFile(binary, allArgs, { timeout: 30000 }, (error, stdout, stderr) => {
      if (error) {
        reject(new Error(`CompassBase command failed: ${error.message}\n${stderr}`));
        return;
      }
      try {
        const result = JSON.parse(stdout);
        resolve(result as T);
      } catch (e) {
        reject(new Error(`Failed to parse CompassBase output: ${e}\nOutput: ${stdout}`));
      }
    });
  });
}

// ── 类型定义 ──

export interface StatusOutput {
  version: string;
  context: {
    estimation_strategy: string;
    estimated_tokens: number | null;
    threshold_tokens: number | null;
    usage_percent: number;
    threshold_level: string;
  };
  rules: {
    total: number;
    by_zone: {
      identity: number;
      workflow: number;
      constraints: number;
      context: number;
      domains: number;
    };
  };
  backup: {
    snapshot_count: number;
    last_backup: string | null;
  } | null;
  health: {
    status: string;
    checks: Array<{
      name: string;
      passed: boolean;
      message: string | null;
    }>;
  };
  statusline: string | null;
  plugins: {
    total: number;
    enabled: number;
    disabled: number;
  } | null;
}

export interface CheckOutput {
  version: string;
  summary: {
    total_rules: number;
    errors: number;
    warnings: number;
    info: number;
  };
  results: Array<{
    rule_id: string;
    severity: string;
    type: string;
    message: string;
    sources: Array<{ file: string; zone: string }> | null;
    suggestion: string | null;
  }>;
}

export interface AuditEntry {
  timestamp: string;
  event_type: string;
  actor: string;
  project_name: string;
  details: Record<string, unknown>;
}

export interface RuleSummary {
  id: string;
  zone: string;
  priority: number;
  description: string | null;
  file: string;
}

// ── 便捷方法 ──

export async function getStatus(): Promise<StatusOutput> {
  return execCommand<StatusOutput>(['status']);
}

export async function runCheck(): Promise<CheckOutput> {
  return execCommand<CheckOutput>(['check']);
}

export async function createBackup(): Promise<unknown> {
  return execCommand(['backup']);
}

export async function syncRules(agent: string): Promise<unknown> {
  return execCommand(['sync', '--agent', agent]);
}

export async function getAuditLog(limit: number = 20): Promise<AuditEntry[]> {
  return execCommand<AuditEntry[]>(['audit', '--limit', String(limit)]);
}

export async function listRules(zone?: string): Promise<RuleSummary[]> {
  const args = ['list-rules'];
  if (zone) {
    args.push('--zone', zone);
  }
  return execCommand<RuleSummary[]>(args);
}

/** Run statusline-ingest for a session */
export async function statuslineIngest(sessionId: string, projectDir?: string): Promise<StatuslineIngestResult> {
  const args = ['statusline-ingest', '--session-id', sessionId];
  if (projectDir) {
    args.push('--project-dir', projectDir);
  }
  return execCommand<StatuslineIngestResult>(args);
}

export interface StatuslineIngestResult {
  status: string;
  session_id: string;
  used_percentage: number;
  total_input_tokens: number;
  backup_triggered: boolean;
  compact_triggered: boolean;
}
