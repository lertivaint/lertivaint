/** CPF-8 SC — kabuk WebView inspector ≠ sayfa DevTools (verify-cpf8-sc0-shell-dev-console.mjs). */

export const CPF8_SC_SHELL_DEV_CONSOLE_CONTRACT = "cpf8-sc-shell-dev-console-100-v1";

const WIRED = new Set();

export function registerShellDevConsoleRouting({ invoke, showNavError, translate, writeStatus }) {
  const status = (text) => {
    if (writeStatus) writeStatus(text);
  };

  const openShellWebInspector = async () => {
    await invoke("shell_open_web_inspector");
    document.documentElement.dataset.cpf8ShellWebInspector = "1";
    window.__lertivaMarkDevToolsSurface?.("shell");
    status(translate("shell-fluidity-diag-shell-inspector-hint"));
  };

  const openPageDevToolsFromFluidity = async () => {
    const mount = window.__lertivaMountPageDevToolsDock;
    const s = await invoke("devtools_status");
    if (!s?.enabled) {
      if (typeof window.__lertivaNotifyPageDevToolsDisabled === "function") {
        window.__lertivaNotifyPageDevToolsDisabled();
      } else {
        status(translate("devtools-open-page-disabled"));
      }
      return;
    }
    if (typeof mount !== "function") {
      status(translate("shell-fluidity-diag-page-devtools-unavailable"));
      return;
    }
    await mount();
    document.documentElement.dataset.cpf8FluidityPageDevTools = "1";
    document.documentElement.dataset.cpf8ScShellDevConsole = CPF8_SC_SHELL_DEV_CONSOLE_CONTRACT;
    status(translate("shell-fluidity-diag-page-devtools-opened"));
  };

  window.__lertivaOpenShellWebInspector = openShellWebInspector;
  window.__lertivaOpenFluidityPageDevTools = openPageDevToolsFromFluidity;

  const bind = (id, fn) => {
    if (WIRED.has(id)) return;
    const el = document.getElementById(id);
    if (!el) return;
    WIRED.add(id);
    el.addEventListener("click", () => {
      fn().catch((err) => {
        if (showNavError) showNavError(String(err));
        else status(String(err));
      });
    });
  };

  const syncPageDevToolsButton = async () => {
  const pageBtn = document.getElementById("shell-fluidity-diag-page-devtools");
  const overlayBtn = document.getElementById("shell-fluidity-diag-overlay-page-devtools");
    try {
      const s = await invoke("devtools_status");
      const disabled = !s?.enabled;
      if (pageBtn) pageBtn.disabled = disabled;
      if (overlayBtn) overlayBtn.disabled = disabled;
    } catch {
      if (pageBtn) pageBtn.disabled = true;
      if (overlayBtn) overlayBtn.disabled = true;
    }
  };

  bind("shell-fluidity-diag-shell-inspector", openShellWebInspector);
  bind("shell-fluidity-diag-page-devtools", openPageDevToolsFromFluidity);
  bind("shell-fluidity-diag-overlay-shell-inspector", openShellWebInspector);
  bind("shell-fluidity-diag-overlay-page-devtools", openPageDevToolsFromFluidity);

  syncPageDevToolsButton().catch(() => {});
  window.__lertivaSyncFluidityPageDevToolsButtons = syncPageDevToolsButton;

  return { openShellWebInspector, openPageDevToolsFromFluidity, syncPageDevToolsButton };
}