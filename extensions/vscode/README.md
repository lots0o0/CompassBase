# CompassBase VS Code Extension

CompassBase integration for Visual Studio Code.

## Features

- **Status Bar**: Shows context usage percentage and health status
- **Command Palette**: Check Rules, Show Status, Create Backup, Sync Rules, Show Audit Log
- **Rule Tree**: Sidebar view showing rules organized by zone
- **Audit View**: Recent audit log entries

## Requirements

- CompassBase CLI (`compassbase`) installed and in PATH, or configured via `compassbase.path` setting

## Configuration

- `compassbase.path`: Path to the compassbase binary (default: "compassbase")
- `compassbase.autoCheckOnSave`: Automatically run checks on rule file save (default: false)

## Development

```bash
npm install
npm run compile
# Press F5 in VS Code to launch Extension Development Host
```
