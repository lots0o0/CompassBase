//! CompassBase VS Code Extension — 规则树视图

import * as vscode from 'vscode';
import * as client from '../client';

/** 规则树节点类型 */
type TreeItem = ZoneItem | RuleItem;

class ZoneItem extends vscode.TreeItem {
  constructor(
    public readonly zone: string,
    public readonly count: number,
  ) {
    super(zone, vscode.TreeItemCollapsibleState.Expanded);
    this.description = `${count} rules`;
    this.iconPath = new vscode.ThemeIcon('folder');
    this.contextValue = 'zone';
  }
}

class RuleItem extends vscode.TreeItem {
  constructor(
    public readonly rule: client.RuleSummary,
  ) {
    super(rule.id, vscode.TreeItemCollapsibleState.None);
    this.description = rule.description || '';
    this.iconPath = new vscode.ThemeIcon('file-text');
    this.contextValue = 'rule';
    this.tooltip = `${rule.id}\nZone: ${rule.zone}\nPriority: ${rule.priority}`;

    // 点击打开规则文件
    this.command = {
      command: 'vscode.open',
      title: 'Open Rule File',
      arguments: [vscode.Uri.file(rule.file)],
    };
  }
}

/** 规则树数据提供者 */
export class RuleTreeProvider implements vscode.TreeDataProvider<TreeItem> {
  private _onDidChangeTreeData = new vscode.EventEmitter<TreeItem | undefined>();
  readonly onDidChangeTreeData = this._onDidChangeTreeData.event;

  refresh(): void {
    this._onDidChangeTreeData.fire(undefined);
  }

  getTreeItem(element: TreeItem): vscode.TreeItem {
    return element;
  }

  getChildren(element?: TreeItem): vscode.ProviderResult<TreeItem[]> {
    if (!element) {
      // 根级别：显示 5 个 zone
      return this.getZones();
    }

    if (element instanceof ZoneItem) {
      return this.getRulesForZone(element.zone);
    }

    return [];
  }

  private async getZones(): Promise<ZoneItem[]> {
    try {
      const status = await client.getStatus();
      const zones = [
        { name: 'identity', count: status.rules.by_zone.identity },
        { name: 'workflow', count: status.rules.by_zone.workflow },
        { name: 'constraints', count: status.rules.by_zone.constraints },
        { name: 'context', count: status.rules.by_zone.context },
        { name: 'domains', count: status.rules.by_zone.domains },
      ];
      return zones.map(z => new ZoneItem(z.name, z.count));
    } catch {
      return [];
    }
  }

  private async getRulesForZone(zone: string): Promise<RuleItem[]> {
    try {
      const rules = await client.listRules(zone);
      return rules.map(r => new RuleItem(r));
    } catch {
      return [];
    }
  }
}
