//! CompassBase VS Code Extension — 命令面板命令

import * as vscode from 'vscode';
import * as client from './client';
import { refreshStatusBar } from './statusBar';

/** 注册所有命令 */
export function registerCommands(context: vscode.ExtensionContext): void {
  // Check Rules
  context.subscriptions.push(
    vscode.commands.registerCommand('compassbase.check', async () => {
      try {
        const output = await client.runCheck();
        const errors = output.summary.errors;
        const warnings = output.summary.warnings;

        if (errors === 0 && warnings === 0) {
          vscode.window.showInformationMessage(
            `✅ All rules passed (${output.summary.total_rules} rules)`
          );
        } else {
          const message = `⚠️ Check found ${errors} errors, ${warnings} warnings`;
          const detail = output.results
            .slice(0, 5)
            .map(r => `[${r.severity}] ${r.message}`)
            .join('\n');

          vscode.window.showWarningMessage(
            message,
            { modal: false, detail },
            'Show Details'
          ).then(choice => {
            if (choice === 'Show Details') {
              const channel = vscode.window.createOutputChannel('CompassBase Check');
              channel.clear();
              channel.appendLine(JSON.stringify(output, null, 2));
              channel.show();
            }
          });
        }
      } catch (e) {
        vscode.window.showErrorMessage(`Check failed: ${e}`);
      }
    })
  );

  // Show Status
  context.subscriptions.push(
    vscode.commands.registerCommand('compassbase.status', async () => {
      try {
        const status = await client.getStatus();
        const channel = vscode.window.createOutputChannel('CompassBase Status');
        channel.clear();
        channel.appendLine(JSON.stringify(status, null, 2));
        channel.show();

        refreshStatusBar();
      } catch (e) {
        vscode.window.showErrorMessage(`Status failed: ${e}`);
      }
    })
  );

  // Create Backup
  context.subscriptions.push(
    vscode.commands.registerCommand('compassbase.backup', async () => {
      try {
        await client.createBackup();
        vscode.window.showInformationMessage('💾 Backup snapshot created');
      } catch (e) {
        vscode.window.showErrorMessage(`Backup failed: ${e}`);
      }
    })
  );

  // Sync Rules
  context.subscriptions.push(
    vscode.commands.registerCommand('compassbase.sync', async () => {
      const agent = await vscode.window.showQuickPick(
        ['claude-code', 'cursor'],
        { placeHolder: 'Select target agent' }
      );
      if (!agent) { return; }

      try {
        await client.syncRules(agent);
        vscode.window.showInformationMessage(`🔄 Rules synced to ${agent}`);
      } catch (e) {
        vscode.window.showErrorMessage(`Sync failed: ${e}`);
      }
    })
  );

  // Show Audit Log
  context.subscriptions.push(
    vscode.commands.registerCommand('compassbase.audit', async () => {
      try {
        const entries = await client.getAuditLog(50);
        const channel = vscode.window.createOutputChannel('CompassBase Audit');
        channel.clear();

        if (entries.length === 0) {
          channel.appendLine('No audit entries found.');
        } else {
          for (const entry of entries) {
            const ts = entry.timestamp.substring(0, 19);
            channel.appendLine(
              `${ts} [${entry.event_type}] ${entry.actor} → ${entry.project_name}`
            );
          }
        }

        channel.show();
      } catch (e) {
        vscode.window.showErrorMessage(`Audit failed: ${e}`);
      }
    })
  );
}
