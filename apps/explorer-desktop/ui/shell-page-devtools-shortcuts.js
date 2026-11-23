/** CPF-8 ED-4 — F12 / delegated ⌥⌘I → sayfa Elements dock (verify-cpf8-ed4-elements-shortcut.mjs). */

export const CPF8_ED4_ELEMENTS_SHORTCUT_CONTRACT = "cpf8-ed4-elements-shortcut-v1";

export function initPageDevToolsShortcuts({
  invoke,
  mountPageInspector,
  mountPageConsole,
  mountPageSources,
  mountPageNetwork,
  mountPagePerformance,
  mountPageMemory,
  mountPageLighthouse,
  showNavError,
}) {
  const tryOpenPageInspector = async () => {
    try {
      const s = await invoke("devtools_status");
      if (!s?.enabled) {
        return false;
      }
      await mountPageInspector?.();
      document.documentElement.dataset.cpf8PageInspectorShortcut = "1";
      document.documentElement.dataset.cpf8Ed4ElementsShortcut = CPF8_ED4_ELEMENTS_SHORTCUT_CONTRACT;
      return true;
    } catch (err) {
      showNavError?.(String(err));
      return true;
    }
  };

  const tryOpenPageConsole = async () => {
    try {
      const s = await invoke("devtools_status");
      if (!s?.enabled) {
        return false;
      }
      await mountPageConsole?.();
      document.documentElement.dataset.cpf8PageConsoleShortcut = "1";
      return true;
    } catch (err) {
      showNavError?.(String(err));
      return true;
    }
  };

  const tryOpenPageSources = async () => {
    try {
      const s = await invoke("devtools_status");
      if (!s?.enabled) {
        return false;
      }
      await mountPageSources?.();
      document.documentElement.dataset.cpf8PageSourcesShortcut = "1";
      return true;
    } catch (err) {
      showNavError?.(String(err));
      return true;
    }
  };

  const tryOpenPageNetwork = async () => {
    try {
      const s = await invoke("devtools_status");
      if (!s?.enabled) {
        return false;
      }
      await mountPageNetwork?.();
      document.documentElement.dataset.cpf8PageNetworkShortcut = "1";
      return true;
    } catch (err) {
      showNavError?.(String(err));
      return true;
    }
  };

  window.__lertivaTryPageDevToolsShortcut = tryOpenPageInspector;
  window.__lertivaTryPageConsoleShortcut = tryOpenPageConsole;
  window.__lertivaTryPageSourcesShortcut = tryOpenPageSources;
  const tryOpenPagePerformance = async () => {
    try {
      const s = await invoke("devtools_status");
      if (!s?.enabled) return false;
      await mountPagePerformance?.();
      document.documentElement.dataset.cpf8PagePerfShortcut = "1";
      return true;
    } catch (err) {
      showNavError?.(String(err));
      return true;
    }
  };

  const tryOpenPageMemory = async () => {
    try {
      const s = await invoke("devtools_status");
      if (!s?.enabled) return false;
      await mountPageMemory?.();
      document.documentElement.dataset.cpf8PageMemoryShortcut = "1";
      return true;
    } catch (err) {
      showNavError?.(String(err));
      return true;
    }
  };

  window.__lertivaTryPageNetworkShortcut = tryOpenPageNetwork;
  window.__lertivaTryPagePerformanceShortcut = tryOpenPagePerformance;
  const tryOpenPageLighthouse = async () => {
    try {
      const s = await invoke("devtools_status");
      if (!s?.enabled) return false;
      await mountPageLighthouse?.();
      document.documentElement.dataset.cpf8PageLighthouseShortcut = "1";
      return true;
    } catch (err) {
      showNavError?.(String(err));
      return true;
    }
  };

  window.__lertivaTryPageMemoryShortcut = tryOpenPageMemory;
  window.__lertivaTryPageLighthouseShortcut = tryOpenPageLighthouse;

  document.addEventListener("keydown", (ev) => {
    if (ev.defaultPrevented) return;
    if (ev.key === "F12") {
      ev.preventDefault();
      tryOpenPageInspector();
      return;
    }
    if (ev.altKey && ev.metaKey && ev.key.toLowerCase() === "j") {
      ev.preventDefault();
      tryOpenPageConsole();
      return;
    }
    if (ev.altKey && ev.metaKey && ev.key.toLowerCase() === "s") {
      ev.preventDefault();
      tryOpenPageSources();
      return;
    }
    if (ev.altKey && ev.metaKey && ev.key.toLowerCase() === "n") {
      ev.preventDefault();
      tryOpenPageNetwork();
      return;
    }
    if (ev.altKey && ev.metaKey && ev.key.toLowerCase() === "p") {
      ev.preventDefault();
      tryOpenPagePerformance();
      return;
    }
    if (ev.altKey && ev.metaKey && ev.key.toLowerCase() === "m") {
      ev.preventDefault();
      tryOpenPageMemory();
      return;
    }
    if (ev.altKey && ev.metaKey && ev.key.toLowerCase() === "l") {
      ev.preventDefault();
      tryOpenPageLighthouse();
    }
  });

  return {
    tryOpenPageInspector,
    tryOpenPageConsole,
    tryOpenPageSources,
    tryOpenPageNetwork,
    tryOpenPagePerformance,
    tryOpenPageMemory,
    tryOpenPageLighthouse,
  };
}