import { PluginSettingTab, Setting, type App } from "obsidian";
import type ParabokPlugin from "./main.ts";

export interface ParabokSettings {
  binary: string;
  repo: string;
}

export const DEFAULT_SETTINGS: ParabokSettings = {
  binary: "parabok",
  repo: "",
};

export class ParabokSettingTab extends PluginSettingTab {
  constructor(
    app: App,
    private plugin: ParabokPlugin,
  ) {
    super(app, plugin);
  }

  display(): void {
    const { containerEl } = this;
    containerEl.empty();
    new Setting(containerEl)
      .setName("parabok binary")
      .setDesc("Path to the standalone executable. Cargo is not required.")
      .addText((text) =>
        text.setValue(this.plugin.settings.binary).onChange(async (value) => {
          this.plugin.settings.binary = value.trim() || "parabok";
          await this.plugin.saveSettings();
        }),
      );
    new Setting(containerEl)
      .setName("repository")
      .setDesc("Folder that contains .parabok. Empty uses the vault folder.")
      .addText((text) =>
        text.setValue(this.plugin.settings.repo).onChange(async (value) => {
          this.plugin.settings.repo = value.trim();
          await this.plugin.saveSettings();
        }),
      );
  }
}
