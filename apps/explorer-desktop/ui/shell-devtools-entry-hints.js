/** CPF-8 DT-7 P0 — Kabuk (WebKit) vs sayfa (CEF/Chromium) DevTools giriş netliği. */

export const CPF8_DT7_P0_SHELL_PAGE_LABELS_CONTRACT = "cpf8-dt7-p0-shell-page-labels-v1";

function pageDevToolsNotifyOnce(fn) {
  if (typeof fn !== "function") return;
  const now = Date.now();
  const last = Number(document.documentElement.dataset.cpf8Dt7P0DisabledHintMs ?? "0");
  if (now - last < 2500) return;
  document.documentElement.dataset.cpf8Dt7P0DisabledHintMs = String(now);
  fn();
}

export function initDevToolsEntryHints({ translate, showNavError, openSettingsDevToolsPanel }) {
  if (document.documentElement.dataset.cpf8Dt7P0Boot === "1") return;
  document.documentElement.dataset.cpf8Dt7P0Boot = "1";
  document.documentElement.dataset.cpf8Dt7P0ShellPageLabels =
    CPF8_DT7_P0_SHELL_PAGE_LABELS_CONTRACT;

  window.__lertivaNotifyPageDevToolsDisabled = () => {
    pageDevToolsNotifyOnce(() => {
      showNavError?.(translate("devtools-open-page-disabled-settings"));
      openSettingsDevToolsPanel?.();
    });
  };

  window.__lertivaMarkDevToolsSurface = (surface) => {
    document.documentElement.dataset.devtoolsActiveSurface = surface;
  };
}

export async function isPageDevToolsEnabled(invoke) {
  try {
    const s = await invoke("devtools_status");
    return Boolean(s?.enabled);
  } catch {
    return false;
  }
}

export function notifyPageDevToolsDisabledIfNeeded(enabled) {
  if (!enabled) {
    window.__lertivaNotifyPageDevToolsDisabled?.();
  }
  return enabled;
}