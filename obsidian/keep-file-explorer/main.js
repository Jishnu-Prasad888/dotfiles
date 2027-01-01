const { Plugin } = require("obsidian");

const TYPE = "file-explorer";

module.exports = class KeepFileExplorer extends Plugin {
  onload() {
    this.app.workspace.onLayoutReady(() => {
      this.guardCloseCommand();
      this.restoreExplorer();
    });
  }

  // Ctrl+W does nothing while the file explorer is the active pane.
  guardCloseCommand() {
    const command = this.app.commands?.commands?.["workspace:close"];
    if (!command?.checkCallback) return;
    const original = command.checkCallback;
    const workspace = this.app.workspace;
    const guarded = function (checking) {
      if (workspace.activeLeaf?.view?.getViewType() === TYPE) return true;
      return original.call(this, checking);
    };
    command.checkCallback = guarded;
    this.register(() => {
      if (command.checkCallback === guarded) command.checkCallback = original;
    });
  }

  async restoreExplorer() {
    const { workspace } = this.app;
    if (workspace.getLeavesOfType(TYPE).length) return;
    const leaf = workspace.getLeftLeaf(false);
    if (!leaf) return;
    await leaf.setViewState({ type: TYPE, active: true });
    await workspace.revealLeaf(leaf);
  }
};
