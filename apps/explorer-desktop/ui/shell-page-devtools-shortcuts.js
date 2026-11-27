/** CPF-8 ED-4 — F12 / delegated ⌥⌘I → sayfa Elements dock (verify-cpf8-ed4-elements-shortcut.mjs). */

import { dispatchShellShortcutKey } from "./shell-shortcut-dispatch.js";
import { notifyPageDevToolsDisabledIfNeeded } from "./shell-devtools-entry-hints.js";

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
  mountPageApplication,
  mountPagePrivacy,
  mountPageRecorder,
  showNavError,
}) {
  const tryOpenPageInspector = async () => {
    try {
      const s = await invoke("devtools_status");
      if (!notifyPageDevToolsDisabledIfNeeded(Boolean(s?.enabled))) {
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
      if (!notifyPageDevToolsDisabledIfNeeded(Boolean(s?.enabled))) {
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
      if (!notifyPageDevToolsDisabledIfNeeded(Boolean(s?.enabled))) {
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
      if (!notifyPageDevToolsDisabledIfNeeded(Boolean(s?.enabled))) {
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
      if (!notifyPageDevToolsDisabledIfNeeded(Boolean(s?.enabled))) return false;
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
      if (!notifyPageDevToolsDisabledIfNeeded(Boolean(s?.enabled))) return false;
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
      if (!notifyPageDevToolsDisabledIfNeeded(Boolean(s?.enabled))) return false;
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

  const tryOpenPageApplication = async () => {
    try {
      const s = await invoke("devtools_status");
      if (!notifyPageDevToolsDisabledIfNeeded(Boolean(s?.enabled))) return false;
      await mountPageApplication?.();
      document.documentElement.dataset.cpf8Dt8ApplicationShortcut = "1";
      return true;
    } catch (err) {
      showNavError?.(String(err));
      return true;
    }
  };

  const tryOpenPagePrivacy = async () => {
    try {
      const s = await invoke("devtools_status");
      if (!notifyPageDevToolsDisabledIfNeeded(Boolean(s?.enabled))) return false;
      await mountPagePrivacy?.();
      document.documentElement.dataset.cpf8Dt8PrivacyShortcut = "1";
      return true;
    } catch (err) {
      showNavError?.(String(err));
      return true;
    }
  };

  const tryOpenPageRecorder = async () => {
    try {
      const s = await invoke("devtools_status");
      if (!notifyPageDevToolsDisabledIfNeeded(Boolean(s?.enabled))) return false;
      await mountPageRecorder?.();
      document.documentElement.dataset.cpf8Dt11RecorderShortcut = "1";
      return true;
    } catch (err) {
      showNavError?.(String(err));
      return true;
    }
  };

  window.__lertivaTryPageApplicationShortcut = tryOpenPageApplication;
  window.__lertivaTryPagePrivacyShortcut = tryOpenPagePrivacy;
  window.__lertivaTryPageRecorderShortcut = tryOpenPageRecorder;

  document.addEventListener("keydown", (ev) => {
    if (ev.defaultPrevented) return;
    const chord = ev.altKey && ev.metaKey;
    if (ev.key !== "F12" && !chord) return;
    ev.preventDefault();
    dispatchShellShortcutKey(ev);
  });

  return {
    tryOpenPageInspector,
    tryOpenPageConsole,
    tryOpenPageSources,
    tryOpenPageNetwork,
    tryOpenPagePerformance,
    tryOpenPageMemory,
    tryOpenPageLighthouse,
    tryOpenPageApplication,
    tryOpenPagePrivacy,
    tryOpenPageRecorder,
  };
}