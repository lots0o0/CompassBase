//! CompassBase VS Code Extension — Compact Trigger
//! Automatically triggers /compact when context usage reaches threshold

import * as vscode from 'vscode';
import * as path from 'path';
import * as fs from 'fs';

/** Known Claude Code command IDs for triggering compact */
const COMPACT_COMMAND_IDS = [
    'claude-code.compact',
    'claude-code.compactContext',
    'claude.compact',
    'claude.compactContext',
];

/** Track which sessions have already triggered compact (in-memory dedup) */
const triggeredSessions = new Set<string>();

/**
 * Trigger compact for a session.
 *
 * Strategy (in order of preference):
 * 1. Try known VSCode command IDs from Claude Code extension
 * 2. Find Claude Code terminal and send /compact command
 * 3. Show notification with "Compact Now" button (fallback)
 */
export async function triggerCompact(sessionId: string): Promise<void> {
    // Dedup: don't trigger twice for the same session
    if (triggeredSessions.has(sessionId)) {
        return;
    }
    triggeredSessions.add(sessionId);

    // Strategy 1: Try VSCode commands
    for (const cmdId of COMPACT_COMMAND_IDS) {
        try {
            await vscode.commands.executeCommand(cmdId);
            vscode.window.showInformationMessage('CompassBase: /compact 已自动触发');
            return;
        } catch {
            // Command not available, try next
        }
    }

    // Strategy 2: Find Claude Code terminal and send /compact
    const terminals = vscode.window.terminals;
    for (const terminal of terminals) {
        if (terminal.name.toLowerCase().includes('claude')) {
            terminal.sendText('/compact');
            vscode.window.showInformationMessage('CompassBase: 已向 Claude Code 终端发送 /compact');
            return;
        }
    }

    // Strategy 3: Show notification with action button
    const choice = await vscode.window.showWarningMessage(
        'CompassBase: 上下文使用量已达压缩阈值，建议执行 /compact',
        'Compact Now',
        'Dismiss'
    );

    if (choice === 'Compact Now') {
        // Open a new terminal with Claude Code and send /compact
        const terminal = vscode.window.createTerminal('Claude Code');
        terminal.show();
        terminal.sendText('claude');
        // Wait for Claude Code to start, then send /compact
        await new Promise(resolve => setTimeout(resolve, 3000));
        terminal.sendText('/compact');
    }
}

/**
 * Check for compact trigger signal files and process them.
 * Called by the context watcher when a .compact-trigger-*.json file appears.
 */
export function checkCompactTriggers(contextDir: string): void {
    if (!fs.existsSync(contextDir)) {
        return;
    }

    try {
        const files = fs.readdirSync(contextDir)
            .filter(f => f.startsWith('.compact-trigger-') && f.endsWith('.json'));

        for (const file of files) {
            const filePath = path.join(contextDir, file);
            try {
                const content = fs.readFileSync(filePath, 'utf-8');
                const trigger = JSON.parse(content);
                const sessionId = trigger.session_id;

                if (sessionId) {
                    // Fire and forget - don't block the watcher
                    triggerCompact(sessionId);
                }

                // Clean up trigger file after processing
                fs.unlinkSync(filePath);
            } catch {
                // Invalid trigger file, try to clean up
                try { fs.unlinkSync(filePath); } catch {}
            }
        }
    } catch {
        // Directory may not be accessible
    }
}
