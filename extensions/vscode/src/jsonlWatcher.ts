//! CompassBase VS Code Extension — JSONL Watcher
//! Reads Claude Code's JSONL log files to extract token usage data
//! when statusLine stdin pipe is not available (VSCode plugin mode)

import * as vscode from 'vscode';
import * as fs from 'fs';
import * as path from 'path';
import * as os from 'os';
import { refreshStatusBar } from './statusBar';

// ── Types ──

/** Session metadata from ~/.claude/sessions/<pid>.json */
export interface JsonlSession {
    sessionId: string;
    cwd: string;
    entrypoint: string;
    pid: string;
}

/** Token usage data parsed from JSONL assistant messages */
export interface UsageData {
    input_tokens: number;
    output_tokens: number;
    cache_creation_input_tokens: number;
    cache_read_input_tokens: number;
}

/** Model context window sizes */
const MODEL_CONTEXT_SIZES: Record<string, number> = {
    'claude-opus': 1_000_000,
    'claude-sonnet': 200_000,
    'claude-haiku': 200_000,
};

const DEFAULT_CONTEXT_SIZE = 200_000;

// ── Path utilities ──

/** Get the Claude home directory (~/.claude) */
export function getClaudeHomeDir(): string {
    return path.join(os.homedir(), '.claude');
}

/**
 * Sanitize project path to match Claude Code's directory naming convention.
 * Claude Code replaces path separators with '-', colons with '-',
 * lowercases the drive letter, and replaces underscores with hyphens.
 * Example: /Users/foo/my-project → -Users-foo-my-project
 * Example: E:\real_project\CompassBase → e--real-project-CompassBase
 */
export function sanitizeProjectPath(projectDir: string): string {
    let sanitized = projectDir
        .replace(/\\/g, '/')
        .replace(/[/:]/g, '-');
    // Claude Code lowercases the drive letter on Windows
    if (/^[A-Z]/.test(sanitized)) {
        sanitized = sanitized[0].toLowerCase() + sanitized.slice(1);
    }
    // Claude Code replaces underscores with hyphens
    sanitized = sanitized.replace(/_/g, '-');
    return sanitized;
}

/**
 * Infer context window size from model ID.
 */
export function inferContextWindowSize(modelId: string): number {
    for (const [prefix, size] of Object.entries(MODEL_CONTEXT_SIZES)) {
        if (modelId.includes(prefix)) {
            return size;
        }
    }
    return DEFAULT_CONTEXT_SIZE;
}

/**
 * Get display name from model ID.
 * Falls back to the raw model ID for unrecognized models.
 */
export function getModelDisplayName(modelId: string): string {
    if (modelId.includes('opus')) return 'Opus';
    if (modelId.includes('sonnet')) return 'Sonnet';
    if (modelId.includes('haiku')) return 'Haiku';
    // Use the model ID itself as display name for non-Anthropic models
    return modelId || 'Unknown';
}

// ── Session discovery ──

/**
 * Scan ~/.claude/sessions/ to find VSCode sessions matching the current project.
 * Returns sessions sorted by most recent first.
 */
export function findVSCodeSessions(homeDir: string, projectDir: string): JsonlSession[] {
    const sessionsDir = path.join(homeDir, 'sessions');
    if (!fs.existsSync(sessionsDir)) {
        return [];
    }

    const normalizedProject = path.resolve(projectDir).replace(/\\/g, '/').toLowerCase();
    const sessions: JsonlSession[] = [];

    try {
        const entries = fs.readdirSync(sessionsDir);

        for (const entry of entries) {
            if (!entry.endsWith('.json')) continue;

            const filePath = path.join(sessionsDir, entry);
            try {
                const content = fs.readFileSync(filePath, 'utf-8');
                const data = JSON.parse(content);

                // Filter for VSCode sessions
                if (data.entrypoint !== 'claude-vscode') continue;

                // Match project directory (case-insensitive for Windows drive letters)
                const sessionCwd = (data.cwd || '').replace(/\\/g, '/').toLowerCase();
                if (sessionCwd && normalizedProject.startsWith(sessionCwd.replace(/\/$/, ''))) {
                    sessions.push({
                        sessionId: data.sessionId || data.session_id || '',
                        cwd: data.cwd || '',
                        entrypoint: data.entrypoint,
                        pid: entry.replace('.json', ''),
                    });
                }
            } catch {
                // Invalid JSON or unreadable file, skip
            }
        }
    } catch {
        // Cannot read sessions directory
    }

    return sessions;
}

// ── JSONL parsing ──

/**
 * Parse a JSONL file to extract the latest assistant message's usage data
 * and the model ID. Reads only the tail of the file for efficiency.
 */
export function parseLatestUsage(jsonlPath: string): { usage: UsageData; modelId: string } | null {
    if (!fs.existsSync(jsonlPath)) {
        return null;
    }

    try {
        const stat = fs.statSync(jsonlPath);
        const fileSize = stat.size;
        if (fileSize === 0) return null;

        // Read only the last 64KB — enough for several assistant messages
        const TAIL_SIZE = 64 * 1024;
        const readStart = Math.max(0, fileSize - TAIL_SIZE);
        const readLen = fileSize - readStart;

        const buf = Buffer.alloc(readLen);
        const fd = fs.openSync(jsonlPath, 'r');
        try {
            fs.readSync(fd, buf, 0, readLen, readStart);
        } finally {
            fs.closeSync(fd);
        }

        const content = buf.toString('utf-8');
        let lines = content.split('\n');

        // If we didn't read from the start, the first line may be incomplete — discard it
        if (readStart > 0 && lines.length > 1) {
            lines = lines.slice(1);
        }

        // Parse from the end to find the last assistant message
        let latestUsage: UsageData | null = null;
        let modelId = 'claude-sonnet'; // default

        for (let i = lines.length - 1; i >= 0; i--) {
            const line = lines[i].trim();
            if (!line) continue;
            try {
                const msg = JSON.parse(line);

                if (msg.type === 'assistant' && msg.message?.usage) {
                    const u = msg.message.usage;
                    latestUsage = {
                        input_tokens: u.input_tokens || 0,
                        output_tokens: u.output_tokens || 0,
                        cache_creation_input_tokens: u.cache_creation_input_tokens || 0,
                        cache_read_input_tokens: u.cache_read_input_tokens || 0,
                    };

                    // Extract model ID
                    if (msg.message?.model) {
                        modelId = msg.message.model;
                    }
                    break; // Found the latest, no need to continue
                }
            } catch {
                // Malformed line, skip
            }
        }

        if (!latestUsage) {
            return null;
        }

        return {
            usage: latestUsage,
            modelId,
        };
    } catch {
        return null;
    }
}

// ── Cache writing ──

/**
 * Write token usage data to statusline-cache format (compatible with CLI version).
 */
export function writeStatuslineCache(
    projectDir: string,
    sessionId: string,
    usage: UsageData,
    modelId: string,
    contextWindowSize: number
): string | null {
    const contextDir = path.join(projectDir, 'CompassBase', 'context');

    try {
        if (!fs.existsSync(contextDir)) {
            fs.mkdirSync(contextDir, { recursive: true });
        }

        const totalInputTokens = usage.input_tokens + usage.cache_creation_input_tokens + usage.cache_read_input_tokens;
        const usedPercentage = contextWindowSize > 0
            ? (totalInputTokens / contextWindowSize) * 100
            : 0;

        const cacheData = {
            session_id: sessionId,
            model: {
                id: modelId,
                display_name: getModelDisplayName(modelId),
            },
            context_window: {
                total_input_tokens: totalInputTokens,
                total_output_tokens: usage.output_tokens,
                context_window_size: contextWindowSize,
                used_percentage: Math.round(usedPercentage * 10) / 10,
                current_usage: {
                    input_tokens: usage.input_tokens,
                    output_tokens: usage.output_tokens,
                    cache_creation_input_tokens: usage.cache_creation_input_tokens,
                    cache_read_input_tokens: usage.cache_read_input_tokens,
                },
            },
            workspace: {
                project_dir: projectDir,
            },
            source: 'vscode-companion-jsonl',
        };

        const cachePath = path.join(contextDir, `statusline-cache-${sessionId}.json`);
        fs.writeFileSync(cachePath, JSON.stringify(cacheData, null, 2));

        return cachePath;
    } catch {
        return null;
    }
}

// ── Watcher lifecycle ──

let jsonlWatcher: fs.FSWatcher | undefined;
let jsonlPollInterval: NodeJS.Timeout | undefined;
let isStarted = false;

/**
 * Start the JSONL watcher for the given project.
 * Scans Claude Code sessions and watches for JSONL changes.
 */
export function startJsonlWatcher(context: vscode.ExtensionContext): void {
    if (isStarted) return;
    isStarted = true;

    const projectDir = vscode.workspace.workspaceFolders?.[0]?.uri.fsPath;
    if (!projectDir) return;

    const homeDir = getClaudeHomeDir();

    // Initial scan
    scanAndWrite(projectDir, homeDir);

    // Watch ~/.claude/projects/ directory for JSONL file changes
    const projectsDir = path.join(homeDir, 'projects');
    if (fs.existsSync(projectsDir)) {
        try {
            jsonlWatcher = fs.watch(projectsDir, { recursive: true }, (eventType, filename) => {
                if (filename && filename.endsWith('.jsonl')) {
                    scanAndWrite(projectDir, homeDir);
                }
            });
            context.subscriptions.push({ dispose: () => jsonlWatcher?.close() });
        } catch {
            // fs.watch not available or failed
        }
    }

    // Also watch sessions directory for new sessions
    const sessionsDir = path.join(homeDir, 'sessions');
    if (fs.existsSync(sessionsDir)) {
        try {
            const sessionsWatcher = fs.watch(sessionsDir, (eventType, filename) => {
                if (filename && filename.endsWith('.json')) {
                    scanAndWrite(projectDir, homeDir);
                }
            });
            context.subscriptions.push({ dispose: () => sessionsWatcher.close() });
        } catch {
            // fs.watch not available or failed
        }
    }

    // Polling fallback every 5 seconds
    jsonlPollInterval = setInterval(() => {
        scanAndWrite(projectDir, homeDir);
    }, 5000);
    context.subscriptions.push({ dispose: () => { if (jsonlPollInterval) clearInterval(jsonlPollInterval); } });
}

/**
 * Stop the JSONL watcher.
 */
export function stopJsonlWatcher(): void {
    isStarted = false;
    if (jsonlWatcher) {
        jsonlWatcher.close();
        jsonlWatcher = undefined;
    }
    if (jsonlPollInterval) {
        clearInterval(jsonlPollInterval);
        jsonlPollInterval = undefined;
    }
}

/**
 * Scan Claude Code sessions and write the latest token usage as statusline cache.
 * Uses session ID to locate JSONL files directly — more reliable than path matching.
 * When multiple sessions exist, picks the most recently active one (by JSONL mtime).
 */
function scanAndWrite(projectDir: string, homeDir: string): void {
    const sessions = findVSCodeSessions(homeDir, projectDir);
    if (sessions.length === 0) return;

    const projectsDir = path.join(homeDir, 'projects');

    // Find the most recently active session by JSONL file mtime
    let bestSession: JsonlSession | null = null;
    let bestJsonlPath: string | null = null;
    let bestMtime = 0;

    for (const session of sessions) {
        if (!session.sessionId) continue;
        const jsonlPath = findJsonlBySessionId(projectsDir, session.sessionId);
        if (!jsonlPath) continue;

        try {
            const stat = fs.statSync(jsonlPath);
            if (stat.mtimeMs > bestMtime) {
                bestMtime = stat.mtimeMs;
                bestSession = session;
                bestJsonlPath = jsonlPath;
            }
        } catch {
            continue;
        }
    }

    if (!bestSession || !bestJsonlPath) return;

    // Parse latest usage from JSONL
    const result = parseLatestUsage(bestJsonlPath);
    if (!result) return;

    // Infer context window size from model ID
    const contextWindowSize = inferContextWindowSize(result.modelId);

    // Write to statusline cache
    const cachePath = writeStatuslineCache(
        projectDir,
        bestSession.sessionId,
        result.usage,
        result.modelId,
        contextWindowSize
    );

    if (cachePath) {
        // Refresh the status bar with new data
        refreshStatusBar();
    }
}

/**
 * Find a JSONL file by session ID across all project directories.
 * Claude Code stores logs as ~/.claude/projects/<sanitized-path>/<sessionId>.jsonl
 * We search by filename (session ID) rather than reconstructing the sanitized path,
 * which avoids fragile path-matching logic.
 */
function findJsonlBySessionId(projectsDir: string, sessionId: string): string | null {
    if (!fs.existsSync(projectsDir)) return null;

    const targetFile = `${sessionId}.jsonl`;

    try {
        const projectEntries = fs.readdirSync(projectsDir);
        for (const entry of projectEntries) {
            const candidateDir = path.join(projectsDir, entry);
            try {
                if (!fs.statSync(candidateDir).isDirectory()) continue;
            } catch { continue; }

            const candidateJsonl = path.join(candidateDir, targetFile);
            if (fs.existsSync(candidateJsonl)) {
                return candidateJsonl;
            }
        }
    } catch {
        // Cannot read projects directory
    }

    return null;
}
