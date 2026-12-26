// Adds a Copy button beside every <pre data-wiz-copy>. Without scripts the command can still be selected.
(() => {
  "use strict";
  if (!navigator.clipboard) return;
  for (const command of document.querySelectorAll("pre[data-wiz-copy]")) {
    const row = document.createElement("div");
    row.className = "wiz-copy";
    const button = document.createElement("button");
    button.type = "button";
    button.textContent = "Copy";
    const status = document.createElement("span");
    status.className = "wiz-copy-status";
    status.setAttribute("role", "status");
    let timer;
    button.addEventListener("click", async () => {
      let result = "Copied";
      try {
        await navigator.clipboard.writeText(command.textContent.trim());
      } catch {
        result = "Not copied";
      }
      button.textContent = result;
      status.textContent = result;
      clearTimeout(timer);
      timer = setTimeout(() => {
        button.textContent = "Copy";
        status.textContent = "";
      }, 2000);
    });
    command.before(row);
    row.append(command, button, status);
  }
})();
