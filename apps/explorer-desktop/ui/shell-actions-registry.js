/**
 * Shell eylemleri — overflow menü ve araç çubuğu main.js yüklenmeden önce çağırabilir.
 */
(function () {
  const actions = {};
  window.__lertivaShellActions = actions;

  const HOME = "https://newtab.lertivaint/";
  const DOWNLOADS_HOME = "https://downloads.lertivaint/";

  async function shellEarlyNavigateEmbedded(url) {
    const fn = window.__TAURI__?.core?.invoke;
    if (typeof window.__lertivaShellNavigateUrl === "function") {
      await window.__lertivaShellNavigateUrl(url);
      return;
    }
    if (typeof fn !== "function") {
      throw new Error("Tauri invoke yok");
    }
    const view = await fn("navigate", { url });
    await window.__lertivaApplyNavigateView?.(view);
  }

  actions.openChromeDownloadsMenu = async function shellEarlyOpenDownloadsMenu() {
    window.__lertivaCloseChromeOverflowMenu?.();
    window.__lertivaDismissChromeSidePanel?.();
    try {
      await shellEarlyNavigateEmbedded(DOWNLOADS_HOME);
    } catch (err) {
      console.warn("[shell-actions] downloads navigate", err);
      window.__lertivaShowNavError?.(String(err));
    }
  };

  actions.newTab = async function shellEarlyNewTab() {
    const fn = window.__TAURI__?.core?.invoke;
    if (typeof fn !== "function") {
      throw new Error("Tauri invoke yok");
    }
    await fn("new_tab", { url: HOME });
    document.documentElement.dataset.earlyNewTab = "1";
  };
  document.documentElement.dataset.shellActionsReady = "1";

  window.__lertivaRegisterShellAction = function (name, fn) {
    if (typeof fn === "function") actions[name] = fn;
  };

  window.__lertivaRunShellAction = function (name, ...args) {
    const fn = actions[name];
    if (typeof fn === "function") {
      return fn(...args);
    }
    console.warn("[shell-actions] not ready:", name);
    return undefined;
  };
})();