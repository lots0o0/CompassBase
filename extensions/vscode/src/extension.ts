//! CompassBase VS Code Extension — 入口

import * as vscode from 'vscode';
import { createStatusBar, refreshStatusBar } from './statusBar';
import { registerCommands } from './commands';
import { RuleTreeProvider } from './views/ruleTree';
import { startContextWatcher } from './contextWatcher';

export function activate(context: vscode.ExtensionContext): void {
  console.log('CompassBase extension activated');

  // 创建状态栏
  createStatusBar(context);

  // 注册命令
  registerCommands(context);

  // 注册规则树视图
  const ruleTreeProvider = new RuleTreeProvider();
  const treeView = vscode.window.createTreeView('compassbase-rule-tree', {
    treeDataProvider: ruleTreeProvider,
    showCollapseAll: true,
  });
  context.subscriptions.push(treeView);

  // 注册刷新命令
  context.subscriptions.push(
    vscode.commands.registerCommand('compassbase.refreshRuleTree', () => {
      ruleTreeProvider.refresh();
      refreshStatusBar();
    })
  );

  // 启动 statusLine 缓存文件监听器
  startContextWatcher(context);

  // 可选：保存规则文件时自动检查
  context.subscriptions.push(
    vscode.workspace.onDidSaveTextDocument((doc) => {
      const autoCheck = vscode.workspace.getConfiguration('compassbase')
        .get<boolean>('autoCheckOnSave', false);

      if (autoCheck && doc.uri.fsPath.includes('CompassBase')) {
        vscode.commands.executeCommand('compassbase.check');
        ruleTreeProvider.refresh();
        refreshStatusBar();
      }
    })
  );
}

export function deactivate(): void {
  console.log('CompassBase extension deactivated');
}
