import { addIcon, Plugin } from "obsidian";
import { ParabokSettingTab, DEFAULT_SETTINGS, type ParabokSettings } from "./settings.ts";
import { ParabokView, VIEW_TYPE } from "./view.ts";

const PARABOK_ICON_SVG = `<polygon points="50,5 89,27 89,73 50,95 11,73 11,27" fill="none" stroke="currentColor" stroke-width="6" stroke-linejoin="round"/><path d="M50 17 C66 20 73 27 77 33 C77 47 77 56 77 67" fill="none" stroke="currentColor" stroke-width="3.5" stroke-linecap="round" opacity="0.85"/><path d="M36 70 V33 H52 C60 33 66 38 66 45 C66 52 60 57 52 57 H36" fill="none" stroke="currentColor" stroke-width="8" stroke-linecap="round" stroke-linejoin="round"/><circle cx="23" cy="67" r="4.5" fill="none" stroke="currentColor" stroke-width="2.5"/><circle cx="50" cy="17" r="4.5" fill="currentColor"/><circle cx="77" cy="33" r="4.5" fill="currentColor"/><circle cx="77" cy="67" r="4.5" fill="currentColor"/>`;

export default class ParabokPlugin extends Plugin {
  settings: ParabokSettings = DEFAULT_SETTINGS;

  async onload(): Promise<void> {
    await this.loadSettings();
    addIcon("parabok", PARABOK_ICON_SVG);
    this.registerView(VIEW_TYPE, (leaf) => new ParabokView(leaf, this));
    this.addSettingTab(new ParabokSettingTab(this.app, this));
    this.addRibbonIcon("parabok", "Open Parabok", () => {
      void this.activate();
    });
    this.addCommand({
      id: "open",
      name: "Open Parabok",
      callback: () => {
        void this.activate();
      },
    });
  }

  onunload(): void {
    this.app.workspace.detachLeavesOfType(VIEW_TYPE);
  }

  async loadSettings(): Promise<void> {
    this.settings = Object.assign({}, DEFAULT_SETTINGS, await this.loadData());
  }

  async saveSettings(): Promise<void> {
    await this.saveData(this.settings);
  }

  private async activate(): Promise<void> {
    const leaf = this.app.workspace.getRightLeaf(false);
    if (!leaf) return;
    await leaf.setViewState({ type: VIEW_TYPE, active: true });
    await this.app.workspace.revealLeaf(leaf);
  }
}
