/** NTP / gömülü iframe → kabuk DevTools ve diagnostik kısayol dağıtımı. */

export const SHELL_IFRAME_SHORTCUT_CONTRACT = "shell-iframe-shortcut-v1";
export const SHELL_CHROME_SHORTCUT_IFRAME_CONTRACT = "shell-iframe-chrome-shortcut-v1";

export function dispatchShellShortcutKey(detail) {
  if (!detail) return;
  const key = detail.key;
  const altKey = !!detail.altKey;
  const metaKey = !!detail.metaKey;

  if (key === "F12") {
    void window.__lertivaTryPageDevToolsShortcut?.();
    return;
  }
  if (!altKey || !metaKey) return;

  const lower = String(key).toLowerCase();
  if (lower === "i") {
    const tryPage = window.__lertivaTryPageDevToolsShortcut;
    if (typeof tryPage === "function") {
      tryPage().then((opened) => {
        if (!opened) window.__lertivaOpenFluidityDiag?.({ preferRuntime: true });
      });
    } else {
      window.__lertivaOpenFluidityDiag?.({ preferRuntime: true });
    }
    return;
  }
  if (lower === "f") {
    window.__lertivaOpenFluidityDiag?.();
    return;
  }
  if (lower === "j") void window.__lertivaTryPageConsoleShortcut?.();
  if (lower === "s") void window.__lertivaTryPageSourcesShortcut?.();
  if (lower === "n") void window.__lertivaTryPageNetworkShortcut?.();
  if (lower === "p") void window.__lertivaTryPagePerformanceShortcut?.();
  if (lower === "m") void window.__lertivaTryPageMemoryShortcut?.();
  if (lower === "l") void window.__lertivaTryPageLighthouseShortcut?.();
  if (lower === "a") void window.__lertivaTryPageApplicationShortcut?.();
  if (lower === "e") void window.__lertivaTryPagePrivacyShortcut?.();
  if (lower === "t") void window.__lertivaToggleDevToolsLertivaTimeline?.();
  if (lower === "r") void window.__lertivaTryPageRecorderShortcut?.();
}

export function initIframeShellShortcutForward(doc = document) {
  const root = doc.documentElement;
  if (!root || root.dataset.shellIframeShortcutForward === "1") return;
  root.dataset.shellIframeShortcutForward = "1";
  doc.addEventListener("keydown", (ev) => {
    if (ev.defaultPrevented) return;
    const chord = ev.altKey && ev.metaKey;
    const mod = ev.ctrlKey || ev.metaKey;
    if (ev.key === "F12" || chord) {
      ev.preventDefault();
      window.parent?.postMessage?.(
        {
          type: "lertivaint-shell-shortcut",
          contract: SHELL_IFRAME_SHORTCUT_CONTRACT,
          key: ev.key,
          altKey: ev.altKey,
          metaKey: ev.metaKey,
          ctrlKey: ev.ctrlKey,
          shiftKey: ev.shiftKey,
        },
        "*",
      );
      return;
    }
    // Chrome: Ctrl+L vb. sayfa iframe odaktayken de omnibox’a gider (B2.1 / CPF-4).
    if ((mod && !ev.altKey) || (ev.altKey && ev.key === "Home")) {
      ev.preventDefault();
      window.parent?.postMessage?.(
        {
          type: "lertivaint-shell-chrome-shortcut",
          contract: SHELL_CHROME_SHORTCUT_IFRAME_CONTRACT,
          key: ev.key,
          altKey: ev.altKey,
          metaKey: ev.metaKey,
          ctrlKey: ev.ctrlKey,
          shiftKey: ev.shiftKey,
        },
        "*",
      );
    }
  });
}