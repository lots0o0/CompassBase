//! CompassBase VS Code Extension — 状态栏
//! Displays real-time context usage from statusline cache files

import * as vscode from 'vscode';
import * as client from './client';
import { getLatestCache } from './contextWatcher';

let statusBarItem: vscode.StatusBarItem;

/** 创建状态栏项 */
export function createStatusBar(context: vscode.ExtensionContext): void {
  statusBarItem = vscode.window.createStatusBarItem(
    vscode.StatusBarAlignment.Left,
    50
  );
  statusBarItem.command = 'compassbase.status';
  statusBarItem.text = '$(compass) CB';
  statusBarItem.tooltip = 'CompassBase — Click for status';
  statusBarItem.show();
  context.subscriptions.push(statusBarItem);

  // 初始更新
  updateStatusBar();

  // 定期刷新（每 5 秒 — 使用缓存文件比轮询 CLI 更快）
  const interval = setInterval(updateStatusBar, 5_000);
  context.subscriptions.push({ dispose: () => clearInterval(interval) });
}

/** 更新状态栏 */
async function updateStatusBar(): Promise<void> {
  // 优先从 statusline 缓存文件读取实时数据
  const projectDir = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath;
  if (projectDir) {
    const cache = getLatestCache(projectDir);
    if (cache) {
      const pct = Math.floor(cache.context_window.used_percentage || 0);
      const model = cache.model.display_name || 'Unknown';
      const ctxSize = cache.context_window.context_window_size;
      const ctxLabel = ctxSize >= 1000000 ? '1M' : '200K';

      const icon = pct >= 95 ? '$(error)' :
                   pct >= 90 ? '$(alert)' :
                   pct >= 80 ? '$(warning)' :
                   '$(check)';

      // Build progress bar
      const filled = Math.floor(pct / 10);
      const bar = '▓'.repeat(filled) + '░'.repeat(10 - filled);

      statusBarItem.text = `${icon} CB [${model}] ${bar} ${pct}% ctx:${ctxLabel}`;
      statusBarItem.tooltip = `CompassBase — Context Usage\nModel: ${model}\nUsage: ${cache.context_window.used_percentage?.toFixed(1) || '0.0'}%\nTokens: ${cache.context_window.total_input_tokens} / ${ctxSize}\nSession: ${cache.session_id}`;
      statusBarItem.show();
      return;
    }
  }

  // Fallback: poll compassbase CLI
  try {
    const status = await client.getStatus();
    const usage = status.context.usage_percent;
    const level = status.context.threshold_level;

    const icon = level === 'normal' ? '$(check)' :
                 level === 'warn' ? '$(warning)' :
                 level === 'compact' ? '$(alert)' :
                 '$(error)';

    statusBarItem.text = `${icon} CB ${usage.toFixed(0)}%`;
    statusBarItem.tooltip = `CompassBase\nUsage: ${usage.toFixed(1)}%\nLevel: ${level}\nRules: ${status.rules.total}\nHealth: ${status.health.status}`;
    statusBarItem.show();
  } catch {
    statusBarItem.text = '$(compass) CB';
    statusBarItem.tooltip = 'CompassBase — Not available';
    statusBarItem.show();
  }
}

/** 手动刷新状态栏 */
export function refreshStatusBar(): void {
  updateStatusBar();
}
