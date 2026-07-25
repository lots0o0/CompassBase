//! CompassBase VS Code Extension — Context Watcher
//! Monitors statusline-cache-*.json files for real-time context status updates

import * as vscode from 'vscode';
import * as fs from 'fs';
import * as path from 'path';
import { execFile } from 'child_process';
import { triggerCompact } from './compactTrigger';
import { refreshStatusBar } from './statusBar';
import { startJsonlWatcher } from './jsonlWatcher';

let watcher: vscode.Disposable | undefined;
let pollInterval: NodeJS.Timeout | undefined;

/** Context data parsed from statusline cache */
export interface ContextCacheData {
    session_id: string;
    model: { id: string; display_name: string };
    context_window: {
        total_input_tokens: number;
        total_output_tokens: number;
        context_window_size: number;
        used_percentage: number;
        current_usage: {
            input_tokens: number;
            output_tokens: number;
            cache_creation_input_tokens: number;
            cache_read_input_tokens: number;
        } | null;
    };
    workspace: { project_dir: string };
}

/** Start watching for statusline cache file changes */
export function startContextWatcher(context: vscode.ExtensionContext): void {
    const projectDir = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath;
    if (!projectDir) {
        return;
    }

    const contextDir = path.join(projectDir, 'CompassBase', 'context');

    // Ensure directory exists
    if (!fs.existsSync(contextDir)) {
        fs.mkdirSync(contextDir, { recursive: true });
    }

    // Use fs.watch for immediate file change detection
    try {
        const fsWatcher = fs.watch(contextDir, (eventType, filename) => {
            if (filename && filename.startsWith('statusline-cache-') && filename.endsWith('.json')) {
                handleCacheFileChange(contextDir, filename);
            }
            if (filename && filename.startsWith('.compact-trigger-')) {
                handleCompactTrigger(contextDir, filename);
            }
        });
        watcher = { dispose: () => fsWatcher.close() };
        context.subscriptions.push(watcher);
    } catch {
        // fs.watch not available, fall back to polling
    }

    // Also poll every 5 seconds as a fallback (fs.watch can miss events on some platforms)
    pollInterval = setInterval(() => {
        checkLatestCache(contextDir);
    }, 5000);
    context.subscriptions.push({ dispose: () => { if (pollInterval) clearInterval(pollInterval); } });

    // Check if CLI version statusLine is providing cache data.
    // If not (VSCode plugin mode without stdin pipe), start the JSONL watcher
    // as a fallback data source for token usage information.
    const hasCliCache = hasStatuslineCache(contextDir);
    if (!hasCliCache) {
        startJsonlWatcher(context);
    }
}

/** Handle a statusline cache file change */
async function handleCacheFileChange(contextDir: string, filename: string): Promise<void> {
    const filePath = path.join(contextDir, filename);
    try {
        const data = readCacheFile(filePath);
        if (data) {
            refreshStatusBar();
        }
    } catch {
        // File may be in the middle of being written
    }
}

/** Handle a compact trigger signal file */
async function handleCompactTrigger(contextDir: string, filename: string): Promise<void> {
    const filePath = path.join(contextDir, filename);
    try {
        const content = fs.readFileSync(filePath, 'utf-8');
        const trigger = JSON.parse(content);
        const sessionId = trigger.session_id;

        if (sessionId) {
            await triggerCompact(sessionId);
        }

        // Clean up trigger file after processing
        try { fs.unlinkSync(filePath); } catch {}
    } catch {
        // Invalid trigger file, ignore
    }
}

/** Check the latest cache file (polling fallback) */
function checkLatestCache(contextDir: string): void {
    try {
        const files = fs.readdirSync(contextDir)
            .filter(f => f.startsWith('statusline-cache-') && f.endsWith('.json'))
            .map(f => ({
                name: f,
                mtime: fs.statSync(path.join(contextDir, f)).mtimeMs
            }))
            .sort((a, b) => b.mtime - a.mtime);

        if (files.length > 0) {
            refreshStatusBar();
        }
    } catch {
        // Directory may not exist yet
    }
}

/** Check if any statusline cache files exist (from CLI statusLine pipe) */
function hasStatuslineCache(contextDir: string): boolean {
    try {
        if (!fs.existsSync(contextDir)) return false;
        const files = fs.readdirSync(contextDir)
            .filter(f => f.startsWith('statusline-cache-') && f.endsWith('.json'));
        return files.length > 0;
    } catch {
        return false;
    }
}

/** Read and parse a cache file */
export function readCacheFile(filePath: string): ContextCacheData | null {
    try {
        const content = fs.readFileSync(filePath, 'utf-8');
        return JSON.parse(content) as ContextCacheData;
    } catch {
        return null;
    }
}

/** Get the latest cache file for the project */
export function getLatestCache(projectDir: string): ContextCacheData | null {
    const contextDir = path.join(projectDir, 'CompassBase', 'context');
    if (!fs.existsSync(contextDir)) {
        return null;
    }

    try {
        const files = fs.readdirSync(contextDir)
            .filter(f => f.startsWith('statusline-cache-') && f.endsWith('.json'))
            .map(f => ({
                name: f,
                path: path.join(contextDir, f),
                mtime: fs.statSync(path.join(contextDir, f)).mtimeMs
            }))
            .sort((a, b) => b.mtime - a.mtime);

        if (files.length === 0) {
            return null;
        }

        return readCacheFile(files[0].path);
    } catch {
        return null;
    }
}
