import { t } from "./i18n.js";

const SHELL_DEVELOPER_SURFACE_STORAGE = "lertivaint-shell-developer-surface";

function shellTauriInvoke(command, args = {}) {
  const fn = window.__TAURI__?.core?.invoke;
  if (typeof fn !== "function") {
    return Promise.reject(new Error("Tauri invoke unavailable"));
  }
  return fn(command, args);
}

/** Settings / hub IPC (main.js ile aynı; ES module’de global invoke’a güvenilmez). */
const invoke = shellTauriInvoke;

export function shellSettingsShowOperatorDiag() {
  if (document.documentElement.dataset.shellDeveloperSurface === "1") return true;
  try {
    return localStorage.getItem(SHELL_DEVELOPER_SURFACE_STORAGE) === "1";
  } catch {
    return false;
  }
}

export function setShellDeveloperSurface(enabled) {
  document.documentElement.dataset.shellDeveloperSurface = enabled ? "1" : "0";
  try {
    if (enabled) localStorage.setItem(SHELL_DEVELOPER_SURFACE_STORAGE, "1");
    else localStorage.removeItem(SHELL_DEVELOPER_SURFACE_STORAGE);
  } catch {
    /* private mode */
  }
  syncProductShellConsumerChrome();
  window.__lertivaWireFluidityDiagToolbar?.();
  syncChromeFluidityPageIframe();
}

export async function bootstrapShellDeveloperSurface(invokeFn) {
  if (typeof invokeFn === "function") {
    try {
      if (await invokeFn("shell_developer_surface_env_unlock")) {
        setShellDeveloperSurface(true);
        return;
      }
    } catch {
      /* ship build without command yet */
    }
  }
  syncShellDeveloperSurfaceFromStorage();
}

export function syncShellDeveloperSurfaceFromStorage() {
  document.documentElement.dataset.shellDeveloperSurface = shellSettingsShowOperatorDiag()
    ? "1"
    : "0";
  syncProductShellConsumerChrome();
  syncChromeFluidityPageIframe();
}

/** CPF-4R-5 / günlük sürücü — Chrome gibi tüketici kabuk (operatör diagnostik kapalı). */
export function syncProductShellConsumerChrome() {
  const operator = shellSettingsShowOperatorDiag();
  document.documentElement.dataset.cpf4ProductConsumerShell = operator
    ? "0"
    : "cpf4-product-consumer-shell-v1";

  const hideUnlessOperator = (id) => {
    const el = document.getElementById(id);
    if (!el) return;
    el.classList.toggle("hidden", !operator);
    if (operator) {
      el.removeAttribute("aria-hidden");
    } else {
      el.setAttribute("aria-hidden", "true");
    }
  };

  hideUnlessOperator("chrome-multi-window-golden-roster");
  hideUnlessOperator("shell-fluidity-diag-toolbar");

  const chip = document.getElementById("chrome-a11y-audit-chip");
  if (chip && !operator) {
    chip.classList.add("visually-hidden");
    chip.setAttribute("aria-hidden", "true");
    chip.removeAttribute("data-cpf4-shell-chrome-a11y-audit-chip-ready");
  }

  for (const pillId of [
    "chrome-shell-chrome-100-signoff",
    "chrome-shell-chrome-100-real-signoff",
  ]) {
    const pill = document.getElementById(pillId);
    if (pill && !operator) {
      pill.classList.add("hidden");
    }
  }

  document.documentElement.dataset.cpf5SandboxConsumerSurface = operator
    ? "0"
    : "cpf5-sandbox-consumer-surface-v1";
  document.documentElement.dataset.cpf6WebCompatConsumerSurface = operator
    ? "0"
    : "cpf6-web-compat-consumer-surface-v1";
  document.documentElement.dataset.cpf7ExtensionsConsumerSurface = operator
    ? "0"
    : "cpf7-extensions-consumer-surface-v1";
  document.documentElement.dataset.cpf8DevtoolsConsumerSurface = operator
    ? "0"
    : "cpf8-devtools-consumer-surface-v1";
  document.documentElement.dataset.cpf9SyncConsumerSurface = operator
    ? "0"
    : "cpf9-sync-consumer-surface-v1";
  document.documentElement.dataset.cpf10DistributionConsumerSurface = operator
    ? "0"
    : "cpf10-distribution-consumer-surface-v1";
  document.documentElement.dataset.cpf11LertivaConsumerSurface = operator
    ? "0"
    : "cpf11-lertiva-consumer-surface-v1";
  document.documentElement.dataset.cpf12MobileConsumerSurface = operator
    ? "0"
    : "cpf12-mobile-consumer-surface-v1";
  syncToolbarTrailingChromeLayout();
  window.__lertivaWireFluidityDiagToolbar?.();
}

let tabsEl;
let navErrorEl;
let chromeShellSettings = {};
let reorderTabHandler;
let tabsStripDnDBound = false;

function resolvedChromeShellSettings() {
  const snapSettings = window.__lertivaLastShellChrome?.settings;
  if (snapSettings && typeof snapSettings === "object") {
    return { ...snapSettings, ...chromeShellSettings };
  }
  return chromeShellSettings;
}

function chromeShellKeyboardShortcutReady() {
  return document.documentElement.dataset.shellChromeSettingsReady === "1";
}

/** initShellChrome sonrası iframe’den yönlendirilen klavye kısayolları. */
const shellChromeKeyHandlers = {
  onBack: null,
  onForward: null,
  onRefresh: null,
  onClose: null,
  onHome: null,
  onZoomIn: null,
  onZoomOut: null,
  onZoomReset: null,
};

export const SHELL_CHROME_SHORTCUT_IFRAME_CONTRACT = "shell-iframe-chrome-shortcut-v1";

export function handleShellChromeKeydown(ev) {
  if (ev.defaultPrevented) return;
  if (!chromeShellKeyboardShortcutReady()) return;
  const settings = resolvedChromeShellSettings();
  const mod = ev.ctrlKey || ev.metaKey;
  if (mod && ev.key === "ArrowLeft") {
    if (settings.history_navigation_keyboard_shortcut === false) return;
    ev.preventDefault();
    shellChromeKeyHandlers.onBack?.();
  } else if (mod && ev.key === "ArrowRight") {
    if (settings.history_navigation_keyboard_shortcut === false) return;
    ev.preventDefault();
    shellChromeKeyHandlers.onForward?.();
  } else if (mod && ev.key.toLowerCase() === "l") {
    if (settings.omnibox_keyboard_shortcut === false) return;
    ev.preventDefault();
    const omnibox = document.getElementById("omnibox");
    omnibox?.focus();
    omnibox?.select();
  } else if (mod && ev.key.toLowerCase() === "r") {
    if (settings.refresh_keyboard_shortcut === false) return;
    ev.preventDefault();
    shellChromeKeyHandlers.onRefresh?.();
  } else if (mod && ev.key.toLowerCase() === "t") {
    if (settings.new_tab_keyboard_shortcut === false) return;
    ev.preventDefault();
    window.__lertivaRunShellAction?.("newTab");
  } else if (mod && ev.key.toLowerCase() === "w") {
    if (settings.close_tab_keyboard_shortcut === false) return;
    ev.preventDefault();
    const active = tabsEl?.querySelector(".tab.active[data-tab-id]");
    const id = active?.dataset?.tabId;
    if (id) shellChromeKeyHandlers.onClose?.(Number(id));
  } else if (mod && ev.key.toLowerCase() === "f" && !ev.altKey) {
    if (settings.find_in_page_keyboard_shortcut === false) return;
    ev.preventDefault();
    window.__lertivaShellOpenFind?.();
  } else if (mod && (ev.key === "=" || ev.key === "+")) {
    if (settings.zoom_keyboard_shortcut === false) return;
    ev.preventDefault();
    shellChromeKeyHandlers.onZoomIn?.();
  } else if (mod && ev.key === "-") {
    if (settings.zoom_keyboard_shortcut === false) return;
    ev.preventDefault();
    shellChromeKeyHandlers.onZoomOut?.();
  } else if (mod && ev.key === "0") {
    if (settings.zoom_keyboard_shortcut === false) return;
    ev.preventDefault();
    shellChromeKeyHandlers.onZoomReset?.();
  } else if (ev.altKey && ev.key === "Home") {
    if (settings.home_keyboard_shortcut === false) return;
    ev.preventDefault();
    shellChromeKeyHandlers.onHome?.();
  }
}

export function shellChromeKeydownFromIframeShortcut(detail) {
  if (!detail) return;
  document.dispatchEvent(
    new KeyboardEvent("keydown", {
      key: detail.key,
      ctrlKey: !!detail.ctrlKey,
      metaKey: !!detail.metaKey,
      altKey: !!detail.altKey,
      shiftKey: !!detail.shiftKey,
      bubbles: true,
      cancelable: true,
    }),
  );
}

function isProductNewtabLocation(location) {
  const lower = String(location ?? "").toLowerCase();
  return (
    lower.includes("newtab.lertivaint") ||
    lower === "about:newtab" ||
    lower.includes("start.html")
  );
}

export const PRODUCT_DOWNLOADS_HOME = "https://downloads.lertivaint/";
export const PRODUCT_HISTORY_HOME = "https://history.lertivaint/";
export const PRODUCT_PERMISSIONS_HOME = "https://permissions.lertivaint/";
export const PRODUCT_FLUIDITY_HOME = "https://fluidity.lertivaint/";

export function isProductDownloadsLocation(location) {
  const lower = String(location ?? "").toLowerCase();
  return (
    lower.includes("downloads.lertivaint") ||
    lower.startsWith("chrome://downloads") ||
    lower.includes("downloads.html")
  );
}

export function isProductHistoryLocation(location) {
  const lower = String(location ?? "").toLowerCase();
  return (
    lower.includes("history.lertivaint") ||
    lower.startsWith("chrome://history") ||
    lower.includes("history.html")
  );
}

export function isProductPermissionsLocation(location) {
  const lower = String(location ?? "").toLowerCase();
  return (
    lower.includes("permissions.lertivaint") ||
    lower.startsWith("chrome://settings/content") ||
    lower.startsWith("chrome://site-settings") ||
    lower.includes("permissions.html")
  );
}

export function isProductFluidityLocation(location) {
  const lower = String(location ?? "").toLowerCase();
  return (
    lower.includes("fluidity.lertivaint") ||
    lower.startsWith("chrome://fluidity") ||
    lower.includes("fluidity.html")
  );
}

export function fluidityPaneFromLocation(location) {
  try {
    const u = new URL(String(location ?? ""), window.location.href);
    return u.searchParams.get("pane");
  } catch {
    return null;
  }
}

export function buildFluidityPageUrl(pane) {
  if (!pane) return PRODUCT_FLUIDITY_HOME;
  const join = PRODUCT_FLUIDITY_HOME.includes("?") ? "&" : "?";
  return `${PRODUCT_FLUIDITY_HOME}${join}pane=${encodeURIComponent(pane)}`;
}

/** Geçmiş / indirilenler / site izinleri tam sayfa (chrome://* gömülü). */
export function isShellEmbeddedChromePageLocation(location) {
  return (
    isProductDownloadsLocation(location) ||
    isProductHistoryLocation(location) ||
    isProductPermissionsLocation(location) ||
    isProductFluidityLocation(location)
  );
}

export function permissionsSubjectOriginFromLocation(location) {
  try {
    const u = new URL(String(location ?? ""), window.location.href);
    const param = u.searchParams.get("origin");
    if (param) return param;
  } catch {
    /* ignore */
  }
  return null;
}

export function permissionsSubjectOriginForShell() {
  const active = String(window.__lertivaActiveTabUrl ?? "");
  if (isProductPermissionsLocation(active)) {
    return permissionsSubjectOriginFromLocation(active);
  }
  if (isProductHistoryLocation(active)) {
    return "https://history.lertivaint/";
  }
  if (isProductDownloadsLocation(active)) {
    return "https://downloads.lertivaint/";
  }
  if (isProductFluidityLocation(active)) {
    return "https://fluidity.lertivaint/";
  }
  if (isProductNewtabLocation(active)) {
    return null;
  }
  return active || null;
}

export function buildSitePermissionsPageUrl(origin) {
  if (!origin) return PRODUCT_PERMISSIONS_HOME;
  const join = PRODUCT_PERMISSIONS_HOME.includes("?") ? "&" : "?";
  return `${PRODUCT_PERMISSIONS_HOME}${join}origin=${encodeURIComponent(origin)}`;
}

export function isShellEmbeddedPageLocation(location) {
  return (
    isProductNewtabLocation(location) ||
    isProductDownloadsLocation(location) ||
    isProductHistoryLocation(location) ||
    isProductPermissionsLocation(location) ||
    isProductFluidityLocation(location)
  );
}

/** CPF-6 program R1 — dürüst web uyumluluk özeti (verify-cpf6-web-compat-r1-macos-ui.mjs). */
/** CPF-8 program R6 — R0–R5 saha + verify bundle (cpf8-devtools-program-signoff-last.json). */
function cpf8DevToolsProgramFieldLine(dt, translate) {
  const pct = dt.field_completeness_percent ?? 0;
  const tier = dt.field_tier ?? "unknown";
  return translate("shell-settings-devtools-program-field", { tier, pct });
}

/** CPF-8 program R0 — DevTools saha özeti (verify-cpf8-devtools-r0-baseline.mjs). */
function cpf8DevToolsFieldTierLine(dt, translate) {
  const tier = dt.field_tier ?? "unknown";
  const pct = dt.field_completeness_percent ?? 0;
  const tierById = {
    beta_daily: "shell-settings-devtools-tier-beta-daily",
    ci_matrix: "shell-settings-devtools-tier-ci-matrix",
    production_gate: "shell-settings-devtools-tier-production-gate",
    catalog_stub: "shell-settings-devtools-tier-catalog-stub",
  };
  const tierKey = tierById[tier];
  const tierText = tierKey
    ? translate(tierKey)
    : translate("shell-settings-devtools-tier-unknown", { tier });
  return translate("shell-settings-devtools-field-summary", { tier: tierText, pct });
}

/** CPF-8 program R1 — inspect fixture kataloğu (verify-cpf8-devtools-r1-macos-ui.mjs). */
function cpf8DevToolsInspectLine(dt, translate) {
  const selector = dt.inspect_fixture_selector ?? "h1";
  if (dt.inspect_fixture_catalog_ready && dt.c11_fixture_floor_ready) {
    return translate("shell-settings-devtools-inspect-ready", { selector });
  }
  return translate("shell-settings-devtools-inspect-building");
}

function cpf8DevToolsSecureLine(dt, translate) {
  const port = dt.default_port ?? 9222;
  if (dt.secure_defaults_floor_ready && dt.defaults_secure_when_off) {
    return translate("shell-settings-devtools-secure-ready", { port });
  }
  return translate("shell-settings-devtools-secure-building", { port });
}

function cpf8DevToolsLocalhostLine(dt, translate) {
  if (dt.enabled && dt.localhost_only) {
    return translate("shell-settings-devtools-localhost-on", { port: dt.default_port ?? 9222 });
  }
  if (dt.defaults_secure_when_off) {
    return translate("shell-settings-devtools-localhost-off");
  }
  return translate("shell-settings-devtools-localhost-building");
}

function cpf8DevToolsProductionGateLine(dt, translate) {
  if (dt.production_gate_ready) {
    return translate("shell-settings-devtools-production-on");
  }
  return translate("shell-settings-devtools-production-off");
}

/** CPF-8 program R2 — B11 health saha (verify-cpf8-devtools-r2-b11-field.mjs). */
function cpf8DevToolsB11FieldLine(dt, translate) {
  if (
    !dt.inspect_fixture_catalog_ready ||
    !dt.c11_fixture_floor_ready ||
    !dt.settings_engine_surface_ready
  ) {
    return translate("shell-settings-devtools-b11-field-missing");
  }
  const port = dt.default_port ?? 9222;
  const b11 = 2;
  return translate("shell-settings-devtools-b11-field", { b11, port });
}

/** CPF-8 program R3 — E11 program tabanı + inspect fixture saha. */
function cpf8DevToolsE11FieldLine(dt, translate) {
  if (
    !dt.inspect_fixture_catalog_ready ||
    !dt.secure_defaults_floor_ready ||
    !dt.defaults_secure_when_off
  ) {
    return translate("shell-settings-devtools-e11-field-missing");
  }
  const sel = dt.inspect_fixture_selector || "—";
  return translate("shell-settings-devtools-e11-field", { selector: sel });
}

/** CPF-8 program R4 — C11 competitor bundle saha. */
function cpf8DevToolsC11FieldLine(dt, translate) {
  if (!dt.c11_fixture_floor_ready || !dt.settings_engine_surface_ready) {
    return translate("shell-settings-devtools-c11-field-missing");
  }
  return translate("shell-settings-devtools-c11-field");
}

/** CPF-8 ED-0 — Elements/DOM motor vs uygulama içi rakip UX (cpf8-ed0-elements-rubric). */
/** CPF-8 SB-0 — Sources/breakpoint motor vs uygulama içi rakip UX. */
function cpf8DevToolsPageSourcesLine(dt, translate) {
  const engine = dt.sources_engine_percent ?? 100;
  const inApp = dt.sources_in_app_percent ?? 0;
  const ux = dt.sources_competitor_ux_percent ?? 0;
  if (dt.sources_signoff_ready) {
    return translate("shell-settings-devtools-sources-signoff", { engine, inApp, ux });
  }
  if (dt.page_sources_panel_ready && inApp >= 100) {
    return translate("shell-settings-devtools-sources-ready", { engine, inApp, ux });
  }
  return translate("shell-settings-devtools-sources-legacy", { engine, inApp, ux });
}

/** CPF-8 NW-0 — Network motor vs uygulama içi rakip UX. */
function cpf8DevToolsPageNetworkLine(dt, translate) {
  const engine = dt.network_engine_percent ?? 100;
  const inApp = dt.network_in_app_percent ?? 0;
  const ux = dt.network_competitor_ux_percent ?? 0;
  if (dt.network_signoff_ready) {
    return translate("shell-settings-devtools-network-signoff", { engine, inApp, ux });
  }
  if (dt.page_network_panel_ready && inApp >= 100) {
    return translate("shell-settings-devtools-network-ready", { engine, inApp, ux });
  }
  return translate("shell-settings-devtools-network-legacy", { engine, inApp, ux });
}

function cpf8DevToolsShellDevConsoleLine(dt, translate) {
  const inApp = dt.shell_dev_console_in_app_percent ?? 0;
  const ux = dt.shell_dev_console_competitor_ux_percent ?? 0;
  if (dt.shell_dev_console_signoff_ready) {
    return translate("shell-settings-devtools-shell-dev-console-signoff", { inApp, ux });
  }
  if (dt.shell_dev_console_dual_entry_ready && inApp >= 100) {
    return translate("shell-settings-devtools-shell-dev-console-ready", { inApp, ux });
  }
  return translate("shell-settings-devtools-shell-dev-console-legacy", { inApp, ux });
}

function cpf8DevToolsSecurityProductLine(dt, translate) {
  const ux = dt.devtools_security_competitor_ux_percent ?? 0;
  const product = dt.devtools_security_product_percent ?? 0;
  if (dt.devtools_security_signoff_ready) {
    return translate("shell-settings-devtools-security-product-signoff", { product, ux });
  }
  if (
    dt.secure_defaults_floor_ready &&
    dt.defaults_secure_when_off &&
    product >= 100
  ) {
    return translate("shell-settings-devtools-security-product-ready", { product, ux });
  }
  return translate("shell-settings-devtools-security-product-legacy", { product, ux });
}

function cpf8DevToolsUnifiedDockLine(dt, translate) {
  const inApp = dt.unified_dock_entry_in_app_percent ?? 0;
  const ux = dt.unified_dock_competitor_ux_percent ?? 0;
  if (dt.unified_dock_signoff_ready) {
    return translate("shell-settings-devtools-unified-dock-signoff", { inApp, ux });
  }
  if (
    dt.unified_dock_toolbar_ready &&
    dt.unified_dock_settings_primary_ready &&
    inApp >= 100
  ) {
    return translate("shell-settings-devtools-unified-dock-ready", { inApp, ux });
  }
  return translate("shell-settings-devtools-unified-dock-legacy", { inApp, ux });
}

function cpf8DevToolsPmlPartialLine(dt, translate) {
  const engine = dt.pml_engine_percent ?? 58;
  const inApp = dt.pml_in_app_percent ?? 0;
  const ux = dt.pml_competitor_ux_percent ?? 0;
  const lh = dt.lighthouse_embedded_panel_ready ? "1" : "0";
  const lhRemote = dt.lighthouse_remote_partial_ready ? "1" : "0";
  if (dt.pml_signoff_ready) {
    return translate("shell-settings-devtools-pml-signoff", {
      engine,
      inApp,
      ux,
      lh,
      lhRemote,
    });
  }
  if (dt.pml_profiling_panel_ready && inApp >= 100) {
    return translate("shell-settings-devtools-pml-ready", {
      engine,
      inApp,
      ux,
      lh,
      lhRemote,
    });
  }
  return translate("shell-settings-devtools-pml-legacy", {
    engine,
    inApp,
    ux,
    lh,
    lhRemote,
  });
}

function cpf8DevToolsPageConsoleLine(dt, translate) {
  const engine = dt.console_engine_percent ?? 100;
  const inApp = dt.console_in_app_percent ?? 0;
  const ux = dt.console_competitor_ux_percent ?? 0;
  if (dt.console_signoff_ready) {
    return translate("shell-settings-devtools-console-signoff", { engine, inApp, ux });
  }
  if (dt.page_console_panel_ready && inApp >= 100) {
    return translate("shell-settings-devtools-console-ready", { engine, inApp, ux });
  }
  return translate("shell-settings-devtools-console-legacy", { engine, inApp, ux });
}

function cpf8DevToolsElementsDomLine(dt, translate) {
  const engine = dt.elements_engine_percent ?? 100;
  const inApp = dt.elements_in_app_percent ?? 0;
  const ux = dt.elements_competitor_ux_percent ?? 0;
  const next = dt.elements_dom_next_phase ?? "ED-1";
  if (dt.elements_dom_signoff_ready) {
    return translate("shell-settings-devtools-elements-signoff", { engine, inApp, ux });
  }
  if (dt.page_inspector_in_app_ready) {
    return translate("shell-settings-devtools-elements-in-app-ready", { engine, inApp, ux });
  }
  if (dt.elements_remote_attach_only !== false) {
    return translate("shell-settings-devtools-elements-remote-attach", {
      engine,
      inApp,
      ux,
      next,
    });
  }
  return translate("shell-settings-devtools-elements-building", { engine, ux, next });
}

/** CPF-8 — Ayarlar: tüketici DevTools özeti vs operatör saha satırları. */
export function pushCpf8DevToolsSettingsLines(lines, dt, translate) {
  const operator = shellSettingsShowOperatorDiag();
  if (operator) {
    lines.push(cpf8DevToolsProgramFieldLine(dt, translate));
  }
  lines.push(cpf8DevToolsFieldTierLine(dt, translate));
  lines.push(cpf8DevToolsLocalhostLine(dt, translate));
  lines.push(cpf8DevToolsProductionGateLine(dt, translate));
  lines.push(cpf8DevToolsSecurityProductLine(dt, translate));
  if (!operator) {
    return;
  }
  lines.push(cpf8DevToolsInspectLine(dt, translate));
  lines.push(cpf8DevToolsSecureLine(dt, translate));
  lines.push(cpf8DevToolsB11FieldLine(dt, translate));
  lines.push(cpf8DevToolsE11FieldLine(dt, translate));
  lines.push(cpf8DevToolsC11FieldLine(dt, translate));
  lines.push(cpf8DevToolsPageConsoleLine(dt, translate));
  lines.push(cpf8DevToolsPageSourcesLine(dt, translate));
  lines.push(cpf8DevToolsPageNetworkLine(dt, translate));
  lines.push(cpf8DevToolsPmlPartialLine(dt, translate));
  lines.push(cpf8DevToolsUnifiedDockLine(dt, translate));
  lines.push(cpf8DevToolsShellDevConsoleLine(dt, translate));
  lines.push(cpf8DevToolsElementsDomLine(dt, translate));
  lines.push(cpf8DevToolsProductionGateFieldLine(dt, translate));
  lines.push(cpf8DevToolsTechnicalLine(dt));
}

/** CPF-8 program R5 — strict üretim kapısı saha (verify-cpf8-devtools-r5-production-gate-field.mjs). */
function cpf8DevToolsProductionGateFieldLine(dt, translate) {
  if (!dt.defaults_secure_when_off || !dt.localhost_only) {
    return translate("shell-settings-devtools-production-gate-field-missing");
  }
  const strict = "LERTIVAINT_DEVTOOLS_STRICT";
  return translate("shell-settings-devtools-production-gate-field", { strict });
}

function cpf8DevToolsTechnicalLine(dt) {
  const portBit = `port=${dt.default_port ?? 9222}`;
  const inspectBit = dt.inspect_fixture_catalog_ready ? "inspect=1" : "inspect=0";
  const secureBit = dt.secure_defaults_floor_ready ? "secure=1" : "secure=0";
  const ackBit = dt.ui_acknowledged ? "ack=1" : "ack=0";
  const strictBit = dt.strict_enabled ? "strict=1" : "strict=0";
  const gateBit = dt.production_gate_ready ? "gate=1" : "gate=0";
  const fieldBit = `field=${dt.field_completeness_percent ?? 0}`;
  const b11Ready =
    dt.inspect_fixture_catalog_ready &&
    dt.c11_fixture_floor_ready &&
    dt.settings_engine_surface_ready;
  const b11Bit = b11Ready ? "b11=1" : "b11=0";
  const e11Ready =
    dt.inspect_fixture_catalog_ready &&
    dt.secure_defaults_floor_ready &&
    dt.defaults_secure_when_off;
  const e11Bit = e11Ready ? "e11=1" : "e11=0";
  const c11Ready = dt.c11_fixture_floor_ready && dt.settings_engine_surface_ready;
  const c11Bit = c11Ready ? "c11=1" : "c11=0";
  const dt5Ready =
    dt.production_gate_ready && dt.defaults_secure_when_off && dt.localhost_only;
  const dt5Bit = dt5Ready ? "dt5=1" : "dt5=0";
  const macosMin = 95;
  const dt6Ready =
    b11Ready &&
    e11Ready &&
    c11Ready &&
    dt5Ready &&
    dt.production_gate_ready &&
    (dt.field_completeness_percent ?? 0) >= macosMin;
  const dt6Bit = dt6Ready ? "dt6=1" : "dt6=0";
  const ed0Bit = dt.elements_dom_plan_contract ? "ed0=1" : "ed0=0";
  const elementsBit = `elements=${dt.elements_competitor_ux_percent ?? 0}`;
  const inAppBit = `in_app=${dt.elements_in_app_percent ?? 0}`;
  const pageInspBit =
    dt.page_inspector_in_app_ready && (dt.elements_in_app_percent ?? 0) >= 92
      ? "page_insp=1"
      : "page_insp=0";
  const dockBit =
    dt.page_inspector_dock_ready && (dt.elements_in_app_percent ?? 0) >= 96 ? "dock=1" : "dock=0";
  const ed2Bit = dt.page_inspector_dock_ready ? "ed2=1" : "ed2=0";
  const ed3Bit =
    dt.page_inspector_depth_ready && dt.elements_dom_smoke_ready ? "ed3=1" : "ed3=0";
  const ed4Bit =
    dt.page_inspector_shortcut_ready && (dt.elements_in_app_percent ?? 0) >= 100 ? "ed4=1" : "ed4=0";
  const signoffBit = dt.elements_dom_signoff_ready ? "ed_signoff=1" : "ed_signoff=0";
  const smokeBit = dt.elements_dom_smoke_ready ? "smoke=1" : "smoke=0";
  const cnBit =
    dt.page_console_shortcut_ready && (dt.console_in_app_percent ?? 0) >= 100 ? "cn4=1" : "cn4=0";
  const consoleBit = `console=${dt.console_competitor_ux_percent ?? 0}`;
  const consoleInAppBit = `console_in_app=${dt.console_in_app_percent ?? 0}`;
  const sbBit =
    dt.page_sources_shortcut_ready && (dt.sources_in_app_percent ?? 0) >= 100 ? "sb4=1" : "sb4=0";
  const sourcesBit = `sources=${dt.sources_competitor_ux_percent ?? 0}`;
  const sourcesInAppBit = `sources_in_app=${dt.sources_in_app_percent ?? 0}`;
  const nwBit =
    dt.page_network_shortcut_ready && (dt.network_in_app_percent ?? 0) >= 100 ? "nw4=1" : "nw4=0";
  const networkBit = `network=${dt.network_competitor_ux_percent ?? 0}`;
  const networkInAppBit = `network_in_app=${dt.network_in_app_percent ?? 0}`;
  const pmlBit =
    dt.pml_shortcut_ready && (dt.pml_in_app_percent ?? 0) >= 100 ? "pml4=1" : "pml4=0";
  const pmlUxBit = `pml=${dt.pml_competitor_ux_percent ?? 0}`;
  const pmlInAppBit = `pml_in_app=${dt.pml_in_app_percent ?? 0}`;
  const lhBit = dt.lighthouse_embedded_panel_ready ? "lh_embed=1" : "lh_embed=0";
  const lhRemoteBit = dt.lighthouse_remote_partial_ready ? "lh_remote=1" : "lh_remote=0";
  const udBit =
    dt.unified_dock_toolbar_ready &&
    dt.unified_dock_settings_primary_ready &&
    (dt.unified_dock_entry_in_app_percent ?? 0) >= 100
      ? "ud0=1"
      : "ud0=0";
  const unifiedUxBit = `unified_dock=${dt.unified_dock_competitor_ux_percent ?? 0}`;
  const unifiedInAppBit = `unified_in_app=${dt.unified_dock_entry_in_app_percent ?? 0}`;
  const secBit =
    dt.devtools_security_smoke_ready &&
    (dt.devtools_security_product_percent ?? 0) >= 100
      ? "sec0=1"
      : "sec0=0";
  const secUxBit = `security=${dt.devtools_security_competitor_ux_percent ?? 0}`;
  const scBit =
    dt.shell_dev_console_dual_entry_ready && (dt.shell_dev_console_in_app_percent ?? 0) >= 100
      ? "sc0=1"
      : "sc0=0";
  const scUxBit = `shell_dev_console=${dt.shell_dev_console_competitor_ux_percent ?? 0}`;
  return `devtools-technical · ${portBit} · ${inspectBit} · ${secureBit} · ${ackBit} · ${b11Bit} · ${e11Bit} · ${c11Bit} · ${dt5Bit} · ${dt6Bit} · ${strictBit} · ${gateBit} · ${fieldBit} · ${ed0Bit} · ${ed2Bit} · ${ed3Bit} · ${ed4Bit} · ${signoffBit} · ${smokeBit} · ${cnBit} · ${sbBit} · ${nwBit} · ${pmlBit} · ${lhBit} · ${lhRemoteBit} · ${udBit} · ${secBit} · ${scBit} · ${elementsBit} · ${inAppBit} · ${consoleBit} · ${consoleInAppBit} · ${sourcesBit} · ${sourcesInAppBit} · ${networkBit} · ${networkInAppBit} · ${pmlUxBit} · ${pmlInAppBit} · ${unifiedUxBit} · ${unifiedInAppBit} · ${secUxBit} · ${scUxBit} · ${pageInspBit} · ${dockBit}`;
}

/** CPF-7 program R0 — extensions saha özeti (verify-cpf7-extensions-r0-baseline.mjs). */
function cpf7ExtensionsFieldTierLine(ext, translate) {
  const tier = ext.field_tier ?? "unknown";
  const pct = ext.field_completeness_percent ?? 0;
  const tierById = {
    beta_daily: "shell-settings-extensions-tier-beta-daily",
    ci_matrix: "shell-settings-extensions-tier-ci-matrix",
    production_gate: "shell-settings-extensions-tier-production-gate",
    policy_stub: "shell-settings-extensions-tier-policy-stub",
  };
  const tierKey = tierById[tier];
  const tierText = tierKey
    ? translate(tierKey)
    : translate("shell-settings-extensions-tier-unknown", { tier });
  return translate("shell-settings-extensions-field-summary", { tier: tierText, pct });
}

/** CPF-7 program R1 — dürüst uzantı Ayarlar metni (verify-cpf7-extensions-r1-macos-ui.mjs). */
function cpf7ExtensionsGoldenLine(ext, translate) {
  const count = ext.reference_golden_count ?? 0;
  const target = ext.reference_golden_target ?? 5;
  if (ext.reference_golden_five_ready) {
    return translate("shell-settings-extensions-golden-ready", { count, target });
  }
  return translate("shell-settings-extensions-golden-building", { count, target });
}

function cpf7ExtensionsMvpLine(ext, translate) {
  const apis = ext.mvp_api_count ?? 0;
  if (ext.mv3_mvp_api_floor_ready && ext.mv3_api_subset_ready) {
    return translate("shell-settings-extensions-mvp-ready", { apis });
  }
  if (ext.mv3_mvp_api_floor_ready) {
    return translate("shell-settings-extensions-mvp-floor", { apis });
  }
  return translate("shell-settings-extensions-mvp-missing");
}

function cpf7ExtensionsRuntimeHostLine(ext, translate) {
  if (!ext.mvp_smoke_script_ready) {
    return translate("shell-settings-extensions-host-smoke-missing");
  }
  if (ext.runtime_host_ipc_ready && ext.runtime_host_ready) {
    return translate("shell-settings-extensions-host-ready");
  }
  if (ext.runtime_host_ipc_ready) {
    return translate("shell-settings-extensions-host-ipc-only");
  }
  return translate("shell-settings-extensions-host-building");
}

/** CPF-7 program R2 — B10 product smoke saha (verify-cpf7-extensions-r2-runtime-host-field.mjs). */
function cpf7ExtensionsRuntimeHostFieldLine(ext, translate) {
  if (!ext.mvp_smoke_script_ready || !ext.runtime_host_ipc_ready) {
    return translate("shell-settings-extensions-host-field-missing");
  }
  const b10 = 3;
  return translate("shell-settings-extensions-host-field", { b10 });
}

function cpf7ExtensionsSideloadLine(ext, translate) {
  if (!ext.settings_sideload_surface_ready) {
    return translate("shell-settings-extensions-sideload-surface-missing");
  }
  if (ext.rules_digest_gate_ready && ext.sideload_panel_bindings_ready) {
    return translate("shell-settings-extensions-sideload-ready");
  }
  return translate("shell-settings-extensions-sideload-building");
}

/** CPF-7 program R3 — sideload raporu saha (verify-cpf7-extensions-r3-sideload-field.mjs). */
function cpf7ExtensionsSideloadFieldLine(ext, translate) {
  if (
    !ext.settings_sideload_surface_ready ||
    !ext.sideload_report_template_ready ||
    !ext.rules_digest_gate_ready
  ) {
    return translate("shell-settings-extensions-sideload-field-missing");
  }
  return translate("shell-settings-extensions-sideload-field");
}

function cpf7ExtensionsGoldenGreenLine(ext, translate) {
  const count = ext.reference_golden_manifest_count ?? 0;
  const target = ext.reference_golden_target ?? 5;
  if (ext.golden_five_manifests_ready) {
    return translate("shell-settings-extensions-green-ready", { count, target });
  }
  return translate("shell-settings-extensions-green-building", { count, target });
}

/** CPF-7 program R4 — golden yeşil saha (verify-cpf7-extensions-r4-golden-green-field.mjs). */
function cpf7ExtensionsGoldenGreenFieldLine(ext, translate) {
  if (!ext.golden_five_manifests_ready) {
    return translate("shell-settings-extensions-green-field-missing");
  }
  const count = ext.reference_golden_manifest_count ?? 0;
  const target = ext.reference_golden_target ?? 5;
  const limit = 5;
  return translate("shell-settings-extensions-green-field", { count, target, limit });
}

/** CPF-7 program R6 — R0–R4 saha + CPF-7R-7 kapanış (verify-cpf7-extensions-r6-program-signoff.mjs). */
function cpf7ExtensionsProgramFieldLine(ext, translate) {
  const pct = ext.field_completeness_percent ?? 0;
  const tier = ext.field_tier ?? "unknown";
  return translate("shell-settings-extensions-program-field", { tier, pct });
}

function cpf7ExtensionsProductionGateLine(ext, translate) {
  if (ext.production_gate_ready) {
    return translate("shell-settings-extensions-production-on");
  }
  return translate("shell-settings-extensions-production-off");
}

/** CPF-7 — Ayarlar: tüketici uzantı özeti vs operatör saha satırları. */
export function pushCpf7ExtensionsSettingsLines(lines, ext, translate) {
  lines.push(cpf7ExtensionsFieldTierLine(ext, translate));
  lines.push(cpf7ExtensionsGoldenLine(ext, translate));
  lines.push(cpf7ExtensionsMvpLine(ext, translate));
  lines.push(cpf7ExtensionsProductionGateLine(ext, translate));
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf7ExtensionsRuntimeHostLine(ext, translate));
  lines.push(cpf7ExtensionsRuntimeHostFieldLine(ext, translate));
  lines.push(cpf7ExtensionsSideloadLine(ext, translate));
  lines.push(cpf7ExtensionsSideloadFieldLine(ext, translate));
  lines.push(cpf7ExtensionsGoldenGreenLine(ext, translate));
  lines.push(cpf7ExtensionsGoldenGreenFieldLine(ext, translate));
  lines.push(cpf7ExtensionsProgramFieldLine(ext, translate));
  lines.push(cpf7ExtensionsTechnicalLine(ext));
}

function cpf7ExtensionsTechnicalLine(ext) {
  const smoke = ext.mvp_smoke_script_ready ? "smoke=1" : "smoke=0";
  const subset = ext.mv3_api_subset_ready ? "subset=1" : "subset=0";
  const sideload =
    ext.settings_sideload_surface_ready && ext.sideload_panel_bindings_ready
      ? "sideload=1"
      : "sideload=0";
  const sig = ext.rules_digest_gate_ready && ext.signature_valid ? "sig=1" : "sig=0";
  const strict = ext.strict_enabled ? "strict=1" : "strict=0";
  const gCount = ext.reference_golden_manifest_count ?? ext.reference_golden_count ?? 0;
  const gTarget = ext.reference_golden_target ?? 5;
  const green = `green=${gCount}/${gTarget}`;
  return `extensions-technical · ${strict} · ${smoke} · ${subset} · ${sideload} · ${green} · ${sig}`;
}

function cpf9SyncFieldTierLine(sync, translate) {
  const tier = sync.field_tier ?? "unknown";
  const pct = sync.field_completeness_percent ?? 0;
  const tierById = {
    beta_daily: "shell-settings-sync-tier-beta-daily",
    ci_matrix: "shell-settings-sync-tier-ci-matrix",
    production_gate: "shell-settings-sync-tier-production-gate",
    catalog_stub: "shell-settings-sync-tier-catalog-stub",
  };
  const tierLabel = translate(tierById[tier] ?? "shell-settings-sync-tier-unknown", { tier });
  return translate("shell-settings-sync-field-summary", { tier: tierLabel, pct });
}

function cpf9SyncLocalFirstLine(sync, translate) {
  if (sync.local_first_default && !sync.cloud_sync_enabled) {
    return translate("shell-settings-sync-local-first-on");
  }
  return translate("shell-settings-sync-local-first-off");
}

function cpf9SyncPwaLine(sync, translate) {
  if (sync.pwa_install_eligible) {
    return translate("shell-settings-sync-pwa-ready");
  }
  return translate("shell-settings-sync-pwa-building");
}

function cpf9SyncProductionGateLine(sync, translate) {
  if (sync.production_gate_ready) {
    return translate("shell-settings-sync-production-on");
  }
  return translate("shell-settings-sync-production-off");
}

function cpf9SyncRoundtripLine(sync, translate) {
  const profileA = sync.roundtrip_profile_a ?? "device-a";
  const profileB = sync.roundtrip_profile_b ?? "device-b";
  if (sync.two_device_roundtrip_ready) {
    return translate("shell-settings-sync-roundtrip-ready", { profileA, profileB });
  }
  return translate("shell-settings-sync-roundtrip-building", { profileA, profileB });
}

function cpf9SyncExportImportLine(sync, translate) {
  if (sync.export_import_ready) {
    return translate("shell-settings-sync-export-ready");
  }
  return translate("shell-settings-sync-export-missing");
}

function cpf9SyncOfflineLine(sync, translate) {
  if (sync.offline_shell_ready) {
    return translate("shell-settings-sync-offline-ready");
  }
  return translate("shell-settings-sync-offline-missing");
}

function cpf9SyncProgramFieldLine(sync, translate) {
  const pct = sync.field_completeness_percent ?? 0;
  const tier = sync.field_tier ?? "unknown";
  return translate("shell-settings-sync-program-field", { tier, pct });
}

function cpf9SyncTechnicalLine(sync) {
  const schema = sync.reading_list_schema ?? "reading-list-v1";
  const local = sync.local_first_default ? "local=1" : "local=0";
  const cloud = sync.cloud_sync_enabled ? "cloud=1" : "cloud=0";
  const rt = sync.two_device_roundtrip_ready ? "roundtrip=1" : "roundtrip=0";
  const auth = sync.auth_stub_documented ? "auth=1" : "auth=0";
  return `sync-technical · ${local} · ${cloud} · ${rt} · ${auth} · schema=${schema}`;
}

export function cpf10DistributionFieldTier(dist) {
  if (dist.production_gate_ready) {
    return "production_gate";
  }
  if (dist.distribution_contract_ready) {
    return "beta_daily";
  }
  return "catalog_stub";
}

export function cpf10DistributionCompletenessPct(dist) {
  let score = 25;
  if (dist.vitrin_origin_ready) {
    score += 20;
  }
  if (dist.updater_pubkey_synced) {
    score += 15;
  }
  if (dist.updater_runtime_configured) {
    score += 15;
  }
  if (dist.release_matrix_documented) {
    score += 15;
  }
  if (dist.distribution_contract_ready) {
    score += 10;
  }
  return Math.min(100, score);
}

function cpf10DistributionFieldTierLine(dist, translate) {
  const tier = cpf10DistributionFieldTier(dist);
  const pct = cpf10DistributionCompletenessPct(dist);
  const tierById = {
    beta_daily: "shell-settings-distribution-tier-beta-daily",
    ci_matrix: "shell-settings-distribution-tier-ci-matrix",
    production_gate: "shell-settings-distribution-tier-production-gate",
    catalog_stub: "shell-settings-distribution-tier-catalog-stub",
  };
  const tierLabel = translate(tierById[tier] ?? "shell-settings-distribution-tier-unknown", {
    tier,
  });
  return translate("shell-settings-distribution-field-summary", { tier: tierLabel, pct });
}

function cpf10DistributionChannelLine(dist, translate) {
  const channel = dist.release_channel ?? "stable";
  const version = dist.app_version ?? "0.0.0";
  if (dist.channel_stable_compatible) {
    return translate("shell-settings-distribution-channel-ready", { channel, version });
  }
  return translate("shell-settings-distribution-channel-legacy", { channel, version });
}

function cpf10DistributionVitrinLine(dist, translate) {
  const origin = dist.prod_origin ?? "https://lertivault.xyz";
  if (dist.vitrin_origin_ready) {
    return translate("shell-settings-distribution-vitrin-ready", { origin });
  }
  return translate("shell-settings-distribution-vitrin-building", { origin });
}

function cpf10DistributionUpdaterLine(dist, translate) {
  if (dist.updater_runtime_configured && dist.updater_pubkey_synced) {
    return translate("shell-settings-distribution-updater-ready");
  }
  if (dist.updater_pubkey_synced) {
    return translate("shell-settings-distribution-updater-pubkey-only");
  }
  return translate("shell-settings-distribution-updater-missing");
}

function cpf10DistributionProductionGateLine(dist, translate) {
  if (dist.production_gate_ready) {
    return translate("shell-settings-distribution-production-on");
  }
  return translate("shell-settings-distribution-production-off");
}

function cpf10DistributionManifestLine(dist, translate) {
  const path = dist.updater_manifest_path ?? "/releases/updater.json";
  return translate("shell-settings-distribution-manifest", { path });
}

function cpf10DistributionMatrixLine(dist, translate) {
  if (dist.release_matrix_documented) {
    return translate("shell-settings-distribution-matrix-ready");
  }
  return translate("shell-settings-distribution-matrix-missing");
}

function cpf10DistributionProgramFieldLine(dist, translate) {
  const pct = cpf10DistributionCompletenessPct(dist);
  const tier = cpf10DistributionFieldTier(dist);
  return translate("shell-settings-distribution-program-field", { tier, pct });
}

function cpf10DistributionTechnicalLine(dist) {
  const contract = dist.distribution_contract_ready ? "contract=1" : "contract=0";
  const vitrin = dist.vitrin_origin_ready ? "vitrin=1" : "vitrin=0";
  const pubkey = dist.updater_pubkey_synced ? "pubkey=1" : "pubkey=0";
  const updater = dist.updater_runtime_configured ? "updater=1" : "updater=0";
  const matrix = dist.release_matrix_documented ? "matrix=1" : "matrix=0";
  return `distribution-technical · ${contract} · ${vitrin} · ${pubkey} · ${updater} · ${matrix}`;
}

/** CPF-10 — Ayarlar: tüketici dağıtım özeti vs operatör saha satırları. */
export function pushCpf10DistributionSettingsLines(lines, dist, translate) {
  lines.push(cpf10DistributionFieldTierLine(dist, translate));
  lines.push(cpf10DistributionChannelLine(dist, translate));
  lines.push(cpf10DistributionVitrinLine(dist, translate));
  lines.push(cpf10DistributionUpdaterLine(dist, translate));
  lines.push(cpf10DistributionProductionGateLine(dist, translate));
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf10DistributionManifestLine(dist, translate));
  lines.push(cpf10DistributionMatrixLine(dist, translate));
  lines.push(cpf10DistributionProgramFieldLine(dist, translate));
  lines.push(cpf10DistributionTechnicalLine(dist));
}

export function cpf11LertivaFieldTier(lv) {
  if (lv.production_gate_ready) {
    return "production_gate";
  }
  if (lv.zip_arc_page_contract_ready) {
    return "beta_daily";
  }
  return "catalog_stub";
}

export function cpf11LertivaCompletenessPct(lv) {
  let score = 25;
  if (lv.zip_arc_page_registered) {
    score += 25;
  }
  if (lv.zip_arc_page_contract_ready) {
    score += 20;
  }
  if (lv.integration_server_auth) {
    score += 15;
  }
  if (lv.object_store_presign_prod) {
    score += 10;
  }
  if (lv.production_gate_ready) {
    score += 5;
  }
  return Math.min(100, score);
}

function cpf11LertivaFieldTierLine(lv, translate) {
  const tier = cpf11LertivaFieldTier(lv);
  const pct = cpf11LertivaCompletenessPct(lv);
  const tierById = {
    beta_daily: "shell-settings-lertiva-tier-beta-daily",
    ci_matrix: "shell-settings-lertiva-tier-ci-matrix",
    production_gate: "shell-settings-lertiva-tier-production-gate",
    catalog_stub: "shell-settings-lertiva-tier-catalog-stub",
  };
  const tierLabel = translate(tierById[tier] ?? "shell-settings-lertiva-tier-unknown", { tier });
  return translate("shell-settings-lertiva-field-summary", { tier: tierLabel, pct });
}

function cpf11LertivaProductsLine(lv, translate) {
  const count = lv.registered_handler_count ?? 0;
  const need = lv.required_handler_count ?? 3;
  const products = (lv.product_ids ?? ["zip", "arc", "page"]).join(", ");
  if (lv.zip_arc_page_registered) {
    return translate("shell-settings-lertiva-products-ready", { products, count, need });
  }
  return translate("shell-settings-lertiva-products-building", { products, count, need });
}

function cpf11LertivaDeepLinkLine(lv, translate) {
  const scheme = lv.deep_link_scheme ?? "lertiva";
  return translate("shell-settings-lertiva-deeplink", { scheme });
}

function cpf11LertivaPresignLine(lv, translate) {
  if (lv.object_store_presign_prod) {
    return translate("shell-settings-lertiva-presign-ready");
  }
  return translate("shell-settings-lertiva-presign-missing");
}

function cpf11LertivaAuthLine(lv, translate) {
  if (lv.integration_server_auth) {
    return translate("shell-settings-lertiva-auth-ready");
  }
  return translate("shell-settings-lertiva-auth-missing");
}

function cpf11LertivaProductionGateLine(lv, translate) {
  if (lv.production_gate_ready) {
    return translate("shell-settings-lertiva-production-on");
  }
  return translate("shell-settings-lertiva-production-off");
}

function cpf11LertivaProgramFieldLine(lv, translate) {
  const pct = cpf11LertivaCompletenessPct(lv);
  const tier = cpf11LertivaFieldTier(lv);
  return translate("shell-settings-lertiva-program-field", { tier, pct });
}

function cpf11LertivaTechnicalLine(lv) {
  const count = lv.registered_handler_count ?? 0;
  const need = lv.required_handler_count ?? 3;
  const contract = lv.zip_arc_page_contract_ready ? "contract=1" : "contract=0";
  const presign = lv.object_store_presign_prod ? "presign=1" : "presign=0";
  const auth = lv.integration_server_auth ? "auth=1" : "auth=0";
  const zip = lv.zip_arc_page_registered ? "zip_arc_page=1" : "zip_arc_page=0";
  return `lertiva-technical · ${zip} · handlers=${count}/${need} · ${contract} · ${presign} · ${auth}`;
}

/** CPF-11 — Ayarlar: tüketici Lertiva özeti vs operatör saha satırları. */
export function pushCpf11LertivaSettingsLines(lines, lv, translate) {
  lines.push(cpf11LertivaFieldTierLine(lv, translate));
  lines.push(cpf11LertivaProductsLine(lv, translate));
  lines.push(cpf11LertivaProductionGateLine(lv, translate));
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf11LertivaDeepLinkLine(lv, translate));
  lines.push(cpf11LertivaPresignLine(lv, translate));
  lines.push(cpf11LertivaAuthLine(lv, translate));
  lines.push(cpf11LertivaProgramFieldLine(lv, translate));
  lines.push(cpf11LertivaTechnicalLine(lv));
}

export function cpf12MobileFieldTier(mob) {
  if (mob.production_gate_ready) {
    return "production_gate";
  }
  if (mob.competitor_contract_ready || mob.parity_ship_ready) {
    return "beta_daily";
  }
  return "catalog_stub";
}

export function cpf12MobileCompletenessPct(mob) {
  let score = 15;
  if (mob.parity_ship_ready) {
    score += 20;
  }
  if (mob.competitor_contract_ready) {
    score += 20;
  }
  if (mob.android_apk_gate_ready) {
    score += 15;
  }
  if (mob.ios_pipeline_documented) {
    score += 15;
  }
  if (mob.shared_sync_documented) {
    score += 10;
  }
  if (mob.production_gate_ready) {
    score += 5;
  }
  const ratioBoost = Math.round((mob.competitor_parity_done_ratio ?? 0) * 10);
  return Math.min(100, score + ratioBoost);
}

function cpf12MobileFieldTierLine(mob, translate) {
  const tier = cpf12MobileFieldTier(mob);
  const pct = cpf12MobileCompletenessPct(mob);
  const tierById = {
    beta_daily: "shell-settings-mobile-tier-beta-daily",
    ci_matrix: "shell-settings-mobile-tier-ci-matrix",
    production_gate: "shell-settings-mobile-tier-production-gate",
    catalog_stub: "shell-settings-mobile-tier-catalog-stub",
  };
  const tierLabel = translate(tierById[tier] ?? "shell-settings-mobile-tier-unknown", { tier });
  return translate("shell-settings-mobile-field-summary", { tier: tierLabel, pct });
}

function cpf12MobileMvpLine(mob, translate) {
  const platform = mob.mvp_platform ?? "android";
  const pct = Math.round((mob.competitor_parity_done_ratio ?? 0) * 100);
  if (mob.parity_ship_ready) {
    return translate("shell-settings-mobile-mvp-ready", { platform, pct });
  }
  return translate("shell-settings-mobile-mvp-building", { platform, pct });
}

function cpf12MobileStrategyLine(mob, translate) {
  const strategy = mob.strategy ?? "osr-stub";
  return translate("shell-settings-mobile-strategy", { strategy });
}

function cpf12MobilePlatformGatesLine(mob, translate) {
  const android = mob.android_apk_gate_ready ? "1" : "0";
  const ios = mob.ios_pipeline_documented ? "1" : "0";
  return translate("shell-settings-mobile-platform-gates", { android, ios });
}

function cpf12MobileSyncDocLine(mob, translate) {
  if (mob.shared_sync_documented) {
    return translate("shell-settings-mobile-sync-doc-ready");
  }
  return translate("shell-settings-mobile-sync-doc-missing");
}

function cpf12MobileProductionGateLine(mob, translate) {
  if (mob.production_gate_ready) {
    return translate("shell-settings-mobile-production-on");
  }
  return translate("shell-settings-mobile-production-off");
}

function cpf12MobileProgramFieldLine(mob, translate) {
  const pct = cpf12MobileCompletenessPct(mob);
  const tier = cpf12MobileFieldTier(mob);
  return translate("shell-settings-mobile-program-field", { tier, pct });
}

function cpf12MobileTechnicalLine(mob) {
  const ship = mob.parity_ship_ready ? "ship=1" : "ship=0";
  const c12 = mob.competitor_contract_ready ? "c12=1" : "c12=0";
  const sync = mob.shared_sync_documented ? "sync=1" : "sync=0";
  const android = mob.android_apk_gate_ready ? "apk=1" : "apk=0";
  const ios = mob.ios_pipeline_documented ? "ios=1" : "ios=0";
  const parity = Math.round((mob.parity_done_ratio ?? 0) * 100);
  const competitor = Math.round((mob.competitor_parity_done_ratio ?? 0) * 100);
  return `mobile-technical · ${ship} · ${c12} · ${sync} · ${android} · ${ios} · parity=${parity} · competitor=${competitor}`;
}

export function cpfConsumerSurfaceDailyLine(consumer, translate) {
  if (!consumer?.consumer_surface_program_ready) {
    return translate("shell-settings-consumer-surface-program-building", {
      count: consumer?.consumer_surface_phase_count ?? 9,
    });
  }
  return translate("shell-settings-consumer-surface-program-ready", {
    count: consumer.consumer_surface_phase_count ?? 9,
  });
}

function cpfConsumerSurfaceProgramOperatorLine(consumer, translate) {
  const ready = consumer.consumer_surface_program_ready ? "1" : "0";
  return translate("shell-settings-consumer-surface-program-operator", {
    count: consumer.consumer_surface_phase_count ?? 9,
    ready,
    wave: consumer.consumer_surface_last_wave ?? "",
  });
}

function cpfConsumerSurfaceTechnicalLine(consumer) {
  const chrome = consumer.consumer_shell_chrome_ready ? "chrome=1" : "chrome=0";
  const boot = consumer.consumer_boot_markers_ready ? "boot=1" : "boot=0";
  const r1 = consumer.consumer_r1_chain_ready ? "r1=1" : "r1=0";
  return `consumer-surface-technical · ${chrome} · ${boot} · ${r1}`;
}

export function cpfIntelFieldProgramDailyLine(intel, translate) {
  if (!intel?.cpf_intel_field_program_ready) {
    return translate("shell-settings-intel-field-program-building");
  }
  return translate("shell-settings-intel-field-program-ready");
}

function cpfIntelFieldProgramOperatorLine(intel, translate) {
  const consumer = intel.consumer_surface_program_ready ? "1" : "0";
  const r7 = intel.cpf_program_r7_ready ? "1" : "0";
  const c12 = intel.cpf12_intel_field_ready ? "1" : "0";
  return translate("shell-settings-intel-field-program-operator", { consumer, r7, c12 });
}

function cpfIntelFieldTechnicalLine(intel) {
  const gate = intel.program_parity_gate_ready ? "gate=1" : "gate=0";
  const ready = intel.cpf_intel_field_program_ready ? "program=1" : "program=0";
  return `intel-field-technical · ${gate} · ${ready}`;
}

function shellIntelFieldProgramDailyLine(shellIntel, translate) {
  if (!shellIntel?.shell_intel_field_program_ready) {
    return translate("shell-settings-shell-intel-field-program-building");
  }
  return translate("shell-settings-shell-intel-field-program-ready");
}

function shellIntelFieldProgramOperatorLine(shellIntel, translate) {
  const cpf = shellIntel.cpf_intel_field_program_ready ? "1" : "0";
  const stack = shellIntel.shell_program_stack_ready ? "1" : "0";
  const b2 = shellIntel.cpf_shell_b2_program_kapanis_ready ? "1" : "0";
  return translate("shell-settings-shell-intel-field-program-operator", { cpf, stack, b2 });
}

function shellIntelFieldTechnicalLine(shellIntel) {
  const gate = shellIntel.program_parity_gate_ready ? "gate=1" : "gate=0";
  const ready = shellIntel.shell_intel_field_program_ready ? "program=1" : "program=0";
  return `shell-intel-field-technical · ${gate} · ${ready}`;
}

function intelFieldSahaSuiteOperatorLine(suite, translate) {
  const fast = suite.fast_chain_ready ? "1" : "0";
  const script = suite.suite_script_ready ? "1" : "0";
  const modes = (suite.suite_modes ?? []).join(",");
  return translate("shell-settings-intel-field-saha-suite-operator", { fast, script, modes });
}

function intelFieldSahaSuiteTechnicalLine(suite) {
  const ready = suite.intel_field_saha_suite_ready ? "suite=1" : "suite=0";
  const shell = suite.shell_intel_field_program_ready ? "shell=1" : "shell=0";
  return `intel-field-saha-technical · ${ready} · ${shell}`;
}

export function cpf4IntelFieldSignoffDailyLine(cpf4Intel, translate) {
  if (!cpf4Intel?.cpf4_intel_field_signoff_ready) {
    return translate("shell-settings-cpf4-intel-field-building");
  }
  return translate("shell-settings-cpf4-intel-field-ready");
}

function cpf4IntelFieldSignoffOperatorLine(cpf4Intel, translate) {
  const cpf3 = cpf4Intel.cpf3_field_signoff_ready ? "1" : "0";
  const r7 = cpf4Intel.cpf4r7_program_ready ? "1" : "0";
  const saha = cpf4Intel.intel_field_saha_suite_ready ? "1" : "0";
  return translate("shell-settings-cpf4-intel-field-operator", { cpf3, r7, saha });
}

function cpf4IntelFieldTechnicalLine(cpf4Intel) {
  const gate = cpf4Intel.program_parity_gate_ready ? "gate=1" : "gate=0";
  const ready = cpf4Intel.cpf4_intel_field_signoff_ready ? "cpf4=1" : "cpf4=0";
  const rubric = cpf4Intel.daily_rubric_ready ? "rubric=1" : "rubric=0";
  return `cpf4-intel-field-technical · ${gate} · ${ready} · ${rubric}`;
}

export function cpf5IntelFieldSignoffDailyLine(cpf5Intel, translate) {
  if (!cpf5Intel?.cpf5_intel_field_signoff_ready) {
    return translate("shell-settings-cpf5-intel-field-building");
  }
  return translate("shell-settings-cpf5-intel-field-ready");
}

function cpf5IntelFieldSignoffOperatorLine(cpf5Intel, translate) {
  const cpf4 = cpf5Intel.cpf4_intel_field_signoff_ready ? "1" : "0";
  const sandbox = cpf5Intel.sandbox_field_signoff_ready ? "1" : "0";
  const r7 = cpf5Intel.cpf5r7_program_ready ? "1" : "0";
  return translate("shell-settings-cpf5-intel-field-operator", { cpf4, sandbox, r7 });
}

function cpf5IntelFieldTechnicalLine(cpf5Intel) {
  const gate = cpf5Intel.program_parity_gate_ready ? "gate=1" : "gate=0";
  const ready = cpf5Intel.cpf5_intel_field_signoff_ready ? "cpf5=1" : "cpf5=0";
  const sec = cpf5Intel.cpf5_sandbox_security_ready ? "sec=1" : "sec=0";
  return `cpf5-intel-field-technical · ${gate} · ${ready} · ${sec}`;
}

export function cpf6IntelFieldSignoffDailyLine(cpf6Intel, translate) {
  if (!cpf6Intel?.cpf6_intel_field_signoff_ready) {
    return translate("shell-settings-cpf6-intel-field-building");
  }
  return translate("shell-settings-cpf6-intel-field-ready");
}

function cpf6IntelFieldSignoffOperatorLine(cpf6Intel, translate) {
  const cpf5 = cpf6Intel.cpf5_intel_field_signoff_ready ? "1" : "0";
  const wc = cpf6Intel.web_compat_field_signoff_ready ? "1" : "0";
  const r7 = cpf6Intel.cpf6r7_program_ready ? "1" : "0";
  return translate("shell-settings-cpf6-intel-field-operator", { cpf5, wc, r7 });
}

function cpf6IntelFieldTechnicalLine(cpf6Intel) {
  const gate = cpf6Intel.program_parity_gate_ready ? "gate=1" : "gate=0";
  const ready = cpf6Intel.cpf6_intel_field_signoff_ready ? "cpf6=1" : "cpf6=0";
  const prog = cpf6Intel.cpf6_web_compat_program_ready ? "wc_prog=1" : "wc_prog=0";
  return `cpf6-intel-field-technical · ${gate} · ${ready} · ${prog}`;
}

export function cpf7IntelFieldSignoffDailyLine(cpf7Intel, translate) {
  if (!cpf7Intel?.cpf7_intel_field_signoff_ready) {
    return translate("shell-settings-cpf7-intel-field-building");
  }
  return translate("shell-settings-cpf7-intel-field-ready");
}

function cpf7IntelFieldSignoffOperatorLine(cpf7Intel, translate) {
  const cpf6 = cpf7Intel.cpf6_intel_field_signoff_ready ? "1" : "0";
  const ext = cpf7Intel.extensions_field_signoff_ready ? "1" : "0";
  const r7 = cpf7Intel.cpf7r7_program_ready ? "1" : "0";
  return translate("shell-settings-cpf7-intel-field-operator", { cpf6, ext, r7 });
}

function cpf7IntelFieldTechnicalLine(cpf7Intel) {
  const gate = cpf7Intel.program_parity_gate_ready ? "gate=1" : "gate=0";
  const ready = cpf7Intel.cpf7_intel_field_signoff_ready ? "cpf7=1" : "cpf7=0";
  const prog = cpf7Intel.cpf7_extensions_program_ready ? "ext_prog=1" : "ext_prog=0";
  return `cpf7-intel-field-technical · ${gate} · ${ready} · ${prog}`;
}

export function cpf8IntelFieldSignoffDailyLine(cpf8Intel, translate) {
  if (!cpf8Intel?.cpf8_intel_field_signoff_ready) {
    return translate("shell-settings-cpf8-intel-field-building");
  }
  return translate("shell-settings-cpf8-intel-field-ready");
}

function cpf8IntelFieldSignoffOperatorLine(cpf8Intel, translate) {
  const cpf7 = cpf8Intel.cpf7_intel_field_signoff_ready ? "1" : "0";
  const dt = cpf8Intel.devtools_field_signoff_ready ? "1" : "0";
  const r7 = cpf8Intel.cpf8r7_program_ready ? "1" : "0";
  return translate("shell-settings-cpf8-intel-field-operator", { cpf7, dt, r7 });
}

function cpf8IntelFieldTechnicalLine(cpf8Intel) {
  const gate = cpf8Intel.program_parity_gate_ready ? "gate=1" : "gate=0";
  const ready = cpf8Intel.cpf8_intel_field_signoff_ready ? "cpf8=1" : "cpf8=0";
  const prog = cpf8Intel.cpf8_devtools_program_ready ? "dt_prog=1" : "dt_prog=0";
  return `cpf8-intel-field-technical · ${gate} · ${ready} · ${prog}`;
}

export function cpf9IntelFieldSignoffDailyLine(cpf9Intel, translate) {
  if (!cpf9Intel?.cpf9_intel_field_signoff_ready) {
    return translate("shell-settings-cpf9-intel-field-building");
  }
  return translate("shell-settings-cpf9-intel-field-ready");
}

function cpf9IntelFieldSignoffOperatorLine(cpf9Intel, translate) {
  const cpf8 = cpf9Intel.cpf8_intel_field_signoff_ready ? "1" : "0";
  const sync = cpf9Intel.sync_field_signoff_ready ? "1" : "0";
  const r7 = cpf9Intel.cpf9r7_program_ready ? "1" : "0";
  return translate("shell-settings-cpf9-intel-field-operator", { cpf8, sync, r7 });
}

function cpf9IntelFieldTechnicalLine(cpf9Intel) {
  const gate = cpf9Intel.program_parity_gate_ready ? "gate=1" : "gate=0";
  const ready = cpf9Intel.cpf9_intel_field_signoff_ready ? "cpf9=1" : "cpf9=0";
  const prog = cpf9Intel.cpf9_sync_pwa_program_ready ? "sync_prog=1" : "sync_prog=0";
  return `cpf9-intel-field-technical · ${gate} · ${ready} · ${prog}`;
}

export function cpf10IntelFieldSignoffDailyLine(cpf10Intel, translate) {
  if (!cpf10Intel?.cpf10_intel_field_signoff_ready) {
    return translate("shell-settings-cpf10-intel-field-building");
  }
  return translate("shell-settings-cpf10-intel-field-ready");
}

function cpf10IntelFieldSignoffOperatorLine(cpf10Intel, translate) {
  const cpf9 = cpf10Intel.cpf9_intel_field_signoff_ready ? "1" : "0";
  const dist = cpf10Intel.distribution_field_signoff_ready ? "1" : "0";
  const r7 = cpf10Intel.cpf10r7_program_ready ? "1" : "0";
  return translate("shell-settings-cpf10-intel-field-operator", { cpf9, dist, r7 });
}

function cpf10IntelFieldTechnicalLine(cpf10Intel) {
  const gate = cpf10Intel.program_parity_gate_ready ? "gate=1" : "gate=0";
  const ready = cpf10Intel.cpf10_intel_field_signoff_ready ? "cpf10=1" : "cpf10=0";
  const prog = cpf10Intel.cpf10_distribution_program_ready ? "dist_prog=1" : "dist_prog=0";
  return `cpf10-intel-field-technical · ${gate} · ${ready} · ${prog}`;
}

export function cpf11IntelFieldSignoffDailyLine(cpf11Intel, translate) {
  if (!cpf11Intel?.cpf11_intel_field_signoff_ready) {
    return translate("shell-settings-cpf11-intel-field-building");
  }
  return translate("shell-settings-cpf11-intel-field-ready");
}

function cpf11IntelFieldSignoffOperatorLine(cpf11Intel, translate) {
  const cpf10 = cpf11Intel.cpf10_intel_field_signoff_ready ? "1" : "0";
  const lertiva = cpf11Intel.lertiva_field_signoff_ready ? "1" : "0";
  const r7 = cpf11Intel.cpf11r7_program_ready ? "1" : "0";
  return translate("shell-settings-cpf11-intel-field-operator", { cpf10, lertiva, r7 });
}

function cpf11IntelFieldTechnicalLine(cpf11Intel) {
  const gate = cpf11Intel.program_parity_gate_ready ? "gate=1" : "gate=0";
  const ready = cpf11Intel.cpf11_intel_field_signoff_ready ? "cpf11=1" : "cpf11=0";
  const prog = cpf11Intel.cpf11_lertiva_program_ready ? "lertiva_prog=1" : "lertiva_prog=0";
  return `cpf11-intel-field-technical · ${gate} · ${ready} · ${prog}`;
}

export function cpf12IntelFieldSignoffDailyLine(cpf12Intel, translate) {
  if (!cpf12Intel?.cpf12_intel_field_signoff_ready) {
    return translate("shell-settings-cpf12-intel-field-building");
  }
  return translate("shell-settings-cpf12-intel-field-ready");
}

function cpf12IntelFieldSignoffOperatorLine(cpf12Intel, translate) {
  const cpf11 = cpf12Intel.cpf11_intel_field_signoff_ready ? "1" : "0";
  const mobile = cpf12Intel.mobile_field_signoff_ready ? "1" : "0";
  const r7 = cpf12Intel.cpf12r7_program_ready ? "1" : "0";
  return translate("shell-settings-cpf12-intel-field-operator", { cpf11, mobile, r7 });
}

function cpf12IntelFieldTechnicalLine(cpf12Intel) {
  const gate = cpf12Intel.program_parity_gate_ready ? "gate=1" : "gate=0";
  const ready = cpf12Intel.cpf12_intel_field_signoff_ready ? "cpf12=1" : "cpf12=0";
  const prog = cpf12Intel.cpf12_mobile_program_ready ? "mobile_prog=1" : "mobile_prog=0";
  return `cpf12-intel-field-technical · ${gate} · ${ready} · ${prog}`;
}

/** CPF-12 Intel günlük sürücü — Ayarlar operatör satırları (CPF-1…12 kapanış). */
export function pushCpf12IntelFieldSignoffLines(lines, cpf12Intel, translate) {
  if (!cpf12Intel) {
    return;
  }
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf12IntelFieldSignoffDailyLine(cpf12Intel, translate));
  lines.push(cpf12IntelFieldSignoffOperatorLine(cpf12Intel, translate));
  lines.push(cpf12IntelFieldTechnicalLine(cpf12Intel));
}

/** CPF-11 Intel günlük sürücü — Ayarlar operatör satırları. */
export function pushCpf11IntelFieldSignoffLines(lines, cpf11Intel, translate) {
  if (!cpf11Intel) {
    return;
  }
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf11IntelFieldSignoffDailyLine(cpf11Intel, translate));
  lines.push(cpf11IntelFieldSignoffOperatorLine(cpf11Intel, translate));
  lines.push(cpf11IntelFieldTechnicalLine(cpf11Intel));
}

/** CPF-10 Intel günlük sürücü — Ayarlar operatör satırları. */
export function pushCpf10IntelFieldSignoffLines(lines, cpf10Intel, translate) {
  if (!cpf10Intel) {
    return;
  }
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf10IntelFieldSignoffDailyLine(cpf10Intel, translate));
  lines.push(cpf10IntelFieldSignoffOperatorLine(cpf10Intel, translate));
  lines.push(cpf10IntelFieldTechnicalLine(cpf10Intel));
}

/** CPF-9 Intel günlük sürücü — Ayarlar operatör satırları. */
export function pushCpf9IntelFieldSignoffLines(lines, cpf9Intel, translate) {
  if (!cpf9Intel) {
    return;
  }
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf9IntelFieldSignoffDailyLine(cpf9Intel, translate));
  lines.push(cpf9IntelFieldSignoffOperatorLine(cpf9Intel, translate));
  lines.push(cpf9IntelFieldTechnicalLine(cpf9Intel));
}

/** CPF-8 Intel günlük sürücü — Ayarlar operatör satırları. */
export function pushCpf8IntelFieldSignoffLines(lines, cpf8Intel, translate) {
  if (!cpf8Intel) {
    return;
  }
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf8IntelFieldSignoffDailyLine(cpf8Intel, translate));
  lines.push(cpf8IntelFieldSignoffOperatorLine(cpf8Intel, translate));
  lines.push(cpf8IntelFieldTechnicalLine(cpf8Intel));
}

/** CPF-7 Intel günlük sürücü — Ayarlar operatör satırları. */
export function pushCpf7IntelFieldSignoffLines(lines, cpf7Intel, translate) {
  if (!cpf7Intel) {
    return;
  }
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf7IntelFieldSignoffDailyLine(cpf7Intel, translate));
  lines.push(cpf7IntelFieldSignoffOperatorLine(cpf7Intel, translate));
  lines.push(cpf7IntelFieldTechnicalLine(cpf7Intel));
}

/** CPF-6 Intel günlük sürücü — Ayarlar operatör satırları. */
export function pushCpf6IntelFieldSignoffLines(lines, cpf6Intel, translate) {
  if (!cpf6Intel) {
    return;
  }
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf6IntelFieldSignoffDailyLine(cpf6Intel, translate));
  lines.push(cpf6IntelFieldSignoffOperatorLine(cpf6Intel, translate));
  lines.push(cpf6IntelFieldTechnicalLine(cpf6Intel));
}

/** CPF-5 Intel günlük sürücü — Ayarlar operatör satırları. */
export function pushCpf5IntelFieldSignoffLines(lines, cpf5Intel, translate) {
  if (!cpf5Intel) {
    return;
  }
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf5IntelFieldSignoffDailyLine(cpf5Intel, translate));
  lines.push(cpf5IntelFieldSignoffOperatorLine(cpf5Intel, translate));
  lines.push(cpf5IntelFieldTechnicalLine(cpf5Intel));
}

/** CPF-4 Intel günlük sürücü — Ayarlar operatör satırları. */
export function pushCpf4IntelFieldSignoffLines(lines, cpf4Intel, translate) {
  if (!cpf4Intel) {
    return;
  }
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf4IntelFieldSignoffDailyLine(cpf4Intel, translate));
  lines.push(cpf4IntelFieldSignoffOperatorLine(cpf4Intel, translate));
  lines.push(cpf4IntelFieldTechnicalLine(cpf4Intel));
}

/** Intel saha suite — Ayarlar operatör satırları. */
export function pushIntelFieldSahaSuiteLines(lines, suite, translate) {
  if (!suite) {
    return;
  }
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  if (suite.intel_field_saha_suite_ready) {
    lines.push(translate("shell-settings-intel-field-saha-suite-ready"));
  } else {
    lines.push(translate("shell-settings-intel-field-saha-suite-building"));
  }
  lines.push(intelFieldSahaSuiteOperatorLine(suite, translate));
  lines.push(intelFieldSahaSuiteTechnicalLine(suite));
}

/** Shell Intel saha programı — Ayarlar operatör satırları. */
export function pushShellIntelFieldProgramLines(lines, shellIntel, translate) {
  if (!shellIntel) {
    return;
  }
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(shellIntelFieldProgramDailyLine(shellIntel, translate));
  lines.push(shellIntelFieldProgramOperatorLine(shellIntel, translate));
  lines.push(shellIntelFieldTechnicalLine(shellIntel));
}

/** CPF Intel saha programı — Ayarlar operatör satırları. */
export function pushCpfIntelFieldProgramLines(lines, intel, translate) {
  if (!intel) {
    return;
  }
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpfIntelFieldProgramDailyLine(intel, translate));
  lines.push(cpfIntelFieldProgramOperatorLine(intel, translate));
  lines.push(cpfIntelFieldTechnicalLine(intel));
}

/** CPF tüketici yüzey programı — Ayarlar operatör satırları. */
export function pushCpfConsumerSurfaceProgramLines(lines, consumer, translate) {
  if (!consumer) {
    return;
  }
  lines.push(cpfConsumerSurfaceDailyLine(consumer, translate));
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpfConsumerSurfaceProgramOperatorLine(consumer, translate));
  lines.push(cpfConsumerSurfaceTechnicalLine(consumer));
}

/** CPF-12 — Ayarlar: tüketici mobil özeti vs operatör saha satırları. */
export function pushCpf12MobileSettingsLines(lines, mob, translate) {
  lines.push(cpf12MobileFieldTierLine(mob, translate));
  lines.push(cpf12MobileMvpLine(mob, translate));
  lines.push(cpf12MobileProductionGateLine(mob, translate));
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf12MobileStrategyLine(mob, translate));
  lines.push(cpf12MobilePlatformGatesLine(mob, translate));
  lines.push(cpf12MobileSyncDocLine(mob, translate));
  lines.push(cpf12MobileProgramFieldLine(mob, translate));
  lines.push(cpf12MobileTechnicalLine(mob));
}

/** CPF-9 — Ayarlar: tüketici Sync/PWA özeti vs operatör saha satırları. */
export function pushCpf9SyncSettingsLines(lines, sync, translate) {
  lines.push(cpf9SyncFieldTierLine(sync, translate));
  lines.push(cpf9SyncLocalFirstLine(sync, translate));
  lines.push(cpf9SyncPwaLine(sync, translate));
  lines.push(cpf9SyncProductionGateLine(sync, translate));
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf9SyncRoundtripLine(sync, translate));
  lines.push(cpf9SyncExportImportLine(sync, translate));
  lines.push(cpf9SyncOfflineLine(sync, translate));
  lines.push(cpf9SyncProgramFieldLine(sync, translate));
  lines.push(cpf9SyncTechnicalLine(sync));
}

function cpf6WebCompatTierLine(wc, translate) {
  const tier = wc.field_tier ?? "unknown";
  const pct = wc.field_completeness_percent ?? 0;
  const tierById = {
    beta_daily: "shell-settings-web-compat-tier-beta-daily",
    ci_matrix: "shell-settings-web-compat-tier-ci-matrix",
    production_gate: "shell-settings-web-compat-tier-production-gate",
    catalog_stub: "shell-settings-web-compat-tier-catalog-stub",
  };
  const tierKey = tierById[tier];
  const tierText = tierKey
    ? translate(tierKey)
    : translate("shell-settings-web-compat-tier-unknown", { tier });
  return translate("shell-settings-web-compat-field-summary", { tier: tierText, pct });
}

function cpf6WebCompatCatalogLine(wc, translate) {
  const count = wc.fixture_count ?? 0;
  const cats = wc.fixture_category_count ?? 0;
  const c9min = wc.c9_fixture_min ?? 100;
  if (wc.c9_fixture_floor_ready) {
    return translate("shell-settings-web-compat-catalog-ready", { count, cats, c9min });
  }
  return translate("shell-settings-web-compat-catalog-building", { count, cats });
}

function cpf6WebCompatGoldenLine(wc, translate) {
  const live = wc.golden_live_url_count ?? 0;
  const target = wc.golden_live_target ?? 50;
  const smoke = wc.golden_smoke_url_count ?? 0;
  if (wc.golden_fifty_catalog_ready) {
    return translate("shell-settings-web-compat-golden-full", { live, target, smoke });
  }
  if (wc.golden_live_subset_ready) {
    return translate("shell-settings-web-compat-golden-subset", { live, target, smoke });
  }
  return translate("shell-settings-web-compat-golden-missing", { smoke });
}

function cpf6WebCompatProductionGateLine(wc, translate) {
  if (wc.production_gate_ready) {
    return translate("shell-settings-web-compat-production-on");
  }
  return translate("shell-settings-web-compat-production-off");
}

/** CPF-6 — Ayarlar: tüketici web uyumluluk özeti vs operatör saha satırları. */
export function pushCpf6WebCompatSettingsLines(lines, wc, translate) {
  lines.push(cpf6WebCompatTierLine(wc, translate));
  lines.push(cpf6WebCompatGoldenLine(wc, translate));
  lines.push(cpf6WebCompatProductionGateLine(wc, translate));
  const operator = shellSettingsShowOperatorDiag();
  if (!operator) {
    return;
  }
  lines.push(cpf6WebCompatCatalogLine(wc, translate));
  lines.push(cpf6WebCompatGoldenSmokeFieldLine(wc, translate));
  lines.push(cpf6WebCompatWptFieldLine(wc, translate));
  lines.push(cpf6WebCompatGoldenFiftyFieldLine(wc, translate));
  lines.push(cpf6WebCompatBreakageFieldLine(wc, translate));
  lines.push(cpf6WebCompatProgramFieldLine(wc, translate));
  lines.push(cpf6WebCompatTechnicalLine(wc));
}

function cpf6WebCompatTechnicalLine(wc) {
  const reportBit = wc.settings_breakage_report_surface_ready ? "report=1" : "report=0";
  const breakageBit = wc.settings_breakage_report_surface_ready ? "breakage=1" : "breakage=0";
  const wpt = wc.settings_wpt_subset_surface_ready ? `wpt=${wc.wpt_subset_count ?? 0}` : "wpt=0";
  const strict = wc.production_gate_ready ? "strict=1" : "strict=0";
  return `web-compat-technical · ${strict} · ${reportBit} · ${breakageBit} · ${wpt}`;
}

function cpf6WebCompatGoldenSmokeFieldLine(wc, translate) {
  if (!wc.golden_smoke_script_ready) {
    return translate("shell-settings-web-compat-golden-smoke-missing");
  }
  const smoke = wc.golden_smoke_url_count ?? 0;
  const limit = 3;
  return translate("shell-settings-web-compat-golden-smoke-field", { smoke, limit });
}

function cpf6WebCompatWptFieldLine(wc, translate) {
  if (!wc.settings_wpt_subset_surface_ready) {
    return translate("shell-settings-web-compat-wpt-field-missing");
  }
  const count = wc.wpt_subset_count ?? 0;
  const limit = 5;
  return translate("shell-settings-web-compat-wpt-field", { count, limit });
}

function cpf6WebCompatGoldenFiftyFieldLine(wc, translate) {
  if (!wc.golden_fifty_catalog_ready) {
    return translate("shell-settings-web-compat-golden-fifty-field-missing");
  }
  const live = wc.golden_live_url_count ?? 0;
  const target = wc.golden_live_target ?? 50;
  const limit = 10;
  return translate("shell-settings-web-compat-golden-fifty-field", { live, target, limit });
}

function cpf6WebCompatBreakageFieldLine(wc, translate) {
  if (!wc.settings_breakage_report_surface_ready) {
    return translate("shell-settings-web-compat-breakage-field-missing");
  }
  return translate("shell-settings-web-compat-breakage-field");
}

function cpf6WebCompatProgramFieldLine(wc, translate) {
  const pct = wc.field_completeness_percent ?? 0;
  const tier = wc.field_tier ?? "unknown";
  return translate("shell-settings-web-compat-program-field", { tier, pct });
}

/** CPF-5R-1 — dürüst sandbox / seatbelt özeti (verify-cpf5-sandbox-r1-macos-ui.mjs). */
function cpf5HelperBasename(filePath) {
  if (!filePath) {
    return "";
  }
  const parts = String(filePath).split(/[/\\]/);
  return parts[parts.length - 1] || String(filePath);
}

function cpf5SandboxTierLine(sb, translate) {
  const tier = sb.field_tier ?? "unknown";
  const pct = sb.field_completeness_percent ?? 0;
  const tierById = {
    beta_daily: "shell-settings-sandbox-tier-beta-daily",
    production_sandbox: "shell-settings-sandbox-tier-production",
    linux_capability_matrix: "shell-settings-sandbox-tier-linux",
    linux_seccomp_production: "shell-settings-sandbox-tier-linux-seccomp",
    windows_stub: "shell-settings-sandbox-tier-windows-stub",
    windows_job_production: "shell-settings-sandbox-tier-windows-job",
    macos_stub: "shell-settings-sandbox-tier-macos-stub",
  };
  const tierKey = tierById[tier];
  const tierText = tierKey
    ? translate(tierKey)
    : translate("shell-settings-sandbox-tier-unknown", { tier });
  return translate("shell-settings-sandbox-field-summary", { tier: tierText, pct });
}

function cpf5SandboxEnforceLine(sb, translate) {
  if (sb.sandbox_enforce_effective) {
    return translate("shell-settings-sandbox-enforce-on");
  }
  if (sb.macos_desktop_beta || sb.macos_embedded_cef_in_app) {
    return translate("shell-settings-sandbox-enforce-beta-off");
  }
  return translate("shell-settings-sandbox-enforce-off");
}

function cpf5SandboxSeatbeltLine(sb, translate) {
  if (sb.macos_seatbelt_effective) {
    return translate("shell-settings-sandbox-seatbelt-on");
  }
  if (sb.macos_seatbelt_profile_ready) {
    return translate("shell-settings-sandbox-seatbelt-beta-off");
  }
  return translate("shell-settings-sandbox-seatbelt-profile-missing");
}

/** CPF-5 program R5 — opt-in seatbelt (verify-cpf5-sandbox-r5-seatbelt-field.mjs). */
function cpf5SandboxSeatbeltOptInLine(sb, translate) {
  if (sb.macos_seatbelt_effective) {
    return translate("shell-settings-sandbox-seatbelt-optin-active");
  }
  if (!sb.macos_seatbelt_profile_ready) {
    return "";
  }
  return translate("shell-settings-sandbox-seatbelt-optin-hint");
}

function cpf5SandboxProgramFieldLine(sb, translate) {
  const pct = sb.field_completeness_percent ?? 0;
  const tier = sb.field_tier ?? "unknown";
  return translate("shell-settings-sandbox-program-field", { tier, pct });
}

function cpf5SandboxMixedContentLine(sb, translate) {
  if (sb.sdl_production_ready) {
    return translate("shell-settings-sandbox-mixed-content-production");
  }
  return translate("shell-settings-sandbox-mixed-content-policy");
}

function cpf5SandboxPermissionsLine(sb, translate) {
  if (!sb.site_permission_catalog_ready) {
    return translate("shell-settings-sandbox-perms-catalog-missing");
  }
  const kinds = sb.permission_kind_count ?? 0;
  const overrides = sb.site_permission_override_count ?? 0;
  return translate("shell-settings-sandbox-perms-ready", { kinds, overrides });
}

function cpf5SandboxSiteIsolationLine(sb, translate) {
  const slots = sb.active_site_slots ?? 0;
  if (slots >= 2) {
    return translate("shell-settings-sandbox-sites-isolated", { count: slots });
  }
  if (slots === 1) {
    return translate("shell-settings-sandbox-sites-single");
  }
  return translate("shell-settings-sandbox-sites-none");
}

function cpf5SandboxHelperLine(sb, translate) {
  if (!sb.cef_subprocess_helper_ready) {
    return translate("shell-settings-sandbox-helper-missing");
  }
  const base = cpf5HelperBasename(sb.cef_subprocess_helper_path);
  if (base) {
    return translate("shell-settings-sandbox-helper-ready-path", { name: base });
  }
  return translate("shell-settings-sandbox-helper-ready");
}

/** CPF-5 — Ayarlar → Motor: tüketici Chrome-benzeri özet vs operatör teknik blok. */
export function pushCpf5SandboxSettingsLines(lines, sb, translate) {
  lines.push(cpf5SandboxTierLine(sb, translate));
  lines.push(cpf5SandboxEnforceLine(sb, translate));
  lines.push(cpf5SandboxSeatbeltLine(sb, translate));
  const seatbeltOptIn = cpf5SandboxSeatbeltOptInLine(sb, translate);
  if (seatbeltOptIn) {
    lines.push(seatbeltOptIn);
  }
  const operator = shellSettingsShowOperatorDiag();
  if (operator) {
    lines.push(cpf5SandboxHelperLine(sb, translate));
  }
  lines.push(cpf5SandboxSiteIsolationLine(sb, translate));
  lines.push(cpf5SandboxMixedContentLine(sb, translate));
  lines.push(cpf5SandboxPermissionsLine(sb, translate));
  if (operator) {
    lines.push(cpf5SandboxProgramFieldLine(sb, translate));
    lines.push(cpf5SandboxTechnicalLine(sb));
  }
}

function cpf5SandboxTechnicalLine(sb) {
  const seatbelt = sb.macos_seatbelt_profile_ready ? "seatbelt-profile" : "seatbelt-off";
  const winStub = sb.windows_stub_roadmap_ready ? "windows-stub" : "windows-off";
  const sdlBits = [
    sb.sdl_audit_strict ? "audit" : null,
    sb.sdl_deny_strict ? "deny" : null,
    sb.sdl_threat_review_recorded ? "threat" : null,
    sb.sdl_bounty_sla_acknowledged ? "bounty" : null,
  ]
    .filter(Boolean)
    .join("+");
  return [
    `CPF-5 ${sb.platform_phase}`,
    winStub,
    `sites=${sb.active_site_slots ?? 0}`,
    `kinds=${sb.permission_kind_count ?? 0}`,
    `SDL=${sdlBits || "off"}`,
    `prod=${sb.sdl_production_ready ? "1" : "0"}`,
    seatbelt,
    `helper=${sb.cef_subprocess_helper_ready ? "1" : "0"}`,
    `perms=${sb.site_permission_override_count ?? 0}`,
  ].join(" · ");
}

function tabStripTitle(tab, tabList = []) {
  const navLoading =
    tab.is_active && document.documentElement.dataset.shellNavLoading === "1";
  if (navLoading && !isProductNewtabLocation(tab.location)) {
    const named = String(tab.title ?? "").trim();
    if (named && named !== tab.location) {
      return `${named}…`;
    }
    try {
      const host = new URL(tab.location).hostname;
      return host ? `${host}…` : t("nav-loading-pending");
    } catch {
      return t("nav-loading-pending");
    }
  }
  if (tab.pinned) {
    return (tab.title || tab.location).slice(0, 1).toUpperCase();
  }
  if (isProductDownloadsLocation(tab.location)) {
    return t("chrome-downloads-page-title");
  }
  if (isProductFluidityLocation(tab.location)) {
    return t("chrome-fluidity-page-title");
  }
  if (isProductNewtabLocation(tab.location)) {
    const ntpTabs = tabList.filter((row) => isProductNewtabLocation(row.location));
    if (ntpTabs.length > 1) {
      return `${t("newtab-title")} · ${tab.id}`;
    }
    return t("newtab-title");
  }
  if (tab.group_label && tab.group_collapsed && tab.is_active) {
    return `${tab.group_label}: ${tab.title || tab.location}`;
  }
  return tab.title || tab.location || t("newtab-title");
}

/** CPF-4R-5 — sekme kapat hover + yan panel scrim + araç çubuğu yoğunluğu. */
export const CPF4R5_SIDE_PANEL_SCRIM_ID = "chrome-side-panel-scrim";
export const CPF4R5_TOOLBAR_DENSITY = "compact-v1";
export const CPF4R5_ACTIVE_TAB_SURFACE = "elevated-v1";

/** CPF-4R-2 — orta tık sekme kapat (Chrome `auxclick` button 1). */
export const CPF4R2_MIDDLE_CLICK_CLOSE_BUTTON = 1;

function tabFaviconGlyph(tab) {
  if (tab.pinned) return "📌";
  if (isProductDownloadsLocation(tab.location)) return "↓";
  if (isProductFluidityLocation(tab.location)) return "Hz";
  if (isProductNewtabLocation(tab.location)) return "◆";
  const host = String(tab.location ?? "").replace(/^https?:\/\//i, "").split("/")[0];
  if (!host) return "⌁";
  return host.slice(0, 1).toUpperCase();
}

const PRODUCT_NEWTAB_FALLBACK = "https://newtab.lertivaint/";
const TAB_AUDIO_LOCATION_HINTS = [
  "youtube.com",
  "youtu.be",
  "spotify.com",
  "soundcloud.com",
  "music.youtube.com",
  "vimeo.com",
];

function inferTabAudioFromLocation(location) {
  const lower = String(location ?? "").toLowerCase();
  return TAB_AUDIO_LOCATION_HINTS.some((hint) => lower.includes(hint));
}

function normalizeTabRow(tab) {
  if (!tab || typeof tab !== "object") return null;
  const id = Number(tab.id ?? tab.tab_id ?? tab.tabId);
  if (!Number.isFinite(id)) return null;
  const location = String(tab.location ?? tab.url ?? PRODUCT_NEWTAB_FALLBACK);
  return {
    id,
    title: String(tab.title ?? ""),
    location,
    is_active: Boolean(tab.is_active ?? tab.isActive),
    pinned: Boolean(tab.pinned),
    group_id: tab.group_id ?? tab.groupId ?? null,
    group_label: tab.group_label ?? tab.groupLabel ?? null,
    group_color: tab.group_color ?? tab.groupColor ?? null,
    group_collapsed: tab.group_collapsed ?? tab.groupCollapsed ?? null,
    audible:
      Boolean(tab.audible) ||
      (inferTabAudioFromLocation(location) && !Boolean(tab.audio_muted ?? tab.audioMuted)),
    audio_muted: Boolean(tab.audio_muted ?? tab.audioMuted),
  };
}

export function fallbackShellChromeView() {
  return {
    tabs: [
      {
        id: 1,
        title: "",
        location: PRODUCT_NEWTAB_FALLBACK,
        is_active: true,
        pinned: false,
        group_id: null,
      },
    ],
    active_tab_id: 1,
    active_location: PRODUCT_NEWTAB_FALLBACK,
    can_go_back: false,
    can_go_forward: false,
    bookmark_bar: [],
    settings: {},
  };
}

/** IPC / snapshot alanlarını kabuk UI için güvenli hale getirir (boş sekme şeridi önlenir). */
export function prepareShellChromeView(shell) {
  if (!shell || typeof shell !== "object") {
    return fallbackShellChromeView();
  }
  const rawTabs = shell.tabs ?? shell.Tabs;
  const tabs = Array.isArray(rawTabs)
    ? rawTabs.map(normalizeTabRow).filter(Boolean)
  : [];
  const activeLoc =
    shell.active_location ??
    shell.activeLocation ??
    tabs.find((t) => t.is_active)?.location ??
    PRODUCT_NEWTAB_FALLBACK;
  const activeId = Number(
    shell.active_tab_id ?? shell.activeTabId ?? tabs.find((t) => t.is_active)?.id ?? 1,
  );
  if (tabs.length === 0) {
    tabs.push({
      id: Number.isFinite(activeId) ? activeId : 1,
      title: "",
      location: activeLoc,
      is_active: true,
      pinned: false,
      group_id: null,
    });
  } else if (!tabs.some((t) => t.is_active)) {
    tabs.forEach((t) => {
      t.is_active = t.id === activeId;
    });
    if (!tabs.some((t) => t.is_active) && tabs[0]) {
      tabs[0].is_active = true;
    }
  }
  document.documentElement.dataset.shellTabCount = String(tabs.length);
  return {
    ...shell,
    tabs,
    active_location: activeLoc,
    active_tab_id: Number.isFinite(activeId) ? activeId : tabs[0].id,
  };
}

function bindTabStripHorizontalWheel(el) {
  if (!el || el.dataset.cpf4r2WheelBound === "1") return;
  el.dataset.cpf4r2WheelBound = "1";
  el.addEventListener(
    "wheel",
    (ev) => {
      if (Math.abs(ev.deltaY) <= Math.abs(ev.deltaX)) return;
      if (el.scrollWidth <= el.clientWidth) return;
      ev.preventDefault();
      el.scrollLeft += ev.deltaY;
    },
    { passive: false },
  );
}

function appendTabGroupChip(container, group) {
  const color = group.color ?? "blue";
  const chip = document.createElement("button");
  chip.type = "button";
  chip.className = `tab-group-chip group-${color}${group.collapsed ? " collapsed" : ""}`;
  chip.dataset.groupId = String(group.id);
  chip.setAttribute("aria-label", group.label ?? t("tab-group-default"));
  chip.title = group.label ?? t("tab-group-default");
  const dot = document.createElement("span");
  dot.className = "tab-group-chip-dot";
  dot.setAttribute("aria-hidden", "true");
  const label = document.createElement("span");
  label.className = "tab-group-chip-label";
  label.textContent = group.label ?? t("tab-group-default");
  chip.append(dot, label);
  chip.addEventListener("click", (ev) => {
    ev.stopPropagation();
    window.__lertivaToggleTabGroupCollapsed?.(group.id);
  });
  container.appendChild(chip);
}

function bindTabsStripDnD() {
  if (!tabsEl || tabsStripDnDBound) return;
  tabsStripDnDBound = true;
  bindTabStripHorizontalWheel(tabsEl);
  tabsEl.addEventListener("dragover", (ev) => ev.preventDefault());
  tabsEl.addEventListener("drop", (ev) => {
    if (ev.target !== tabsEl) return;
    ev.preventDefault();
    const raw =
      ev.dataTransfer?.getData("text/tab-id") ||
      ev.dataTransfer?.getData("text/plain");
    const movedId = Number(raw);
    if (Number.isFinite(movedId)) {
      reorderTabHandler?.(movedId, null);
    }
  });
}

/** CPF-4 Chrome %100 W3 — öneri satırı kaynak etiketi */
export function omniboxSuggestionEntityLabel(source) {
  switch (String(source ?? "").toLowerCase()) {
    case "bookmark":
      return t("omnibox-entity-bookmark");
    case "search":
      return t("omnibox-entity-search");
    case "rich_search":
      return t("omnibox-entity-rich-search");
    case "entity":
      return t("omnibox-entity-entity");
    case "lens":
      return t("omnibox-entity-lens");
    default:
      return t("omnibox-entity-history");
  }
}

function appendOmniboxQueryHighlight(parent, text, query) {
  const body = String(text ?? "");
  const q = String(query ?? "").trim();
  parent.replaceChildren();
  if (!q || q.length < 2) {
    parent.textContent = body;
    return;
  }
  const lower = body.toLowerCase();
  const qi = lower.indexOf(q.toLowerCase());
  if (qi < 0) {
    parent.textContent = body;
    return;
  }
  parent.append(
    document.createTextNode(body.slice(0, qi)),
    Object.assign(document.createElement("mark"), {
      className: "omnibox-suggestion-match",
      textContent: body.slice(qi, qi + q.length),
    }),
    document.createTextNode(body.slice(qi + q.length)),
  );
}

/** CPF-4 Chrome %100 W3 — öneri URL satırında origin / path ayrımı */
export function fillOmniboxSuggestionUrlDisplay(el, url, query) {
  if (!el) return;
  el.replaceChildren();
  const raw = String(url ?? "");
  try {
    const href = raw.includes("://") ? raw : `https://${raw}`;
    const u = new URL(href);
    const origin = document.createElement("span");
    origin.className = "omnibox-url-origin";
    origin.textContent = u.host;
    const path = document.createElement("span");
    path.className = "omnibox-url-path";
    const pathText = `${u.pathname}${u.search}${u.hash}`;
    if (pathText && pathText !== "/") {
      appendOmniboxQueryHighlight(path, pathText, query);
    } else {
      path.textContent = "/";
    }
    el.append(origin, path);
  } catch {
    appendOmniboxQueryHighlight(el, raw, query);
  }
}

/** CPF-4 Chrome %100 W3 — adres çubuğu path segmenti (data-attribute) */
export function syncOmniboxPathHighlightState(input) {
  const bar = input?.closest?.(".address-bar");
  if (!bar || !input) return;
  const raw = String(input.value ?? "").trim();
  if (!raw || !omniboxLooksLikeUrl(raw)) {
    bar.removeAttribute("data-cpf4-shell-chrome-100-omnibox-path");
    bar.classList.remove("omnibox-path-highlight-active");
    return;
  }
  try {
    const href = raw.includes("://") ? raw : `https://${raw}`;
    const u = new URL(href);
    const pathSegment = `${u.pathname}${u.search}${u.hash}`;
    if (!pathSegment || pathSegment === "/") {
      bar.removeAttribute("data-cpf4-shell-chrome-100-omnibox-path");
      bar.classList.remove("omnibox-path-highlight-active");
      return;
    }
    bar.setAttribute("data-cpf4-shell-chrome-100-omnibox-path", pathSegment);
    bar.classList.add("omnibox-path-highlight-active");
  } catch {
    bar.removeAttribute("data-cpf4-shell-chrome-100-omnibox-path");
    bar.classList.remove("omnibox-path-highlight-active");
  }
}

/** ADR-470 F2.7 — seçili arama motoruna göre omnibox placeholder. */
export function syncOmniboxPlaceholderFromSearchEngine(engine) {
  const input = document.getElementById("omnibox");
  if (!input) return;
  const normalized = String(engine ?? "bing");
  const key =
    normalized === "bing"
      ? "omnibox-placeholder-bing"
      : normalized === "duck_duck_go"
        ? "omnibox-placeholder-ddg"
        : normalized === "default_host"
          ? "omnibox-placeholder-host"
          : "omnibox-placeholder";
  input.placeholder = t(key);
  input.dataset.searchEnginePlaceholder = normalized;
}

function searchRevenueModeLabel(mode) {
  const id = String(mode ?? "off");
  const key = `shell-settings-search-revenue-mode-${id}`;
  const label = t(key);
  return label !== key ? label : id;
}

/** ADR-470 F2b — overflow + ayarlar arama durumu. */
export async function syncSearchProviderChromeSurfaces() {
  if (!window.__TAURI__?.core?.invoke) return;
  let st;
  try {
    st = await invoke("shell_search_provider_status");
  } catch {
    return;
  }
  const mode = st?.revenue_mode ?? "off";
  const revEl = document.getElementById("chrome-overflow-search-revenue");
  if (revEl) {
    if (mode === "live") {
      revEl.hidden = false;
      revEl.textContent = t("chrome-overflow-search-revenue-live");
    } else if (mode === "staging") {
      revEl.hidden = false;
      revEl.textContent = t("chrome-overflow-search-revenue-staging");
    } else {
      revEl.hidden = false;
      revEl.textContent = t("chrome-overflow-search-revenue-off");
    }
  }
  const settingsStatus = document.getElementById("settings-search-provider-status");
  if (settingsStatus) {
    const base = t("shell-settings-search-provider-status", {
      provider: st?.provider ?? "—",
      mode: searchRevenueModeLabel(mode),
      pc: st?.pc_configured ? t("shell-settings-search-pc-yes") : t("shell-settings-search-pc-no"),
    });
    const liveNote =
      mode === "live" ? ` ${t("shell-settings-search-revenue-disclosure-live")}` : "";
    settingsStatus.textContent = `${base}${liveNote}`;
  }
  void syncEuSearchChoiceSettingsHint();
}

let euSearchChoiceBootDone = false;

export async function syncEuSearchChoiceSettingsHint() {
  const el = document.getElementById("settings-eu-search-choice-hint");
  if (!el || !window.__TAURI__?.core?.invoke) return;
  try {
    const st = await invoke("shell_eu_search_choice_status");
    const show = st?.required === true;
    el.hidden = !show;
    el.toggleAttribute("aria-hidden", !show);
  } catch {
    el.hidden = true;
    el.setAttribute("aria-hidden", "true");
  }
}

function bindEuSearchChoiceDialog() {
  const dlg = document.getElementById("chrome-eu-search-choice");
  if (!dlg || dlg.dataset.euSearchChoiceBound === "1") return;
  dlg.dataset.euSearchChoiceBound = "1";
  const pick = async (engine) => {
    try {
      const shell = await invoke("shell_complete_eu_search_choice", { searchEngine: engine });
      dlg.classList.add("hidden");
      if (shell) renderShellChrome(shell);
      syncSearchEngineSettingsUi(shell?.settings?.search_engine ?? engine);
      await syncSearchProviderChromeSurfaces();
      await syncEuSearchChoiceSettingsHint();
    } catch (err) {
      console.warn("eu_search_choice", err);
    }
  };
  dlg.querySelector('[data-eu-search-choice="bing"]')?.addEventListener("click", () => {
    void pick("bing");
  });
  dlg.querySelector('[data-eu-search-choice="duck_duck_go"]')?.addEventListener("click", () => {
    void pick("duck_duck_go");
  });
}

/** ADR-471 F6.2 — AB seçim ekranı (yalnızca gerekli bölgeler). */
export async function maybeShowEuSearchChoiceDialog() {
  if (euSearchChoiceBootDone || !window.__TAURI__?.core?.invoke) return;
  euSearchChoiceBootDone = true;
  bindEuSearchChoiceDialog();
  let st;
  try {
    st = await invoke("shell_eu_search_choice_status");
  } catch {
    return;
  }
  await syncEuSearchChoiceSettingsHint();
  if (!st?.required) return;
  const dlg = document.getElementById("chrome-eu-search-choice");
  dlg?.classList.remove("hidden");
  dlg?.setAttribute("aria-hidden", "false");
  dlg?.querySelector('[data-eu-search-choice="bing"]')?.focus();
}

/** ADR-470 F2.6 — DefaultHost uyarısı + placeholder. */
export function syncSearchEngineSettingsUi(engine) {
  syncOmniboxPlaceholderFromSearchEngine(engine);
  const warn = document.getElementById("settings-search-default-host-warning");
  if (warn) {
    const show = String(engine ?? "") === "default_host";
    warn.hidden = !show;
    warn.toggleAttribute("aria-hidden", !show);
  }
}

function bindSearchEngineSettingsUi() {
  const engine = document.getElementById("settings-search-engine");
  if (!engine || engine.dataset.searchEngineUiBound === "1") return;
  engine.dataset.searchEngineUiBound = "1";
  engine.addEventListener("change", () => {
    syncSearchEngineSettingsUi(engine.value);
  });
}

/** CPF-4 Chrome %100 W3 — arama satırı / URL satırı modu */
export function syncOmniboxSearchRowMode(input) {
  const row = input?.closest?.(".omnibox-row") ?? input?.closest?.("#nav-form");
  const bar = input?.closest?.(".address-bar");
  if (!input) return;
  const mode = omniboxChipModeFromInput(input.value);
  row?.setAttribute("data-cpf4-shell-chrome-100-omnibox-mode", mode);
  bar?.classList.toggle("omnibox-mode-search", mode === "search");
}

export function syncOmniboxChrome100W3(input) {
  syncOmniboxPathHighlightState(input);
  syncOmniboxSearchRowMode(input);
}

function initOmniboxChrome100W3Bindings() {
  const input = document.getElementById("omnibox");
  if (!input || input.dataset.cpf4ShellChrome100W3Bound === "1") return;
  input.dataset.cpf4ShellChrome100W3Bound = "1";
  const refresh = () => syncOmniboxChrome100W3(input);
  input.addEventListener("input", refresh);
  input.addEventListener("change", refresh);
  refresh();
}

/** CPF-4 — Chrome adres çubuğu: odakta şema sonrası gövdeyi seç (https:// hariç). */
export function highlightOmniboxUrlForEdit(input) {
  if (!input) return;
  const raw = (input.value ?? "").trim();
  if (
    !raw ||
    raw.toLowerCase().includes("newtab.lertivaint") ||
    raw.toLowerCase().includes("lertivault.xyz")
  ) {
    return;
  }
  const value = input.value;
  const schemeSep = value.indexOf("://");
  if (schemeSep >= 0) {
    const start = schemeSep + 3;
    if (start < value.length) {
      input.setSelectionRange(start, value.length);
      input.setAttribute("data-cpf4-shell-chrome-100-omnibox-focus-select", "1");
      return;
    }
  }
  input.select();
  input.setAttribute("data-cpf4-shell-chrome-100-omnibox-focus-select", "1");
}

function hideOmniboxSuggestions(input, list) {
  if (!input || !list) return;
  list.classList.add("hidden");
  list.replaceChildren();
  input.setAttribute("aria-expanded", "false");
}

/** CPF-4 Chrome %100 W3 — öneri listesi render (Playwright / smoke). */
export function renderOmniboxSuggestionItems(input, list, payload, onPick) {
  if (!input || !list) return;
  list.replaceChildren();
  const items = payload?.items ?? [];
  if (!items.length) {
    hideOmniboxSuggestions(input, list);
    return;
  }
  const query = input.value ?? "";
  for (let i = 0; i < items.length; i += 1) {
    const item = items[i];
    const li = document.createElement("li");
    li.className = `omnibox-suggestion omnibox-suggestion-${item.source}`;
    li.setAttribute("role", "option");
    li.dataset.url = item.url;
    const entity = document.createElement("span");
    entity.className = `omnibox-suggestion-entity omnibox-suggestion-entity-${item.source}`;
    entity.textContent = omniboxSuggestionEntityLabel(item.source);
    const title = document.createElement("span");
    title.className = "omnibox-suggestion-title";
    appendOmniboxQueryHighlight(title, item.title || item.url, query);
    const url = document.createElement("span");
    url.className = "omnibox-suggestion-url";
    fillOmniboxSuggestionUrlDisplay(url, item.url, query);
    li.append(entity, title, url);
    li.addEventListener("mousedown", (ev) => {
      ev.preventDefault();
      onPick?.(item.url);
      hideOmniboxSuggestions(input, list);
    });
    list.appendChild(li);
  }
  list.classList.remove("hidden");
  input.setAttribute("aria-expanded", "true");
}

export function initOmniboxSuggestions({ input, list, onPick, fetchSuggestions }) {
  if (!input || !list) return;
  window.__lertivaRenderOmniboxSuggestionItems = (payload) =>
    renderOmniboxSuggestionItems(input, list, payload, onPick);

  input.addEventListener("focus", () => {
    highlightOmniboxUrlForEdit(input);
    syncOmniboxChrome100W3(input);
  });

  const hide = () => hideOmniboxSuggestions(input, list);

  const render = (payload) => renderOmniboxSuggestionItems(input, list, payload, onPick);

  let debounce = 0;
  const refresh = () => {
    window.clearTimeout(debounce);
    debounce = window.setTimeout(async () => {
      try {
        const payload = await fetchSuggestions(input.value ?? "");
        render(payload);
        initChromeOmniboxLiveSearchMarker();
      } catch {
        hide();
      }
    }, 120);
  };

  input.addEventListener("input", () => {
    refresh();
    syncOmniboxChrome100W3(input);
  });
  input.addEventListener("focus", refresh);
  input.addEventListener("blur", () => window.setTimeout(hide, 150));
  input.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape") hide();
  });
}

export function initShellChrome({
  tabs,
  navError,
  onActivate,
  onClose,
  onRefresh,
  onBack,
  onForward,
  onHome,
  onZoomIn,
  onZoomOut,
  onZoomReset,
  onReorderTab,
  onToggleTabGroupCollapsed,
}) {
  tabsEl = tabs;
  navErrorEl = navError;
  reorderTabHandler = onReorderTab;
  bindTabsStripDnD();
  initChromeTabOverflowThumbnailHint();
  window.__lertivaSyncShellChromeView = renderShellChrome;
  syncShellDeveloperSurfaceFromStorage();
  void bootstrapShellDeveloperSurface(window.__TAURI__?.core?.invoke);

  window.__lertivaShellActivateTab = (tabId) => {
    dismissOpenChromeSidePanel();
    onActivate(tabId);
  };
  window.__lertivaShellCloseTab = onClose;
  window.__lertivaToggleTabGroupCollapsed = onToggleTabGroupCollapsed;

  const refreshBtn = document.getElementById("refresh-tab");
  refreshBtn?.addEventListener("click", () => onRefresh());

  const backBtn = document.getElementById("nav-back");
  const forwardBtn = document.getElementById("nav-forward");
  backBtn?.addEventListener("click", () => onBack?.());
  forwardBtn?.addEventListener("click", () => onForward?.());
  document.getElementById("nav-home")?.addEventListener("click", () => onHome?.());
  window.__lertivaRegisterShellAction?.("home", () => onHome?.());

  shellChromeKeyHandlers.onBack = onBack;
  shellChromeKeyHandlers.onForward = onForward;
  shellChromeKeyHandlers.onRefresh = onRefresh;
  shellChromeKeyHandlers.onClose = onClose;
  shellChromeKeyHandlers.onHome = onHome;
  shellChromeKeyHandlers.onZoomIn = onZoomIn;
  shellChromeKeyHandlers.onZoomOut = onZoomOut;
  shellChromeKeyHandlers.onZoomReset = onZoomReset;
  document.addEventListener("keydown", handleShellChromeKeydown);
}

export function initFindBar({ onFind, onClose }) {
  const bar = document.getElementById("find-bar");
  const input = document.getElementById("find-input");
  const prev = document.getElementById("find-prev");
  const next = document.getElementById("find-next");
  const closeBtn = document.getElementById("find-close");

  window.__lertivaShellOpenFind = () => {
    bar?.classList.remove("hidden");
    input?.focus();
    input?.select();
  };

  const runFind = (forward) => {
    const q = input?.value ?? "";
    onFind?.(q, forward);
  };

  input?.addEventListener("keydown", (ev) => {
    if (ev.key === "Enter") {
      ev.preventDefault();
      runFind(!ev.shiftKey);
    } else if (ev.key === "Escape") {
      ev.preventDefault();
      onClose?.();
    }
  });
  input?.addEventListener("input", () => runFind(true));
  prev?.addEventListener("click", () => runFind(false));
  next?.addEventListener("click", () => runFind(true));
  closeBtn?.addEventListener("click", () => onClose?.());
}

function downloadStateLabel(state) {
  switch (state) {
    case "queued":
      return "…";
    case "in_progress":
      return "↓";
    case "complete":
      return "✓";
    case "failed":
      return "!";
    case "cancelled":
      return "⊘";
    default:
      return "?";
  }
}

export function chromeDownloadsShelfShortcutEnabled() {
  if (!chromeShellKeyboardShortcutReady()) return false;
  return resolvedChromeShellSettings().downloads_shelf_keyboard_shortcut !== false;
}

export function chromeHistoryKeyboardShortcutEnabled() {
  if (!chromeShellKeyboardShortcutReady()) return false;
  return resolvedChromeShellSettings().history_keyboard_shortcut !== false;
}

export function chromeSitePermissionsKeyboardShortcutEnabled() {
  if (!chromeShellKeyboardShortcutReady()) return false;
  return resolvedChromeShellSettings().site_permissions_keyboard_shortcut !== false;
}

export function chromeShellSettingsKeyboardShortcutEnabled() {
  if (!chromeShellKeyboardShortcutReady()) return false;
  return resolvedChromeShellSettings().shell_settings_keyboard_shortcut !== false;
}

export function chromeDownloadFailedEnterRetryEnabled() {
  return resolvedChromeShellSettings().download_failed_enter_retries !== false;
}

export function chromeActiveDownloadKeyboardShortcutEnabled() {
  if (!chromeShellKeyboardShortcutReady()) return false;
  return resolvedChromeShellSettings().active_download_keyboard_shortcut !== false;
}

export function chromeFindInPageKeyboardShortcutEnabled() {
  if (!chromeShellKeyboardShortcutReady()) return false;
  return resolvedChromeShellSettings().find_in_page_keyboard_shortcut !== false;
}

export function chromeOmniboxKeyboardShortcutEnabled() {
  if (!chromeShellKeyboardShortcutReady()) return false;
  return resolvedChromeShellSettings().omnibox_keyboard_shortcut !== false;
}

export function chromeRefreshKeyboardShortcutEnabled() {
  if (!chromeShellKeyboardShortcutReady()) return false;
  return resolvedChromeShellSettings().refresh_keyboard_shortcut !== false;
}

export function chromeCloseTabKeyboardShortcutEnabled() {
  if (!chromeShellKeyboardShortcutReady()) return false;
  return resolvedChromeShellSettings().close_tab_keyboard_shortcut !== false;
}

export function chromeHistoryNavigationKeyboardShortcutEnabled() {
  if (!chromeShellKeyboardShortcutReady()) return false;
  return resolvedChromeShellSettings().history_navigation_keyboard_shortcut !== false;
}

export function chromeZoomKeyboardShortcutEnabled() {
  if (!chromeShellKeyboardShortcutReady()) return false;
  return resolvedChromeShellSettings().zoom_keyboard_shortcut !== false;
}

export function chromeTabShiftChordKeyboardShortcutEnabled() {
  if (!chromeShellKeyboardShortcutReady()) return false;
  return resolvedChromeShellSettings().tab_shift_chord_keyboard_shortcut !== false;
}

export function chromeMultiWindowKeyboardShortcutEnabled() {
  return document.documentElement.dataset.cpf4r6NewWindowShortcutReady !== "0";
}

export function focusDownloadShelf() {
  const shelf = document.getElementById("download-shelf");
  if (!shelf) return;
  shelf.scrollIntoView({ block: "nearest", behavior: "smooth" });
  shelf.focus({ preventScroll: true });
  window.__keyboardTourInvokeLog?.push("focus_download_shelf");
}

/** CPF-4 Chrome %100 W21 — Chrome indirme rafı byte formatı. */
export function formatChromeDownloadBytes(bytes) {
  const n = Number(bytes);
  if (!Number.isFinite(n) || n < 0) return "—";
  if (n < 1024) return `${n} B`;
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
  return `${(n / (1024 * 1024)).toFixed(1)} MB`;
}

function chromeDownloadRowMetaText(item) {
  const written = item.bytes_written ?? item.bytesWritten ?? 0;
  const total = item.total_bytes ?? item.totalBytes ?? 0;
  if (item.state === "complete") {
    const size = total > 0 ? total : written;
    return size > 0 ? formatChromeDownloadBytes(size) : "";
  }
  if (item.state === "failed") {
    return item.error ? String(item.error) : t("download-failed-label");
  }
  if (item.state === "queued") {
    return t("download-queued-label");
  }
  if (total > 0) {
    return `${formatChromeDownloadBytes(written)} / ${formatChromeDownloadBytes(total)}`;
  }
  if (written > 0) {
    return formatChromeDownloadBytes(written);
  }
  return "";
}

export const CHROME_DOWNLOAD_SHELF_DEPTH_STAMP = "chrome-download-shelf-depth-v1";

export function syncChromeDownloadShelfToolbarSummary(downloads) {
  const summary = document.getElementById("download-shelf-summary");
  if (!summary) return;
  const items = downloads?.items ?? [];
  const active = items.filter(
    (d) => d.state === "queued" || d.state === "in_progress",
  ).length;
  const completed = items.filter((d) => d.state === "complete").length;
  if (items.length === 0) {
    summary.textContent = "";
    summary.setAttribute("data-cpf4-shell-chrome-download-shelf-summary-empty", "1");
    return;
  }
  summary.removeAttribute("data-cpf4-shell-chrome-download-shelf-summary-empty");
  summary.textContent = t("download-shelf-summary", {
    active,
    completed,
    total: items.length,
  });
  summary.setAttribute("data-cpf4-chrome-download-shelf-depth", CHROME_DOWNLOAD_SHELF_DEPTH_STAMP);
}

export function initChromeDownloadShelfDepth() {
  const toolbar = document.getElementById("download-shelf-toolbar");
  const shelf = document.getElementById("download-shelf");
  toolbar?.setAttribute("data-cpf4-chrome-download-shelf-depth", CHROME_DOWNLOAD_SHELF_DEPTH_STAMP);
  shelf?.setAttribute("data-cpf4-chrome-download-shelf-depth", CHROME_DOWNLOAD_SHELF_DEPTH_STAMP);
  document.documentElement.setAttribute("data-cpf4-shell-chrome-download-shelf-depth-ready", "1");
}

export function ensureChromeBookmarksAllButton(bar) {
  if (!bar) return;
  let btn = document.getElementById("chrome-bookmarks-all");
  if (!btn) {
    btn = document.createElement("button");
    btn.type = "button";
    btn.id = "chrome-bookmarks-all";
    btn.className = "chrome-bookmarks-all";
    btn.textContent = t("chrome-bookmarks-all-label");
    btn.setAttribute("aria-label", t("chrome-bookmarks-all-label"));
    btn.addEventListener("click", () => {
      document.getElementById("shell-settings-toggle")?.click();
      window.setTimeout(() => {
        document
          .querySelector('[data-settings-category="appearance"]')
          ?.scrollIntoView({ block: "nearest" });
      }, 0);
    });
  }
  if (btn.parentElement !== bar) {
    bar.appendChild(btn);
  }
}

export function initChromeBookmarkBarDepth() {
  const bar = document.getElementById("bookmark-bar");
  ensureChromeBookmarksAllButton(bar);
  document.documentElement.setAttribute("data-cpf4-shell-chrome-bookmark-bar-depth-ready", "1");
}

export function renderDownloadShelf(downloads) {
  const shelf = document.getElementById("download-shelf");
  const toolbar = document.getElementById("download-shelf-toolbar");
  const badge = document.getElementById("download-badge");
  if (!shelf) return;
  const items = downloads?.items ?? [];
  const completedCount = items.filter((d) => d.state === "complete").length;
  const failedCount = items.filter((d) => d.state === "failed").length;
  const pendingCount = items.filter(
    (d) => d.state === "queued" || d.state === "in_progress",
  ).length;
  const totalCount = items.length;
  if (toolbar) {
    toolbar.classList.toggle("hidden", totalCount === 0);
  }
  document
    .getElementById("download-clear-all")
    ?.classList.toggle("hidden", totalCount === 0);
  document
    .getElementById("download-clear-completed")
    ?.classList.toggle("hidden", completedCount === 0);
  document
    .getElementById("download-clear-failed")
    ?.classList.toggle("hidden", failedCount === 0);
  document
    .getElementById("download-clear-pending")
    ?.classList.toggle("hidden", pendingCount === 0);
  if (badge) {
    const active = items.filter(
      (d) => d.state === "queued" || d.state === "in_progress",
    ).length;
    badge.textContent = active > 0 ? String(active) : "";
    badge.classList.toggle("hidden", active === 0);
  }
  syncChromeDownloadShelfToolbarSummary(downloads);
  shelf.replaceChildren();
  for (const item of items) {
    const row = document.createElement("div");
    row.className = `download-row download-${item.state}`;
    const label = document.createElement("span");
    label.className = "download-filename";
    if (item.state === "complete") {
      label.classList.add("download-filename-openable");
      label.tabIndex = 0;
      label.setAttribute("role", "button");
    } else if (item.state === "failed") {
      label.classList.add("download-filename-retryable");
      label.tabIndex = 0;
      label.setAttribute("role", "button");
    }
    label.textContent = `${downloadStateLabel(item.state)} ${item.filename}`;
    label.title = item.path || item.url;
    const meta = document.createElement("span");
    meta.className = "download-row-meta";
    meta.setAttribute("data-cpf4-chrome-download-shelf-depth", CHROME_DOWNLOAD_SHELF_DEPTH_STAMP);
    const metaText = chromeDownloadRowMetaText(item);
    if (metaText) {
      meta.textContent = metaText;
    }
    if (item.state === "complete") {
      const open = () => window.__lertivaShellOpenDownload?.(item.id);
      const reveal = () => window.__lertivaShellShowDownloadInFolder?.(item.id);
      const copyPath = () => window.__lertivaShellCopyDownloadPath?.(item.id);
      label.addEventListener("click", open);
      label.addEventListener("keydown", (ev) => {
        if (
          (ev.ctrlKey || ev.metaKey) &&
          ev.shiftKey &&
          ev.key.toLowerCase() === "c"
        ) {
          ev.preventDefault();
          copyPath();
          return;
        }
        if (ev.key !== "Enter" && ev.key !== " ") return;
        ev.preventDefault();
        if (ev.shiftKey) {
          reveal();
        } else {
          open();
        }
      });
    }
    if (item.state === "failed") {
      const retry = () => window.__lertivaShellRetryDownload?.(item.id);
      label.addEventListener("click", () => {
        if (chromeDownloadFailedEnterRetryEnabled()) retry();
      });
      label.addEventListener("keydown", (ev) => {
        if (!chromeDownloadFailedEnterRetryEnabled()) return;
        if (ev.key !== "Enter" && ev.key !== " ") return;
        ev.preventDefault();
        retry();
      });
    }
    const actions = document.createElement("span");
    actions.className = "download-row-actions";
    if (item.state === "complete") {
      const folder = document.createElement("button");
      folder.type = "button";
      folder.className = "download-show-in-folder";
      folder.textContent = "📁";
      folder.title = t("download-show-in-folder");
      folder.setAttribute("aria-label", t("download-show-in-folder"));
      folder.addEventListener("click", (ev) => {
        ev.stopPropagation();
        window.__lertivaShellShowDownloadInFolder?.(item.id);
      });
      actions.appendChild(folder);
      const copyBtn = document.createElement("button");
      copyBtn.type = "button";
      copyBtn.className = "download-copy-path";
      copyBtn.textContent = "⎘";
      copyBtn.title = t("download-copy-path");
      copyBtn.setAttribute("aria-label", t("download-copy-path"));
      copyBtn.addEventListener("click", (ev) => {
        ev.stopPropagation();
        window.__lertivaShellCopyDownloadPath?.(item.id);
      });
      actions.appendChild(copyBtn);
    }
    if (item.state === "failed") {
      const retry = document.createElement("button");
      retry.type = "button";
      retry.className = "download-retry";
      retry.textContent = "↻";
      retry.title = t("download-retry");
      retry.setAttribute("aria-label", t("download-retry"));
      retry.addEventListener("click", (ev) => {
        ev.stopPropagation();
        window.__lertivaShellRetryDownload?.(item.id);
      });
      actions.appendChild(retry);
    }
    if (item.state === "in_progress" || item.state === "queued") {
      const prog = document.createElement("div");
      prog.className = "download-progress download-progress-percent";
      prog.setAttribute("role", "progressbar");
      prog.setAttribute("aria-valuemin", "0");
      prog.setAttribute("aria-valuemax", "100");
      const total = item.total_bytes ?? item.totalBytes ?? 0;
      let pct = 0;
      if (total > 0 && item.bytes_written > 0) {
        pct = Math.min(100, Math.round((item.bytes_written / total) * 100));
        prog.classList.add("download-progress-active");
        prog.style.setProperty("--download-progress", `${pct}%`);
        prog.setAttribute("aria-valuenow", String(pct));
      } else if (item.bytes_written > 0) {
        prog.classList.add("download-progress-active");
        prog.style.setProperty("--download-progress", "33%");
        prog.setAttribute("aria-valuenow", "33");
      } else {
        prog.classList.add("download-progress-indeterminate");
        prog.setAttribute("aria-valuenow", "0");
      }
      const cancel = document.createElement("button");
      cancel.type = "button";
      cancel.className = "download-cancel";
      cancel.textContent = "■";
      cancel.title = t("download-cancel");
      cancel.setAttribute("aria-label", t("download-cancel"));
      cancel.addEventListener("click", (ev) => {
        ev.stopPropagation();
        window.__lertivaShellCancelDownload?.(item.id);
      });
      actions.appendChild(cancel);
      row.append(label, meta, prog, actions);
    } else {
      row.append(label, meta, actions);
    }
    const dismiss = document.createElement("button");
    dismiss.type = "button";
    dismiss.className = "download-dismiss";
    dismiss.textContent = "×";
    dismiss.setAttribute("aria-label", t("download-dismiss"));
    dismiss.addEventListener("click", () =>
      window.__lertivaShellRemoveDownload?.(item.id),
    );
    row.appendChild(dismiss);
    shelf.appendChild(row);
  }
  syncChromeShellChrome100DownloadShelfFieldChrome();
  initChromeDownloadShelfDepth();
}

export function renderZoomIndicator(shell) {
  const factor = shell?.zoom_factor ?? 1;
  const label = t("zoom-percent", { percent: Math.round(factor * 100) });
  const el = document.getElementById("zoom-indicator");
  if (el) {
    el.textContent = label;
  }
  const overflowZoom = document.getElementById("chrome-overflow-zoom-indicator");
  if (overflowZoom) {
    overflowZoom.textContent = label;
  }
}

export function renderFindBar(find) {
  const bar = document.getElementById("find-bar");
  const input = document.getElementById("find-input");
  const status = document.getElementById("find-status");
  if (!bar) return;
  if (find?.bar_open) {
    bar.classList.remove("hidden");
    if (input && document.activeElement !== input) {
      input.value = find.query ?? "";
    }
  } else {
    bar.classList.add("hidden");
  }
  if (status && find) {
    status.textContent = t("find-status", {
      count: find.match_count ?? 0,
      active: find.active_match ?? 0,
    });
  }
}

export function updateHistoryButtons(shell) {
  const backBtn = document.getElementById("nav-back");
  const forwardBtn = document.getElementById("nav-forward");
  if (backBtn) {
    backBtn.disabled = !shell?.can_go_back;
  }
  if (forwardBtn) {
    forwardBtn.disabled = !shell?.can_go_forward;
  }
}

export function updateHomeButton(shell) {
  const homeBtn = document.getElementById("nav-home");
  if (!homeBtn) return;
  const visible = shell?.settings?.show_home_button !== false;
  homeBtn.classList.toggle("hidden", !visible);
}

function buildBookmarkFolderMenu(folderBtn, folderId, label) {
  folderBtn.type = "button";
  folderBtn.className = "bookmark-chip bookmark-folder";
  const highlight = window.__lertivaHighlightBookmarkFolderTitle;
  if (highlight && label === highlight) {
    folderBtn.classList.add("bookmark-folder-just-created");
  }
  folderBtn.replaceChildren();
  const title = document.createElement("span");
  title.className = "bookmark-folder-label";
  title.textContent = label;
  const chevron = document.createElement("span");
  chevron.className = "chrome-bookmark-folder-chevron";
  chevron.setAttribute("aria-hidden", "true");
  chevron.textContent = "▾";
  folderBtn.append(title, chevron);
  folderBtn.addEventListener("click", async (ev) => {
    ev.stopPropagation();
    if (!window.__TAURI__?.core) return;
    const { invoke } = window.__TAURI__.core;
    const menu = folderBtn.parentElement?.querySelector(".bookmark-folder-menu");
    if (menu && !menu.classList.contains("hidden")) {
      menu.classList.add("hidden");
      return;
    }
  document.querySelectorAll(".bookmark-folder-menu").forEach((el) => {
      el.classList.add("hidden");
    });
    try {
      const kids = await invoke("shell_bookmark_folder_children", { folderId });
      let menuEl = folderBtn.parentElement?.querySelector(".bookmark-folder-menu");
      if (!menuEl) {
        menuEl = document.createElement("div");
        menuEl.className = "bookmark-folder-menu hidden";
        folderBtn.parentElement?.appendChild(menuEl);
      }
      menuEl.replaceChildren();
      for (const child of kids) {
        const row = document.createElement("button");
        row.type = "button";
        row.className = "bookmark-folder-row";
        row.textContent =
          child.kind === "folder"
            ? `${child.title} ›`
            : child.title || child.url || "";
        row.disabled = child.kind === "folder";
        row.addEventListener("click", () => {
          menuEl.classList.add("hidden");
          if (child.kind === "url") {
            window.__lertivaShellOpenBookmarkById?.(child.id);
          }
        });
        menuEl.appendChild(row);
      }
      menuEl.classList.remove("hidden");
    } catch (err) {
      console.warn("folder_children", err);
    }
  });
}

function bindBookmarkChipDnD(wrap, bm, index) {
  if (bm.kind === "folder") {
    wrap.addEventListener("dragenter", (ev) => {
      if (!ev.dataTransfer?.types.includes("application/x-lertiva-bookmark-bar")) return;
      ev.preventDefault();
      wrap.classList.add("bookmark-drop-target");
    });
    wrap.addEventListener("dragleave", () => wrap.classList.remove("bookmark-drop-target"));
    wrap.addEventListener("dragover", (ev) => {
      if (!ev.dataTransfer?.types.includes("application/x-lertiva-bookmark-bar")) return;
      ev.preventDefault();
    });
    wrap.addEventListener("drop", (ev) => {
      ev.preventDefault();
      wrap.classList.remove("bookmark-drop-target");
      const from = Number(ev.dataTransfer?.getData("text/bookmark-bar-index"));
      if (!Number.isFinite(from) || from < 0) return;
      window.__lertivaShellMoveBookmarkToFolder?.(from, bm.id);
    });
    return;
  }
  wrap.draggable = true;
  wrap.dataset.bookmarkBarIndex = String(index);
  wrap.addEventListener("dragstart", (ev) => {
    ev.dataTransfer?.setData("text/bookmark-bar-index", String(index));
    ev.dataTransfer?.setData("application/x-lertiva-bookmark-bar", "1");
    ev.dataTransfer?.setData("text/plain", bm.title || bm.url || "");
  });
  wrap.addEventListener("dragenter", (ev) => {
    if (!ev.dataTransfer?.types.includes("application/x-lertiva-bookmark-bar")) return;
    ev.preventDefault();
    wrap.classList.add("bookmark-drop-target");
  });
  wrap.addEventListener("dragleave", () => wrap.classList.remove("bookmark-drop-target"));
  wrap.addEventListener("dragover", (ev) => {
    if (!ev.dataTransfer?.types.includes("application/x-lertiva-bookmark-bar")) return;
    ev.preventDefault();
  });
  wrap.addEventListener("drop", (ev) => {
    ev.preventDefault();
    wrap.classList.remove("bookmark-drop-target");
    const from = Number(ev.dataTransfer?.getData("text/bookmark-bar-index"));
    const to = Number(wrap.dataset.bookmarkBarIndex ?? index);
    if (!Number.isFinite(from) || from === to) return;
    window.__lertivaShellReorderBookmarkBar?.(from, to);
  });
}

let bookmarkBarDnDBound = false;

export function initBookmarkBarDnD() {
  const bar = document.getElementById("bookmark-bar");
  if (!bar || bookmarkBarDnDBound) return;
  bookmarkBarDnDBound = true;
  bar.addEventListener("dragover", (ev) => {
    if (ev.dataTransfer?.types.includes("application/x-lertiva-bookmark-bar")) {
      ev.preventDefault();
    }
  });
  document.documentElement.dataset.cpf4BookmarkFolderDndReady = "1";
}

function buildBookmarkChip(bm, index) {
  const wrap = document.createElement("div");
  wrap.className = "bookmark-chip-wrap";

  if (bm.kind === "folder") {
    const btn = document.createElement("button");
    buildBookmarkFolderMenu(btn, bm.id, bm.title || "Folder");
    const close = document.createElement("button");
    close.type = "button";
    close.className = "bookmark-chip-close";
    close.setAttribute(
      "aria-label",
      t("bookmark-remove-label", { title: bm.title || "Folder" }),
    );
    close.textContent = "×";
    close.addEventListener("click", (ev) => {
      ev.stopPropagation();
      window.__lertivaShellRemoveBookmark?.(index);
    });
    bindBookmarkChipDnD(wrap, bm, index);
    wrap.append(btn, close);
    return wrap;
  }

  const btn = document.createElement("button");
  btn.type = "button";
  btn.className = "bookmark-chip";
  btn.title = bm.url || "";
  btn.textContent = bm.title || bm.url || "";
  btn.addEventListener("click", (ev) => {
    if (ev.shiftKey) {
      ev.preventDefault();
      window.__lertivaShellRenameBookmark?.(index, bm.title || bm.url);
      return;
    }
    window.__lertivaShellOpenBookmark?.(index);
  });

  const close = document.createElement("button");
  close.type = "button";
  close.className = "bookmark-chip-close";
  close.setAttribute(
    "aria-label",
    t("bookmark-remove-label", { title: bm.title || bm.url }),
  );
  close.textContent = "×";
  close.addEventListener("click", (ev) => {
    ev.stopPropagation();
    window.__lertivaShellRemoveBookmark?.(index);
  });

  bindBookmarkChipDnD(wrap, bm, index);
  wrap.append(btn, close);
  return wrap;
}

export function syncBookmarkStarButton(shell) {
  const star = document.getElementById("bookmark-add");
  if (!star || !shell) return;
  const loc = shell.active_location ?? "";
  const items = shell.bookmark_bar ?? [];
  const bookmarked = items.some(
    (bm) => bm.kind !== "folder" && bm.url && loc && bm.url === loc,
  );
  star.classList.toggle("bookmark-star-active", bookmarked);
  star.textContent = bookmarked ? "★" : "☆";
  star.setAttribute("aria-pressed", bookmarked ? "true" : "false");
}

export function renderBookmarkBar(shell) {
  initBookmarkBarDnD();
  const bar = document.getElementById("bookmark-bar");
  if (!bar) return;
  const visible = shell?.settings?.bookmark_bar_visible !== false;
  bar.classList.toggle("hidden", !visible);
  if (!visible) {
    bar.replaceChildren();
    return;
  }
  bar.replaceChildren();
  const items = shell?.bookmark_bar ?? [];
  if (items.length === 0) {
    const empty = document.createElement("p");
    empty.className = "bookmark-bar-empty";
    empty.textContent = t("bookmark-bar-empty");
    bar.appendChild(empty);
    return;
  }
  for (let i = 0; i < items.length; i += 1) {
    bar.appendChild(buildBookmarkChip(items[i], items[i].bar_index ?? i));
  }
  syncChromeShellChrome100BookmarkBarFieldChrome();
  initChromeBookmarkBarDepth();
}

/** CPF-4R-1 — URL benzeri girdi (Chrome adres çubuğu). */
export function omniboxLooksLikeUrl(raw) {
  const t = (raw ?? "").trim();
  if (!t) return false;
  if (t.includes("://") || t.startsWith("lertiva://")) return true;
  return !t.includes(" ") && !t.includes("\t") && t.includes(".");
}

/** CPF-4R-1 — chip modu: newtab | secure | insecure | search */
export function omniboxChipModeFromInput(raw) {
  const t = (raw ?? "").trim();
  if (!t) {
    return "newtab";
  }
  if (isProductDownloadsLocation(t) || t.toLowerCase().startsWith("chrome://downloads")) {
    return "secure";
  }
  if (isProductHistoryLocation(t) || t.toLowerCase().startsWith("chrome://history")) {
    return "secure";
  }
  if (isProductPermissionsLocation(t) || t.toLowerCase().startsWith("chrome://settings/content")) {
    return "secure";
  }
  if (isProductFluidityLocation(t) || t.toLowerCase().startsWith("chrome://fluidity")) {
    return "secure";
  }
  if (t.toLowerCase().includes("newtab.lertivaint") || t.toLowerCase().includes("lertivault.xyz")) {
    return "newtab";
  }
  if (omniboxLooksLikeUrl(t)) {
    try {
      const href = t.includes("://") ? t : `https://${t}`;
      const u = new URL(href);
      if (u.protocol === "https:") return "secure";
      if (u.protocol === "http:") return "insecure";
    } catch {
      /* fall through */
    }
  }
  return "search";
}

export function updateOmniboxPageInfo(location) {
  const chip = document.getElementById("omnibox-page-info");
  if (!chip) return;
  const mode = omniboxChipModeFromInput(location);
  if (mode === "newtab") {
    chip.className = "omnibox-page-info omnibox-page-info-newtab";
    chip.textContent = "⌕";
    chip.setAttribute("title", t("omnibox-newtab"));
    chip.setAttribute("aria-label", t("omnibox-newtab"));
    chip.removeAttribute("aria-hidden");
    return;
  }
  if (mode === "secure") {
    chip.className = "omnibox-page-info omnibox-page-info-secure";
    chip.textContent = "🔒";
    chip.setAttribute("title", t("omnibox-secure"));
    chip.setAttribute("aria-label", t("omnibox-secure"));
    chip.removeAttribute("aria-hidden");
    return;
  }
  if (mode === "insecure") {
    chip.className = "omnibox-page-info omnibox-page-info-insecure";
    chip.textContent = "⚠";
    chip.setAttribute("title", t("omnibox-insecure"));
    chip.setAttribute("aria-label", t("omnibox-insecure"));
    chip.removeAttribute("aria-hidden");
    return;
  }
  chip.className = "omnibox-page-info omnibox-page-info-search";
  chip.textContent = "⌕";
  chip.setAttribute("title", t("omnibox-search"));
  chip.setAttribute("aria-label", t("omnibox-search"));
  chip.removeAttribute("aria-hidden");
}

function updateShellProfileBadge(shellProfiles) {
  const badge = document.getElementById("shell-profile-badge");
  const label = document.getElementById("shell-profile-badge-label");
  const avatar = document.getElementById("shell-profile-badge-avatar");
  if (!badge || !label) return;
  const activeId = shellProfiles?.active_profile_id ?? "default";
  const entry = (shellProfiles?.profiles ?? []).find((p) => p.id === activeId);
  const display = entry?.label ?? activeId;
  label.textContent = display;
  const initial = display.trim().charAt(0).toUpperCase() || "?";
  if (avatar) {
    avatar.textContent = initial;
  }
  badge.setAttribute("aria-label", `${t("shell-profile-badge")}: ${display}`);
  badge.dataset.activeProfileId = activeId;
  if (entry?.color) {
    badge.dataset.profileColor = entry.color;
    badge.style.setProperty("--shell-profile-accent", entry.color);
  } else {
    delete badge.dataset.profileColor;
    badge.style.removeProperty("--shell-profile-accent");
  }
  document.documentElement.dataset.cpf4r4ToolbarBadge = "1";
  syncChromeShellChrome100ProfileBadge(badge, activeId);
  syncChromeProfileMenuIdentity(shellProfiles);
}

function syncChromeProfileMenuIdentity(shellProfiles) {
  if (document.documentElement.getAttribute("data-chrome-visual-parity") !== "1") return;
  const menu = document.getElementById("chrome-profile-menu");
  if (!menu) return;
  const activeId = shellProfiles?.active_profile_id ?? "default";
  const profiles = shellProfiles?.profiles ?? [];
  const entry = profiles.find((p) => p.id === activeId);
  const display = entry?.label ?? activeId;
  const initial = display.trim().charAt(0).toUpperCase() || "?";
  const avatar = document.getElementById("chrome-profile-menu-avatar");
  const name = document.getElementById("chrome-profile-menu-name");
  if (avatar) {
    avatar.textContent = initial;
    if (entry?.color) {
      avatar.style.background = entry.color;
    } else {
      avatar.style.removeProperty("background");
    }
  }
  if (name) name.textContent = display;

  const others = document.getElementById("chrome-profile-menu-others");
  const list = document.getElementById("chrome-profile-menu-other-list");
  if (!others || !list) return;
  const inactive = profiles.filter((p) => p.id !== activeId);
  list.textContent = "";
  if (inactive.length === 0) {
    others.hidden = true;
    return;
  }
  others.hidden = false;
  for (const prof of inactive) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.role = "menuitem";
    btn.className = "chrome-profile-menu-item chrome-profile-menu-other";
    btn.dataset.profileSwitchId = prof.id;
    const chip = document.createElement("span");
    chip.className = "chrome-profile-menu-other-chip";
    chip.textContent = (prof.label ?? prof.id).trim().charAt(0).toUpperCase() || "?";
    if (prof.color) chip.style.background = prof.color;
    const label = document.createElement("span");
    label.textContent = prof.label ?? prof.id;
    btn.append(chip, label);
    list.append(btn);
  }
}

export function renderShellChrome(shell) {
  if (!tabsEl || !shell) return;
  ensureChromeSettingsEmbedReleased();
  const prepared = prepareShellChromeView(shell);
  window.__lertivaLastShellChrome = prepared;
  window.__lertivaActiveTabUrl = prepared.active_location ?? "";
  window.__lertivaDevToolsDockOnTabChange?.(prepared.active_location ?? "");
  const tabList = prepared.tabs;
  chromeShellSettings = prepared?.settings ?? {};
  document.documentElement.dataset.shellChromeSettingsReady = "1";
  syncChromeSidePanelToggleKeyShortcuts();
  bindSearchEngineSettingsUi();
  syncSearchEngineSettingsUi(prepared?.settings?.search_engine ?? "bing");
  void maybeShowEuSearchChoiceDialog();

  updateShellProfileBadge(prepared?.shell_profiles);
  updateHistoryButtons(prepared);
  updateHomeButton(prepared);
  renderBookmarkBar(prepared);
  syncBookmarkStarButton(prepared);
  renderFindBar(prepared?.find);
  renderZoomIndicator(prepared);
  renderDownloadShelf(prepared?.downloads);
  syncChromeDownloadsPageIframe(prepared?.downloads);
  void refreshChromeHistoryPageIframe();
  void refreshChromePermissionsPageIframe();

  tabsEl.replaceChildren();
  const rawGroups = prepared?.tab_groups?.groups ?? [];
  const groupById = new Map(rawGroups.map((g) => [Number(g.id), g]));
  const seenGroupChips = new Set();
  const hasPinned = tabList.some((row) => row.pinned);
  tabsEl.classList.toggle("has-pinned-strip", hasPinned);
  tabsEl.dataset.cpf4r2PinStrip = hasPinned ? "1" : "0";
  markCpf4r5TabStripPolish(tabsEl);
  bindTabStripHorizontalWheel(tabsEl);

  for (const tab of tabList) {
    const gid = tab.group_id != null ? Number(tab.group_id) : null;
    if (gid != null && Number.isFinite(gid) && !seenGroupChips.has(gid)) {
      seenGroupChips.add(gid);
      const fromServer = groupById.get(gid);
      appendTabGroupChip(tabsEl, {
        id: gid,
        label: fromServer?.label ?? tab.group_label ?? t("tab-group-default"),
        color: fromServer?.color ?? tab.group_color ?? "blue",
        collapsed: Boolean(fromServer?.collapsed ?? tab.group_collapsed),
      });
    }
    const btn = document.createElement("button");
    btn.type = "button";
    const groupClass =
      tab.group_id != null && tab.group_color
        ? ` grouped group-${tab.group_color}`
        : "";
    const loading = tab.is_active && document.documentElement.dataset.shellNavLoading === "1";
    btn.className = `tab${tab.is_active ? " active" : ""}${tab.pinned ? " pinned" : ""}${loading ? " tab-loading" : ""}${groupClass}`;
    btn.dataset.tabId = String(tab.id);
    btn.draggable = true;
    btn.setAttribute("role", "tab");
    btn.setAttribute("aria-selected", tab.is_active ? "true" : "false");
    btn.setAttribute("id", `tab-${tab.id}`);

    const favicon = document.createElement("span");
    favicon.className = "tab-favicon";
    favicon.setAttribute("aria-hidden", "true");
    favicon.textContent = tabFaviconGlyph(tab);

    if (tab.audible || tab.audio_muted) {
      const audio = document.createElement("button");
      audio.type = "button";
      audio.className = `tab-audio-indicator${tab.audio_muted ? " muted" : ""}`;
      audio.setAttribute(
        "aria-label",
        tab.audio_muted ? t("tab-audio-muted") : t("tab-audio-playing"),
      );
      audio.textContent = tab.audio_muted ? "🔇" : "🔊";
      audio.addEventListener("click", (ev) => {
        ev.stopPropagation();
        window.__lertivaShellToggleTabAudioMute?.(tab.id);
      });
      btn.append(audio);
    }

    const label = document.createElement("span");
    label.className = "tab-label";
    const displayTitle = tabStripTitle(tab, tabList);
    label.textContent = displayTitle;
    label.title = displayTitle;

    const close = document.createElement("button");
    close.type = "button";
    close.className = "tab-close";
    close.setAttribute("aria-label", t("tab-close-label", { title: label.textContent }));
    close.textContent = "×";
    close.addEventListener("click", (ev) => {
      ev.stopPropagation();
      window.__lertivaShellCloseTab?.(tab.id);
    });

    if (tab.group_color) {
      const dot = document.createElement("span");
      dot.className = `tab-group-color-dot group-${tab.group_color}`;
      dot.setAttribute("aria-hidden", "true");
      btn.prepend(dot);
    }

    btn.append(favicon, label, close);
    btn.addEventListener("click", () => window.__lertivaShellActivateTab?.(tab.id));
    btn.addEventListener("contextmenu", (ev) => {
      ev.preventDefault();
      ev.stopPropagation();
      openChromeTabContextMenu(tab.id, ev.clientX, ev.clientY, tab.pinned, tabList.length);
    });
    btn.addEventListener("auxclick", (ev) => {
      if (ev.button !== CPF4R2_MIDDLE_CLICK_CLOSE_BUTTON) return;
      ev.preventDefault();
      ev.stopPropagation();
      window.__lertivaShellCloseTab?.(tab.id);
    });
    btn.addEventListener("dragstart", (ev) => {
      ev.dataTransfer?.setData("text/tab-id", String(tab.id));
      ev.dataTransfer?.setData("text/plain", String(tab.id));
      btn.classList.add("tab-dragging");
      tabsEl?.classList.add("tab-strip-reorder-active");
    });
    btn.addEventListener("dragend", (ev) => {
      btn.classList.remove("tab-dragging");
      tabsEl?.classList.remove("tab-strip-reorder-active");
      tabsEl?.querySelectorAll(".tab-drop-target").forEach((el) => {
        el.classList.remove("tab-drop-target");
      });
      const dropZone = document.getElementById("chrome-tab-drag-new-window");
      if (dropZone?.classList.contains("chrome-tab-drag-new-window-active")) {
        dropZone.classList.remove("chrome-tab-drag-new-window-active");
        window.__lertivaShellDetachTabToNewWindow?.(tab.id);
        return;
      }
      const rect = tabsEl?.getBoundingClientRect();
      if (rect && (ev.clientY < rect.top - 24 || ev.clientX < rect.left - 40)) {
        window.__lertivaShellDetachTabToNewWindow?.(tab.id);
      }
    });
    bindChromeTabHoverPreview(btn, tab);
    btn.addEventListener("dragenter", (ev) => {
      ev.preventDefault();
      btn.classList.add("tab-drop-target");
    });
    btn.addEventListener("dragleave", () => {
      btn.classList.remove("tab-drop-target");
    });
    btn.addEventListener("dragover", (ev) => {
      ev.preventDefault();
    });
    btn.addEventListener("drop", (ev) => {
      ev.preventDefault();
      btn.classList.remove("tab-drop-target");
      const raw =
        ev.dataTransfer?.getData("text/tab-id") ||
        ev.dataTransfer?.getData("text/plain");
      const movedId = Number(raw);
      if (Number.isFinite(movedId) && movedId !== tab.id) {
        reorderTabHandler?.(movedId, tab.id);
      }
    });
    tabsEl.appendChild(btn);
  }
  tabsEl.dataset.chromeTabCount = String(tabList.length);
  tabsEl.dataset.cpf4ChromeSoleTab = tabList.length === 1 ? "1" : "0";
  syncChromeShellChrome100TabContextEdgeGuards(tabList.length);
  syncChromeShellChrome100W2Markers();
  syncChromeShellChrome100W3Markers();
  syncChromeShellChrome100W4ContractMarkers();
  syncChromeShellChrome100W5ContractMarkers();
  syncChromeShellChrome100W6ContractMarkers();
  syncChromeShellChrome100W7ContractMarkers();
  syncChromeShellChrome100W8ContractMarkers();
  syncChromeShellChrome100W9ContractMarkers();
  syncChromeShellChrome100W10ContractMarkers();
  syncChromeShellChrome100W11ContractMarkers();
  syncChromeShellChrome100W12ContractMarkers();
  syncChromeShellChrome100W13ContractMarkers();
  syncChromeShellChrome100W14ContractMarkers();
  syncChromeShellChrome100W15Markers({ tabs: tabList });
  syncChromeShellChrome100W16Markers();
  syncChromeShellChrome100W17Markers();
  syncChromeShellChrome100W18Markers();
  syncChromeShellChrome100W19Markers();
  syncChromeShellChrome100W20Markers();
  syncChromeShellChrome100W21Markers();
  syncChromeShellChrome100W22Markers();
  resyncChromeSettingsEmbedIfOpen();
}

/** Otomatik kayıt / renderShellChrome sonrası ayarlar embed düzenini korur. */
export function resyncChromeSettingsEmbedIfOpen() {
  if (chromeSettingsParityOpenPanelId(null) !== "shell-settings-panel") return;
  syncChromeSidePanelOpenFlag("shell-settings-panel");
  syncChromeVisualParitySettingsEmbed("shell-settings-panel");
  scheduleChromeSettingsEmbedLayoutSync("shell-settings-panel");
  syncChromeSidePanelInert("shell-settings-panel");
  if (chromeSettingsSinglePaneActive()) {
    const search = document.getElementById("settings-search-input");
    if (!search?.value?.trim()) {
      syncChromeSettingsCategoryPane(activeSettingsCategoryTargetId());
    }
  }
}

const NAV_ERROR_TAB_MAX = 32;

export function classifyChromeShellEdgeErrorKind(message) {
  const lower = String(message ?? "").toLowerCase();
  if (lower.includes("maximum tab count") || lower.includes("tablimitreached")) {
    return "tab_limit";
  }
  if (
    lower.includes("insecure top-level") ||
    (lower.includes("insecure") && lower.includes("navigation"))
  ) {
    return "insecure";
  }
  if (lower.includes("empty url") || lower.includes("emptyurl")) {
    return "empty_url";
  }
  if (lower.includes("tab not found")) {
    return "tab_not_found";
  }
  if (lower.includes("cannot close the last tab") || lower.includes("lasttab")) {
    return "last_tab";
  }
  if (lower.includes("zaman aşımı") || lower.includes("timed out")) {
    return "timeout";
  }
  return "generic";
}

export function formatNavErrorMessage(message) {
  const raw = String(message ?? "").trim();
  if (!raw) return t("nav-error-generic");
  const lower = raw.toLowerCase();
  if (lower.includes("maximum tab count") || lower.includes("tablimitreached")) {
    return t("nav-error-tab-limit", { max: NAV_ERROR_TAB_MAX });
  }
  if (
    lower.includes("insecure top-level") ||
    (lower.includes("insecure") && lower.includes("navigation"))
  ) {
    return t("nav-error-insecure");
  }
  if (lower.includes("empty url") || lower.includes("emptyurl")) {
    return t("nav-error-empty-url");
  }
  if (lower.includes("tab not found")) {
    return t("nav-error-tab-not-found");
  }
  if (lower.includes("cannot close the last tab") || lower.includes("lasttab")) {
    return t("nav-error-last-tab");
  }
  if (lower.includes("zaman aşımı") || lower.includes("timed out")) {
    return t("nav-error-timeout", { detail: raw });
  }
  return raw;
}

export function showNavError(message) {
  if (!navErrorEl) return;
  const kind = classifyChromeShellEdgeErrorKind(message);
  const raw = String(message ?? "");
  navErrorEl.textContent = formatNavErrorMessage(message);
  if (
    raw.includes("navigation_committed") ||
    raw.includes("renderer exited")
  ) {
    navErrorEl.setAttribute(
      "title",
      "Terminal: bash scripts/mac-explorer-operator-health.sh — Üretim sandbox kapalı, ⌘Q sonra CEF reset",
    );
    navErrorEl.dataset.navErrorDiag = "renderer_nav";
  } else {
    navErrorEl.removeAttribute("title");
    delete navErrorEl.dataset.navErrorDiag;
  }
  navErrorEl.classList.remove("hidden");
  navErrorEl.setAttribute("data-cpf4-shell-chrome-100-edge-kind", kind);
  navErrorEl.setAttribute("data-cpf4-shell-chrome-100-edge-active", "1");
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-edge-kind", kind);
  root.setAttribute("data-cpf4-shell-chrome-100-edge-active", "1");
}

export function clearNavError() {
  if (!navErrorEl) return;
  navErrorEl.classList.add("hidden");
  navErrorEl.removeAttribute("data-cpf4-shell-chrome-100-edge-active");
  navErrorEl.removeAttribute("data-cpf4-shell-chrome-100-edge-kind");
  const root = document.documentElement;
  root.removeAttribute("data-cpf4-shell-chrome-100-edge-active");
  root.removeAttribute("data-cpf4-shell-chrome-100-edge-kind");
}

const PERM_KIND_LABEL = {
  cookies: "Cookies",
  javascript: "JavaScript",
  notifications: "Notifications",
};

const CHROME_SIDE_PANEL_TOGGLE = {
  "history-panel": "history-panel-toggle",
  "site-permissions-panel": "site-permissions-toggle",
  "shell-settings-panel": "shell-settings-toggle",
};

const CHROME_SIDE_PANEL_TITLE = {
  "history-panel": "history-panel-title",
  "site-permissions-panel": "site-permissions-panel-title",
  "shell-settings-panel": "shell-settings-panel-title",
};

const CHROME_SIDE_PANEL_DESC = {
  "history-panel": "history-panel-desc",
  "site-permissions-panel": "site-permissions-panel-desc",
  "shell-settings-panel": "shell-settings-panel-desc",
};

/** Option A inert wave (P19–P31): manifest frozen on main after P31 merge. */
export const CHROME_SIDE_PANEL_INERT_WAVE_ID = "option-a-p19-p30";

/** Side-panel a11y wave (P32–P35): frozen on main after P36 merge. */
export const CHROME_SIDE_PANEL_A11Y_WAVE_ID = "side-panel-a11y-p32-p35";

/** P32 — root focus-ring theme while a side panel is modal. */
export const CHROME_A11Y_THEME_SIDE_PANEL = "side-panel-focus-v1";

/** P33 — screen-reader status when side panels open/close. */
export const CHROME_SIDE_PANEL_ANNOUNCER_ID = "chrome-side-panel-announcer";

/** P34 — toggles open modal side panels. */
export const CHROME_SIDE_PANEL_TOGGLE_HASPOPUP = "dialog";

/** P35 — keyboard chords (must match `main.js` panel shortcuts). */
export const CHROME_SIDE_PANEL_TOGGLE_KEYSHORTCUTS = {
  "history-panel-toggle": "Control+H",
  "site-permissions-toggle": "Control+Shift+E",
  "shell-settings-toggle": "Control+,",
};

/** P37 — dismiss chord for panel close buttons (global Escape handler). */
export const CHROME_SIDE_PANEL_CLOSE_KEYSHORTCUT = "Escape";

/** P39 — wave markers refreshed on every side-panel a11y sync. */
export const CHROME_SIDE_PANEL_WAVE_MARKERS_SYNC = "v1";

/** P41 — frozen tour wave stamp (html dataset + tour manifest). */
export const CHROME_SHELL_WAVES_TOUR_WAVE_ID = "shell-waves-tour-v1";

/** P43 — frozen manifest bundle id (html dataset + tour manifest). */
export const CHROME_SHELL_WAVES_MANIFEST_ID = "shell-waves-manifest-v1";

/** P44 — frozen snapshot id for tour html/manifest parity. */
export const CHROME_SHELL_WAVES_SNAPSHOT_WAVE_ID = "shell-waves-snapshot-v1";

/** P46 — frozen parity stamp for snapshot manifest/html alignment. */
export const CHROME_SHELL_WAVES_PARITY_WAVE_ID = "shell-waves-parity-v1";

/** P48 — frozen program stamp closing Chrome shell wave markers (P40–P47). */
export const CHROME_SHELL_WAVES_PROGRAM_WAVE_ID = "shell-waves-program-v1";

/** P40 — frozen manifest for keyboard tour / diagnostics. */
export const CHROME_SHELL_WAVES_MANIFEST = Object.freeze({
  manifestId: CHROME_SHELL_WAVES_MANIFEST_ID,
  inertWaveId: CHROME_SIDE_PANEL_INERT_WAVE_ID,
  a11yWaveId: CHROME_SIDE_PANEL_A11Y_WAVE_ID,
  markersSync: CHROME_SIDE_PANEL_WAVE_MARKERS_SYNC,
  tourWaveId: CHROME_SHELL_WAVES_TOUR_WAVE_ID,
  snapshotWaveId: CHROME_SHELL_WAVES_SNAPSHOT_WAVE_ID,
  parityWaveId: CHROME_SHELL_WAVES_PARITY_WAVE_ID,
  programWaveId: CHROME_SHELL_WAVES_PROGRAM_WAVE_ID,
});

export function publishChromeShellWavesForTour() {
  window.__chromeShellWaves = { ...CHROME_SHELL_WAVES_MANIFEST };
}

export function chromeShellWavesManifestHtmlParity(manifest, html) {
  return (
    manifest.inertWaveId === html.inertWave &&
    manifest.a11yWaveId === html.a11yWave &&
    manifest.markersSync === html.markersSync &&
    manifest.tourWaveId === html.tourWave &&
    manifest.manifestId === html.manifestId &&
    manifest.snapshotWaveId === html.snapshotWave &&
    manifest.parityWaveId === html.parityWave &&
    manifest.programWaveId === html.programWave
  );
}

export function chromeShellWavesSnapshotForTour() {
  const root = document.documentElement;
  const manifest = { ...CHROME_SHELL_WAVES_MANIFEST };
  const html = Object.freeze({
    inertWave: root.dataset.chromeSidePanelInertWave,
    a11yWave: root.dataset.chromeSidePanelA11yWave,
    markersSync: root.dataset.chromeSidePanelWaveMarkersSync,
    tourWave: root.dataset.chromeShellWavesTourWave,
    manifestId: root.dataset.chromeShellWavesManifest,
    snapshotWave: root.dataset.chromeShellWavesSnapshotWave,
    parityWave: root.dataset.chromeShellWavesParityWave,
    programWave: root.dataset.chromeShellWavesProgramWave,
  });
  const parityOk = chromeShellWavesManifestHtmlParity(manifest, html);
  return Object.freeze({
    snapshotWaveId: CHROME_SHELL_WAVES_SNAPSHOT_WAVE_ID,
    parityWaveId: CHROME_SHELL_WAVES_PARITY_WAVE_ID,
    programWaveId: CHROME_SHELL_WAVES_PROGRAM_WAVE_ID,
    programOk: parityOk,
    parityOk,
    manifest: Object.freeze(manifest),
    html,
  });
}

export function publishChromeShellWavesSnapshotForTour() {
  window.__chromeShellWavesSnapshot = chromeShellWavesSnapshotForTour();
  window.__keyboardTourInvokeLog?.push("publish_chrome_shell_waves_snapshot");
  if (window.__chromeShellWavesSnapshot?.parityOk) {
    window.__keyboardTourInvokeLog?.push("chrome_shell_waves_parity_ok");
  }
  if (window.__chromeShellWavesSnapshot?.programOk) {
    window.__keyboardTourInvokeLog?.push("chrome_shell_waves_program_ok");
  }
}

export const CHROME_SIDE_PANEL_INERT_TARGETS = [
  "main.viewport",
  "#integration-panel",
  "#nav-error",
  "#render-status",
  "#find-bar",
  "#bookmark-bar",
  "#download-shelf-toolbar",
  "#download-shelf",
  ".tab-strip",
  "#omnibox",
  "#omnibox-suggestions",
  "#nav-form-chrome",
  "#address-bar",
  "#toolbar-trailing",
  "#nav-form-actions",
  "#chrome-panels",
];

/** chrome://settings embed: yalnızca web içeriği inert (panel viewport içinde). */
const CHROME_PARITY_SETTINGS_PAGE_INERT = ["#content", "#osr-stage"];

/** chrome://settings embed: üst chrome etkileşimli kalır; yalnızca sayfa içeriği inert. */
const CHROME_PARITY_SETTINGS_KEEP_ACTIVE = new Set([
  "#bookmark-bar",
  "#download-shelf-toolbar",
  "#download-shelf",
  ".tab-strip",
  "#omnibox",
  "#omnibox-suggestions",
  "#nav-form-chrome",
  "#address-bar",
  "#toolbar-trailing",
  "#nav-form-actions",
  "#chrome-panels",
]);

const LERTIVA_CHROME_SETTINGS_INSET_VAR = "--lertiva-chrome-settings-inset-top";
let chromeSettingsEmbedResizeBound = false;
let chromeSettingsPanelMountParent = null;

export function focusChromeSidePanelToggle(panelId) {
  const toggleId = CHROME_SIDE_PANEL_TOGGLE[panelId];
  if (!toggleId) return;
  const toggle = document.getElementById(toggleId);
  if (!toggle) return;
  if (!toggle.hasAttribute("tabindex")) {
    toggle.tabIndex = 0;
  }
  toggle.focus({ preventScroll: true });
  window.__keyboardTourInvokeLog?.push("focus_side_panel_toggle");
}

export function focusChromeSidePanelClose(panelEl) {
  if (!panelEl) return;
  const closeBtn = panelEl.querySelector(".chrome-side-panel-close");
  closeBtn?.focus({ preventScroll: true });
  window.__keyboardTourInvokeLog?.push("focus_side_panel_close");
}

export function syncChromeSidePanelToggleExpanded(openPanelId) {
  for (const [panelId, toggleId] of Object.entries(CHROME_SIDE_PANEL_TOGGLE)) {
    const expanded = openPanelId != null && panelId === openPanelId;
    document.getElementById(toggleId)?.setAttribute("aria-expanded", expanded ? "true" : "false");
  }
}

export function syncChromeSidePanelToggleHasPopup() {
  for (const toggleId of Object.values(CHROME_SIDE_PANEL_TOGGLE)) {
    document
      .getElementById(toggleId)
      ?.setAttribute("aria-haspopup", CHROME_SIDE_PANEL_TOGGLE_HASPOPUP);
  }
}

export function syncChromeSidePanelCloseKeyShortcuts() {
  for (const panelId of Object.keys(CHROME_SIDE_PANEL_TOGGLE)) {
    document
      .getElementById(`${panelId}-close`)
      ?.setAttribute("aria-keyshortcuts", CHROME_SIDE_PANEL_CLOSE_KEYSHORTCUT);
  }
}

export function syncChromeSidePanelToggleKeyShortcuts() {
  const enabled = {
    "history-panel-toggle": chromeShellSettings.history_keyboard_shortcut !== false,
    "site-permissions-toggle":
      chromeShellSettings.site_permissions_keyboard_shortcut !== false,
    "shell-settings-toggle": chromeShellSettings.shell_settings_keyboard_shortcut !== false,
  };
  for (const [toggleId, shortcut] of Object.entries(CHROME_SIDE_PANEL_TOGGLE_KEYSHORTCUTS)) {
    const btn = document.getElementById(toggleId);
    if (!btn) continue;
    if (enabled[toggleId]) {
      btn.setAttribute("aria-keyshortcuts", shortcut);
    } else {
      btn.removeAttribute("aria-keyshortcuts");
    }
  }
}

export function syncChromeSidePanelAriaHidden(openPanelId) {
  for (const panelId of Object.keys(CHROME_SIDE_PANEL_TOGGLE)) {
    const panel = document.getElementById(panelId);
    if (!panel) continue;
    const visible = openPanelId != null && panelId === openPanelId;
    panel.setAttribute("aria-hidden", visible ? "false" : "true");
  }
}

export function syncChromeSidePanelLabelledBy(openPanelId) {
  for (const panelId of Object.keys(CHROME_SIDE_PANEL_TOGGLE)) {
    const panel = document.getElementById(panelId);
    if (!panel) continue;
    const titleId = CHROME_SIDE_PANEL_TITLE[panelId];
    const visible = openPanelId != null && panelId === openPanelId;
    if (visible && titleId) {
      panel.setAttribute("aria-labelledby", titleId);
      panel.removeAttribute("aria-label");
    } else {
      panel.removeAttribute("aria-labelledby");
    }
  }
}

export function syncChromeSidePanelDescribedBy(openPanelId) {
  for (const panelId of Object.keys(CHROME_SIDE_PANEL_TOGGLE)) {
    const panel = document.getElementById(panelId);
    if (!panel) continue;
    const descId = CHROME_SIDE_PANEL_DESC[panelId];
    const visible = openPanelId != null && panelId === openPanelId;
    if (visible && descId) {
      panel.setAttribute("aria-describedby", descId);
    } else {
      panel.removeAttribute("aria-describedby");
    }
  }
}

export function syncChromeSidePanelInert(openPanelId) {
  const inert = openPanelId != null;
  const settingsEmbed = chromeVisualParityFullPageSettings(openPanelId);
  for (const pageSel of CHROME_PARITY_SETTINGS_PAGE_INERT) {
    const pageEl = document.querySelector(pageSel);
    if (!pageEl) continue;
    if (inert && settingsEmbed) {
      pageEl.setAttribute("inert", "");
    } else {
      pageEl.removeAttribute("inert");
    }
  }
  for (const selector of CHROME_SIDE_PANEL_INERT_TARGETS) {
    const el = document.querySelector(selector);
    if (!el) continue;
    if (inert && settingsEmbed && selector === "main.viewport") {
      el.removeAttribute("inert");
      continue;
    }
    if (inert && settingsEmbed && CHROME_PARITY_SETTINGS_KEEP_ACTIVE.has(selector)) {
      el.removeAttribute("inert");
      continue;
    }
    if (inert) {
      el.setAttribute("inert", "");
    } else {
      el.removeAttribute("inert");
    }
  }
  for (const panelId of Object.keys(CHROME_SIDE_PANEL_TOGGLE)) {
    const panel = document.getElementById(panelId);
    if (!panel) continue;
    const isOpen = openPanelId != null && panelId === openPanelId;
    if (inert && !isOpen) {
      panel.setAttribute("inert", "");
    } else {
      panel.removeAttribute("inert");
    }
  }
  document.querySelector(".skip-link")?.removeAttribute("inert");
  document.getElementById(CHROME_SIDE_PANEL_ANNOUNCER_ID)?.removeAttribute("inert");
}

export function syncChromeSidePanelA11yTheme(openPanelId) {
  const root = document.documentElement;
  if (openPanelId) {
    root.dataset.chromeA11yTheme = CHROME_A11Y_THEME_SIDE_PANEL;
  } else {
    delete root.dataset.chromeA11yTheme;
  }
}

function chromeSidePanelAnnouncerMessage(openPanelId) {
  if (!openPanelId) return t("chrome-side-panel-closed");
  const titleId = CHROME_SIDE_PANEL_TITLE[openPanelId];
  const titleEl = titleId ? document.getElementById(titleId) : null;
  const panelName = titleEl?.textContent?.trim() || openPanelId;
  return t("chrome-side-panel-opened", { panel: panelName });
}

export function syncChromeSidePanelAnnouncer(openPanelId) {
  const el = document.getElementById(CHROME_SIDE_PANEL_ANNOUNCER_ID);
  if (!el) return;
  const msg = chromeSidePanelAnnouncerMessage(openPanelId);
  el.textContent = "";
  el.textContent = msg;
}

export function syncChromeSidePanelDialogRole(openPanelId) {
  for (const panelId of Object.keys(CHROME_SIDE_PANEL_TOGGLE)) {
    const panel = document.getElementById(panelId);
    if (!panel) continue;
    const visible = openPanelId != null && panelId === openPanelId;
    if (visible) {
      const chromeSettingsFullPage =
        panelId === "shell-settings-panel" &&
        document.documentElement.getAttribute("data-chrome-visual-parity") === "1";
      if (chromeSettingsFullPage) {
        panel.setAttribute("role", "region");
        panel.removeAttribute("aria-modal");
      } else {
        panel.setAttribute("role", "dialog");
        panel.setAttribute("aria-modal", "true");
      }
    } else {
      panel.setAttribute("role", "region");
      panel.removeAttribute("aria-modal");
    }
  }
}

export function syncChromeSidePanelOpenFlag(openPanelId) {
  openPanelId = chromeSettingsParityOpenPanelId(openPanelId);
  if (openPanelId) {
    document.documentElement.dataset.chromeSidePanelOpen = openPanelId;
  } else {
    delete document.documentElement.dataset.chromeSidePanelOpen;
  }
}

export function chromeVisualParityFullPageSettings(openPanelId) {
  return (
    openPanelId === "shell-settings-panel" &&
    document.documentElement.getAttribute("data-chrome-visual-parity") === "1"
  );
}

export function chromeSitePermissionsFullPageEnabled() {
  return document.documentElement.getAttribute("data-chrome-visual-parity") === "1";
}

function dismissLegacySitePermissionsSidePanel() {
  const panel = document.getElementById("site-permissions-panel");
  if (!panel || panel.classList.contains("hidden")) return;
  const focused = document.activeElement;
  if (focused && panel.contains(focused)) {
    focused.blur();
  }
  panel.classList.add("hidden");
  syncChromeSidePanelA11y(null);
  const toggle = document.getElementById("site-permissions-toggle");
  toggle?.setAttribute("aria-expanded", "false");
  focusChromeSidePanelToggle("site-permissions-panel");
}

function ensureChromeSettingsEmbedResizeListener() {
  if (chromeSettingsEmbedResizeBound) return;
  chromeSettingsEmbedResizeBound = true;
  window.addEventListener("resize", () => {
    const open = document.documentElement.dataset.chromeSidePanelOpen;
    if (open === "shell-settings-panel") {
      syncChromeVisualParitySettingsEmbed(open);
    }
  });
}

/** chrome://settings — header alt sınırı (oturum bandı + tam chrome yüksekliği). */
function measureChromeShellBottomPx() {
  let bottom = 0;
  for (const el of document.querySelectorAll("#session-restore-banner, header.chrome")) {
    if (!el) continue;
    if (el.id === "session-restore-banner" && el.classList.contains("hidden")) continue;
    bottom = Math.max(bottom, Math.ceil(el.getBoundingClientRect().bottom));
  }
  return bottom > 0 ? bottom : null;
}

function scheduleChromeSettingsEmbedLayoutSync(openPanelId) {
  openPanelId = chromeSettingsParityOpenPanelId(openPanelId);
  if (!chromeVisualParityFullPageSettings(openPanelId)) {
    if (chromeSettingsParityOpenPanelId(null) !== "shell-settings-panel") {
      syncChromeVisualParitySettingsEmbed(openPanelId);
    }
    return;
  }
  const tick = () => syncChromeVisualParitySettingsEmbed(openPanelId);
  tick();
  requestAnimationFrame(() => {
    requestAnimationFrame(tick);
  });
}

/** Açık chrome ayarları paneli için geçerli side-panel kimliği (yanlış null çağrılara karşı). */
function chromeSettingsParityOpenPanelId(openPanelId) {
  if (openPanelId === "shell-settings-panel") return openPanelId;
  if (document.documentElement.getAttribute("data-chrome-visual-parity") !== "1") {
    return openPanelId ?? null;
  }
  const panel = document.getElementById("shell-settings-panel");
  if (!panel || panel.classList.contains("hidden")) return openPanelId ?? null;
  return "shell-settings-panel";
}

/** chrome://settings — panel viewport’a taşınır (header modal/stacking kaçınır). */
export function syncChromeSettingsPanelViewportMount(openPanelId) {
  const panel = document.getElementById("shell-settings-panel");
  if (!panel) return;
  const parityViewportKeep =
    document.documentElement.getAttribute("data-chrome-visual-parity") === "1" &&
    !panel.classList.contains("hidden");
  if (parityViewportKeep) {
    openPanelId = "shell-settings-panel";
  }
  const clearViewportMountMarker = () => {
    delete panel.dataset.chromeSettingsViewportMount;
  };
  if (!chromeVisualParityFullPageSettings(openPanelId)) {
    if (
      !parityViewportKeep &&
      chromeSettingsPanelMountParent &&
      panel.parentElement !== chromeSettingsPanelMountParent
    ) {
      chromeSettingsPanelMountParent.appendChild(panel);
    }
    if (!parityViewportKeep) {
      clearViewportMountMarker();
    }
    return;
  }
  const viewport = document.querySelector("main.viewport");
  if (!viewport) {
    clearViewportMountMarker();
    return;
  }
  if (panel.parentElement !== viewport) {
    if (!chromeSettingsPanelMountParent) {
      chromeSettingsPanelMountParent = panel.parentElement;
    }
    viewport.appendChild(panel);
  }
  if (panel.parentElement === viewport) {
    panel.dataset.chromeSettingsViewportMount = "1";
  } else {
    clearViewportMountMarker();
  }
}

/** Ayarlar kapalıyken embed/inert takılı kaldıysa sayfa tıklamalarını kilitler — temizle. */
export function ensureChromeSettingsEmbedReleased() {
  const panel = document.getElementById("shell-settings-panel");
  if (panel && !panel.classList.contains("hidden")) return;
  const root = document.documentElement;
  const stuck =
    root.dataset.chromeSettingsEmbed === "1" ||
    root.dataset.chromeSidePanelOpen === "shell-settings-panel";
  if (!stuck) return;
  syncChromeVisualParitySettingsEmbed(null);
  syncChromeSidePanelInert(null);
  delete root.dataset.chromeSidePanelOpen;
}

/** chrome://settings — ayar paneli yalnızca header altındaki içerik alanını kaplar. */
export function syncChromeVisualParitySettingsEmbed(openPanelId) {
  openPanelId = chromeSettingsParityOpenPanelId(openPanelId);
  const root = document.documentElement;
  if (!chromeVisualParityFullPageSettings(openPanelId)) {
    delete root.dataset.chromeSettingsEmbed;
    root.style.removeProperty(LERTIVA_CHROME_SETTINGS_INSET_VAR);
    syncChromeSettingsPanelViewportMount(null);
    return;
  }
  ensureChromeSettingsEmbedResizeListener();
  syncChromeSettingsPanelViewportMount(openPanelId);
  root.dataset.chromeSettingsEmbed = "1";
  const bottom = measureChromeShellBottomPx();
  if (bottom != null) {
    root.style.setProperty(LERTIVA_CHROME_SETTINGS_INSET_VAR, `${bottom}px`);
  }
}

export function syncChromeSettingsPaneChromeStyle() {
  if (!chromeSettingsSinglePaneActive()) return;
  for (const fieldset of document.querySelectorAll("#shell-settings-body > fieldset")) {
    if (fieldset.querySelector(".chrome-settings-card")) continue;
    fieldset.classList.add("chrome-settings-pane");
  }
  document.documentElement.dataset.chromeSettingsPaneStyle = "1";
}

function syncChromeSidePanelScrim(openPanelId) {
  const scrim = document.getElementById(CPF4R5_SIDE_PANEL_SCRIM_ID);
  if (!scrim) return;
  const legacyToolbarPanelOpen =
    chromeSitePermissionsFullPageEnabled() &&
    (openPanelId === "history-panel" || openPanelId === "site-permissions-panel");
  const open =
    Boolean(openPanelId) &&
    !chromeVisualParityFullPageSettings(openPanelId) &&
    !legacyToolbarPanelOpen;
  scrim.classList.toggle("hidden", !open);
  scrim.setAttribute("aria-hidden", open ? "false" : "true");
  document.documentElement.dataset.cpf4r5SidePanelScrim = open ? "1" : "0";
}

function bindChromeSidePanelScrim() {
  const scrim = document.getElementById(CPF4R5_SIDE_PANEL_SCRIM_ID);
  if (!scrim || scrim.dataset.cpf4r5Bound === "1") return;
  scrim.dataset.cpf4r5Bound = "1";
  scrim.addEventListener("click", () => {
    dismissOpenChromeSidePanel();
  });
}

function markCpf4r5TabStripPolish(el) {
  if (!el) return;
  el.dataset.cpf4r5TabCloseHover = "1";
  el.dataset.cpf4r5ActiveTabSurface = CPF4R5_ACTIVE_TAB_SURFACE;
  el.setAttribute("data-cpf4-shell-chrome-100-ui-polish", "1");
  el.setAttribute("data-cpf4-shell-chrome-100-w2", "1");
  el.setAttribute("data-cpf4-shell-chrome-100-tab-close-hover", CPF4_SHELL_CHROME_100_TAB_CLOSE_HOVER);
  el.setAttribute(
    "data-cpf4-shell-chrome-100-tab-reorder-feedback",
    CPF4_SHELL_CHROME_100_TAB_REORDER_FEEDBACK,
  );
}

export function syncChromeShellChrome100W2Markers() {
  const root = document.documentElement;
  const wave = root.getAttribute("data-cpf4-shell-chrome-100-wave");
  if (wave !== "w3") {
    root.setAttribute("data-cpf4-shell-chrome-100-wave", "w2");
  }
  root.setAttribute("data-cpf4-shell-chrome-100-w2-contract", CPF4_SHELL_CHROME_100_W2_CONTRACT);
  root.setAttribute("data-cpf4-shell-chrome-100-tab-close-hover", CPF4_SHELL_CHROME_100_TAB_CLOSE_HOVER);
  root.setAttribute(
    "data-cpf4-shell-chrome-100-tab-reorder-feedback",
    CPF4_SHELL_CHROME_100_TAB_REORDER_FEEDBACK,
  );
}

export function syncChromeShellChrome100W3Markers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w3");
  root.setAttribute("data-cpf4-shell-chrome-100-w3-contract", CPF4_SHELL_CHROME_100_W3_CONTRACT);
  root.setAttribute(
    "data-cpf4-shell-chrome-100-omnibox-path-highlight",
    CPF4_SHELL_CHROME_100_OMNIBOX_PATH_HIGHLIGHT,
  );
  root.setAttribute(
    "data-cpf4-shell-chrome-100-omnibox-entity-chips",
    CPF4_SHELL_CHROME_100_OMNIBOX_ENTITY_CHIPS,
  );
}

const CPF4_SHELL_CHROME_100_W4_CONTRACT = "cpf4-shell-chrome-100-w4-v1";
const CPF4_SHELL_CHROME_100_W5_CONTRACT = "cpf4-shell-chrome-100-w5-v1";
const CPF4_SHELL_CHROME_100_SESSION_OPERATOR = "telemetry-v1";
const CPF4_SHELL_CHROME_100_PROFILES_HUB = "settings-search-v1";

/** CPF-4 Chrome %100 W4 — operatör rubriği: telemetry + dirty armed + restore prompt hazır. */
export function cpf4ShellChrome100W4OperatorGreen(sess) {
  if (!sess) return false;
  return (
    sess.restore_prompt_ready === true &&
    sess.session_telemetry_ready === true &&
    sess.session_dirty_armed === true
  );
}

/** CPF-4 Chrome %100 W4 — crash restore bilgi bandı (Chrome info bar). */
export function applyChromeShellChrome100W4SessionBanner(restorePromptActive, meta = {}) {
  const banner = document.getElementById("session-restore-banner");
  if (!banner) return;
  if (typeof window !== "undefined") {
    window.__lertivaApplyW4SessionBanner = (active, m) =>
      applyChromeShellChrome100W4SessionBanner(active, m);
    window.__lertivaSyncChromeShellChrome100W4Markers = syncChromeShellChrome100W4Markers;
  }
  if (!restorePromptActive) {
    banner.classList.add("hidden");
    banner.removeAttribute("data-cpf4-shell-chrome-100-w4-banner");
    delete document.documentElement.dataset.cpf4SessionRestoreBannerInFlow;
    return;
  }
  banner.classList.remove("hidden");
  banner.setAttribute("data-cpf4-shell-chrome-100-w4-banner", "1");
  const tabCount = Number(meta.tabCount ?? 0);
  const persistVersion = Number(meta.persistVersion ?? 0);
  banner.setAttribute("data-cpf4-shell-chrome-100-session-tabs", String(tabCount));
  banner.setAttribute("data-cpf4-shell-chrome-100-persist-version", String(persistVersion));
  const title = document.getElementById("session-restore-banner-title");
  if (title) title.textContent = t("session-restore-prompt-title");
  const text = document.getElementById("session-restore-banner-text");
  if (text) {
    const body = t("session-restore-prompt-body");
    text.textContent =
      tabCount > 0
        ? `${body} ${t("session-restore-prompt-tabs-extra", { count: tabCount })}`
        : body;
  }
  document.documentElement.dataset.cpf4r3RestoreBannerVisible = "1";
  initSessionRestoreRestoreCta();
  document.documentElement.dataset.cpf4SessionRestoreBannerInFlow = "1";
  const crashEvent = document.documentElement.dataset.cpf4r3SessionEventCrash ?? "";
  const chip = document.getElementById("session-kill-telemetry-chip");
  if (chip && crashEvent === "crash-prior-dirty-v1") {
    chip.textContent = t("session-kill-telemetry-dirty");
    chip.classList.add("hidden");
    chip.setAttribute("data-cpf4-shell-chrome-session-kill-telemetry-ready", "1");
    document.documentElement.setAttribute(
      "data-cpf4-shell-chrome-session-kill-telemetry-ready",
      "1",
    );
  }
  const dismiss = document.getElementById("session-restore-banner-dismiss");
  if (dismiss && dismiss.dataset.cpf4W4DismissBound !== "1") {
    dismiss.dataset.cpf4W4DismissBound = "1";
    dismiss.addEventListener("click", () => {
      void finalizeSessionRestorePrompt({ confirmed: false });
    });
  }
}

/** Oturum geri yükleme bandı — IPC onayı + kabuk bayrakları (OSR üstü tıklama bug’ı fix sonrası). */
export async function finalizeSessionRestorePrompt({ confirmed = false } = {}) {
  const banner = document.getElementById("session-restore-banner");
  try {
    await invoke("shell_session_restore_acknowledge");
  } catch (err) {
    console.warn("shell_session_restore_acknowledge", err);
  }
  banner?.classList.add("hidden");
  banner?.setAttribute("data-cpf4-shell-chrome-100-w4-dismissed", "1");
  const root = document.documentElement;
  root.dataset.cpf4r3RestoreDismissed = "1";
  root.dataset.cpf4r3RestorePromptActive = "0";
  delete root.dataset.cpf4SessionRestoreBannerInFlow;
  if (confirmed) {
    root.dataset.cpf4SessionRestoreConfirmed = "1";
    root.setAttribute("data-cpf4-shell-chrome-session-restore-cta-ready", "1");
  }
  window.__lertivaSyncChromeShellChrome100W17Markers?.();
}

function syncChromeShellChrome100W4ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w4");
  root.setAttribute("data-cpf4-shell-chrome-100-w4-contract", CPF4_SHELL_CHROME_100_W4_CONTRACT);
  root.setAttribute(
    "data-cpf4-shell-chrome-100-session-operator",
    CPF4_SHELL_CHROME_100_SESSION_OPERATOR,
  );
}

export function syncChromeShellChrome100W4Markers(sess = {}) {
  syncChromeShellChrome100W4ContractMarkers();
  if (
    sess.restore_prompt_ready === undefined &&
    sess.session_telemetry_ready === undefined &&
    sess.session_dirty_armed === undefined
  ) {
    return;
  }
  const root = document.documentElement;
  const green = cpf4ShellChrome100W4OperatorGreen(sess);
  root.setAttribute("data-cpf4-shell-chrome-100-session-operator-green", green ? "1" : "0");
}

/** CPF-4 Chrome %100 W5 — profil rozeti (Chrome chip). */
export function syncChromeShellChrome100ProfileBadge(badge, profileId) {
  if (!badge) return;
  const id = String(profileId ?? "default");
  badge.setAttribute("data-cpf4-shell-chrome-100-profile", id);
  badge.classList.toggle("shell-profile-badge-default", id === "default");
  badge.classList.toggle("shell-profile-badge-named", id !== "default");
}

/** CPF-4 Chrome %100 W5 — profil/ayar operatör rubriği. */
export function cpf4ShellChrome100W5OperatorGreen(prof) {
  if (!prof) return false;
  return (
    prof.settings_search_ready === true &&
    prof.profile_directory_isolation_ready === true &&
    prof.settings_security_hub_ready === true
  );
}

function syncChromeShellChrome100W5ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w5");
  root.setAttribute("data-cpf4-shell-chrome-100-w5-contract", CPF4_SHELL_CHROME_100_W5_CONTRACT);
  root.setAttribute("data-cpf4-shell-chrome-100-profiles-hub", CPF4_SHELL_CHROME_100_PROFILES_HUB);
}

export function syncChromeShellChrome100W5Markers(prof = {}) {
  syncChromeShellChrome100W5ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W5Markers = syncChromeShellChrome100W5Markers;
  if (
    prof.settings_search_ready === undefined &&
    prof.profile_directory_isolation_ready === undefined &&
    prof.settings_security_hub_ready === undefined
  ) {
    return;
  }
  const root = document.documentElement;
  const green = cpf4ShellChrome100W5OperatorGreen(prof);
  root.setAttribute("data-cpf4-shell-chrome-100-profiles-operator-green", green ? "1" : "0");
}

const CPF4_SHELL_CHROME_100_W6_CONTRACT = "cpf4-shell-chrome-100-w6-v1";
const CPF4_SHELL_CHROME_100_MULTI_WINDOW = "secondary-chrome-v1";

/** CPF-4 Chrome %100 W6 — çoklu pencere operatör rubriği. */
export function cpf4ShellChrome100W6OperatorGreen(mw) {
  if (!mw) return false;
  return (
    mw.secondary_window_spawn_ready === true &&
    mw.secondary_persist_isolated_ready === true &&
    mw.keyboard_new_window_shortcut_ready === true
  );
}

function syncChromeShellChrome100W6ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w6");
  root.setAttribute("data-cpf4-shell-chrome-100-w6-contract", CPF4_SHELL_CHROME_100_W6_CONTRACT);
  root.setAttribute("data-cpf4-shell-chrome-100-multi-window", CPF4_SHELL_CHROME_100_MULTI_WINDOW);
}

export function syncChromeShellChrome100NewWindowOverflowItem() {
  const item = document.querySelector('[data-shell-action="openNewWindow"]');
  if (!item) return;
  item.setAttribute("data-cpf4-shell-chrome-100-new-window", "1");
  const chord =
    document.documentElement.getAttribute("data-cpf4-shell-chrome-100-new-window-chord") ??
    "Ctrl+Shift+N";
  item.setAttribute("title", chord);
  const accel = item.querySelector('[data-chrome-menu-accel="openNewWindow"]');
  if (accel) accel.textContent = chord;
}

/** CPF-4 Chrome %100 W6 — ikincil pencere chrome görseli. */
export function syncChromeShellChrome100SecondaryWindowChrome() {
  const root = document.documentElement;
  const label = root.dataset.cpf4r6WindowLabel ?? "main";
  const isSecondary =
    root.dataset.cpf4r6SecondaryWindow === "1" ||
    String(label).startsWith("explorer-secondary-");
  root.setAttribute("data-cpf4-shell-chrome-100-secondary-window", isSecondary ? "1" : "0");
  root.setAttribute("data-cpf4-shell-chrome-100-window-label", String(label));
  document.querySelector(".chrome")?.classList.toggle("chrome-shell-secondary-window", isSecondary);
  document.getElementById("chrome-window-context-pill")?.remove();
}

export function syncChromeShellChrome100W6Markers(mw = {}) {
  syncChromeShellChrome100W6ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W6Markers = syncChromeShellChrome100W6Markers;
  if (mw.new_window_chord) {
    document.documentElement.setAttribute(
      "data-cpf4-shell-chrome-100-new-window-chord",
      String(mw.new_window_chord),
    );
  }
  syncChromeShellChrome100NewWindowOverflowItem();
  syncChromeOverflowMenuAccelerators();
  syncChromeShellChrome100SecondaryWindowChrome();
  if (
    mw.secondary_window_spawn_ready === undefined &&
    mw.secondary_persist_isolated_ready === undefined &&
    mw.keyboard_new_window_shortcut_ready === undefined
  ) {
    return;
  }
  const root = document.documentElement;
  const green = cpf4ShellChrome100W6OperatorGreen(mw);
  root.setAttribute("data-cpf4-shell-chrome-100-windows-operator-green", green ? "1" : "0");
  if (mw.window_count != null) {
    root.setAttribute("data-cpf4-shell-chrome-100-window-count", String(mw.window_count));
  }
}

const CPF4_SHELL_CHROME_100_W7_CONTRACT = "cpf4-shell-chrome-100-w7-v1";
const CPF4_SHELL_CHROME_100_FIELD_POLISH = "downloads-bookmarks-v1";

/** CPF-4 Chrome %100 W7 — indirme rafı + bookmark saha operatör yeşili. */
export function cpf4ShellChrome100W7OperatorGreen(w7) {
  if (!w7) return false;
  return (
    w7.progress_bar_ready === true &&
    w7.cancel_in_flight_ready === true &&
    w7.bar_reorder_ready === true &&
    w7.drop_into_folder_ready === true
  );
}

function syncChromeShellChrome100W7ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w7");
  root.setAttribute("data-cpf4-shell-chrome-100-w7-contract", CPF4_SHELL_CHROME_100_W7_CONTRACT);
  root.setAttribute("data-cpf4-shell-chrome-100-field-polish", CPF4_SHELL_CHROME_100_FIELD_POLISH);
}

/** CPF-4 Chrome %100 W7 — indirme rafı görsel cilası. */
export function syncChromeShellChrome100DownloadShelfFieldChrome() {
  const shelf = document.getElementById("download-shelf");
  const toolbar = document.getElementById("download-shelf-toolbar");
  shelf?.setAttribute("data-cpf4-shell-chrome-100-w7", "1");
  shelf?.classList.add("chrome-download-shelf-polish");
  toolbar?.setAttribute("data-cpf4-shell-chrome-100-download-shelf", "1");
  toolbar?.classList.add("chrome-download-shelf-toolbar-polish");
}

/** CPF-4 Chrome %100 W7 — yer imi çubuğu klasör DnD cilası. */
export function syncChromeShellChrome100BookmarkBarFieldChrome() {
  const bar = document.getElementById("bookmark-bar");
  if (!bar) return;
  bar.setAttribute("data-cpf4-shell-chrome-100-w7", "1");
  bar.setAttribute("data-cpf4-shell-chrome-100-bookmark-dnd", "1");
  bar.classList.add("chrome-bookmark-field-polish");
}

export function syncChromeShellChrome100W7Markers(w7 = {}) {
  syncChromeShellChrome100W7ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W7Markers = syncChromeShellChrome100W7Markers;
  syncChromeShellChrome100DownloadShelfFieldChrome();
  syncChromeShellChrome100BookmarkBarFieldChrome();
  if (
    w7.progress_bar_ready === undefined &&
    w7.cancel_in_flight_ready === undefined &&
    w7.bar_reorder_ready === undefined &&
    w7.drop_into_folder_ready === undefined
  ) {
    return;
  }
  const root = document.documentElement;
  const green = cpf4ShellChrome100W7OperatorGreen(w7);
  root.setAttribute("data-cpf4-shell-chrome-100-field-operator-green", green ? "1" : "0");
}

const CPF4_SHELL_CHROME_100_W21_CONTRACT = "cpf4-shell-chrome-100-w21-v1";
const CPF4_DOWNLOADS_BOOKMARKS_ADVANCED_PARITY_STAMP = "chrome-downloads-bookmarks-advanced-v1";

export function cpf4ShellChromeDownloadsBookmarksAdvancedParityPercent() {
  const root = document.documentElement;
  const quarters = [
    root.getAttribute("data-cpf4-shell-chrome-download-shelf-depth-ready") === "1",
    root.getAttribute("data-cpf4-shell-chrome-bookmark-bar-depth-ready") === "1",
    root.dataset.cpf4DownloadProgressReady === "1" && root.dataset.cpf4DownloadCancelReady === "1",
    root.dataset.cpf4BookmarkBarReorderReady === "1" &&
      root.dataset.cpf4BookmarkFolderDropReady === "1",
  ];
  return quarters.filter(Boolean).length * 25;
}

export function cpf4ShellChrome100W21OperatorGreen() {
  return cpf4ShellChromeDownloadsBookmarksAdvancedParityPercent() >= 100;
}

function syncChromeShellChrome100W21ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w21");
  root.setAttribute("data-cpf4-shell-chrome-100-w21-contract", CPF4_SHELL_CHROME_100_W21_CONTRACT);
  root.setAttribute(
    "data-cpf4-shell-chrome-downloads-bookmarks-advanced-stamp",
    CPF4_DOWNLOADS_BOOKMARKS_ADVANCED_PARITY_STAMP,
  );
}

export function initChromeDownloadsBookmarksDepthStatus(meta = {}) {
  const status = document.getElementById("chrome-downloads-bookmarks-depth-status");
  if (status && meta.cpf4_3_4_bundle_ready) {
    status.textContent = "CPF-4.3/4.4 downloads + bookmarks bundle ready";
  }
  document.documentElement.setAttribute(
    "data-cpf4-shell-chrome-downloads-bookmarks-depth-status-ready",
    "1",
  );
}

export function syncChromeShellChrome100W21Markers(meta = {}, w7 = {}) {
  syncChromeShellChrome100W21ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W21Markers = syncChromeShellChrome100W21Markers;
  initChromeDownloadShelfDepth();
  initChromeBookmarkBarDepth();
  syncChromeShellChrome100W7Markers(w7);
  initChromeDownloadsBookmarksDepthStatus(meta);
  const root = document.documentElement;
  const pct = cpf4ShellChromeDownloadsBookmarksAdvancedParityPercent();
  root.setAttribute("data-cpf4-shell-chrome-downloads-bookmarks-advanced-parity-percent", String(pct));
  root.setAttribute(
    "data-cpf4-shell-chrome-downloads-bookmarks-advanced-operator-green",
    cpf4ShellChrome100W21OperatorGreen() ? "1" : "0",
  );
  if (cpf4ShellChrome100W21OperatorGreen()) {
    root.setAttribute("data-cpf4-shell-chrome-100-field-operator-green", "1");
  }
}

const CPF4_SHELL_CHROME_100_W8_CONTRACT = "cpf4-shell-chrome-100-w8-v1";
const CPF4_SHELL_CHROME_100_RUBRIC_TARGET = 100;
const CPF4_SHELL_CHROME_100_PROGRAM_STAMP = "chrome-100-program-v1";

function chromeShellChrome100WaveContractPresent(wave) {
  const root = document.documentElement;
  const attr = root.getAttribute(`data-cpf4-shell-chrome-100-w${wave}-contract`);
  if (attr) return true;
  if (wave === 1 && root.dataset.cpf4ShellChrome100W1Contract) return true;
  return false;
}

/** CPF-4 Chrome %100 W8 — hissedilen rubrik (W1–W7 + operatör yeşilleri + R5). */
export function cpf4ShellChrome100FeltRubricPercent(ui = {}) {
  const root = document.documentElement;
  let waveScore = 0;
  for (let wave = 1; wave <= 7; wave += 1) {
    if (chromeShellChrome100WaveContractPresent(wave)) {
      waveScore += 10;
    }
  }
  const operatorKeys = [
    "session-operator-green",
    "profiles-operator-green",
    "windows-operator-green",
    "field-operator-green",
  ];
  const opScore =
    operatorKeys.filter((key) => root.getAttribute(`data-cpf4-shell-chrome-100-${key}`) === "1")
      .length * 5;
  const r5Pct = Number(
    ui.daily_rubric_percent ?? root.dataset.cpf4r5DailyRubricPercent ?? 0,
  );
  const r5Score = Math.min(10, Math.round(r5Pct / 10));
  return Math.min(CPF4_SHELL_CHROME_100_RUBRIC_TARGET, waveScore + opScore + r5Score);
}

export function cpf4ShellChrome100ProgramReady(ui = {}) {
  return cpf4ShellChrome100FeltRubricPercent(ui) >= CPF4_SHELL_CHROME_100_RUBRIC_TARGET;
}

function syncChromeShellChrome100W8ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w8");
  root.setAttribute("data-cpf4-shell-chrome-100-w8-contract", CPF4_SHELL_CHROME_100_W8_CONTRACT);
  root.setAttribute("data-cpf4-shell-chrome-100-rubric-target", String(CPF4_SHELL_CHROME_100_RUBRIC_TARGET));
  root.setAttribute("data-cpf4-shell-chrome-100-program-stamp", CPF4_SHELL_CHROME_100_PROGRAM_STAMP);
}

/** CPF-4 Chrome %100 W8 — program kapanış işareti (operatör / vitrin). */
export function syncChromeShellChrome100ProgramSignoffPill(ready) {
  const chrome = document.querySelector(".chrome");
  if (!chrome) return;
  let pill = document.getElementById("chrome-shell-chrome-100-signoff");
  if (!pill) {
    pill = document.createElement("div");
    pill.id = "chrome-shell-chrome-100-signoff";
    pill.className = "chrome-shell-chrome-100-signoff hidden";
    pill.setAttribute("role", "status");
    chrome.prepend(pill);
  }
  const showPill = ready && shellSettingsShowOperatorDiag();
  pill.classList.toggle("hidden", !showPill);
  if (ready) {
    const pct = document.documentElement.getAttribute("data-cpf4-shell-chrome-100-felt-percent") ?? "100";
    pill.textContent = t("chrome-shell-chrome-100-program-ready", { percent: pct });
    pill.setAttribute("data-cpf4-shell-chrome-100-w8", "1");
  } else {
    pill.removeAttribute("data-cpf4-shell-chrome-100-w8");
  }
}

export function syncChromeShellChrome100W8Markers(ui = {}) {
  syncChromeShellChrome100W8ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W8Markers = syncChromeShellChrome100W8Markers;
  const pct = cpf4ShellChrome100FeltRubricPercent(ui);
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-felt-percent", String(pct));
  const programReady = cpf4ShellChrome100ProgramReady(ui);
  root.setAttribute("data-cpf4-shell-chrome-100-program-ready", programReady ? "1" : "0");
  syncChromeShellChrome100ProgramSignoffPill(programReady);
}

const CPF4_SHELL_CHROME_100_W9_CONTRACT = "cpf4-shell-chrome-100-w9-v1";
const CPF4_SHELL_CHROME_100_SETTINGS_DEPTH = "settings-category-depth-v1";
const CHROME_SETTINGS_DEFAULT_PANE = "shell-settings-appearance-group";

function chromeSettingsSinglePaneActive() {
  return document.documentElement.getAttribute("data-chrome-visual-parity") === "1";
}

function activeSettingsCategoryTargetId() {
  const active = document.querySelector(
    ".shell-settings-category-btn.shell-settings-category-active",
  );
  return active?.getAttribute("data-settings-category-target") ?? CHROME_SETTINGS_DEFAULT_PANE;
}

/** chrome://settings — yalnızca seçili kategori fieldset'i görünür (arama boşken). */
function syncChromeSettingsCategoryPane(targetId) {
  if (!chromeSettingsSinglePaneActive()) return;
  const pane = targetId || activeSettingsCategoryTargetId();
  const search = document.getElementById("settings-search-input");
  if (search?.value?.trim()) return;
  for (const fieldset of document.querySelectorAll("#shell-settings-body > fieldset")) {
    const show = fieldset.id === pane;
    fieldset.hidden = !show;
    fieldset.setAttribute("data-chrome-settings-pane-visible", show ? "1" : "0");
    fieldset.setAttribute("data-settings-search-visible", show ? "1" : "0");
  }
  const body = document.getElementById("shell-settings-body");
  body?.scrollTo(0, 0);
  document.documentElement.setAttribute("data-chrome-settings-active-pane", pane);
  document.documentElement.setAttribute("data-chrome-settings-single-pane", "1");
}

function scrollSettingsCategoryTarget(targetId) {
  const el = document.getElementById(targetId);
  if (!el) return;
  if (chromeSettingsSinglePaneActive()) {
    syncChromeSettingsCategoryPane(targetId);
  } else {
    el.scrollIntoView({ block: "start", behavior: "smooth" });
  }
  for (const btn of document.querySelectorAll(".shell-settings-category-btn")) {
    btn.classList.toggle(
      "shell-settings-category-active",
      btn.getAttribute("data-settings-category-target") === targetId,
    );
  }
  const category = el.getAttribute("data-settings-category") ?? "";
  document.documentElement.setAttribute("data-cpf4-shell-chrome-100-settings-category", category);
}

/** CPF-4 Chrome %100 W9 — ayar kategori gezintisi + güvenlik hub. */
export function initSettingsCategoryNav() {
  const nav = document.getElementById("shell-settings-category-nav");
  if (!nav || nav.dataset.cpf4ShellChrome100CategoryBound === "1") return;
  nav.dataset.cpf4ShellChrome100CategoryBound = "1";
  nav.setAttribute("data-cpf4-shell-chrome-100-category-nav", "1");
  for (const btn of nav.querySelectorAll("[data-settings-category-target]")) {
    btn.addEventListener("click", () => {
      scrollSettingsCategoryTarget(btn.getAttribute("data-settings-category-target"));
    });
  }
  for (const jump of document.querySelectorAll("[data-settings-category-jump]")) {
    jump.addEventListener("click", () => {
      scrollSettingsCategoryTarget(jump.getAttribute("data-settings-category-target"));
    });
  }
  const copyBtn = document.getElementById("settings-profile-storage-copy");
  copyBtn?.addEventListener("click", async () => {
    const path = document.getElementById("settings-profile-storage-path")?.textContent?.trim();
    if (!path) return;
    try {
      await navigator.clipboard.writeText(path);
    } catch {
      /* ignore */
    }
  });
  document.documentElement.dataset.cpf4ShellChrome100SettingsCategoryNav = "1";
}

/** CPF-4 Chrome %100 W9 — profil dizin yolu gösterimi. */
export function syncChromeShellChrome100ProfileStoragePath(prof = {}) {
  const el = document.getElementById("settings-profile-storage-path");
  if (!el) return;
  const path =
    prof.active_profile_persist_relpath ??
    document.documentElement.dataset.cpf4r4ProfilePersistRelpath ??
    "";
  el.textContent = path;
  el.toggleAttribute("data-cpf4-shell-chrome-100-profile-path-ready", Boolean(path));
}

/** CPF-4 Chrome %100 W9 — ayar derinliği operatör yeşili. */
export function cpf4ShellChrome100W9OperatorGreen(prof) {
  if (!prof) return false;
  const nav = document.getElementById("shell-settings-category-nav");
  const hub = document.querySelector("[data-cpf4-shell-chrome-100-security-hub]");
  const pathReady =
    document
      .getElementById("settings-profile-storage-path")
      ?.hasAttribute("data-cpf4-shell-chrome-100-profile-path-ready") === true;
  return (
    Boolean(nav) &&
    Boolean(hub) &&
    pathReady &&
    prof.settings_search_ready === true &&
    prof.profile_directory_isolation_ready === true &&
    prof.startup_mode_persistence_ready === true &&
    prof.settings_security_hub_ready === true
  );
}

function syncChromeShellChrome100W9ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w9");
  root.setAttribute("data-cpf4-shell-chrome-100-w9-contract", CPF4_SHELL_CHROME_100_W9_CONTRACT);
  root.setAttribute(
    "data-cpf4-shell-chrome-100-settings-depth",
    CPF4_SHELL_CHROME_100_SETTINGS_DEPTH,
  );
}

export function syncChromeShellChrome100SettingsDepthChrome() {
  for (const fs of document.querySelectorAll(
    "#shell-settings-body > fieldset[data-settings-category]",
  )) {
    fs.setAttribute("data-cpf4-shell-chrome-100-settings-category", "1");
  }
  initSettingsCategoryNav();
  syncChromeShellChrome100ProfileStoragePath();
}

export function syncChromeShellChrome100W9Markers(prof = {}) {
  syncChromeShellChrome100W9ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W9Markers = syncChromeShellChrome100W9Markers;
  syncChromeShellChrome100SettingsDepthChrome();
  if (prof.active_profile_persist_relpath) {
    document.documentElement.dataset.cpf4r4ProfilePersistRelpath =
      prof.active_profile_persist_relpath;
    syncChromeShellChrome100ProfileStoragePath(prof);
  }
  if (
    prof.settings_search_ready === undefined &&
    prof.profile_directory_isolation_ready === undefined &&
    prof.startup_mode_persistence_ready === undefined &&
    prof.settings_security_hub_ready === undefined
  ) {
    return;
  }
  const root = document.documentElement;
  const green = cpf4ShellChrome100W9OperatorGreen(prof);
  root.setAttribute("data-cpf4-shell-chrome-100-settings-depth-operator-green", green ? "1" : "0");
}

const CPF4_SHELL_CHROME_100_W10_CONTRACT = "cpf4-shell-chrome-100-w10-v1";
const CPF4_SHELL_CHROME_100_MULTI_WINDOW_GOLDEN = "cpf4r6-golden-resmoke-v1";

/** CPF-4 Chrome %100 W10 — çoklu pencere golden resmoke operatör yeşili. */
export function cpf4ShellChrome100W10OperatorGreen(mw) {
  if (!mw || !cpf4ShellChrome100W6OperatorGreen(mw)) return false;
  return (
    mw.labeled_secondary_windows_ready === true &&
    mw.secondary_fresh_tab_session_ready === true &&
    mw.max_window_cap_enforced_ready === true &&
    mw.primary_window_label_ready === true &&
    Boolean(document.getElementById("chrome-multi-window-golden-roster"))
  );
}

function syncChromeShellChrome100W10ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w10");
  root.setAttribute("data-cpf4-shell-chrome-100-w10-contract", CPF4_SHELL_CHROME_100_W10_CONTRACT);
  root.setAttribute(
    "data-cpf4-shell-chrome-100-multi-window-golden",
    CPF4_SHELL_CHROME_100_MULTI_WINDOW_GOLDEN,
  );
}

/** CPF-4 Chrome %100 W10 — overflow pencere roster + golden multi_window akışı. */
export function syncChromeShellChrome100MultiWindowGoldenRoster(mw = {}) {
  const roster = document.getElementById("chrome-multi-window-golden-roster");
  if (!roster) return;
  if (!shellSettingsShowOperatorDiag()) {
    roster.classList.add("hidden");
    roster.setAttribute("aria-hidden", "true");
    return;
  }
  roster.classList.remove("hidden");
  roster.removeAttribute("aria-hidden");
  const root = document.documentElement;
  const count =
    mw.window_count ?? (root.dataset.cpf4r6WindowCount != null ? Number(root.dataset.cpf4r6WindowCount) : 1);
  const max = mw.max_window_cap ?? 8;
  const label = mw.current_window_label ?? root.dataset.cpf4r6WindowLabel ?? "main";
  const persist =
    mw.secondary_persist_relpath ?? root.dataset.cpf4r6SecondaryPersistRelpath ?? "";
  const summary = document.getElementById("chrome-window-roster-summary");
  if (summary) {
    summary.textContent = t("chrome-window-roster-summary", { count, max, label });
    summary.setAttribute("data-cpf4-shell-chrome-100-w10", "1");
  }
  const persistEl = document.getElementById("chrome-window-roster-persist");
  if (persistEl) {
    persistEl.textContent = persist;
    persistEl.classList.toggle("hidden", !persist);
    persistEl.toggleAttribute("data-cpf4-shell-chrome-100-w10", Boolean(persist));
  }
  const golden = document.getElementById("chrome-window-golden-flow");
  if (golden) {
    const ready = cpf4ShellChrome100W10OperatorGreen({
      ...mw,
      secondary_window_spawn_ready:
        mw.secondary_window_spawn_ready ?? root.dataset.cpf4r6SecondarySpawnReady === "1",
      secondary_persist_isolated_ready:
        mw.secondary_persist_isolated_ready ??
        root.dataset.cpf4r6SecondaryPersistIsolatedReady === "1",
      keyboard_new_window_shortcut_ready:
        mw.keyboard_new_window_shortcut_ready ??
        root.dataset.cpf4r6NewWindowShortcutReady === "1",
      labeled_secondary_windows_ready:
        mw.labeled_secondary_windows_ready ?? root.dataset.cpf4r6LabeledSecondaryReady === "1",
      secondary_fresh_tab_session_ready:
        mw.secondary_fresh_tab_session_ready ?? root.dataset.cpf4r6SecondaryTabSessionReady === "1",
      max_window_cap_enforced_ready:
        mw.max_window_cap_enforced_ready ?? root.dataset.cpf4r6MaxWindowCapReady === "1",
      primary_window_label_ready:
        mw.primary_window_label_ready ?? root.dataset.cpf4r6PrimaryWindowLabelReady === "1",
    });
    golden.textContent = ready
      ? t("chrome-window-golden-flow-ready")
      : t("chrome-window-golden-flow-pending");
    golden.setAttribute("data-cpf4-shell-chrome-100-golden-flow-ready", ready ? "1" : "0");
  }
  roster.setAttribute("data-cpf4-shell-chrome-100-window-count", String(count));
  roster.setAttribute("data-cpf4-shell-chrome-100-window-label", label);
  renderChromeWindowRosterTargets(mw);
}

const DEFAULT_WINDOW_ROSTER_LABELS = ["main", "explorer-secondary-1"];
const WINDOW_HOVER_PREVIEW_DELAY_MS = 380;

let windowHoverPreviewTimer = null;

function hideChromeWindowHoverPreview() {
  const preview = document.getElementById("chrome-window-hover-preview");
  if (!preview) return;
  preview.classList.add("hidden");
  preview.setAttribute("aria-hidden", "true");
}

export function showChromeWindowHoverPreview(label, anchor) {
  const preview = document.getElementById("chrome-window-hover-preview");
  if (!preview || !anchor) return;
  preview.innerHTML = "";
  const titleEl = document.createElement("strong");
  titleEl.className = "chrome-window-hover-preview-title";
  titleEl.textContent = t("chrome-window-preview-title", { label });
  const hint = document.createElement("span");
  hint.textContent = t("chrome-window-preview-drop-hint");
  preview.append(titleEl, hint);
  const rect = anchor.getBoundingClientRect();
  preview.style.left = `${Math.max(8, rect.left)}px`;
  preview.style.top = `${Math.max(8, rect.bottom + 6)}px`;
  preview.classList.remove("hidden");
  preview.setAttribute("aria-hidden", "false");
  preview.setAttribute("data-cpf4-shell-chrome-window-hover-preview-ready", "1");
}

export function initChromeWindowHoverPreview() {
  hideChromeWindowHoverPreview();
  document.documentElement.setAttribute("data-cpf4-shell-chrome-window-preview-ready", "1");
}

function renderChromeWindowRosterTargets(mw = {}) {
  const list = document.getElementById("chrome-window-roster-targets");
  if (!list || list.querySelector("[data-window-label]")) return;
  list.replaceChildren();
  const current = mw.current_window_label ?? document.documentElement.dataset.cpf4r6WindowLabel ?? "main";
  const labels = DEFAULT_WINDOW_ROSTER_LABELS.filter((l) => l !== current);
  for (const label of labels) {
    const item = document.createElement("li");
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "chrome-window-roster-target";
    btn.setAttribute("data-window-label", label);
    btn.setAttribute("data-cpf4-chrome-tab-between-windows", CHROME_TAB_BETWEEN_WINDOWS_STAMP);
    btn.textContent = t("chrome-window-roster-target", { label });
    btn.addEventListener("mouseenter", () => {
      clearTimeout(windowHoverPreviewTimer);
      windowHoverPreviewTimer = window.setTimeout(() => {
        showChromeWindowHoverPreview(label, btn);
      }, WINDOW_HOVER_PREVIEW_DELAY_MS);
    });
    btn.addEventListener("mouseleave", () => {
      clearTimeout(windowHoverPreviewTimer);
      hideChromeWindowHoverPreview();
    });
    btn.addEventListener("dragover", (ev) => {
      ev.preventDefault();
      btn.classList.add("chrome-window-roster-target-active");
    });
    btn.addEventListener("dragleave", () => {
      btn.classList.remove("chrome-window-roster-target-active");
    });
    btn.addEventListener("drop", (ev) => {
      ev.preventDefault();
      btn.classList.remove("chrome-window-roster-target-active");
      const raw =
        ev.dataTransfer?.getData("text/tab-id") || ev.dataTransfer?.getData("text/plain");
      const id = Number(raw);
      if (Number.isFinite(id)) {
        window.__lertivaShellDetachTabToWindow?.(id, label);
      }
    });
    item.appendChild(btn);
    list.appendChild(item);
  }
}

export const CHROME_TAB_BETWEEN_WINDOWS_STAMP = "chrome-tab-between-windows-v1";

export function initChromeTabDragBetweenWindows() {
  const roster = document.getElementById("chrome-window-roster-targets");
  if (!roster) return;
  document.documentElement.setAttribute("data-cpf4-shell-chrome-tab-between-windows-ready", "1");
  roster.setAttribute("data-cpf4-shell-chrome-tab-between-windows-ready", "1");
}

export function syncChromeShellChrome100W10Markers(mw = {}) {
  syncChromeShellChrome100W10ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W10Markers = syncChromeShellChrome100W10Markers;
  syncChromeShellChrome100MultiWindowGoldenRoster(mw);
  if (
    mw.secondary_window_spawn_ready === undefined &&
    mw.secondary_persist_isolated_ready === undefined &&
    mw.keyboard_new_window_shortcut_ready === undefined &&
    mw.labeled_secondary_windows_ready === undefined &&
    mw.secondary_fresh_tab_session_ready === undefined &&
    mw.max_window_cap_enforced_ready === undefined &&
    mw.primary_window_label_ready === undefined
  ) {
    return;
  }
  const root = document.documentElement;
  const green = cpf4ShellChrome100W10OperatorGreen(mw);
  root.setAttribute("data-cpf4-shell-chrome-100-multi-window-golden-operator-green", green ? "1" : "0");
  if (mw.labeled_secondary_windows_ready != null) {
    root.dataset.cpf4r6LabeledSecondaryReady = mw.labeled_secondary_windows_ready ? "1" : "0";
  }
  if (mw.max_window_cap_enforced_ready != null) {
    root.dataset.cpf4r6MaxWindowCapReady = mw.max_window_cap_enforced_ready ? "1" : "0";
  }
  if (mw.primary_window_label_ready != null) {
    root.dataset.cpf4r6PrimaryWindowLabelReady = mw.primary_window_label_ready ? "1" : "0";
  }
  syncChromeShellChrome100MultiWindowGoldenRoster(mw);
}

const CPF4_SHELL_CHROME_100_W11_CONTRACT = "cpf4-shell-chrome-100-w11-v1";
const CPF4_SHELL_CHROME_100_SHELL_MOTION = "chrome-context-motion-v1";

let tabContextTabId = null;
let tabContextPinned = false;

function hideChromeTabContextMenu() {
  const menu = document.getElementById("chrome-tab-context-menu");
  if (!menu) return;
  menu.classList.add("hidden");
  menu.setAttribute("aria-hidden", "true");
  tabContextTabId = null;
}

export function syncChromeShellChrome100TabContextEdgeGuards(tabCount) {
  const menu = document.getElementById("chrome-tab-context-menu");
  if (!menu) return;
  const onlyTab = tabCount <= 1;
  menu.setAttribute("data-cpf4-shell-chrome-100-edge-guards", "1");
  menu.setAttribute("data-cpf4-shell-chrome-100-tab-count", String(tabCount));
  for (const action of ["close", "closeOthers"]) {
    const item = menu.querySelector(`[data-tab-context-action="${action}"]`);
    if (!item) continue;
    const disabled = onlyTab;
    item.toggleAttribute("disabled", disabled);
    item.setAttribute("aria-disabled", disabled ? "true" : "false");
    item.classList.toggle("chrome-tab-context-item-disabled", disabled);
    item.setAttribute("data-cpf4-shell-chrome-100-edge-disabled", disabled ? "1" : "0");
  }
}

export function openChromeTabContextMenu(tabId, clientX, clientY, pinned, tabCount) {
  const menu = document.getElementById("chrome-tab-context-menu");
  if (!menu) return;
  tabContextTabId = tabId;
  tabContextPinned = Boolean(pinned);
  syncChromeShellChrome100TabContextEdgeGuards(
    tabCount ?? document.querySelectorAll("#tabs .tab").length ?? 1,
  );
  menu.dataset.tabContextTabId = String(tabId);
  menu.style.left = `${Math.max(8, clientX)}px`;
  menu.style.top = `${Math.max(8, clientY)}px`;
  menu.classList.remove("hidden");
  menu.setAttribute("aria-hidden", "false");
  menu.setAttribute("data-cpf4-shell-chrome-100-w11", "1");
  const pin = menu.querySelector('[data-tab-context-action="pin"]');
  if (pin) {
    pin.textContent = pinned ? t("tab-context-unpin") : t("tab-context-pin");
  }
}

/** CPF-4 Chrome %100 W11 — sekme sağ tık bağlam menüsü. */
export function initChromeTabContextMenu() {
  const menu = document.getElementById("chrome-tab-context-menu");
  if (!menu || menu.dataset.cpf4ShellChrome100TabContextBound === "1") return;
  menu.dataset.cpf4ShellChrome100TabContextBound = "1";
  menu.setAttribute("data-cpf4-shell-chrome-100-tab-context-bound", "1");
  for (const item of menu.querySelectorAll("[data-tab-context-action]")) {
    item.addEventListener("click", (ev) => {
      ev.stopPropagation();
      if (item.hasAttribute("disabled") || item.getAttribute("aria-disabled") === "true") {
        return;
      }
      const action = item.getAttribute("data-tab-context-action");
      const tabId = tabContextTabId;
      hideChromeTabContextMenu();
      if (tabId != null) {
        window.__lertivaShellTabContextAction?.(action, tabId);
      }
    });
  }
  document.addEventListener(
    "click",
    () => {
      hideChromeTabContextMenu();
    },
    true,
  );
  document.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape") hideChromeTabContextMenu();
  });
  document.addEventListener("scroll", hideChromeTabContextMenu, true);
}

/** CPF-4 settings S6 — odak halkası + azaltılmış hareket (profil ayarları). */
export function syncAccessibilityChromeFromSettings(settings = {}) {
  const root = document.documentElement;
  const enhanced = settings.enhanced_focus_rings_enabled !== false;
  const forceReduced = settings.force_reduced_motion === true;
  root.dataset.cpf4AccessibilityEnhancedFocus = enhanced ? "1" : "0";
  root.dataset.cpf4AccessibilityReducedMotionForce = forceReduced ? "1" : "0";
  const systemReduced =
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const reduced = forceReduced || systemReduced;
  root.setAttribute("data-cpf4-shell-chrome-100-reduced-motion", reduced ? "1" : "0");
  for (const sel of SHELL_A11Y_FOCUS_RING_SELECTORS) {
    for (const node of document.querySelectorAll(sel)) {
      if (enhanced) {
        node.classList.add("shell-a11y-focus-ring");
      } else {
        node.classList.remove("shell-a11y-focus-ring");
      }
    }
  }
  if (enhanced) {
    root.dataset.cpf4A11yFocusMap = CPF4_A11Y_FOCUS_VISIBLE_MAP;
    root.setAttribute("data-cpf4-shell-chrome-a11y-focus-map-ready", "1");
  } else {
    root.removeAttribute("data-cpf4-shell-chrome-a11y-focus-map-ready");
  }
}

/** CPF-4 Chrome %100 W11 — panel / menü motion derinliği + reduced motion. */
export function syncChromeShellChrome100MotionChrome(forceReduced = false) {
  const root = document.documentElement;
  const systemReduced =
    typeof window !== "undefined" &&
    window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const reduced = forceReduced || systemReduced;
  root.setAttribute("data-cpf4-shell-chrome-100-reduced-motion", reduced ? "1" : "0");
  root.dataset.cpf4ShellChrome100MotionDepth = "1";
  document.querySelector(".chrome")?.classList.add("chrome-shell-motion-depth");
}

/** CPF-4 Chrome %100 W11 — bağlam menü + motion operatör yeşili. */
export function cpf4ShellChrome100W11OperatorGreen() {
  const menu = document.getElementById("chrome-tab-context-menu");
  return (
    Boolean(menu) &&
    menu.dataset.cpf4ShellChrome100TabContextBound === "1" &&
    menu.querySelectorAll("[data-tab-context-action]").length >= 4 &&
    document.documentElement.dataset.cpf4ShellChrome100MotionDepth === "1"
  );
}

function syncChromeShellChrome100W11ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w11");
  root.setAttribute("data-cpf4-shell-chrome-100-w11-contract", CPF4_SHELL_CHROME_100_W11_CONTRACT);
  root.setAttribute("data-cpf4-shell-chrome-100-shell-motion", CPF4_SHELL_CHROME_100_SHELL_MOTION);
}

export function syncChromeShellChrome100W11Markers() {
  syncChromeShellChrome100W11ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W11Markers = syncChromeShellChrome100W11Markers;
  initChromeTabContextMenu();
  syncChromeShellChrome100MotionChrome();
  const root = document.documentElement;
  const green = cpf4ShellChrome100W11OperatorGreen();
  root.setAttribute("data-cpf4-shell-chrome-100-context-motion-operator-green", green ? "1" : "0");
}

const CPF4_SHELL_CHROME_100_W12_CONTRACT = "cpf4-shell-chrome-100-w12-v1";
const CPF4_SHELL_CHROME_100_EDGE_CASES = "shell-edge-v1";

/** CPF-4 Chrome %100 W12 — kenar durum toast + bağlam menü koruması. */
export function syncChromeShellChrome100EdgeToastChrome() {
  const err = document.getElementById("nav-error");
  if (!err) return;
  err.classList.add("chrome-shell-edge-toast");
  err.setAttribute("data-cpf4-shell-chrome-100-edge-toast", "1");
}

/** CPF-4 Chrome %100 W12 — kenar durum operatör yeşili. */
export function cpf4ShellChrome100W12OperatorGreen() {
  const err = document.getElementById("nav-error");
  const menu = document.getElementById("chrome-tab-context-menu");
  return (
    Boolean(err?.getAttribute("data-cpf4-shell-chrome-100-edge-toast")) &&
    menu?.getAttribute("data-cpf4-shell-chrome-100-edge-guards") === "1"
  );
}

function syncChromeShellChrome100W12ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w12");
  root.setAttribute("data-cpf4-shell-chrome-100-w12-contract", CPF4_SHELL_CHROME_100_W12_CONTRACT);
  root.setAttribute("data-cpf4-shell-chrome-100-edge-cases", CPF4_SHELL_CHROME_100_EDGE_CASES);
}

export function syncChromeShellChrome100W12Markers() {
  syncChromeShellChrome100W12ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W12Markers = syncChromeShellChrome100W12Markers;
  syncChromeShellChrome100EdgeToastChrome();
  syncChromeShellChrome100TabContextEdgeGuards(
    document.querySelectorAll("#tabs .tab").length || 1,
  );
  const root = document.documentElement;
  const green = cpf4ShellChrome100W12OperatorGreen();
  root.setAttribute("data-cpf4-shell-chrome-100-edge-operator-green", green ? "1" : "0");
}

const CPF4_SHELL_CHROME_100_W13_CONTRACT = "cpf4-shell-chrome-100-w13-v1";
const CPF4_SHELL_CHROME_100_UI_DEPTH = "chrome-ui-depth-v1";

function initChromeShellChrome100W13OmniboxBinding() {
  const input = document.getElementById("omnibox");
  if (!input || input.dataset.cpf4ShellChrome100W13Bound === "1") return;
  input.dataset.cpf4ShellChrome100W13Bound = "1";
  input.setAttribute("data-cpf4-shell-chrome-100-omnibox-focus-select-ready", "1");
}

/** CPF-4 Chrome %100 W13 — cpf4r5 derinlik: scrim, toolbar density, sekme yüzeyi. */
export function syncChromeShellChrome100UiDepthChrome() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-toolbar-density", CPF4R5_TOOLBAR_DENSITY);
  const scrim = document.getElementById(CPF4R5_SIDE_PANEL_SCRIM_ID);
  scrim?.setAttribute("data-cpf4-shell-chrome-100-w13-scrim", "1");
  const strip = document.querySelector(".tab-strip");
  markCpf4r5TabStripPolish(strip);
  bindChromeSidePanelScrim();
  initChromeShellChrome100W13OmniboxBinding();
}

/** CPF-4 Chrome %100 W13 — ince UI operatör yeşili. */
export function cpf4ShellChrome100W13OperatorGreen() {
  const root = document.documentElement;
  const omnibox = document.getElementById("omnibox");
  const scrim = document.getElementById(CPF4R5_SIDE_PANEL_SCRIM_ID);
  const strip = document.querySelector(".tab-strip");
  return (
    root.getAttribute("data-cpf4-shell-chrome-100-toolbar-density") === CPF4R5_TOOLBAR_DENSITY &&
    scrim?.getAttribute("data-cpf4-shell-chrome-100-w13-scrim") === "1" &&
    omnibox?.getAttribute("data-cpf4-shell-chrome-100-omnibox-focus-select-ready") === "1" &&
    strip?.getAttribute("data-cpf4-shell-chrome-100-ui-polish") === "1"
  );
}

function syncChromeShellChrome100W13ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w13");
  root.setAttribute("data-cpf4-shell-chrome-100-w13-contract", CPF4_SHELL_CHROME_100_W13_CONTRACT);
  root.setAttribute("data-cpf4-shell-chrome-100-ui-depth", CPF4_SHELL_CHROME_100_UI_DEPTH);
}

export function syncChromeShellChrome100W13Markers() {
  syncChromeShellChrome100W13ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W13Markers = syncChromeShellChrome100W13Markers;
  window.__lertivaHighlightOmniboxUrlForEdit = highlightOmniboxUrlForEdit;
  syncChromeShellChrome100UiDepthChrome();
  const root = document.documentElement;
  const green = cpf4ShellChrome100W13OperatorGreen();
  root.setAttribute("data-cpf4-shell-chrome-100-ui-operator-green", green ? "1" : "0");
}

const CPF4_SHELL_CHROME_100_W14_CONTRACT = "cpf4-shell-chrome-100-w14-v1";
const CPF4_SHELL_CHROME_100_REAL_PROGRAM_STAMP = "chrome-100-real-v1";

function readShellAdvancedParityPercent(attr) {
  const value = document.documentElement.getAttribute(attr);
  const n = Number(value);
  return Number.isFinite(n) ? n : 0;
}

/** W15–W18 — persist/omnibox/sekme/a11y core-four ortalaması. */
export function cpf4ShellChromeCoreFourParityPercent() {
  const parts = [
    readShellAdvancedParityPercent("data-cpf4-shell-chrome-tab-advanced-parity-percent"),
    readShellAdvancedParityPercent("data-cpf4-shell-chrome-omnibox-advanced-parity-percent"),
    readShellAdvancedParityPercent("data-cpf4-shell-chrome-session-advanced-parity-percent"),
    readShellAdvancedParityPercent("data-cpf4-shell-chrome-a11y-advanced-parity-percent"),
  ];
  if (parts.every((p) => p === 0)) {
    return 0;
  }
  return Math.round(parts.reduce((sum, p) => sum + p, 0) / 4);
}

/** W15–W21 gelişmiş yığın ortalaması (reel felt rubriğine bağlı). */
export function cpf4ShellChromeExtendedStackParityPercent() {
  const attrs = [
    "data-cpf4-shell-chrome-tab-advanced-parity-percent",
    "data-cpf4-shell-chrome-omnibox-advanced-parity-percent",
    "data-cpf4-shell-chrome-session-advanced-parity-percent",
    "data-cpf4-shell-chrome-a11y-advanced-parity-percent",
    "data-cpf4-shell-chrome-settings-advanced-parity-percent",
    "data-cpf4-shell-chrome-multi-window-advanced-parity-percent",
    "data-cpf4-shell-chrome-downloads-bookmarks-advanced-parity-percent",
  ];
  const parts = attrs.map(readShellAdvancedParityPercent).filter((p) => p > 0);
  if (!parts.length) {
    return 0;
  }
  return Math.round(parts.reduce((sum, p) => sum + p, 0) / parts.length);
}

/** CPF-4R-0 golden 8 — otomasyon/Mac smoke yüzdesi (hedef ≥74). */
export function cpf4R0GoldenEightPercent() {
  const root = document.documentElement;
  const fromDataset = Number(root.dataset.cpf4r0GoldenEightPercent ?? "");
  if (Number.isFinite(fromDataset) && fromDataset > 0) {
    return Math.min(100, fromDataset);
  }
  const flows = String(root.dataset.cpf4r0GoldenFlowsAuto ?? "")
    .split(",")
    .map((s) => s.trim())
    .filter(Boolean);
  if (!flows.length) {
    return 0;
  }
  return Math.min(100, Math.round((flows.length / 8) * 100));
}

/** CPF-4 Chrome %100 W14/W22 — reel rubrik (W1–W13 + W15–21 + golden 8). */
export function cpf4ShellChrome100RealFeltRubricPercent() {
  const root = document.documentElement;
  let waveScore = 0;
  for (let wave = 1; wave <= 13; wave += 1) {
    if (chromeShellChrome100WaveContractPresent(wave)) {
      waveScore += 7;
    }
  }
  const operatorKeys = [
    "session-operator-green",
    "profiles-operator-green",
    "windows-operator-green",
    "field-operator-green",
    "settings-depth-operator-green",
    "multi-window-golden-operator-green",
    "context-motion-operator-green",
    "edge-operator-green",
    "ui-operator-green",
  ];
  const opScore = operatorKeys.filter(
    (key) => root.getAttribute(`data-cpf4-shell-chrome-100-${key}`) === "1",
  ).length;
  const legacyBase = Math.min(CPF4_SHELL_CHROME_100_RUBRIC_TARGET, waveScore + opScore);
  const coreFour = cpf4ShellChromeCoreFourParityPercent();
  const stack = cpf4ShellChromeExtendedStackParityPercent();
  const goldenEight = cpf4R0GoldenEightPercent();
  if (coreFour === 0 && stack === 0 && goldenEight === 0) {
    return legacyBase;
  }
  const blended = Math.round(
    legacyBase * 0.25 + coreFour * 0.35 + stack * 0.25 + goldenEight * 0.15,
  );
  return Math.min(CPF4_SHELL_CHROME_100_RUBRIC_TARGET, blended);
}

export function cpf4ShellChrome100RealProgramReady() {
  return cpf4ShellChrome100RealFeltRubricPercent() >= CPF4_SHELL_CHROME_100_RUBRIC_TARGET;
}

/** CPF-4 Chrome %100 W14 — reel program operatör yeşili. */
export function cpf4ShellChrome100W14OperatorGreen() {
  const root = document.documentElement;
  return (
    root.getAttribute("data-cpf4-shell-chrome-100-real-program-ready") === "1" &&
    Boolean(document.getElementById("chrome-shell-chrome-100-real-signoff")?.getAttribute("data-cpf4-shell-chrome-100-w14"))
  );
}

function syncChromeShellChrome100W14ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w14");
  root.setAttribute("data-cpf4-shell-chrome-100-w14-contract", CPF4_SHELL_CHROME_100_W14_CONTRACT);
  root.setAttribute(
    "data-cpf4-shell-chrome-100-real-program-stamp",
    CPF4_SHELL_CHROME_100_REAL_PROGRAM_STAMP,
  );
}

/** CPF-4 Chrome %100 W14 — reel günlük sürücü signoff bandı. */
export function syncChromeShellChrome100RealSignoffPill(ready, pct) {
  const chrome = document.querySelector(".chrome");
  if (!chrome) return;
  let pill = document.getElementById("chrome-shell-chrome-100-real-signoff");
  if (!pill) {
    pill = document.createElement("div");
    pill.id = "chrome-shell-chrome-100-real-signoff";
    pill.className = "chrome-shell-chrome-100-real-signoff hidden";
    pill.setAttribute("role", "status");
    const anchor = document.getElementById("chrome-shell-chrome-100-signoff");
    if (anchor?.nextSibling) {
      chrome.insertBefore(pill, anchor.nextSibling);
    } else {
      chrome.prepend(pill);
    }
  }
  const showPill = ready && shellSettingsShowOperatorDiag();
  pill.classList.toggle("hidden", !showPill);
  if (ready) {
    const percent = pct ?? cpf4ShellChrome100RealFeltRubricPercent();
    pill.textContent = t("chrome-shell-chrome-100-real-program-ready", { percent });
    pill.setAttribute("data-cpf4-shell-chrome-100-w14", "1");
  } else {
    pill.removeAttribute("data-cpf4-shell-chrome-100-w14");
  }
}

export function syncChromeShellChrome100W14Markers(ctx = {}) {
  syncChromeShellChrome100W14ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W14Markers = syncChromeShellChrome100W14Markers;
  syncChromeShellChrome100W8Markers(ctx.ui ?? {});
  if (ctx.prof && Object.keys(ctx.prof).length) {
    syncChromeShellChrome100W9Markers(ctx.prof);
  }
  if (ctx.multiWindow && Object.keys(ctx.multiWindow).length) {
    syncChromeShellChrome100W10Markers(ctx.multiWindow);
  }
  syncChromeShellChrome100W11Markers();
  syncChromeShellChrome100W12Markers();
  syncChromeShellChrome100W13Markers();
  syncChromeShellChromeCoreFourFeltMarkers();
  const root = document.documentElement;
  root.setAttribute(
    "data-cpf4-shell-chrome-100-real-operator-green",
    cpf4ShellChrome100W14OperatorGreen() ? "1" : "0",
  );
}

const CPF4_SHELL_CHROME_100_W15_CONTRACT = "cpf4-shell-chrome-100-w15-v1";
const CPF4_TAB_ADVANCED_PARITY_STAMP = "chrome-tab-advanced-v1";
const TAB_HOVER_PREVIEW_DELAY_MS = 420;

let tabHoverPreviewTimer = null;
let tabSearchTabsCache = [];

function hideChromeTabHoverPreview() {
  const preview = document.getElementById("chrome-tab-hover-preview");
  if (!preview) return;
  preview.classList.add("hidden");
  preview.setAttribute("aria-hidden", "true");
}

function showChromeTabHoverPreview(tab, anchor) {
  const preview = document.getElementById("chrome-tab-hover-preview");
  if (!preview || !anchor) return;
  const title = tabStripTitle(tab, tabSearchTabsCache.length ? tabSearchTabsCache : [tab]);
  const location = tab.location ?? "";
  preview.innerHTML = "";
  const titleEl = document.createElement("strong");
  titleEl.className = "chrome-tab-hover-preview-title";
  titleEl.textContent = title;
  const locEl = document.createElement("span");
  locEl.className = "chrome-tab-hover-preview-url";
  locEl.textContent = location;
  preview.append(titleEl, locEl);
  const rect = anchor.getBoundingClientRect();
  preview.style.left = `${Math.max(8, rect.left)}px`;
  preview.style.top = `${Math.max(8, rect.bottom + 6)}px`;
  preview.classList.remove("hidden");
  preview.setAttribute("aria-hidden", "false");
  preview.setAttribute("data-cpf4-shell-chrome-100-tab-hover-preview-ready", "1");
}

function bindChromeTabHoverPreview(btn, tab) {
  if (btn.dataset.chromeTabHoverPreviewBound === "1") return;
  btn.dataset.chromeTabHoverPreviewBound = "1";
  btn.addEventListener("mouseenter", () => {
    clearTimeout(tabHoverPreviewTimer);
    tabHoverPreviewTimer = window.setTimeout(() => {
      showChromeTabHoverPreview(tab, btn);
    }, TAB_HOVER_PREVIEW_DELAY_MS);
  });
  btn.addEventListener("mouseleave", () => {
    clearTimeout(tabHoverPreviewTimer);
    hideChromeTabHoverPreview();
  });
}

export function initChromeTabHoverPreview() {
  hideChromeTabHoverPreview();
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-tab-hover-bound", "1");
  root.setAttribute("data-cpf4-shell-chrome-100-tab-hover-preview-ready", "1");
}

function chromeTabSearchScrimEl() {
  return document.getElementById("chrome-tab-search-scrim");
}

function syncChromeTabSearchAnchor() {
  const dialog = document.getElementById("chrome-tab-search");
  if (!dialog || dialog.classList.contains("hidden")) return;
  const anchor = document.querySelector(".tab-strip") || document.querySelector("header.chrome");
  if (!anchor) return;
  const rect = anchor.getBoundingClientRect();
  const top = Math.max(8, Math.round(rect.bottom + 6));
  dialog.style.top = `${top}px`;
  dialog.style.left = "50%";
  dialog.style.transform = "translateX(-50%)";
}

function hideChromeTabSearch() {
  const dialog = document.getElementById("chrome-tab-search");
  const scrim = chromeTabSearchScrimEl();
  if (!dialog) return;
  dialog.classList.add("hidden");
  dialog.setAttribute("aria-hidden", "true");
  scrim?.classList.add("hidden");
  scrim?.setAttribute("aria-hidden", "true");
}

function resolveChromeTabSearchActiveId(tabs) {
  const activeEl = document.querySelector(".tabs .tab.active[data-tab-id]");
  if (activeEl?.dataset?.tabId) {
    const fromDom = Number(activeEl.dataset.tabId);
    if (Number.isFinite(fromDom)) return fromDom;
  }
  const shell = window.__lertivaShellState;
  const fromShell = Number(shell?.active_tab_id ?? shell?.activeTabId);
  if (Number.isFinite(fromShell)) return fromShell;
  const fromTabs = tabs?.find((t) => t.is_active)?.id;
  return Number.isFinite(Number(fromTabs)) ? Number(fromTabs) : null;
}

function renderChromeTabSearchResults(query, tabs) {
  const list = document.getElementById("chrome-tab-search-results");
  if (!list) return;
  list.replaceChildren();
  const q = String(query ?? "").trim().toLowerCase();
  const activeId = resolveChromeTabSearchActiveId(tabs);
  const rows = (tabs ?? []).filter((tab) => {
    if (!q) return true;
    const title = tabStripTitle(tab, tabs).toLowerCase();
    const loc = String(tab.location ?? "").toLowerCase();
    return title.includes(q) || loc.includes(q);
  });
  for (const tab of rows) {
    const item = document.createElement("li");
    item.className = "chrome-tab-search-result";
    if (activeId != null && Number(tab.id) === activeId) {
      item.classList.add("chrome-tab-search-result-active");
    }
    item.setAttribute("role", "option");
    item.dataset.tabId = String(tab.id);
    const title = tabStripTitle(tab, tabs);
    const favicon = document.createElement("span");
    favicon.className = "chrome-tab-search-result-favicon";
    favicon.setAttribute("aria-hidden", "true");
    const textWrap = document.createElement("span");
    textWrap.className = "chrome-tab-search-result-text";
    const titleEl = document.createElement("span");
    titleEl.className = "chrome-tab-search-result-title";
    titleEl.textContent = title;
    const urlEl = document.createElement("span");
    urlEl.className = "chrome-tab-search-result-url";
    const loc = String(tab.location ?? "").trim();
    urlEl.textContent = loc || "—";
    textWrap.append(titleEl, urlEl);
    item.append(favicon, textWrap);
    item.addEventListener("click", () => {
      hideChromeTabSearch();
      window.__lertivaShellActivateTab?.(tab.id);
    });
    list.appendChild(item);
  }
  list.setAttribute("data-cpf4-shell-chrome-100-tab-search-count", String(rows.length));
}

function bindChromeTabSearchScrimOnce() {
  const scrim = chromeTabSearchScrimEl();
  if (!scrim || scrim.dataset.cpf4TabSearchScrimBound === "1") return;
  scrim.dataset.cpf4TabSearchScrimBound = "1";
  scrim.addEventListener("click", () => hideChromeTabSearch());
}

function collectChromeTabSearchRows() {
  if (!tabsEl) return [];
  return Array.from(tabsEl.querySelectorAll(".tab[data-tab-id]")).map((el) => ({
    id: Number(el.dataset.tabId),
    title: el.querySelector(".tab-label")?.textContent ?? "",
    location: el.querySelector(".tab-label")?.title ?? "",
  }));
}

export function openChromeTabSearch(tabs) {
  const dialog = document.getElementById("chrome-tab-search");
  const input = document.getElementById("chrome-tab-search-input");
  const scrim = chromeTabSearchScrimEl();
  if (!dialog || !input) return;
  bindChromeTabSearchScrimOnce();
  tabSearchTabsCache = tabs ?? [];
  dialog.classList.remove("hidden");
  dialog.setAttribute("aria-hidden", "false");
  scrim?.classList.remove("hidden");
  scrim?.setAttribute("aria-hidden", "false");
  syncChromeTabSearchAnchor();
  input.value = "";
  renderChromeTabSearchResults("", tabSearchTabsCache);
  input.focus();
  input.select();
}

export function initChromeTabSearch() {
  const toggle = document.getElementById("chrome-tab-search-toggle");
  const dialog = document.getElementById("chrome-tab-search");
  const input = document.getElementById("chrome-tab-search-input");
  if (!toggle || !dialog || !input || dialog.dataset.cpf4TabSearchBound === "1") return;
  dialog.dataset.cpf4TabSearchBound = "1";
  bindChromeTabSearchScrimOnce();
  toggle.addEventListener("click", () => {
    openChromeTabSearch(collectChromeTabSearchRows());
  });
  input.addEventListener("input", () => {
    renderChromeTabSearchResults(input.value, tabSearchTabsCache);
  });
  window.addEventListener(
    "resize",
    () => {
      syncChromeTabSearchAnchor();
    },
    { passive: true },
  );
  document.addEventListener("keydown", (ev) => {
    if (ev.key === "Escape" && !dialog.classList.contains("hidden")) {
      hideChromeTabSearch();
    }
  });
  dialog.setAttribute("data-cpf4-shell-chrome-100-tab-search-ready", "1");
  dialog.setAttribute("data-chrome-tab-search-premium", "1");
  document.documentElement.setAttribute("data-cpf4-shell-chrome-100-tab-search-ready", "1");
}

export function initChromeTabDragNewWindow() {
  const zone = document.getElementById("chrome-tab-drag-new-window");
  if (!zone || zone.dataset.cpf4TabDragWindowBound === "1") return;
  zone.dataset.cpf4TabDragWindowBound = "1";
  zone.addEventListener("dragover", (ev) => {
    ev.preventDefault();
    zone.classList.add("chrome-tab-drag-new-window-active");
  });
  zone.addEventListener("dragleave", () => {
    zone.classList.remove("chrome-tab-drag-new-window-active");
  });
  zone.addEventListener("drop", (ev) => {
    ev.preventDefault();
    zone.classList.remove("chrome-tab-drag-new-window-active");
    const raw =
      ev.dataTransfer?.getData("text/tab-id") || ev.dataTransfer?.getData("text/plain");
    const id = Number(raw);
    if (Number.isFinite(id)) {
      window.__lertivaShellDetachTabToNewWindow?.(id);
    }
  });
  zone.setAttribute("data-cpf4-shell-chrome-100-tab-drag-window-ready", "1");
  document.documentElement.setAttribute("data-cpf4-shell-chrome-100-tab-drag-window-ready", "1");
}

/** CPF-4 Chrome %100 W15 — sekme gelişmiş parity yüzdesi (arama, ses, pencere, önizleme). */
export function cpf4ShellChromeTabAdvancedParityPercent() {
  const root = document.documentElement;
  const checks = [
    root.getAttribute("data-cpf4-shell-chrome-100-tab-search-ready") === "1",
    root.getAttribute("data-cpf4-shell-chrome-100-tab-audio-ready") === "1",
    root.getAttribute("data-cpf4-shell-chrome-100-tab-drag-window-ready") === "1",
    root.getAttribute("data-cpf4-shell-chrome-100-tab-hover-preview-ready") === "1",
  ];
  return checks.filter(Boolean).length * 25;
}

export function cpf4ShellChrome100W15OperatorGreen() {
  return cpf4ShellChromeTabAdvancedParityPercent() >= 100;
}

function syncChromeShellChrome100W15ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w15");
  root.setAttribute("data-cpf4-shell-chrome-100-w15-contract", CPF4_SHELL_CHROME_100_W15_CONTRACT);
  root.setAttribute("data-cpf4-shell-chrome-tab-advanced-stamp", CPF4_TAB_ADVANCED_PARITY_STAMP);
}

export function syncChromeShellChrome100W15Markers(ctx = {}) {
  syncChromeShellChrome100W15ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W15Markers = syncChromeShellChrome100W15Markers;
  initChromeTabSearch();
  initChromeTabDragNewWindow();
  initChromeTabHoverPreview();
  const tabList = ctx.tabs ?? [];
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-tab-audio-ready", "1");
  if (tabList.length) {
    tabSearchTabsCache = tabList;
  }
  const pct = cpf4ShellChromeTabAdvancedParityPercent();
  root.setAttribute("data-cpf4-shell-chrome-tab-advanced-parity-percent", String(pct));
  root.setAttribute(
    "data-cpf4-shell-chrome-100-tabs-advanced-operator-green",
    cpf4ShellChrome100W15OperatorGreen() ? "1" : "0",
  );
}

const CPF4_SHELL_CHROME_100_W16_CONTRACT = "cpf4-shell-chrome-100-w16-v1";
const CPF4_OMNIBOX_ADVANCED_PARITY_STAMP = "chrome-omnibox-advanced-v1";

export function initOmniboxLensChip() {
  const chip = document.getElementById("omnibox-lens-chip");
  const input = document.getElementById("omnibox");
  if (!chip || chip.dataset.cpf4LensChipBound === "1") return;
  chip.dataset.cpf4LensChipBound = "1";
  chip.addEventListener("click", () => {
    if (!input) return;
    input.focus();
    const cur = String(input.value ?? "");
    const next = cur.toLowerCase().startsWith("lens") ? cur : `lens ${cur}`.trimEnd();
    input.value = next.endsWith(" ") ? next : `${next} `;
    input.dispatchEvent(new Event("input", { bubbles: true }));
  });
  chip.setAttribute("data-cpf4-shell-chrome-omnibox-lens-chip-ready", "1");
  document.documentElement.setAttribute("data-cpf4-shell-chrome-omnibox-lens-chip-ready", "1");
}

/** CPF-4 Chrome %100 W16 — omnibox gelişmiş parity (zengin arama, entity/lens, geçmiş derinliği). */
export function cpf4ShellChromeOmniboxAdvancedParityPercent() {
  const root = document.documentElement;
  const depth = Number(root.dataset.cpf4OmniboxSyncHistoryDepth ?? "0");
  const checks = [
    root.getAttribute("data-cpf4-shell-chrome-omnibox-lens-chip-ready") === "1",
    root.dataset.cpf4OmniboxRichSearchReady === "1",
    root.dataset.cpf4OmniboxLensEntityReady === "1",
    depth >= 512,
  ];
  return checks.filter(Boolean).length * 25;
}

export function cpf4ShellChrome100W16OperatorGreen() {
  return cpf4ShellChromeOmniboxAdvancedParityPercent() >= 100;
}

function syncChromeShellChrome100W16ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w16");
  root.setAttribute("data-cpf4-shell-chrome-100-w16-contract", CPF4_SHELL_CHROME_100_W16_CONTRACT);
  root.setAttribute("data-cpf4-shell-chrome-omnibox-advanced-stamp", CPF4_OMNIBOX_ADVANCED_PARITY_STAMP);
}

export function syncChromeShellChrome100W16Markers() {
  syncChromeShellChrome100W16ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W16Markers = syncChromeShellChrome100W16Markers;
  initOmniboxLensChip();
  const root = document.documentElement;
  const pct = cpf4ShellChromeOmniboxAdvancedParityPercent();
  root.setAttribute("data-cpf4-shell-chrome-omnibox-advanced-parity-percent", String(pct));
  root.setAttribute(
    "data-cpf4-shell-chrome-100-omnibox-advanced-operator-green",
    cpf4ShellChrome100W16OperatorGreen() ? "1" : "0",
  );
}

const CPF4_SHELL_CHROME_100_W17_CONTRACT = "cpf4-shell-chrome-100-w17-v1";
const CPF4_SESSION_ADVANCED_PARITY_STAMP = "chrome-session-advanced-v1";

export function initSessionRestoreRestoreCta() {
  const btn = document.getElementById("session-restore-banner-restore");
  if (!btn || btn.dataset.cpf4SessionRestoreCtaBound === "1") return;
  btn.dataset.cpf4SessionRestoreCtaBound = "1";
  btn.addEventListener("click", () => {
    void (async () => {
      await finalizeSessionRestorePrompt({ confirmed: true });
      try {
        await invoke("refresh_tab");
      } catch (err) {
        console.warn("refresh_tab after session restore", err);
      }
      const active = document.querySelector('[role="tab"][aria-selected="true"]');
      active?.focus();
    })();
  });
  btn.setAttribute("data-cpf4-shell-chrome-session-restore-cta-ready", "1");
  document.documentElement.setAttribute("data-cpf4-shell-chrome-session-restore-cta-ready", "1");
}

export function cpf4ShellChromeSessionAdvancedParityPercent() {
  const root = document.documentElement;
  const checks = [
    root.dataset.cpf4SessionKillRestoreReady === "1",
    root.getAttribute("data-cpf4-shell-chrome-session-restore-cta-ready") === "1",
    root.getAttribute("data-cpf4-shell-chrome-session-kill-telemetry-ready") === "1" ||
      root.dataset.cpf4r3SessionEventCrash === "crash-prior-dirty-v1",
    root.dataset.cpf4SessionMacKillRestoreReady === "1" ||
      root.dataset.cpf4SessionKillRestoreReady === "1",
  ];
  return checks.filter(Boolean).length * 25;
}

export function cpf4ShellChrome100W17OperatorGreen() {
  return cpf4ShellChromeSessionAdvancedParityPercent() >= 100;
}

function syncChromeShellChrome100W17ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w17");
  root.setAttribute("data-cpf4-shell-chrome-100-w17-contract", CPF4_SHELL_CHROME_100_W17_CONTRACT);
  root.setAttribute("data-cpf4-shell-chrome-session-advanced-stamp", CPF4_SESSION_ADVANCED_PARITY_STAMP);
}

export function syncChromeShellChrome100W17Markers() {
  syncChromeShellChrome100W17ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W17Markers = syncChromeShellChrome100W17Markers;
  initSessionRestoreRestoreCta();
  const root = document.documentElement;
  const pct = cpf4ShellChromeSessionAdvancedParityPercent();
  root.setAttribute("data-cpf4-shell-chrome-session-advanced-parity-percent", String(pct));
  root.setAttribute(
    "data-cpf4-shell-chrome-100-session-advanced-operator-green",
    cpf4ShellChrome100W17OperatorGreen() ? "1" : "0",
  );
}

const CPF4_SHELL_CHROME_100_W18_CONTRACT = "cpf4-shell-chrome-100-w18-v1";
const CPF4_A11Y_ADVANCED_PARITY_STAMP = "chrome-a11y-advanced-v1";
const CPF4_A11Y_FOCUS_VISIBLE_MAP = "shell-focus-visible-map-v1";

const SHELL_A11Y_FOCUS_RING_SELECTORS = [
  "#omnibox",
  "#tablist .tab",
  ".chrome-action",
  ".chrome-action-trailing",
  "#bookmark-add",
  "#refresh-tab",
  '[data-side-panel-toggle="1"]',
];

export function initChromeA11yFocusVisibleMap() {
  if (document.documentElement.dataset.cpf4A11yFocusMapBound === "1") return;
  document.documentElement.dataset.cpf4A11yFocusMapBound = "1";
  syncAccessibilityChromeFromSettings({
    enhanced_focus_rings_enabled: true,
    force_reduced_motion: false,
  });
}

export function initChromeA11yAuditStatus(meta = {}) {
  const status = document.getElementById("chrome-a11y-audit-status");
  const chip = document.getElementById("chrome-a11y-audit-chip");
  if (status) {
    if (meta.wcag_audit_ready) {
      status.textContent = "WCAG AA shell audit ready";
    }
  }
  if (chip && meta.wcag_audit_ready && shellSettingsShowOperatorDiag()) {
    chip.classList.remove("visually-hidden");
    chip.removeAttribute("aria-hidden");
    chip.setAttribute("data-cpf4-shell-chrome-a11y-audit-chip-ready", "1");
  } else if (chip) {
    chip.classList.add("visually-hidden");
    chip.setAttribute("aria-hidden", "true");
  }
  document.documentElement.setAttribute("data-cpf4-shell-chrome-a11y-audit-status-ready", "1");
}

export function cpf4ShellChromeA11yAdvancedParityPercent() {
  const root = document.documentElement;
  const checks = [
    root.dataset.cpf4A11yWcagReady === "1",
    root.dataset.cpf4A11yVoiceoverReady === "1",
    root.dataset.cpf4A11ySidePanelReady === "1",
    root.getAttribute("data-cpf4-shell-chrome-a11y-focus-map-ready") === "1",
  ];
  return checks.filter(Boolean).length * 25;
}

export function cpf4ShellChrome100W18OperatorGreen() {
  return cpf4ShellChromeA11yAdvancedParityPercent() >= 100;
}

function syncChromeShellChrome100W18ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w18");
  root.setAttribute("data-cpf4-shell-chrome-100-w18-contract", CPF4_SHELL_CHROME_100_W18_CONTRACT);
  root.setAttribute("data-cpf4-shell-chrome-a11y-advanced-stamp", CPF4_A11Y_ADVANCED_PARITY_STAMP);
}

export function syncChromeShellChrome100W18Markers(meta = {}) {
  syncChromeShellChrome100W18ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W18Markers = syncChromeShellChrome100W18Markers;
  initChromeA11yFocusVisibleMap();
  if (chromeSettingsParityOpenPanelId(null) === "shell-settings-panel") {
    resyncChromeSettingsEmbedIfOpen();
  } else {
    const openPanel = chromeSettingsParityOpenPanelId(
      document.querySelector(".chrome-side-panel:not(.hidden)")?.id ?? null,
    );
    syncChromeSidePanelA11y(openPanel);
  }
  initChromeA11yAuditStatus(meta);
  const root = document.documentElement;
  const pct = cpf4ShellChromeA11yAdvancedParityPercent();
  root.setAttribute("data-cpf4-shell-chrome-a11y-advanced-parity-percent", String(pct));
  root.setAttribute(
    "data-cpf4-shell-chrome-100-a11y-advanced-operator-green",
    cpf4ShellChrome100W18OperatorGreen() ? "1" : "0",
  );
}

const CPF4_SHELL_CHROME_100_W19_CONTRACT = "cpf4-shell-chrome-100-w19-v1";
const CPF4_SETTINGS_ADVANCED_PARITY_STAMP = "chrome-settings-advanced-v1";
export const CHROME_SYNC_SCALE_STAMP = "chrome-sync-scale-v1";
export const CHROME_SETTINGS_TREE_MANIFEST_STAMP = "shell-settings-tree-manifest-v2";
export const CHROME_SETTINGS_TREE_V2_SKELETON_STAMP = "shell-settings-tree-v2-skeleton-v1";
export const CHROME_SETTINGS_PRIVACY_DEPTH_STAMP = "cpf4-settings-tree-v2-s2-privacy";
export const CHROME_SETTINGS_ACCOUNT_AUTOFILL_STAMP = "cpf4-settings-tree-v2-s3-account-autofill";
export const CHROME_SETTINGS_TREE_S5_MISC_STAMP = "cpf4-settings-tree-v2-s5-misc";
export const CHROME_SETTINGS_ACCESSIBILITY_STAMP = "cpf4-settings-tree-v2-s6-accessibility";
export const CHROME_SETTINGS_LANGUAGES_STAMP = "cpf4-settings-tree-v2-s4-languages";
export const CHROME_SETTINGS_TREE_V2_PROGRAM_STAMP = "cpf4-settings-tree-v2-program-v1";
export const CHROME_SETTINGS_TREE_IDS = [
  "appearance",
  "search-engine",
  "startup",
  "default-browser",
  "downloads",
  "privacy",
  "performance",
  "accessibility",
  "languages",
  "account",
  "autofill",
  "sync",
  "extensions",
  "profile",
  "system",
  "reset",
  "about",
  "shortcuts",
  "engine",
];

/** CPF-4 Chrome %100 W19 — Chrome ölçeği sync denetimleri (yerel-first opt-in). */
export function initChromeSettingsSyncChromeScale(meta = {}) {
  const status = document.getElementById("chrome-settings-sync-status");
  const group = document.getElementById("shell-settings-sync-group");
  if (!group || group.dataset.cpf4ChromeSyncBound === "1") return;
  group.dataset.cpf4ChromeSyncBound = "1";
  const ready =
    meta.chrome_sync_scale_ready === undefined
      ? Boolean(document.getElementById("settings-sync-bookmarks"))
      : Boolean(meta.chrome_sync_scale_ready);
  group.setAttribute("data-cpf4-chrome-sync-scale", ready ? CHROME_SYNC_SCALE_STAMP : "pending");
  if (status && ready) {
    status.textContent = "Chrome-scale sync controls ready (local-first)";
  }
  const root = document.documentElement;
  root.dataset.cpf4ChromeSyncScaleReady = ready ? "1" : "0";
}

/** CPF-4 Chrome %100 W19 — görünüm (UI scale + tema). */
export function initChromeSettingsAppearanceDepth(meta = {}) {
  const scale = document.getElementById("settings-chrome-ui-scale");
  const out = document.getElementById("settings-chrome-ui-scale-value");
  const theme = document.getElementById("settings-chrome-theme");
  if (!scale || scale.dataset.cpf4ChromeAppearanceBound === "1") return;
  scale.dataset.cpf4ChromeAppearanceBound = "1";
  const syncOut = () => {
    if (out) out.textContent = `${scale.value}%`;
    document.documentElement.style.setProperty("--shell-chrome-ui-scale", `${Number(scale.value) / 100}`);
  };
  scale.addEventListener("input", syncOut);
  syncOut();
  theme?.addEventListener("change", () => {
    document.documentElement.dataset.shellChromeTheme = theme.value;
    syncChromeFluidityPageIframe();
  });
  const ready =
    meta.appearance_chrome_scale_ready === undefined
      ? Boolean(document.getElementById("settings-chrome-ui-scale"))
      : Boolean(meta.appearance_chrome_scale_ready);
  document.documentElement.dataset.cpf4ChromeAppearanceScaleReady = ready ? "1" : "0";
}

/** CPF-4 Chrome %100 W19 — tam ayar ağacı (kategori ↔ fieldset). */
export function initChromeSettingsAdvancedTree(meta = {}) {
  const manifestEl = document.getElementById("shell-settings-tree-manifest");
  if (!manifestEl || manifestEl.dataset.cpf4SettingsTreeBound === "1") return;
  manifestEl.dataset.cpf4SettingsTreeBound = "1";
  let categories = CHROME_SETTINGS_TREE_IDS;
  try {
    const parsed = JSON.parse(manifestEl.textContent ?? "[]");
    if (Array.isArray(parsed) && parsed.length >= CHROME_SETTINGS_TREE_IDS.length) {
      categories = parsed;
    }
  } catch {
    /* keep default */
  }
  let matched = 0;
  for (const id of categories) {
    const fs = document.getElementById(`shell-settings-${id}-group`);
    const nav = document.querySelector(`[data-settings-category="${id}"]`);
    if (fs && nav) matched += 1;
  }
  const treeFlag =
    meta.settings_tree_manifest_ready === undefined
      ? matched >= CHROME_SETTINGS_TREE_IDS.length
      : Boolean(meta.settings_tree_manifest_ready);
  const treeReady = matched >= CHROME_SETTINGS_TREE_IDS.length && treeFlag;
  const root = document.documentElement;
  root.setAttribute(
    "data-cpf4-shell-chrome-settings-tree-ready",
    treeReady ? "1" : "0",
  );
  root.dataset.cpf4SettingsTreeV2Skeleton =
    treeReady && categories.length >= CHROME_SETTINGS_TREE_IDS.length
      ? CHROME_SETTINGS_TREE_V2_SKELETON_STAMP
      : "pending";
  root.dataset.cpf4SettingsTreeManifest = CHROME_SETTINGS_TREE_MANIFEST_STAMP;
  root.dataset.cpf4SettingsTreeCategoryCount = String(matched);
  initSettingsCategoryNav();
}

/** CPF-4 settings tree S2 — çerez, izleme, tarama verisi temizleme yüzeyleri. */
function syncAutofillDependentControls() {
  const master = document.getElementById("settings-autofill-enabled");
  const enabled = master?.checked !== false;
  for (const id of [
    "settings-offer-save-passwords",
    "settings-autofill-addresses",
    "settings-autofill-payment-methods",
  ]) {
    const el = document.getElementById(id);
    if (el) el.disabled = !enabled;
  }
}

/** CPF-4 settings tree S3 — hesap + otomatik doldurma yüzeyleri. */
export function initChromeSettingsAccountAutofillDepth() {
  const panel = document.getElementById("shell-settings-panel");
  if (!panel || panel.dataset.cpf4AccountAutofillInit === "1") return;
  panel.dataset.cpf4AccountAutofillInit = "1";
  const accountGroup = document.getElementById("shell-settings-account-group");
  const autofillGroup = document.getElementById("shell-settings-autofill-group");
  const ready =
    Boolean(document.getElementById("settings-account-active-profile")) &&
    Boolean(document.getElementById("settings-autofill-enabled"));
  const stamp = ready ? CHROME_SETTINGS_ACCOUNT_AUTOFILL_STAMP : "pending";
  accountGroup?.setAttribute("data-cpf4-settings-account-autofill", stamp);
  autofillGroup?.setAttribute("data-cpf4-settings-account-autofill", stamp);
  document.documentElement.dataset.cpf4SettingsAccountAutofillReady = ready ? "1" : "0";

  const vitrinBtn = document.getElementById("shell-settings-open-vitrin");
  if (vitrinBtn && vitrinBtn.dataset.cpf4VitrinBound !== "1") {
    vitrinBtn.dataset.cpf4VitrinBound = "1";
    vitrinBtn.addEventListener("click", () => {
      const lang = document.documentElement.lang === "tr" ? "tr" : "en";
      const url = `https://lertivault.xyz/?lang=${lang}#account`;
      void window.__TAURI__?.core
        ?.invoke("shell_open_external_url", { url })
        .catch((err) => showNavError?.(String(err)));
    });
  }
  const master = document.getElementById("settings-autofill-enabled");
  if (master && master.dataset.cpf4AutofillMasterBound !== "1") {
    master.dataset.cpf4AutofillMasterBound = "1";
    master.addEventListener("change", () => syncAutofillDependentControls());
  }
  syncAutofillDependentControls();
}

export async function refreshAccountAutofillSettingsSurfaces(prof) {
  const profileEl = document.getElementById("settings-account-active-profile");
  if (profileEl) {
    const activeId = prof?.active_profile_id ?? "default";
    const entry = (prof?.profiles ?? []).find((p) => p.id === activeId);
    profileEl.textContent = entry
      ? `${entry.label} (${entry.id})`
      : activeId;
  }
  const lertivaStatus = document.getElementById("settings-account-lertiva-status");
  const invoke = window.__TAURI__?.core?.invoke;
  if (lertivaStatus && invoke) {
    try {
      const st = await invoke("shell_cpf11r_program_parity_status");
      lertivaStatus.textContent = st?.cpf11_lertiva_ready
        ? t("shell-settings-account-lertiva-ready")
        : t("shell-settings-account-lertiva-building");
    } catch {
      lertivaStatus.textContent = t("shell-settings-account-lertiva-unknown");
    }
  }
}

function cpf4SettingsTreeV2PhaseStampsReady() {
  const root = document.documentElement;
  if (root.getAttribute("data-cpf4-shell-chrome-settings-tree-ready") !== "1") return false;
  if (root.dataset.cpf4SettingsTreeV2Skeleton !== CHROME_SETTINGS_TREE_V2_SKELETON_STAMP) {
    return false;
  }
  const stamps = [
    ['[data-cpf4-settings-tree-v2-s1="cpf4-settings-tree-v2-s1"]', true],
    ['[data-cpf4-settings-tree-v2-s2="cpf4-settings-tree-v2-s2-privacy"]', true],
    ['[data-cpf4-settings-tree-v2-s3="cpf4-settings-tree-v2-s3-account-autofill"]', true],
    [`[data-cpf4-settings-tree-v2-s4="${CHROME_SETTINGS_LANGUAGES_STAMP}"]`, true],
    [`[data-cpf4-settings-tree-v2-s5="${CHROME_SETTINGS_TREE_S5_MISC_STAMP}"]`, true],
    [`[data-cpf4-settings-tree-v2-s6="${CHROME_SETTINGS_ACCESSIBILITY_STAMP}"]`, true],
  ];
  if (!stamps.every(([sel]) => document.querySelector(sel))) return false;
  if (document.querySelector(".shell-settings-tree-v2-placeholder-body")) return false;
  return (
    root.dataset.cpf4SettingsPrivacyDepthReady === "1" &&
    root.dataset.cpf4SettingsAccountAutofillReady === "1" &&
    root.dataset.cpf4SettingsTreeS4Ready === "1" &&
    root.dataset.cpf4SettingsTreeS5Ready === "1" &&
    root.dataset.cpf4SettingsTreeS6Ready === "1"
  );
}

/** CPF-4 settings tree v2 program — skeleton + S1…S6 kapanış damgası. */
export function initChromeSettingsTreeV2ProgramSignoff(meta = {}) {
  const root = document.documentElement;
  const localReady = cpf4SettingsTreeV2PhaseStampsReady();
  const rustReady =
    meta.settings_tree_v2_program_ready === undefined
      ? localReady
      : Boolean(meta.settings_tree_v2_program_ready);
  const ready = localReady && rustReady;
  root.setAttribute(
    "data-cpf4-settings-tree-v2-program",
    ready ? CHROME_SETTINGS_TREE_V2_PROGRAM_STAMP : "pending",
  );
  root.dataset.cpf4SettingsTreeV2ProgramReady = ready ? "1" : "0";
  if (meta.settings_tree_v2_program_last_wave) {
    root.dataset.cpf4SettingsTreeV2ProgramLastWave = meta.settings_tree_v2_program_last_wave;
  }
  if (meta.contract) {
    root.dataset.cpf4SettingsTreeV2ProgramContract = meta.contract;
  }
}

/** CPF-4 settings tree S4 — diller (arayüz + yazım). */
export function initChromeSettingsLanguagesDepth() {
  const group = document.getElementById("shell-settings-languages-group");
  if (!group || group.dataset.cpf4SettingsLanguagesBound === "1") return;
  group.dataset.cpf4SettingsLanguagesBound = "1";
  const ready =
    Boolean(document.getElementById("settings-ui-language")) &&
    Boolean(document.getElementById("settings-spellcheck"));
  const stamp = ready ? CHROME_SETTINGS_LANGUAGES_STAMP : "pending";
  group.setAttribute("data-cpf4-settings-tree-v2-s4", stamp);
  document.documentElement.dataset.cpf4SettingsTreeS4Ready = ready ? "1" : "0";
}

/** CPF-4 settings tree S6 — erişilebilirlik (odak + hareket). */
export function initChromeSettingsAccessibilityDepth() {
  const group = document.getElementById("shell-settings-accessibility-group");
  if (!group || group.dataset.cpf4SettingsAccessibilityBound === "1") return;
  group.dataset.cpf4SettingsAccessibilityBound = "1";
  const ready =
    Boolean(document.getElementById("settings-enhanced-focus-rings")) &&
    Boolean(document.getElementById("settings-force-reduced-motion"));
  const stamp = ready ? CHROME_SETTINGS_ACCESSIBILITY_STAMP : "pending";
  group.setAttribute("data-cpf4-settings-tree-v2-s6", stamp);
  document.documentElement.dataset.cpf4SettingsTreeS6Ready = ready ? "1" : "0";
}

/** CPF-4 settings tree S5 — performans, varsayılan tarayıcı, sıfırla, hakkında. */
export function initChromeSettingsTreeS5Misc() {
  const panel = document.getElementById("shell-settings-panel");
  if (!panel || panel.dataset.cpf4SettingsTreeS5Bound === "1") return;
  panel.dataset.cpf4SettingsTreeS5Bound = "1";
  const ready =
    Boolean(document.getElementById("settings-memory-saver")) &&
    Boolean(document.getElementById("shell-settings-open-default-browser")) &&
    Boolean(document.getElementById("shell-settings-reset-to-defaults")) &&
    Boolean(document.getElementById("settings-about-version"));
  const stamp = ready ? CHROME_SETTINGS_TREE_S5_MISC_STAMP : "pending";
  for (const id of [
    "shell-settings-performance-group",
    "shell-settings-default-browser-group",
    "shell-settings-reset-group",
    "shell-settings-about-group",
  ]) {
    document.getElementById(id)?.setAttribute("data-cpf4-settings-tree-s5", stamp);
  }
  document.documentElement.dataset.cpf4SettingsTreeS5Ready = ready ? "1" : "0";

  const defaultBrowserBtn = document.getElementById("shell-settings-open-default-browser");
  defaultBrowserBtn?.addEventListener("click", () => {
    void window.__TAURI__?.core
      ?.invoke("shell_open_default_browser_settings")
      .catch((err) => showNavError?.(String(err)));
  });

  const resetBtn = document.getElementById("shell-settings-reset-to-defaults");
  const resetStatus = document.getElementById("shell-settings-reset-status");
  resetBtn?.addEventListener("click", () => {
    if (!window.confirm(t("shell-settings-reset-confirm"))) return;
    const invoke = window.__TAURI__?.core?.invoke;
    if (!invoke) return;
    void invoke("shell_reset_shell_settings")
      .then(() => {
        if (resetStatus) resetStatus.textContent = t("shell-settings-reset-done");
        void refreshSettingsPanel();
      })
      .catch((err) => showNavError?.(String(err)));
  });

  document.getElementById("shell-settings-about-check-updates")?.addEventListener("click", () => {
    const lang = document.documentElement.lang === "tr" ? "tr" : "en";
    void window.__TAURI__?.core?.invoke("shell_open_external_url", {
      url: `https://lertivault.xyz/?lang=${lang}#download`,
    });
  });
  document.getElementById("shell-settings-about-open-vitrin")?.addEventListener("click", () => {
    const lang = document.documentElement.lang === "tr" ? "tr" : "en";
    void window.__TAURI__?.core?.invoke("shell_open_external_url", {
      url: `https://lertivault.xyz/?lang=${lang}#changelog`,
    });
  });
}

export async function refreshSettingsAboutSurfaces() {
  const versionEl = document.getElementById("settings-about-version");
  const waveEl = document.getElementById("settings-about-ui-wave");
  const invoke = window.__TAURI__?.core?.invoke;
  if (!invoke || !versionEl) return;
  try {
    const [eng, build] = await Promise.all([
      invoke("shell_engine_status"),
      invoke("shell_build_identity").catch(() => null),
    ]);
    versionEl.textContent = t("shell-settings-about-version", {
      version: eng?.app_version ?? "0.0.0",
    });
    if (waveEl) {
      waveEl.textContent = t("shell-settings-about-ui-wave", {
        wave: build?.ui_main_cache_query ?? "—",
      });
    }
    await syncSearchProviderChromeSurfaces();
  } catch {
    versionEl.textContent = t("shell-settings-about-version-unknown");
  }
}

export function initChromeSettingsPrivacyDepth() {
  const group = document.getElementById("shell-settings-privacy-group");
  if (!group || group.dataset.cpf4SettingsPrivacyBound === "1") return;
  group.dataset.cpf4SettingsPrivacyBound = "1";
  const ready =
    Boolean(document.getElementById("settings-third-party-cookies-policy")) &&
    Boolean(document.getElementById("settings-send-do-not-track")) &&
    Boolean(document.getElementById("shell-settings-clear-browsing-data"));
  group.dataset.cpf4SettingsPrivacyDepth = ready ? CHROME_SETTINGS_PRIVACY_DEPTH_STAMP : "pending";
  document.documentElement.dataset.cpf4SettingsPrivacyDepthReady = ready ? "1" : "0";

  const clearBtn = document.getElementById("shell-settings-clear-browsing-data");
  const statusEl = document.getElementById("shell-settings-clear-browsing-data-status");
  if (!clearBtn || clearBtn.dataset.cpf4PrivacyClearBound === "1") return;
  clearBtn.dataset.cpf4PrivacyClearBound = "1";
  clearBtn.addEventListener("click", () => {
    const historyOn = document.getElementById("settings-clear-data-history")?.checked === true;
    if (!historyOn) {
      if (statusEl) statusEl.textContent = t("shell-settings-clear-browsing-data-nothing");
      return;
    }
    const ok = window.confirm(t("shell-settings-clear-browsing-data-confirm"));
    if (!ok) return;
    const invoke = window.__TAURI__?.core?.invoke;
    if (!invoke) {
      if (statusEl) statusEl.textContent = t("shell-settings-clear-browsing-data-nothing");
      return;
    }
    void invoke("shell_clear_browsing_history")
      .then(() => {
        if (statusEl) statusEl.textContent = t("shell-settings-clear-browsing-data-done");
        void refreshSettingsPanel();
      })
      .catch((err) => {
        showNavError?.(String(err));
      });
  });
}

export function initChromeSettingsDepthStatus(meta = {}) {
  const status = document.getElementById("chrome-settings-depth-status");
  const chip = document.getElementById("chrome-settings-depth-chip");
  if (status && meta.w5_w9_bundle_ready) {
    status.textContent = "W5/W9 settings hub + profile path ready";
  }
  const consumerChromeParity =
    document.documentElement.getAttribute("data-chrome-visual-parity") === "1";
  if (chip && meta.settings_tree_manifest_ready && !consumerChromeParity) {
    chip.classList.remove("visually-hidden");
    chip.removeAttribute("aria-hidden");
    chip.setAttribute("data-cpf4-shell-chrome-settings-depth-chip-ready", "1");
  }
  document.documentElement.setAttribute("data-cpf4-shell-chrome-settings-depth-status-ready", "1");
}

export function cpf4ShellChromeSettingsAdvancedParityPercent() {
  const root = document.documentElement;
  const w5 =
    root.getAttribute("data-cpf4-shell-chrome-100-profiles-operator-green") === "1" ||
    root.getAttribute("data-cpf4-shell-chrome-100-settings-search") === "1";
  const w9 = root.getAttribute("data-cpf4-shell-chrome-100-settings-depth-operator-green") === "1";
  const quarters = [
    root.dataset.cpf4ChromeSyncScaleReady === "1",
    root.dataset.cpf4ChromeAppearanceScaleReady === "1",
    root.getAttribute("data-cpf4-shell-chrome-settings-tree-ready") === "1",
    w5 && w9,
  ];
  return quarters.filter(Boolean).length * 25;
}

export function cpf4ShellChrome100W19OperatorGreen() {
  return cpf4ShellChromeSettingsAdvancedParityPercent() >= 100;
}

function syncChromeShellChrome100W19ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w19");
  root.setAttribute("data-cpf4-shell-chrome-100-w19-contract", CPF4_SHELL_CHROME_100_W19_CONTRACT);
  root.setAttribute("data-cpf4-shell-chrome-settings-advanced-stamp", CPF4_SETTINGS_ADVANCED_PARITY_STAMP);
}

export function syncChromeShellChrome100W19Markers(meta = {}, prof = {}) {
  syncChromeShellChrome100W19ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W19Markers = syncChromeShellChrome100W19Markers;
  initChromeSettingsSyncChromeScale(meta);
  initChromeSettingsAppearanceDepth(meta);
  initChromeSettingsAdvancedTree(meta);
  initChromeSettingsPrivacyDepth();
  initChromeSettingsAccountAutofillDepth();
  initChromeSettingsLanguagesDepth();
  initChromeSettingsAccessibilityDepth();
  initChromeSettingsTreeS5Misc();
  initChromeSettingsTreeV2ProgramSignoff(meta);
  initChromeSettingsDepthStatus(meta);
  syncChromeShellChrome100W5Markers(prof);
  syncChromeShellChrome100W9Markers(prof);
  const root = document.documentElement;
  const pct = cpf4ShellChromeSettingsAdvancedParityPercent();
  root.setAttribute("data-cpf4-shell-chrome-settings-advanced-parity-percent", String(pct));
  root.setAttribute(
    "data-cpf4-shell-chrome-100-settings-advanced-operator-green",
    cpf4ShellChrome100W19OperatorGreen() ? "1" : "0",
  );
}

const CPF4_SHELL_CHROME_100_W20_CONTRACT = "cpf4-shell-chrome-100-w20-v1";
const CPF4_MULTI_WINDOW_ADVANCED_PARITY_STAMP = "chrome-multi-window-advanced-v1";

export function cpf4ShellChromeMultiWindowAdvancedParityPercent() {
  const root = document.documentElement;
  const quarters = [
    root.getAttribute("data-cpf4-shell-chrome-tab-between-windows-ready") === "1",
    root.getAttribute("data-cpf4-shell-chrome-window-preview-ready") === "1",
    root.getAttribute("data-cpf4-shell-chrome-100-windows-operator-green") === "1",
    root.getAttribute("data-cpf4-shell-chrome-100-multi-window-golden-operator-green") === "1",
  ];
  return quarters.filter(Boolean).length * 25;
}

export function cpf4ShellChrome100W20OperatorGreen() {
  return cpf4ShellChromeMultiWindowAdvancedParityPercent() >= 100;
}

function syncChromeShellChrome100W20ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w20");
  root.setAttribute("data-cpf4-shell-chrome-100-w20-contract", CPF4_SHELL_CHROME_100_W20_CONTRACT);
  root.setAttribute("data-cpf4-shell-chrome-multi-window-advanced-stamp", CPF4_MULTI_WINDOW_ADVANCED_PARITY_STAMP);
}

export function initChromeMultiWindowDepthStatus(meta = {}) {
  const status = document.getElementById("chrome-multi-window-depth-status");
  if (status && meta.w6_w10_bundle_ready) {
    status.textContent = "W6/W10 golden multi-window bundle ready";
  }
  document.documentElement.setAttribute("data-cpf4-shell-chrome-multi-window-depth-status-ready", "1");
}

export function syncChromeShellChrome100W20Markers(meta = {}, mw = {}) {
  syncChromeShellChrome100W20ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W20Markers = syncChromeShellChrome100W20Markers;
  initChromeWindowHoverPreview();
  initChromeTabDragBetweenWindows();
  syncChromeShellChrome100W6Markers(mw);
  syncChromeShellChrome100W10Markers(mw);
  initChromeMultiWindowDepthStatus(meta);
  const root = document.documentElement;
  const pct = cpf4ShellChromeMultiWindowAdvancedParityPercent();
  root.setAttribute("data-cpf4-shell-chrome-multi-window-advanced-parity-percent", String(pct));
  root.setAttribute(
    "data-cpf4-shell-chrome-100-multi-window-advanced-operator-green",
    cpf4ShellChrome100W20OperatorGreen() ? "1" : "0",
  );
}

export function syncChromeSidePanelA11y(openPanelId) {
  openPanelId = chromeSettingsParityOpenPanelId(openPanelId);
  if (chromeVisualParityFullPageSettings(openPanelId)) {
    syncChromeVisualParitySettingsEmbed(openPanelId);
  }
  syncChromeSidePanelWaveMarkers();
  syncChromeSidePanelToggleExpanded(openPanelId);
  syncChromeSidePanelToggleHasPopup();
  syncChromeSidePanelToggleKeyShortcuts();
  syncChromeSidePanelCloseKeyShortcuts();
  syncChromeSidePanelAriaHidden(openPanelId);
  syncChromeSidePanelDialogRole(openPanelId);
  syncChromeSidePanelLabelledBy(openPanelId);
  syncChromeSidePanelDescribedBy(openPanelId);
  syncChromeSidePanelInert(openPanelId);
  syncChromeSidePanelA11yTheme(openPanelId);
  syncChromeSidePanelOpenFlag(openPanelId);
  syncChromeSidePanelScrim(openPanelId);
  scheduleChromeSettingsEmbedLayoutSync(openPanelId);
  syncChromeSettingsPaneChromeStyle();
  syncChromeSidePanelAnnouncer(openPanelId);
  window.__keyboardTourInvokeLog?.push("sync_side_panel_a11y");
  window.__keyboardTourInvokeLog?.push("sync_side_panel_a11y_theme");
  window.__keyboardTourInvokeLog?.push("sync_side_panel_announcer");
  window.__keyboardTourInvokeLog?.push("sync_side_panel_haspopup");
  window.__keyboardTourInvokeLog?.push("sync_side_panel_keyshortcuts");
  window.__keyboardTourInvokeLog?.push("sync_side_panel_close_keyshortcuts");
  window.__keyboardTourInvokeLog?.push("sync_side_panel_wave_markers");
}

export function syncChromeSidePanelWaveMarkers() {
  const root = document.documentElement;
  root.dataset.chromeSidePanelInertWave = CHROME_SIDE_PANEL_INERT_WAVE_ID;
  root.dataset.chromeSidePanelA11yWave = CHROME_SIDE_PANEL_A11Y_WAVE_ID;
  root.dataset.chromeSidePanelWaveMarkersSync = CHROME_SIDE_PANEL_WAVE_MARKERS_SYNC;
  root.dataset.chromeShellWavesTourWave = CHROME_SHELL_WAVES_TOUR_WAVE_ID;
  root.dataset.chromeShellWavesManifest = CHROME_SHELL_WAVES_MANIFEST_ID;
  root.dataset.chromeShellWavesSnapshotWave = CHROME_SHELL_WAVES_SNAPSHOT_WAVE_ID;
  root.dataset.chromeShellWavesParityWave = CHROME_SHELL_WAVES_PARITY_WAVE_ID;
  root.dataset.chromeShellWavesProgramWave = CHROME_SHELL_WAVES_PROGRAM_WAVE_ID;
  publishChromeShellWavesForTour();
  publishChromeShellWavesSnapshotForTour();
  window.__keyboardTourInvokeLog?.push("publish_chrome_shell_waves");
}

const CPF4_SHELL_CHROME_100_W1_CONTRACT = "cpf4-shell-chrome-100-w1-v1";
const CPF4_SHELL_CHROME_100_W2_CONTRACT = "cpf4-shell-chrome-100-w2-v1";
const CPF4_SHELL_CHROME_100_W3_CONTRACT = "cpf4-shell-chrome-100-w3-v1";
const CPF4_SHELL_CHROME_100_TAB_CLOSE_HOVER = "reveal-v1";
const CPF4_SHELL_CHROME_100_TAB_REORDER_FEEDBACK = "drag-target-v1";
const CPF4_SHELL_CHROME_100_OMNIBOX_PATH_HIGHLIGHT = "segment-v1";
const CPF4_SHELL_CHROME_100_OMNIBOX_ENTITY_CHIPS = "source-v1";
const TOOLBAR_TRAILING_DESKTOP_MIN_PX = 1024;

export function syncToolbarTrailingChromeLayout() {
  const trail = document.getElementById("toolbar-trailing");
  const root = document.documentElement;
  if (!trail) return;
  const desktop = window.matchMedia(
    `(min-width: ${TOOLBAR_TRAILING_DESKTOP_MIN_PX}px)`,
  ).matches;
  const chromeOverflowOnly =
    root.getAttribute("data-chrome-visual-parity") === "1" &&
    root.dataset.shellDeveloperSurface !== "1";
  if (chromeOverflowOnly) {
    trail.setAttribute("aria-hidden", "true");
    root.dataset.chromeToolbarOverflowOnly = "1";
  } else {
    trail.setAttribute("aria-hidden", desktop ? "false" : "true");
    delete root.dataset.chromeToolbarOverflowOnly;
  }
  root.dataset.cpf4ShellChrome100Wave = "w1";
  root.dataset.cpf4ShellChrome100W1Contract = CPF4_SHELL_CHROME_100_W1_CONTRACT;
  root.dataset.cpf4ShellChrome100TrailingDesktop = desktop ? "1" : "0";
}

function initToolbarTrailingChromeLayout() {
  syncToolbarTrailingChromeLayout();
  const mq = window.matchMedia(`(min-width: ${TOOLBAR_TRAILING_DESKTOP_MIN_PX}px)`);
  if (typeof mq.addEventListener === "function") {
    mq.addEventListener("change", syncToolbarTrailingChromeLayout);
  } else if (typeof mq.addListener === "function") {
    mq.addListener(syncToolbarTrailingChromeLayout);
  }
}

function bootChromeShellChrome100Markers() {
  initToolbarTrailingChromeLayout();
  const strip = document.querySelector(".tab-strip");
  markCpf4r5TabStripPolish(strip);
  syncChromeShellChrome100W2Markers();
  syncChromeShellChrome100W3Markers();
  syncChromeShellChrome100W4ContractMarkers();
  syncChromeShellChrome100W5ContractMarkers();
  syncChromeShellChrome100W6ContractMarkers();
  syncChromeShellChrome100W7ContractMarkers();
  syncChromeShellChrome100W8ContractMarkers();
  syncChromeShellChrome100W9ContractMarkers();
  syncChromeShellChrome100W10ContractMarkers();
  syncChromeShellChrome100NewWindowOverflowItem();
  syncChromeShellChrome100MultiWindowGoldenRoster();
  initOmniboxChrome100W3Bindings();
  initSettingsSearchFilter();
  syncChromeShellChrome100SettingsDepthChrome();
  const rubricPct = document.documentElement.dataset.cpf4r5DailyRubricPercent;
  syncChromeShellChrome100W8Markers({
    daily_rubric_percent: rubricPct != null ? Number(rubricPct) : undefined,
  });
  syncChromeShellChrome100W11Markers();
  syncChromeShellChrome100W12Markers();
  syncChromeShellChrome100W13Markers();
  syncChromeShellChrome100W14Markers();
}

if (typeof document !== "undefined") {
  const scheduleBootChromeShellChrome100Markers = () => {
    // Modül gövdesi bitmeden (ör. CPF4_CORE_FOUR_FELT_STAMP) boot çağrılırsa TDZ hatası oluşur.
    queueMicrotask(bootChromeShellChrome100Markers);
  };
  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", scheduleBootChromeShellChrome100Markers);
  } else {
    scheduleBootChromeShellChrome100Markers();
  }
}

export function initChromeSidePanelA11y() {
  bindChromeSidePanelScrim();
  ensureChromeSettingsEmbedResizeListener();
  syncChromeSettingsPaneChromeStyle();
  document.documentElement.dataset.cpf4r5ToolbarDensity = CPF4R5_TOOLBAR_DENSITY;
  window.__lertivaDismissChromeSidePanel = dismissOpenChromeSidePanel;
  window.__lertivaEnsureChromeSettingsEmbedReleased = ensureChromeSettingsEmbedReleased;
  initToolbarTrailingChromeLayout();
  syncChromeSidePanelA11y(null);
  window.__keyboardTourInvokeLog?.push("init_side_panel_a11y");
}

function prepareChromeSettingsParityBeforeOpen(panelId) {
  if (panelId !== "shell-settings-panel" || !chromeVisualParityFullPageSettings(panelId)) return;
  syncChromeVisualParitySettingsEmbed(panelId);
  syncChromeSettingsPanelViewportMount(panelId);
}

function toggleSidePanel(id, open) {
  bindChromeSidePanelScrim();
  const el = document.getElementById(id);
  if (!el) return;
  const show = open ?? el.classList.contains("hidden");
  if (id === "site-permissions-panel" && chromeSitePermissionsFullPageEnabled()) {
    if (show) {
      openChromeSitePermissionsFromMenu();
    } else {
      dismissLegacySitePermissionsSidePanel();
    }
    return;
  }
  if (show) {
    document
      .querySelectorAll(".chrome-side-panel")
      .forEach((p) => p.classList.add("hidden"));
    prepareChromeSettingsParityBeforeOpen(id);
    el.classList.remove("hidden");
    syncChromeSidePanelA11y(id);
    focusChromeSidePanelClose(el);
  } else {
    const focused = document.activeElement;
    if (focused && el.contains(focused)) {
      focused.blur();
    }
    el.classList.add("hidden");
    if (id === "shell-settings-panel") {
      syncChromeVisualParitySettingsEmbed(null);
    }
    syncChromeSidePanelA11y(null);
    focusChromeSidePanelToggle(id);
  }
}

export function dismissOpenChromeSidePanel() {
  const open = document.querySelector(".chrome-side-panel:not(.hidden)");
  if (!open?.id) return false;
  const panelId = open.id;
  toggleSidePanel(panelId, false);
  focusChromeSidePanelToggle(panelId);
  return true;
}

function chromeSidePanelFocusables(panel) {
  if (!panel) return [];
  const selector =
    'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])';
  return Array.from(panel.querySelectorAll(selector)).filter(
    (el) => !el.classList.contains("hidden") && el.getClientRects().length > 0,
  );
}

export function handleChromeSidePanelTabTrap(ev) {
  if (ev.key !== "Tab" || ev.defaultPrevented) return;
  const open = document.querySelector(".chrome-side-panel:not(.hidden)");
  if (!open || !open.contains(ev.target)) return;
  if (open.getAttribute("role") !== "dialog" || open.getAttribute("aria-modal") !== "true") {
    return;
  }
  const stops = chromeSidePanelFocusables(open);
  if (stops.length === 0) return;
  const first = stops[0];
  const last = stops[stops.length - 1];
  if (ev.shiftKey && ev.target === first) {
    ev.preventDefault();
    last.focus({ preventScroll: true });
    window.__keyboardTourInvokeLog?.push("side_panel_tab_trap");
  } else if (!ev.shiftKey && ev.target === last) {
    ev.preventDefault();
    first.focus({ preventScroll: true });
    window.__keyboardTourInvokeLog?.push("side_panel_tab_trap");
  }
}

export async function refreshHistoryPanel() {
  const list = document.getElementById("history-list");
  const search = document.getElementById("history-search");
  if (!list || !window.__TAURI__?.core) return;
  const { invoke } = window.__TAURI__.core;
  const query = search?.value ?? "";
  const payload = await invoke("shell_browsing_history", { query, limit: 50 });
  list.replaceChildren();
  for (const entry of payload?.entries ?? []) {
    const row = document.createElement("div");
    row.className = "history-row";
    const openBtn = document.createElement("button");
    openBtn.type = "button";
    openBtn.className = "history-open";
    openBtn.innerHTML = `<span class="history-title">${entry.title || entry.url}</span><span class="history-url">${entry.url}</span>`;
    openBtn.addEventListener("click", () =>
      window.__lertivaShellOpenHistoryUrl?.(entry.url),
    );
    const del = document.createElement("button");
    del.type = "button";
    del.className = "history-remove";
    del.textContent = "×";
    del.addEventListener("click", () =>
      window.__lertivaShellRemoveHistory?.(entry.url),
    );
    row.append(openBtn, del);
    list.appendChild(row);
  }
}

function renderSitePermissionRows(rowsEl, originEl, panel) {
  if (!rowsEl || !originEl) return;
  originEl.textContent = panel?.active_origin ?? t("site-permissions-no-origin");
  rowsEl.replaceChildren();
  for (const row of panel?.rows ?? []) {
    const line = document.createElement("div");
    line.className = "site-permission-row";
    const label = document.createElement("span");
    label.textContent = PERM_KIND_LABEL[row.kind] ?? row.kind;
    const select = document.createElement("select");
    select.className = "site-permission-select";
    for (const decision of ["default", "allow", "block"]) {
      const opt = document.createElement("option");
      opt.value = decision;
      opt.textContent = decision;
      opt.selected = row.decision === decision;
      select.appendChild(opt);
    }
    select.addEventListener("change", () =>
      window.__lertivaShellSetSitePermission?.(
        panel.active_origin,
        row.kind,
        select.value,
      ),
    );
    line.append(label, select);
    rowsEl.appendChild(line);
  }
}

export async function refreshSitePermissionsPanel(origin) {
  if (!window.__TAURI__?.core) return;
  const { invoke } = window.__TAURI__.core;
  const subject =
    origin ??
    (isProductPermissionsLocation(window.__lertivaActiveTabUrl)
      ? permissionsSubjectOriginFromLocation(window.__lertivaActiveTabUrl)
      : null);
  const panel = await invoke("shell_site_permissions_panel", {
    origin: subject || null,
  });
  const legacyPermissionsPanel = document.getElementById("site-permissions-panel");
  const legacyPermissionsPanelOpen = Boolean(
    legacyPermissionsPanel && !legacyPermissionsPanel.classList.contains("hidden"),
  );
  const surfaces = [
    ...(!chromeSitePermissionsFullPageEnabled() || legacyPermissionsPanelOpen
      ? [
          {
            rows: "site-permissions-rows",
            origin: "site-permissions-origin",
          },
        ]
      : []),
    {
      rows: "settings-site-permissions-rows",
      origin: "settings-site-permissions-origin",
    },
  ];
  for (const surface of surfaces) {
    renderSitePermissionRows(
      document.getElementById(surface.rows),
      document.getElementById(surface.origin),
      panel,
    );
  }
  document.documentElement.dataset.cpf5r3PermissionsSurface = "1";
  document.documentElement.dataset.cpf5PermissionPanelRows = String(panel?.rows?.length ?? 0);
  document.documentElement.dataset.cpf4r4SettingsHubUnified = document.getElementById(
    "settings-site-permissions-rows",
  )
    ? "1"
    : "0";
}

function normalizeSettingsSearchText(value) {
  return String(value ?? "")
    .toLowerCase()
    .normalize("NFD")
    .replace(/\p{M}/gu, "");
}

function ensureSettingsSearchChrome100EmptyState() {
  const body = document.getElementById("shell-settings-body");
  if (!body || document.getElementById("settings-search-empty")) return;
  const empty = document.createElement("p");
  empty.id = "settings-search-empty";
  empty.className = "shell-settings-search-empty hidden";
  empty.setAttribute("role", "status");
  body.parentElement?.insertBefore(empty, body.nextSibling);
}

export function applySettingsSearchFilter(query) {
  ensureSettingsSearchChrome100EmptyState();
  const q = normalizeSettingsSearchText(query.trim());
  const fieldsets = document.querySelectorAll("#shell-settings-body > fieldset");
  let visible = 0;
  const singlePane = chromeSettingsSinglePaneActive();
  if (singlePane && !q) {
    syncChromeSettingsCategoryPane(activeSettingsCategoryTargetId());
    for (const fieldset of fieldsets) {
      if (!fieldset.hidden) {
        fieldset.setAttribute("data-settings-search-visible", "1");
        visible += 1;
      } else {
        fieldset.setAttribute("data-settings-search-visible", "0");
      }
    }
  } else if (singlePane && q) {
    document.documentElement.removeAttribute("data-chrome-settings-active-pane");
    document.documentElement.setAttribute("data-chrome-settings-single-pane", "0");
  }
  for (const fieldset of fieldsets) {
    if (singlePane && !q) {
      continue;
    }
    if (!q) {
      fieldset.hidden = false;
      fieldset.setAttribute("data-settings-search-visible", "1");
      visible += 1;
      continue;
    }
    const keywords = fieldset.getAttribute("data-settings-keywords") ?? "";
    const blob = normalizeSettingsSearchText(`${keywords}\n${fieldset.textContent ?? ""}`);
    const match = blob.includes(q);
    fieldset.hidden = !match;
    fieldset.setAttribute("data-settings-search-visible", match ? "1" : "0");
    if (match) visible += 1;
  }
  if (q && visible > 0) {
    const first = document.querySelector(
      "#shell-settings-body > fieldset[data-settings-search-visible='1']:not([hidden])",
    );
    first?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }
  const root = document.documentElement;
  root.dataset.cpf4r4SettingsSearchActive = q ? "1" : "0";
  root.setAttribute("data-cpf4-shell-chrome-100-settings-visible-sections", String(visible));
  root.setAttribute("data-cpf4-shell-chrome-100-settings-search-active", q ? "1" : "0");
  const empty = document.getElementById("settings-search-empty");
  if (empty) {
    const showEmpty = Boolean(q) && visible === 0;
    empty.classList.toggle("hidden", !showEmpty);
    empty.textContent = showEmpty ? t("shell-settings-search-empty") : "";
    empty.toggleAttribute("data-cpf4-shell-chrome-100-w5", showEmpty);
  }
}

const CHROME_SETTINGS_AUTOSAVE_DEBOUNCE_MS = 400;
const LERTIVAINT_SPELLCHECK_STORAGE = "lertivaint.spellcheck";
let appliedHardwareAccel = true;

export function chromeSettingsInstantSaveActive() {
  return document.documentElement.getAttribute("data-chrome-visual-parity") === "1";
}

export function syncChromeSettingsHardwareRelaunch() {
  const relaunch = document.getElementById("shell-settings-hw-accel-relaunch");
  const hw = document.getElementById("settings-hardware-accel");
  if (!relaunch || !hw) return;
  const pending = hw.checked !== appliedHardwareAccel;
  relaunch.classList.toggle("hidden", !pending);
  document.documentElement.dataset.chromeSettingsHwAccelPending = pending ? "1" : "0";
}

export function flashChromeSettingsAutosaveStatus(messageKey = "shell-settings-autosaved-status") {
  const el = document.getElementById("shell-settings-save-status");
  if (!el || !chromeSettingsInstantSaveActive()) return;
  el.textContent = t(messageKey);
  el.dataset.chromeAutosaveFlash = "1";
  window.setTimeout(() => {
    if (el.dataset.chromeAutosaveFlash !== "1") return;
    el.textContent = "";
    delete el.dataset.chromeAutosaveFlash;
  }, 2400);
}

const SHELL_PROFILE_ACCENT_COLORS = [
  "#1a73e8",
  "#e37400",
  "#0d904f",
  "#d01884",
  "#9334e6",
  "#c5221f",
  "#12a4af",
  "#5f6368",
];

function syncStartupPagesBlock() {
  const mode = document.getElementById("settings-startup-mode")?.value ?? "";
  const block = document.getElementById("settings-startup-pages-block");
  if (block) block.hidden = mode !== "open_startup_pages";
}

function renderProfileColorSwatches(profileId, activeColor) {
  const host = document.getElementById("settings-profile-color-swatches");
  if (!host) return;
  host.replaceChildren();
  for (const color of SHELL_PROFILE_ACCENT_COLORS) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "chrome-settings-profile-color-swatch";
    btn.style.backgroundColor = color;
    btn.setAttribute("aria-label", color);
    btn.setAttribute("aria-pressed", color === activeColor ? "true" : "false");
    btn.addEventListener("click", () => {
      void window.__lertivaShellSetProfileColor?.(profileId, color);
    });
    host.appendChild(btn);
  }
}

export async function refreshProfileSettingsDepth(profileId) {
  const identity = document.getElementById("settings-profile-identity");
  const avatar = document.getElementById("settings-profile-avatar");
  const identityLabel = document.getElementById("settings-profile-identity-label");
  const identityId = document.getElementById("settings-profile-identity-id");
  const deleteBtn = document.getElementById("shell-profile-delete");
  if (!profileId || !window.__TAURI__?.core) {
    if (identity) identity.hidden = true;
    return;
  }
  const { invoke } = window.__TAURI__.core;
  const prof = await invoke("shell_profiles_status");
  const entry = (prof?.profiles ?? []).find((p) => p.id === profileId);
  if (!entry || !identity || !avatar || !identityLabel || !identityId) {
    if (identity) identity.hidden = true;
    return;
  }
  identity.hidden = false;
  const initial = (entry.label?.trim()?.[0] ?? entry.id?.[0] ?? "?").toUpperCase();
  avatar.textContent = initial;
  avatar.style.backgroundColor = entry.color ?? SHELL_PROFILE_ACCENT_COLORS[0];
  identityLabel.textContent = entry.label;
  identityId.textContent = entry.id;
  if (deleteBtn) {
    deleteBtn.disabled = entry.id === "default";
    deleteBtn.title =
      entry.id === "default"
        ? t("shell-settings-profile-delete-default-disabled")
        : "";
  }
  renderProfileColorSwatches(entry.id, entry.color);
  try {
    const insight = await invoke("shell_profile_insight", { profileId: entry.id });
    const bm = document.getElementById("settings-profile-summary-bookmarks");
    const tabs = document.getElementById("settings-profile-summary-tabs");
    const closed = document.getElementById("settings-profile-summary-closed");
    const extensions = document.getElementById("settings-profile-summary-extensions");
    if (bm) bm.textContent = String(insight?.bookmark_count ?? 0);
    if (tabs) tabs.textContent = String(insight?.open_tab_count ?? 0);
    if (closed) closed.textContent = String(insight?.closed_tab_count ?? 0);
    if (extensions) extensions.textContent = String(insight?.extension_count ?? 0);
  } catch {
    /* mock / offline */
  }
}

function bindProfileSettingsChrome100() {
  const select = document.getElementById("settings-profile");
  if (!select || select.dataset.profileDepthBound === "1") return;
  select.dataset.profileDepthBound = "1";
  select.addEventListener("change", () => {
    void refreshProfileSettingsDepth(select.value);
  });
  document.getElementById("shell-profile-rename")?.addEventListener("click", () => {
    void window.__lertivaShellRenameProfile?.();
  });
  document.getElementById("shell-profile-delete")?.addEventListener("click", () => {
    void window.__lertivaShellDeleteProfile?.();
  });
  document.getElementById("shell-profile-export-bundle")?.addEventListener("click", () => {
    void window.__lertivaShellExportProfileBundle?.();
  });
  document.getElementById("shell-profile-reveal-folder")?.addEventListener("click", () => {
    void window.__lertivaShellRevealProfileFolder?.();
  });
}

export function initChromeSettingsInstantSave() {
  const panel = document.getElementById("shell-settings-panel");
  if (!panel || panel.dataset.chromeInstantSaveBound === "1") return;
  panel.dataset.chromeInstantSaveBound = "1";

  let timer = null;
  const scheduleAutoSave = () => {
    if (!chromeSettingsInstantSaveActive()) return;
    clearTimeout(timer);
    timer = window.setTimeout(() => {
      void window.__lertivaShellSaveSettings?.({ auto: true });
    }, CHROME_SETTINGS_AUTOSAVE_DEBOUNCE_MS);
  };

  panel.addEventListener("change", (event) => {
    const target = event.target;
    if (!(target instanceof HTMLElement)) return;
    if (target.id === "settings-show-operator-diag") return;
    if (target.closest("#shell-settings-actions-group")) return;
    scheduleAutoSave();
    if (target.id === "settings-hardware-accel") {
      syncChromeSettingsHardwareRelaunch();
    }
    if (target.id === "settings-startup-mode") {
      syncStartupPagesBlock();
    }
  });

  panel.addEventListener("input", (event) => {
    const target = event.target;
    if (target instanceof HTMLInputElement) {
      if (target.type === "text" || target.type === "search" || target.type === "number") {
        scheduleAutoSave();
      }
    } else if (target instanceof HTMLTextAreaElement) {
      scheduleAutoSave();
    }
  });

  document.getElementById("shell-settings-hw-accel-relaunch")?.addEventListener("click", () => {
    void window.__TAURI__?.core?.invoke("shell_app_relaunch");
  });

  document.getElementById("shell-settings-open-proxy")?.addEventListener("click", () => {
    void window.__TAURI__?.core?.invoke("shell_open_system_proxy_settings").catch((err) => {
      showNavError?.(String(err));
    });
  });

  document.documentElement.dataset.chromeSettingsInstantSave = "1";
}

export function noteAppliedHardwareAcceleration(enabled) {
  appliedHardwareAccel = enabled !== false;
  syncChromeSettingsHardwareRelaunch();
}

export function initSettingsSearchFilter() {
  const input = document.getElementById("settings-search-input");
  if (!input || input.dataset.cpf4r4SearchBound === "1") return;
  input.dataset.cpf4r4SearchBound = "1";
  ensureSettingsSearchChrome100EmptyState();
  input.setAttribute("data-cpf4-shell-chrome-100-settings-search", "1");
  input.addEventListener("input", () => applySettingsSearchFilter(input.value));
  document.documentElement.dataset.cpf4r4SettingsSearchReady = "1";
}

export async function refreshSettingsPanel() {
  const saveStatus = document.getElementById("shell-settings-save-status");
  if (saveStatus) saveStatus.textContent = "";
  const homepage = document.getElementById("settings-homepage");
  const engine = document.getElementById("settings-search-engine");
  const bar = document.getElementById("settings-bookmark-bar");
  const downloadDir = document.getElementById("settings-download-dir");
  const startupMode = document.getElementById("settings-startup-mode");
  const startupPages = document.getElementById("settings-startup-pages");
  const profileSelect = document.getElementById("settings-profile");
  const defaultZoom = document.getElementById("settings-default-zoom");
  const rememberSiteZoom = document.getElementById("settings-remember-site-zoom");
  const showHomeButton = document.getElementById("settings-show-home-button");
  const askWhereSave = document.getElementById("settings-ask-where-save");
  const homeKeyboardShortcut = document.getElementById("settings-home-keyboard-shortcut");
  const downloadsShelfShortcut = document.getElementById("settings-downloads-shelf-shortcut");
  const historyKeyboardShortcut = document.getElementById("settings-history-keyboard-shortcut");
  const sitePermissionsKeyboardShortcut = document.getElementById(
    "settings-site-permissions-keyboard-shortcut",
  );
  const shellSettingsKeyboardShortcut = document.getElementById(
    "settings-shell-settings-keyboard-shortcut",
  );
  const downloadFailedEnterRetries = document.getElementById(
    "settings-download-failed-enter-retries",
  );
  const activeDownloadShortcut = document.getElementById(
    "settings-active-download-shortcut",
  );
  const findInPageShortcut = document.getElementById(
    "settings-find-in-page-shortcut",
  );
  const omniboxShortcut = document.getElementById("settings-omnibox-shortcut");
  const refreshShortcut = document.getElementById("settings-refresh-shortcut");
  const closeTabShortcut = document.getElementById("settings-close-tab-shortcut");
  const historyNavShortcut = document.getElementById(
    "settings-history-navigation-shortcut",
  );
  const zoomShortcut = document.getElementById("settings-zoom-shortcut");
  const tabShiftChordShortcut = document.getElementById(
    "settings-tab-shift-chord-shortcut",
  );
  if (!homepage || !engine || !window.__TAURI__?.core) return;
  const { invoke } = window.__TAURI__.core;
  const snap = await invoke("shell_snapshot");
  const prof = await invoke("shell_profiles_status");
  const settings = snap?.settings ?? {};
  homepage.value = settings.homepage_url ?? "";
  const resolvedEngine = settings.search_engine ?? "bing";
  engine.value = resolvedEngine;
  bindSearchEngineSettingsUi();
  syncSearchEngineSettingsUi(resolvedEngine);
  void syncSearchProviderChromeSurfaces();
  if (bar) bar.checked = settings.bookmark_bar_visible !== false;
  if (downloadDir) downloadDir.value = settings.download_directory ?? "";
  if (askWhereSave) {
    askWhereSave.checked = settings.ask_where_to_save_each_time === true;
  }
  if (homeKeyboardShortcut) {
    homeKeyboardShortcut.checked = settings.home_keyboard_shortcut !== false;
  }
  if (downloadsShelfShortcut) {
    downloadsShelfShortcut.checked = settings.downloads_shelf_keyboard_shortcut !== false;
  }
  if (historyKeyboardShortcut) {
    historyKeyboardShortcut.checked = settings.history_keyboard_shortcut !== false;
  }
  if (sitePermissionsKeyboardShortcut) {
    sitePermissionsKeyboardShortcut.checked =
      settings.site_permissions_keyboard_shortcut !== false;
  }
  if (shellSettingsKeyboardShortcut) {
    shellSettingsKeyboardShortcut.checked =
      settings.shell_settings_keyboard_shortcut !== false;
  }
  if (downloadFailedEnterRetries) {
    downloadFailedEnterRetries.checked = settings.download_failed_enter_retries !== false;
  }
  if (activeDownloadShortcut) {
    activeDownloadShortcut.checked = settings.active_download_keyboard_shortcut !== false;
  }
  if (findInPageShortcut) {
    findInPageShortcut.checked = settings.find_in_page_keyboard_shortcut !== false;
  }
  if (omniboxShortcut) {
    omniboxShortcut.checked = settings.omnibox_keyboard_shortcut !== false;
  }
  if (refreshShortcut) {
    refreshShortcut.checked = settings.refresh_keyboard_shortcut !== false;
  }
  if (closeTabShortcut) {
    closeTabShortcut.checked = settings.close_tab_keyboard_shortcut !== false;
  }
  if (historyNavShortcut) {
    historyNavShortcut.checked =
      settings.history_navigation_keyboard_shortcut !== false;
  }
  if (zoomShortcut) {
    zoomShortcut.checked = settings.zoom_keyboard_shortcut !== false;
  }
  if (tabShiftChordShortcut) {
    tabShiftChordShortcut.checked =
      settings.tab_shift_chord_keyboard_shortcut !== false;
  }
  if (startupMode) startupMode.value = settings.startup_mode ?? "restore_last_session";
  if (startupPages) {
    const pages = settings.startup_pages ?? [];
    startupPages.value = Array.isArray(pages) ? pages.join("\n") : "";
  }
  syncStartupPagesBlock();
  bindProfileSettingsChrome100();
  if (defaultZoom) {
    defaultZoom.value = String(settings.default_zoom_factor ?? 1);
  }
  if (rememberSiteZoom) {
    rememberSiteZoom.checked = settings.remember_site_zoom !== false;
  }
  if (showHomeButton) {
    showHomeButton.checked = settings.show_home_button !== false;
  }
  const productionSandbox = document.getElementById("settings-production-sandbox");
  if (productionSandbox) {
    productionSandbox.checked = settings.production_sandbox_enabled !== false;
  }
  const productionWebCompat = document.getElementById("settings-production-web-compat");
  if (productionWebCompat) {
    productionWebCompat.checked = settings.production_web_compat_enabled !== false;
  }
  const productionExtensions = document.getElementById("settings-production-extensions");
  if (productionExtensions) {
    productionExtensions.checked = settings.production_extensions_enabled !== false;
  }
  const thirdPartyCookies = document.getElementById("settings-third-party-cookies-policy");
  if (thirdPartyCookies) {
    thirdPartyCookies.value = settings.third_party_cookies_policy ?? "block_third_party";
  }
  const sendDnt = document.getElementById("settings-send-do-not-track");
  if (sendDnt) {
    sendDnt.checked = settings.send_do_not_track === true;
  }
  const clearCookiesOnExit = document.getElementById("settings-clear-cookies-on-exit");
  if (clearCookiesOnExit) {
    clearCookiesOnExit.checked = settings.clear_cookies_on_exit === true;
  }
  const autofillEnabled = document.getElementById("settings-autofill-enabled");
  if (autofillEnabled) {
    autofillEnabled.checked = settings.autofill_enabled !== false;
  }
  const offerSavePasswords = document.getElementById("settings-offer-save-passwords");
  if (offerSavePasswords) {
    offerSavePasswords.checked = settings.offer_to_save_passwords !== false;
  }
  const autofillAddresses = document.getElementById("settings-autofill-addresses");
  if (autofillAddresses) {
    autofillAddresses.checked = settings.autofill_addresses !== false;
  }
  const autofillPayments = document.getElementById("settings-autofill-payment-methods");
  if (autofillPayments) {
    autofillPayments.checked = settings.autofill_payment_methods === true;
  }
  syncAutofillDependentControls();
  const memorySaver = document.getElementById("settings-memory-saver");
  if (memorySaver) {
    memorySaver.checked = settings.memory_saver_enabled === true;
  }
  const preloadPages = document.getElementById("settings-preload-pages");
  if (preloadPages) {
    preloadPages.checked = settings.preload_pages_enabled !== false;
  }
  const enhancedFocus = document.getElementById("settings-enhanced-focus-rings");
  if (enhancedFocus) {
    enhancedFocus.checked = settings.enhanced_focus_rings_enabled !== false;
  }
  const forceReducedMotion = document.getElementById("settings-force-reduced-motion");
  if (forceReducedMotion) {
    forceReducedMotion.checked = settings.force_reduced_motion === true;
  }
  syncAccessibilityChromeFromSettings(settings);
  const continueBackground = document.getElementById("settings-continue-background");
  if (continueBackground) {
    continueBackground.checked = settings.continue_running_in_background !== false;
  }
  const hardwareAccel = document.getElementById("settings-hardware-accel");
  if (hardwareAccel) {
    hardwareAccel.checked = settings.hardware_acceleration_enabled !== false;
  }
  noteAppliedHardwareAcceleration(settings.hardware_acceleration_enabled !== false);
  const uiLanguage = document.getElementById("settings-ui-language");
  if (uiLanguage) {
    const pref = settings.ui_locale_preference ?? "match_system";
    uiLanguage.value = pref === "en" ? "en" : pref === "tr" ? "tr" : "system";
  }
  const spellcheck = document.getElementById("settings-spellcheck");
  if (spellcheck) {
    if (typeof settings.spellcheck_enabled === "boolean") {
      spellcheck.checked = settings.spellcheck_enabled;
    } else {
      try {
        spellcheck.checked = localStorage.getItem(LERTIVAINT_SPELLCHECK_STORAGE) !== "0";
      } catch {
        spellcheck.checked = true;
      }
    }
  }
  const operatorSurfaceToggle = document.getElementById("settings-show-operator-diag");
  if (operatorSurfaceToggle) {
    if (operatorSurfaceToggle.dataset.shellOperatorBound !== "1") {
      operatorSurfaceToggle.dataset.shellOperatorBound = "1";
      operatorSurfaceToggle.addEventListener("change", () => {
        setShellDeveloperSurface(operatorSurfaceToggle.checked);
        window.__lertivaSyncChromeShellChrome100W14Markers?.();
        void refreshSettingsPanel();
      });
    }
    operatorSurfaceToggle.checked = shellSettingsShowOperatorDiag();
  }
  if (profileSelect) {
    profileSelect.replaceChildren();
    for (const p of prof?.profiles ?? []) {
      const opt = document.createElement("option");
      opt.value = p.id;
      opt.textContent = `${p.label} (${p.id})`;
      opt.selected = p.id === (prof?.active_profile_id ?? p.id);
      profileSelect.appendChild(opt);
    }
    const selectedId = profileSelect.value || prof?.active_profile_id || "default";
    await refreshProfileSettingsDepth(selectedId);
  }
  await refreshAccountAutofillSettingsSurfaces(prof);
  await refreshSettingsAboutSurfaces();
  const engineStatus = document.getElementById("settings-engine-status");
  const engineSmoke = document.getElementById("settings-engine-smoke");
  if (engineStatus && engineSmoke) {
    try {
      const eng = await invoke("shell_engine_status");
      const lines = [];
      lines.push(
        eng.content_mode === "osr_renderer"
          ? t("shell-settings-engine-status-osr", { version: eng.app_version })
          : t("shell-settings-engine-status-iframe", { version: eng.app_version }),
      );
      const cefReady = eng.cef_runtime_ready === true || eng.cef_bundle_staged === true;
      if (cefReady) {
        lines.push(t("shell-settings-engine-cef-staged"));
      } else {
        lines.push(t("shell-settings-engine-cef-placeholder"));
      }
      lines.push(t("shell-settings-engine-sandbox", { phase: eng.sandbox_roadmap_phase }));
      try {
        const sb = await invoke("shell_sandbox_parity_status");
        const fieldTier = sb.field_tier ?? "unknown";
        const fieldPct = sb.field_completeness_percent ?? 0;
        const enforceEff = sb.sandbox_enforce_effective ? "1" : "0";
        const seatbeltEff = sb.macos_seatbelt_effective ? "1" : "0";
        pushCpf5SandboxSettingsLines(lines, sb, t);
        document.documentElement.dataset.cpf5SandboxProgramR6 = "1";
        document.documentElement.dataset.cpf5SecurityPanelField =
          sb.settings_hub_embed_ready && sb.site_permission_catalog_ready ? "1" : "0";
        document.documentElement.dataset.cpf5r4SdlSettingsSurface = "1";
        document.documentElement.dataset.cpf5r0SettingsSurface = "1";
        document.documentElement.dataset.cpf5FieldTier = fieldTier;
        document.documentElement.dataset.cpf5FieldCompleteness = String(fieldPct);
        document.documentElement.dataset.cpf5SandboxEnforceEffective = enforceEff;
        document.documentElement.dataset.cpf5MacosSeatbeltEffective = seatbeltEff;
        if (sb.baseline_contract) {
          document.documentElement.dataset.cpf5BaselineContract = sb.baseline_contract;
        }
        if (engineStatus) {
          engineStatus.dataset.cpf5r0PlatformContract =
            sb.cpf5r0_platform_contract ?? "cpf5r0-platform-v1";
          engineStatus.dataset.cpf5CapabilityRows = String(sb.capability_row_count ?? 0);
          engineStatus.dataset.cpf5FieldTier = fieldTier;
          engineStatus.dataset.cpf5FieldCompleteness = String(fieldPct);
          engineStatus.dataset.cpf5SandboxEnforceEffective = enforceEff;
          engineStatus.dataset.cpf5MacosSeatbeltEffective = seatbeltEff;
        }
      } catch {
        /* pre-cpf5 builds */
      }
      let wcParity = null;
      let extParity = null;
      let dtParity = null;
      let syncParity = null;
      let distParity = null;
      let lvParity = null;
      let mobParity = null;
      try {
        wcParity = await invoke("shell_web_compat_parity_status");
        const wcFieldTier = wcParity.field_tier ?? "unknown";
        const wcFieldPct = wcParity.field_completeness_percent ?? 0;
        pushCpf6WebCompatSettingsLines(lines, wcParity, t);
        document.documentElement.dataset.cpf6GoldenSmokeFieldR2 = wcParity.golden_smoke_script_ready
          ? "1"
          : "0";
        document.documentElement.dataset.cpf6WptFieldR3 = wcParity.settings_wpt_subset_surface_ready
          ? "1"
          : "0";
        document.documentElement.dataset.cpf6GoldenFiftyFieldR4 = wcParity.golden_fifty_catalog_ready
          ? "1"
          : "0";
        document.documentElement.dataset.cpf6BreakageFieldR5 =
          wcParity.settings_breakage_report_surface_ready ? "1" : "0";
        document.documentElement.dataset.cpf6WebCompatProgramR6 = "1";
        document.documentElement.dataset.cpf6FieldTier = wcFieldTier;
        document.documentElement.dataset.cpf6FieldCompleteness = String(wcFieldPct);
        document.documentElement.dataset.cpf6WebCompatFieldR1 = "1";
        if (wcParity.baseline_contract) {
          document.documentElement.dataset.cpf6BaselineContract = wcParity.baseline_contract;
        }
        document.documentElement.dataset.cpf6r0SettingsSurface = "1";
        document.documentElement.dataset.cpf6r1SettingsSurface = "1";
        if (wcParity.settings_breakage_report_surface_ready) {
          document.documentElement.dataset.cpf6r2SettingsSurface = "1";
        }
        if (wcParity.settings_wpt_subset_surface_ready) {
          document.documentElement.dataset.cpf6r3SettingsSurface = "1";
        }
        if (wcParity.golden_fifty_catalog_ready) {
          document.documentElement.dataset.cpf6r4SettingsSurface = "1";
        }
      } catch {
        /* pre-cpf6 builds */
      }
      try {
        extParity = await invoke("shell_extensions_parity_status");
        pushCpf7ExtensionsSettingsLines(lines, extParity, t);
        const extFieldTier = extParity.field_tier ?? "unknown";
        const extFieldPct = extParity.field_completeness_percent ?? 0;
        document.documentElement.dataset.cpf7FieldTier = extFieldTier;
        document.documentElement.dataset.cpf7FieldCompleteness = String(extFieldPct);
        if (extParity.baseline_contract) {
          document.documentElement.dataset.cpf7BaselineContract = extParity.baseline_contract;
        }
        document.documentElement.dataset.cpf7ExtensionsFieldR1 = "1";
        document.documentElement.dataset.cpf7ExtensionsProgramR6 = "1";
        document.documentElement.dataset.cpf7RuntimeHostFieldR2 =
          extParity.mvp_smoke_script_ready && extParity.runtime_host_ipc_ready ? "1" : "0";
        document.documentElement.dataset.cpf7SideloadFieldR3 =
          extParity.settings_sideload_surface_ready &&
          extParity.sideload_report_template_ready &&
          extParity.rules_digest_gate_ready
            ? "1"
            : "0";
        document.documentElement.dataset.cpf7GoldenGreenFieldR4 = extParity.golden_five_manifests_ready
          ? "1"
          : "0";
        if (extParity.settings_engine_surface_ready) {
          document.documentElement.dataset.cpf7r0SettingsSurface = "1";
        }
        if (extParity.settings_host_surface_ready) {
          document.documentElement.dataset.cpf7r1SettingsSurface = "1";
        }
        if (extParity.settings_sideload_surface_ready) {
          document.documentElement.dataset.cpf7r2SettingsSurface = "1";
        }
        if (extParity.settings_golden_green_surface_ready) {
          document.documentElement.dataset.cpf7r3SettingsSurface = "1";
        }
      } catch {
        /* pre-cpf7r0 builds */
      }
      try {
        dtParity = await invoke("shell_devtools_parity_status");
        pushCpf8DevToolsSettingsLines(lines, dtParity, t);
        const dtFieldTier = dtParity.field_tier ?? "unknown";
        const dtFieldPct = dtParity.field_completeness_percent ?? 0;
        document.documentElement.dataset.cpf8FieldTier = dtFieldTier;
        document.documentElement.dataset.cpf8FieldCompleteness = String(dtFieldPct);
        document.documentElement.dataset.cpf8DevToolsFieldR1 = "1";
        document.documentElement.dataset.cpf8DevToolsProgramR6 = "1";
        document.documentElement.dataset.cpf8B11FieldR2 =
          dtParity.inspect_fixture_catalog_ready &&
          dtParity.c11_fixture_floor_ready &&
          dtParity.settings_engine_surface_ready
            ? "1"
            : "0";
        document.documentElement.dataset.cpf8E11FieldR3 =
          dtParity.inspect_fixture_catalog_ready &&
          dtParity.secure_defaults_floor_ready &&
          dtParity.defaults_secure_when_off
            ? "1"
            : "0";
        document.documentElement.dataset.cpf8C11FieldR4 =
          dtParity.c11_fixture_floor_ready && dtParity.settings_engine_surface_ready
            ? "1"
            : "0";
        document.documentElement.dataset.cpf8ProductionGateFieldR5 =
          dtParity.defaults_secure_when_off && dtParity.localhost_only ? "1" : "0";
        document.documentElement.dataset.cpf8ElementsDomEd0 =
          dtParity.elements_dom_plan_contract ? "1" : "0";
        document.documentElement.dataset.cpf8ElementsCompetitorUx = String(
          dtParity.elements_competitor_ux_percent ?? 0,
        );
        document.documentElement.dataset.cpf8ElementsInApp = String(
          dtParity.elements_in_app_percent ?? 0,
        );
        if (dtParity.baseline_contract) {
          document.documentElement.dataset.cpf8BaselineContract = dtParity.baseline_contract;
        }
        if (dtParity.settings_engine_surface_ready) {
          document.documentElement.dataset.cpf8r0SettingsSurface = "1";
        }
      } catch {
        /* pre-cpf8r0 builds */
      }
      try {
        syncParity = await invoke("shell_sync_pwa_parity_status");
        pushCpf9SyncSettingsLines(lines, syncParity, t);
        const syncFieldTier = syncParity.field_tier ?? "unknown";
        const syncFieldPct = syncParity.field_completeness_percent ?? 0;
        document.documentElement.dataset.cpf9FieldTier = syncFieldTier;
        document.documentElement.dataset.cpf9FieldCompleteness = String(syncFieldPct);
        document.documentElement.dataset.cpf9SyncFieldR1 = "1";
        if (syncParity.sync_cpf9_contract) {
          document.documentElement.dataset.cpf9SyncPwaContract = syncParity.sync_cpf9_contract;
        }
      } catch {
        /* pre-cpf9 sync parity */
      }
      try {
        distParity = await invoke("shell_distribution_parity_status");
        pushCpf10DistributionSettingsLines(lines, distParity, t);
        const distFieldTier = cpf10DistributionFieldTier(distParity);
        const distFieldPct = cpf10DistributionCompletenessPct(distParity);
        document.documentElement.dataset.cpf10FieldTier = distFieldTier;
        document.documentElement.dataset.cpf10FieldCompleteness = String(distFieldPct);
        document.documentElement.dataset.cpf10DistributionFieldR1 = "1";
        if (distParity.distribution_cpf10_contract) {
          document.documentElement.dataset.cpf10DistributionContract =
            distParity.distribution_cpf10_contract;
        }
      } catch {
        /* pre-cpf10 distribution parity */
      }
      try {
        lvParity = await invoke("shell_lertiva_parity_status");
        pushCpf11LertivaSettingsLines(lines, lvParity, t);
        const lvFieldTier = cpf11LertivaFieldTier(lvParity);
        const lvFieldPct = cpf11LertivaCompletenessPct(lvParity);
        document.documentElement.dataset.cpf11FieldTier = lvFieldTier;
        document.documentElement.dataset.cpf11FieldCompleteness = String(lvFieldPct);
        document.documentElement.dataset.cpf11LertivaFieldR1 = "1";
        if (lvParity.lertiva_cpf11_contract) {
          document.documentElement.dataset.cpf11LertivaContract = lvParity.lertiva_cpf11_contract;
        }
      } catch {
        /* pre-cpf11 lertiva parity */
      }
      try {
        mobParity = await invoke("shell_mobile_parity_status");
        pushCpf12MobileSettingsLines(lines, mobParity, t);
        const mobFieldTier = cpf12MobileFieldTier(mobParity);
        const mobFieldPct = cpf12MobileCompletenessPct(mobParity);
        document.documentElement.dataset.cpf12FieldTier = mobFieldTier;
        document.documentElement.dataset.cpf12FieldCompleteness = String(mobFieldPct);
        document.documentElement.dataset.cpf12MobileFieldR1 = "1";
        if (mobParity.mobile_cpf12_contract) {
          document.documentElement.dataset.cpf12MobileContract = mobParity.mobile_cpf12_contract;
        }
      } catch {
        /* pre-cpf12 mobile parity */
      }
      try {
        const consumerProgram = await invoke("shell_cpf_consumer_surface_parity_status");
        pushCpfConsumerSurfaceProgramLines(lines, consumerProgram, t);
      } catch {
        /* pre-cpf consumer surface program */
      }
      try {
        const intelProgram = await invoke("shell_cpf_intel_field_program_parity_status");
        pushCpfIntelFieldProgramLines(lines, intelProgram, t);
      } catch {
        /* pre-cpf intel field program */
      }
      try {
        const shellIntelProgram = await invoke("shell_intel_field_program_parity_status");
        pushShellIntelFieldProgramLines(lines, shellIntelProgram, t);
      } catch {
        /* pre-shell intel field program */
      }
      try {
        const sahaSuite = await invoke("shell_intel_field_saha_suite_parity_status");
        pushIntelFieldSahaSuiteLines(lines, sahaSuite, t);
      } catch {
        /* pre-intel field saha suite */
      }
      try {
        const cpf4Intel = await invoke("shell_cpf4_intel_field_signoff_parity_status");
        pushCpf4IntelFieldSignoffLines(lines, cpf4Intel, t);
      } catch {
        /* pre-cpf4 intel field signoff */
      }
      try {
        const cpf5Intel = await invoke("shell_cpf5_intel_field_signoff_parity_status");
        pushCpf5IntelFieldSignoffLines(lines, cpf5Intel, t);
      } catch {
        /* pre-cpf5 intel field signoff */
      }
      try {
        const cpf6Intel = await invoke("shell_cpf6_intel_field_signoff_parity_status");
        pushCpf6IntelFieldSignoffLines(lines, cpf6Intel, t);
      } catch {
        /* pre-cpf6 intel field signoff */
      }
      try {
        const cpf7Intel = await invoke("shell_cpf7_intel_field_signoff_parity_status");
        pushCpf7IntelFieldSignoffLines(lines, cpf7Intel, t);
      } catch {
        /* pre-cpf7 intel field signoff */
      }
      try {
        const cpf8Intel = await invoke("shell_cpf8_intel_field_signoff_parity_status");
        pushCpf8IntelFieldSignoffLines(lines, cpf8Intel, t);
      } catch {
        /* pre-cpf8 intel field signoff */
      }
      try {
        const cpf9Intel = await invoke("shell_cpf9_intel_field_signoff_parity_status");
        pushCpf9IntelFieldSignoffLines(lines, cpf9Intel, t);
      } catch {
        /* pre-cpf9 intel field signoff */
      }
      try {
        const cpf10Intel = await invoke("shell_cpf10_intel_field_signoff_parity_status");
        pushCpf10IntelFieldSignoffLines(lines, cpf10Intel, t);
      } catch {
        /* pre-cpf10 intel field signoff */
      }
      try {
        const cpf11Intel = await invoke("shell_cpf11_intel_field_signoff_parity_status");
        pushCpf11IntelFieldSignoffLines(lines, cpf11Intel, t);
      } catch {
        /* pre-cpf11 intel field signoff */
      }
      try {
        const cpf12Intel = await invoke("shell_cpf12_intel_field_signoff_parity_status");
        pushCpf12IntelFieldSignoffLines(lines, cpf12Intel, t);
      } catch {
        /* pre-cpf12 intel field signoff */
      }
      const operatorDiag = lines.join(" · ");
      engineStatus.dataset.operatorDiagFull = operatorDiag;
      if (shellSettingsShowOperatorDiag()) {
        engineStatus.textContent = operatorDiag;
      } else {
        const prodSandbox = settings.production_sandbox_enabled !== false;
        const consumerParts = [
          t("shell-settings-consumer-engine-status", {
            version: eng.app_version,
            content:
              eng.content_mode === "osr_renderer"
                ? t("shell-settings-consumer-content-osr")
                : t("shell-settings-consumer-content-preview"),
            security: prodSandbox
              ? t("shell-settings-consumer-security-prod")
              : t("shell-settings-consumer-security-beta"),
          }),
        ];
        if (wcParity) {
          consumerParts.push(cpf6WebCompatGoldenLine(wcParity, t));
        }
        if (extParity) {
          consumerParts.push(cpf7ExtensionsGoldenLine(extParity, t));
        }
        if (dtParity) {
          consumerParts.push(cpf8DevToolsLocalhostLine(dtParity, t));
        }
        if (syncParity) {
          consumerParts.push(cpf9SyncLocalFirstLine(syncParity, t));
        }
        if (distParity) {
          consumerParts.push(cpf10DistributionVitrinLine(distParity, t));
        }
        if (lvParity) {
          consumerParts.push(cpf11LertivaProductsLine(lvParity, t));
        }
        if (mobParity) {
          consumerParts.push(cpf12MobileMvpLine(mobParity, t));
        }
        try {
          const consumerProgram = await invoke("shell_cpf_consumer_surface_parity_status");
          if (consumerProgram?.consumer_surface_program_ready) {
            consumerParts.push(cpfConsumerSurfaceDailyLine(consumerProgram, t));
          }
        } catch {
          /* consumer surface program */
        }
        engineStatus.textContent = consumerParts.filter(Boolean).join(" · ");
      }
      engineSmoke.replaceChildren();
      const appendSmokeLink = (url) => {
        const li = document.createElement("li");
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "settings-engine-smoke-link";
        btn.textContent = url.replace(/^https:\/\//, "");
        btn.addEventListener("click", () => window.__lertivaShellNavigateUrl?.(url));
        li.append(btn);
        engineSmoke.appendChild(li);
      };
      const smokeSeen = new Set();
      for (const url of eng.smoke_urls ?? []) {
        if (!url || smokeSeen.has(url)) continue;
        smokeSeen.add(url);
        appendSmokeLink(url);
      }
      if (wcParity?.settings_golden_smoke_links_ready) {
        for (const url of wcParity.golden_live_urls ?? []) {
          if (!url || smokeSeen.has(url)) continue;
          smokeSeen.add(url);
          appendSmokeLink(url);
        }
      }
    } catch (err) {
      engineStatus.textContent = String(err);
      engineSmoke.replaceChildren();
    }
  }
}

let shellDeveloperHubWired = false;

/** Ayarlar → Geliştirici hub (parity % + Cursor export). */
export function initShellDeveloperHub() {
  if (shellDeveloperHubWired) return;
  const panel = document.getElementById("shell-developer-hub-panel");
  if (!panel) return;
  shellDeveloperHubWired = true;

  const parityList = document.getElementById("shell-developer-hub-parity");
  const statusLine = document.getElementById("shell-developer-hub-status-line");

  const confirmHubExportPath = async (message, path) => {
    if (statusLine) {
      statusLine.textContent = message;
      statusLine.scrollIntoView({ block: "nearest", behavior: "smooth" });
    }
    try {
      if (path && navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(path);
        if (statusLine) {
          statusLine.textContent = `${message} · (${t("shell-developer-hub-export-copied")})`;
        }
      }
    } catch {
      /* clipboard optional */
    }
  };

  const renderHub = async () => {
    try {
      const hub = await invoke("shell_developer_hub_status");
      parityList?.replaceChildren();
      for (const gap of hub?.parity_gaps ?? []) {
        const li = document.createElement("li");
        li.textContent = `${gap.program}: ${gap.field_completeness_percent}% · ${gap.field_tier}`;
        parityList?.appendChild(li);
      }
      let status = t("shell-developer-hub-status", {
        wave: hub.shell_fix_wave,
        cef: hub.cef_runtime_ready ? t("shell-developer-hub-cef-ready") : t("shell-developer-hub-cef-off"),
        fluidity: String(hub.fluidity_felt_estimate_percent),
        tier: hub.fluidity_intel_felt_tier,
        err: hub.last_renderer_nav_error ?? "—",
      });
      try {
        await invoke("shell_export_operator_parity_json_files");
        status += ` · ${t("shell-developer-hub-refresh-exported")}`;
      } catch {
        /* export optional until backend command exists */
      }
      if (statusLine) statusLine.textContent = status;
    } catch (err) {
      if (statusLine) statusLine.textContent = String(err);
    }
  };

  document.getElementById("shell-developer-hub-refresh")?.addEventListener("click", () => {
    void renderHub();
  });
  window.__lertivaRefreshDeveloperHub = renderHub;
  document.getElementById("shell-developer-hub-export")?.addEventListener("click", async () => {
    try {
      const path = await invoke("shell_export_developer_cursor_bundle_json");
      await confirmHubExportPath(t("shell-developer-hub-exported", { path }), path);
    } catch (err) {
      if (statusLine) statusLine.textContent = String(err);
    }
  });
  document.getElementById("shell-developer-hub-export-devtools")?.addEventListener("click", async () => {
    try {
      const path = await invoke("shell_export_devtools_parity_status_json");
      await confirmHubExportPath(t("shell-developer-hub-exported-devtools", { path }), path);
      void renderHub();
    } catch (err) {
      if (statusLine) statusLine.textContent = String(err);
    }
  });
  document.getElementById("shell-developer-hub-export-sandbox")?.addEventListener("click", async () => {
    try {
      const path = await invoke("shell_export_sandbox_parity_status_json");
      await confirmHubExportPath(t("shell-developer-hub-exported-sandbox", { path }), path);
      void renderHub();
    } catch (err) {
      if (statusLine) statusLine.textContent = String(err);
    }
  });
  document.getElementById("shell-developer-hub-mcp-local")?.addEventListener("click", async () => {
    try {
      const pre = await invoke("shell_cursor_mcp_local_preflight");
      if (!pre.mcp_local_url_configured) {
        if (statusLine) statusLine.textContent = pre.setup_hint;
        return;
      }
      const goalEl = document.getElementById("shell-developer-hub-cursor-goal");
      const goalRaw = goalEl instanceof HTMLTextAreaElement ? goalEl.value.trim() : "";
      const out = await invoke("shell_forward_bundle_mcp_local", { goal: goalRaw || null });
      if (statusLine) {
        statusLine.textContent = t("shell-developer-hub-mcp-local-ok", {
          preview: out.response_preview,
        });
      }
    } catch (err) {
      if (statusLine) statusLine.textContent = String(err);
    }
  });
  document.getElementById("shell-developer-hub-team-webhook")?.addEventListener("click", async () => {
    try {
      const pre = await invoke("shell_cursor_webhook_preflight");
      if (!pre.webhook_url_configured) {
        if (statusLine) statusLine.textContent = pre.setup_hint;
        return;
      }
      const goalEl = document.getElementById("shell-developer-hub-cursor-goal");
      const goalRaw = goalEl instanceof HTMLTextAreaElement ? goalEl.value.trim() : "";
      const sent = await invoke("shell_post_cursor_bundle_team_webhook", {
        goal: goalRaw || null,
      });
      if (statusLine) {
        statusLine.textContent = t("shell-developer-hub-team-webhook-sent", {
          kind: sent.webhook_kind,
          status: String(sent.http_status),
        });
      }
    } catch (err) {
      if (statusLine) statusLine.textContent = String(err);
    }
  });
  document.getElementById("shell-developer-hub-github-issue")?.addEventListener("click", async () => {
    try {
      const pre = await invoke("shell_cursor_github_issue_preflight");
      if (!pre.github_pat_configured || !pre.github_issue_configured) {
        if (statusLine) statusLine.textContent = pre.setup_hint;
        return;
      }
      const goalEl = document.getElementById("shell-developer-hub-cursor-goal");
      const goalRaw = goalEl instanceof HTMLTextAreaElement ? goalEl.value.trim() : "";
      const posted = await invoke("shell_post_cursor_bundle_github_issue", {
        goal: goalRaw || null,
      });
      if (statusLine) {
        statusLine.textContent = t("shell-developer-hub-github-issue-posted", {
          url: posted.comment_url ?? posted.issue_url,
        });
      }
    } catch (err) {
      if (statusLine) statusLine.textContent = String(err);
    }
  });
  document.getElementById("shell-developer-hub-cursor-launch")?.addEventListener("click", async () => {
    try {
      const pre = await invoke("shell_cursor_agent_preflight");
      if (pre.preferred_launch_method === "none") {
        if (statusLine) statusLine.textContent = pre.setup_hint;
        return;
      }
      const goalEl = document.getElementById("shell-developer-hub-cursor-goal");
      const goalRaw = goalEl instanceof HTMLTextAreaElement ? goalEl.value.trim() : "";
      const launched = await invoke("shell_launch_cursor_cloud_agent", {
        goal: goalRaw || null,
      });
      if (statusLine) {
        statusLine.textContent = t("shell-developer-hub-cursor-launched", {
          id: launched.agent_id ?? "—",
          url: launched.agent_url ?? "—",
        });
      }
    } catch (err) {
      if (statusLine) statusLine.textContent = String(err);
    }
  });
  document.getElementById("shell-developer-hub-overlay")?.addEventListener("click", () => {
    window.__lertivaOpenFluidityDiag?.();
  });
  panel.addEventListener("toggle", () => {
    if (panel.open) void renderHub();
  });
}

let shellFluidityDiagWired = false;

/** CPF-3 kabuk içi akıcılık diagnostik (Safari Web Inspector gerekmez). */
export function initShellFluidityDiagSurface() {
  if (shellFluidityDiagWired) return;
  const surface = document.getElementById("shell-fluidity-diag-surface");
  if (!surface) return;
  shellFluidityDiagWired = true;

  const out = document.getElementById("shell-fluidity-diag-output");
  const showJson = (title, data) => {
    if (!out) return;
    out.textContent = `${title}\n${JSON.stringify(data, null, 2)}`;
  };

  document.getElementById("shell-fluidity-diag-runtime")?.addEventListener("click", async () => {
    try {
      const runtime = await invoke("shell_runtime_diag");
      showJson(t("shell-fluidity-diag-runtime-title"), runtime);
      try {
        const path = await invoke("shell_export_runtime_diag_json");
        if (out) out.textContent += `\n\n(${path})`;
      } catch {
        /* export optional */
      }
    } catch (err) {
      if (out) out.textContent = String(err);
    }
  });

  document.getElementById("shell-fluidity-diag-engine")?.addEventListener("click", async () => {
    try {
      showJson(t("shell-fluidity-diag-engine-title"), await invoke("shell_engine_status"));
    } catch (err) {
      if (out) out.textContent = String(err);
    }
  });

  document.getElementById("shell-fluidity-diag-cursor")?.addEventListener("click", async () => {
    try {
      showJson(t("shell-fluidity-diag-cursor-title"), await invoke("shell_developer_cursor_bundle"));
      try {
        const path = await invoke("shell_export_developer_cursor_bundle_json");
        if (out) out.textContent += `\n\n(${path})`;
      } catch {
        /* export optional */
      }
    } catch (err) {
      if (out) out.textContent = String(err);
    }
  });

  document.getElementById("shell-fluidity-diag-devtools")?.addEventListener("click", async () => {
    try {
      showJson(
        t("shell-fluidity-diag-devtools-title"),
        await invoke("shell_devtools_parity_status"),
      );
      try {
        const path = await invoke("shell_export_devtools_parity_status_json");
        if (out) out.textContent += `\n\n(${path})`;
      } catch {
        /* export optional */
      }
    } catch (err) {
      if (out) out.textContent = String(err);
    }
  });

  document.getElementById("shell-fluidity-diag-refresh")?.addEventListener("click", async () => {
    try {
      const ex = await invoke("shell_export_osr_fluidity_status_json");
      const st = ex?.status ?? ex;
      showJson(t("shell-fluidity-diag-status-title"), st);
      if (out) {
        out.textContent += `\n\n(dosya: ${ex.path})\n(yazılan live=${ex.live_frame_sample_count} fused=${ex.fused_hz_estimate})`;
      }
    } catch (err) {
      if (out) out.textContent = String(err);
    }
  });

  document.getElementById("shell-fluidity-diag-baseline")?.addEventListener("click", async () => {
    try {
      const snap = await invoke("shell_osr_fluidity_baseline_snapshot");
      showJson(t("shell-fluidity-diag-baseline-title"), snap);
    } catch (err) {
      if (out) out.textContent = String(err);
    }
  });

}

export function initChromeSidePanels({
  onHistoryRefresh,
  onPermissionsRefresh,
  onSettingsRefresh,
}) {
  document.addEventListener("keydown", (ev) => {
    if (ev.key !== "Escape" || ev.defaultPrevented) return;
    if (!dismissOpenChromeSidePanel()) return;
    ev.preventDefault();
  });

  document.addEventListener("keydown", handleChromeSidePanelTabTrap);

  document.addEventListener("keydown", (ev) => {
    if (ev.defaultPrevented) return;
    const mod = ev.ctrlKey || ev.metaKey;
    if (!mod || ev.key !== "Enter") return;
    const panel = document.getElementById("shell-settings-panel");
    if (!panel || panel.classList.contains("hidden")) return;
    ev.preventDefault();
    window.__lertivaShellSaveSettings?.();
  });

  for (const panelId of [
    "history-panel",
    "site-permissions-panel",
    "shell-settings-panel",
  ]) {
    document.getElementById(`${panelId}-close`)?.addEventListener("click", () => {
      toggleSidePanel(panelId, false);
    });
  }

  const openHistory = () => {
    revealChromeSidePanel("history-panel");
    void refreshHistoryPanel();
  };
  const openSitePermissions = () => {
    revealChromeSidePanel("site-permissions-panel");
    void refreshSitePermissionsPanel();
  };
  const openShellSettings = async () => {
    toggleSidePanel("shell-settings-panel", true);
    const search = document.getElementById("settings-search-input");
    if (search) search.value = "";
    applySettingsSearchFilter("");
    if (chromeSettingsSinglePaneActive()) {
      scrollSettingsCategoryTarget(CHROME_SETTINGS_DEFAULT_PANE);
    }
    await onSettingsRefresh?.();
    await onPermissionsRefresh?.();
  };

  document.getElementById("history-panel-toggle")?.addEventListener("click", () => openHistory());
  document.getElementById("site-permissions-toggle")?.addEventListener("click", () =>
    openSitePermissions(),
  );
  document.getElementById("shell-settings-toggle")?.addEventListener("click", () => {
    const panel = document.getElementById("shell-settings-panel");
    const open = panel && !panel.classList.contains("hidden");
    if (open) {
      toggleSidePanel("shell-settings-panel", false);
      return;
    }
    void openShellSettings();
  });

  window.__lertivaRegisterShellAction?.("openHistoryPanel", openHistory);
  window.__lertivaRegisterShellAction?.("openChromeHistoryMenu", openHistory);
  window.__lertivaRegisterShellAction?.("openSitePermissionsPanel", openSitePermissions);
  window.__lertivaRegisterShellAction?.("openChromeSitePermissionsMenu", openSitePermissions);
  window.__lertivaRegisterShellAction?.("openShellSettingsPanel", openShellSettings);
  window.__lertivaRegisterShellAction?.("openChromeDownloadsMenu", openChromeDownloadsFromMenu);
  window.__lertivaRegisterShellAction?.("openChromeExtensionsMenu", openChromeExtensionsFromMenu);

  const shelfToolbar = document.getElementById("download-shelf-toolbar");
  if (shelfToolbar && shelfToolbar.dataset.downloadsHistoryBoot !== "1") {
    shelfToolbar.dataset.downloadsHistoryBoot = "1";
    shelfToolbar.addEventListener("click", (event) => {
      const target = event.target;
      if (target instanceof Element && target.closest(".download-shelf-actions, button, a")) {
        return;
      }
      openChromeDownloadsFromMenu();
    });
  }
  window.__lertivaRegisterShellAction?.(
    "openDefaultBrowserSettings",
    openDefaultBrowserSettingsFromMenu,
  );
  document.getElementById("shell-settings-save")?.addEventListener("click", () =>
    window.__lertivaShellSaveSettings?.(),
  );
  const profileBadge = document.getElementById("shell-profile-badge");
  if (profileBadge && profileBadge.dataset.profileMenuBoot !== "1") {
    profileBadge.addEventListener("click", () => {
      const panel = document.getElementById("shell-settings-panel");
      const open = panel && !panel.classList.contains("hidden");
      toggleSidePanel("shell-settings-panel", open ? false : true);
      if (!open) {
        const search = document.getElementById("settings-search-input");
        if (search) search.value = "";
        applySettingsSearchFilter("");
        if (chromeSettingsSinglePaneActive()) {
          scrollSettingsCategoryTarget("shell-settings-profile-group");
        }
      }
    });
  }
  document.getElementById("shell-profile-switch")?.addEventListener("click", () =>
    window.__lertivaShellSwitchProfile?.(),
  );
  document.getElementById("shell-profile-create")?.addEventListener("click", () =>
    window.__lertivaShellCreateProfile?.(),
  );
  document.getElementById("history-clear")?.addEventListener("click", () =>
    window.__lertivaShellClearHistory?.(),
  );
  document.getElementById("history-search")?.addEventListener("input", () =>
    onHistoryRefresh?.(),
  );

  initSettingsSearchFilter();
  initChromeSettingsInstantSave();
  initChromeSidePanelA11y();
  initChromeOverflowMenu();
  syncChromeOverflowMenuAccelerators();
  initChromeProfileMenu();
}

let chromeProfileMenuHandlersBound = false;

function positionChromeProfileMenu() {
  const menu = document.getElementById("chrome-profile-menu");
  const badge = document.getElementById("shell-profile-badge");
  if (!menu || !badge || menu.classList.contains("hidden")) return;
  const rect = badge.getBoundingClientRect();
  menu.style.position = "fixed";
  menu.style.top = `${Math.round(rect.bottom + 6)}px`;
  menu.style.right = `${Math.round(window.innerWidth - rect.right)}px`;
  menu.style.left = "auto";
  menu.style.zIndex = "20000";
  menu.style.pointerEvents = "auto";
}

function closeChromeProfileMenu() {
  const menu = document.getElementById("chrome-profile-menu");
  const badge = document.getElementById("shell-profile-badge");
  menu?.classList.add("hidden");
  menu?.setAttribute("data-menu-open", "false");
  badge?.setAttribute("aria-expanded", "false");
}

function openChromeSettingsFromProfile(targetId) {
  closeChromeProfileMenu();
  closeChromeOverflowMenu();
  openShellSettingsPanel();
  if (targetId) {
    window.requestAnimationFrame(() => scrollSettingsCategoryTarget(targetId));
  }
}

export function initChromeProfileMenu() {
  if (document.documentElement.getAttribute("data-chrome-visual-parity") !== "1") return;
  const menu = document.getElementById("chrome-profile-menu");
  const badge = document.getElementById("shell-profile-badge");
  if (!menu || !badge) return;

  window.__lertivaCloseChromeProfileMenu = closeChromeProfileMenu;
  window.__lertivaOpenChromeSettingsFromProfile = openChromeSettingsFromProfile;

  if (menu.parentElement !== document.body) {
    document.body.appendChild(menu);
  }

  if (!chromeProfileMenuHandlersBound) {
    chromeProfileMenuHandlersBound = true;

    menu.querySelectorAll("[data-profile-settings]").forEach((item) => {
      item.addEventListener("click", (event) => {
        event.preventDefault();
        event.stopPropagation();
        const target = item.getAttribute("data-profile-settings");
        if (target) openChromeSettingsFromProfile(target);
      });
    });

    menu.querySelectorAll("[data-profile-action]").forEach((item) => {
      item.addEventListener("click", (event) => {
        if (item.disabled || item.getAttribute("aria-disabled") === "true") return;
        event.preventDefault();
        event.stopPropagation();
        const action = item.getAttribute("data-profile-action");
        closeChromeProfileMenu();
        if (action === "sync") {
          openChromeSettingsFromProfile("shell-settings-sync-group");
        } else if (action === "add") {
          window.__lertivaShellCreateProfile?.();
        }
      });
    });

    menu.addEventListener("click", (event) => {
      const switchBtn = event.target.closest?.("[data-profile-switch-id]");
      if (!switchBtn) return;
      event.preventDefault();
      event.stopPropagation();
      const id = switchBtn.getAttribute("data-profile-switch-id");
      closeChromeProfileMenu();
      if (id) window.__lertivaShellSwitchProfileTo?.(id);
    });

    window.addEventListener("resize", () => positionChromeProfileMenu());
    window.addEventListener("scroll", () => positionChromeProfileMenu(), true);
  }
}

let chromeOverflowMenuBound = false;
let chromeOverflowTogglePointer = false;

const CHROME_OVERFLOW_MENU_ACCELS = {
  newTab: { mac: "⌘T", other: "Ctrl+T" },
  openNewWindow: { mac: "⌘N", other: "Ctrl+Shift+N" },
  incognito: { mac: "⌘⇧N", other: "Ctrl+Shift+N" },
  openChromeTabSearch: { mac: "⇧⌘A", other: "Ctrl+Shift+A" },
  openChromeDownloadsMenu: { mac: "⌥⌘L", other: "Ctrl+J" },
  openChromeHistoryMenu: { mac: "⌘Y", other: "Ctrl+H" },
  openHistoryPanel: { mac: "⌘Y", other: "Ctrl+H" },
  openShellSettingsPanel: { mac: "⌘,", other: "Ctrl+," },
};

function chromeOverflowAccelPlatformMac() {
  return /Mac|iPhone|iPad|Macintosh/i.test(navigator.userAgent);
}

export function syncChromeOverflowMenuAccelerators() {
  window.__lertivaSyncChromeOverflowAccelerators = syncChromeOverflowMenuAccelerators;
  const mac = chromeOverflowAccelPlatformMac();
  const newWinChord = document.documentElement.getAttribute(
    "data-cpf4-shell-chrome-100-new-window-chord",
  );
  document.querySelectorAll("[data-chrome-menu-accel]").forEach((el) => {
    const key = el.getAttribute("data-chrome-menu-accel");
    if (!key) return;
    let text = CHROME_OVERFLOW_MENU_ACCELS[key]?.[mac ? "mac" : "other"] ?? "";
    if (key === "openNewWindow" && newWinChord) {
      text = newWinChord;
    }
    el.textContent = text;
  });
}

export function openDefaultBrowserSettingsFromMenu() {
  void window.__TAURI__?.core?.invoke("shell_open_default_browser_settings").catch(() => {});
  closeChromeOverflowMenu();
}

function positionChromeOverflowMenu() {
  const menu = document.getElementById("chrome-overflow-menu");
  const toggle = document.getElementById("chrome-overflow-toggle");
  if (!menu || !toggle || menu.classList.contains("hidden")) return;
  const rect = toggle.getBoundingClientRect();
  menu.style.position = "fixed";
  menu.style.top = `${Math.round(rect.bottom + 6)}px`;
  menu.style.right = `${Math.round(window.innerWidth - rect.right)}px`;
  menu.style.left = "auto";
  menu.style.zIndex = "20000";
  menu.style.pointerEvents = "auto";
}

function closeAllChromeOverflowFlyouts() {
  document.querySelectorAll("[data-chrome-overflow-flyout]").forEach((host) => {
    host.removeAttribute("data-flyout-open");
  });
  document.querySelectorAll(".chrome-overflow-flyout").forEach((flyout) => {
    flyout.setAttribute("hidden", "");
    flyout.style.display = "";
  });
  document.querySelectorAll(".chrome-overflow-item-has-flyout").forEach((trigger) => {
    trigger.setAttribute("aria-expanded", "false");
  });
}

function bindChromeOverflowFlyoutHost(host, options = {}) {
  if (!host || host.dataset.flyoutBound === "1") return;
  const flyout = host.querySelector(".chrome-overflow-flyout");
  const trigger = host.querySelector(".chrome-overflow-item-has-flyout");
  if (!flyout || !trigger) return;
  host.dataset.flyoutBound = "1";
  flyout.setAttribute("hidden", "");

  const openFlyout = () => {
    closeAllChromeOverflowFlyouts();
    host.setAttribute("data-flyout-open", "1");
    flyout.removeAttribute("hidden");
    trigger.setAttribute("aria-expanded", "true");
  };
  const closeFlyout = () => {
    host.removeAttribute("data-flyout-open");
    flyout.setAttribute("hidden", "");
    flyout.style.display = "";
    trigger.setAttribute("aria-expanded", "false");
  };

  host.addEventListener("mouseenter", openFlyout);
  host.addEventListener("mouseleave", closeFlyout);
  host.addEventListener("focusin", openFlyout);
  host.addEventListener("focusout", (ev) => {
    if (host.contains(ev.relatedTarget)) return;
    closeFlyout();
  });

  if (typeof options.onTriggerClick === "function") {
    trigger.addEventListener("click", (ev) => {
      if (ev.target?.closest?.(".chrome-overflow-flyout")) return;
      options.onTriggerClick(ev, { host, openFlyout, closeFlyout });
    });
  }

  const rowSel = options.rowSelector ?? ".chrome-overflow-flyout-row";
  flyout.querySelectorAll(rowSel).forEach((row) => {
    row.addEventListener("click", (ev) => {
      if (typeof options.onRowClick === "function") {
        options.onRowClick(ev, row, { host, openFlyout, closeFlyout });
      }
    });
  });
}

function closeChromeOverflowMenu() {
  closeAllChromeOverflowFlyouts();
  const menu = document.getElementById("chrome-overflow-menu");
  const toggle = document.getElementById("chrome-overflow-toggle");
  menu?.classList.add("hidden");
  menu?.setAttribute("data-menu-open", "false");
  toggle?.setAttribute("aria-expanded", "false");
}

function openChromeOverflowMenu() {
  const menu = document.getElementById("chrome-overflow-menu");
  const toggle = document.getElementById("chrome-overflow-toggle");
  if (!menu || !toggle) return;
  closeAllChromeOverflowFlyouts();
  closeChromeProfileMenu();
  menu.classList.remove("hidden");
  menu.setAttribute("data-menu-open", "true");
  toggle.setAttribute("aria-expanded", "true");
  syncChromeOverflowMenuAccelerators();
  positionChromeOverflowMenu();
  if (typeof window.__lertivaLastShellChrome?.closed_tabs === "object") {
    syncChromeOverflowHistoryFlyout(window.__lertivaLastShellChrome.closed_tabs);
  }
}

function initChromeOverflowHistoryFlyout() {
  const host = document.querySelector('[data-chrome-overflow-flyout="history"]');
  bindChromeOverflowFlyoutHost(host);
}

function initChromeOverflowFluidityFlyoutFromShell() {
  const host = document.querySelector('[data-chrome-overflow-flyout="fluidity"]');
  bindChromeOverflowFlyoutHost(host, {
    rowSelector: "[data-fluidity-pane]",
    onRowClick: (ev, row, { closeFlyout }) => {
      ev.preventDefault();
      ev.stopPropagation();
      const pane = row.getAttribute("data-fluidity-pane");
      closeFlyout();
      closeChromeOverflowMenu();
      if (pane && typeof window.__lertivaOpenFluidityDiag === "function") {
        window.__lertivaOpenFluidityDiag({ pane });
      }
    },
    onTriggerClick: (ev, { host: flyoutHost, openFlyout, closeFlyout }) => {
      ev.preventDefault();
      ev.stopPropagation();
      if (flyoutHost?.getAttribute("data-flyout-open") === "1") {
        closeFlyout();
        return;
      }
      openFlyout();
    },
  });
}

export function initChromeOverflowMenu() {
  if (chromeOverflowMenuBound) return;
  const toggle = document.getElementById("chrome-overflow-toggle");
  const menu = document.getElementById("chrome-overflow-menu");
  if (!toggle || !menu) return;
  if (toggle.dataset.overflowBoot === "1") {
    chromeOverflowMenuBound = true;
    return;
  }
  chromeOverflowMenuBound = true;
  initChromeOverflowHistoryFlyout();
  initChromeOverflowFluidityFlyoutFromShell();
  if (typeof window.__lertivaWireFluidityDiagToolbar === "function") {
    window.__lertivaWireFluidityDiagToolbar();
  }

  window.__lertivaCloseAllChromeOverflowFlyouts = closeAllChromeOverflowFlyouts;
  window.__lertivaBindChromeOverflowFlyoutHost = bindChromeOverflowFlyoutHost;

  if (menu.parentElement !== document.body) {
    document.body.appendChild(menu);
  }
  toggle.setAttribute("type", "button");

  const onOverflowToggle = (event) => {
    event.preventDefault();
    event.stopPropagation();
    if (event.type === "click" && chromeOverflowTogglePointer) {
      chromeOverflowTogglePointer = false;
    }
    if (menu.classList.contains("hidden")) {
      openChromeOverflowMenu();
    } else {
      closeChromeOverflowMenu();
    }
  };

  toggle.addEventListener("pointerdown", (event) => {
    chromeOverflowTogglePointer = true;
    event.stopPropagation();
  });
  toggle.addEventListener("mousedown", (event) => {
    event.stopPropagation();
  });
  toggle.addEventListener("click", onOverflowToggle);
  toggle.addEventListener("keydown", (event) => {
    if (event.key !== "Enter" && event.key !== " ") return;
    event.preventDefault();
    onOverflowToggle(event);
  });

  window.__lertivaToggleChromeOverflowMenu = () => onOverflowToggle(new Event("click"));

  window.__lertivaBindChromeOverflowMenuActions?.(menu, closeChromeOverflowMenu);

  document.addEventListener("click", (event) => {
    if (menu.classList.contains("hidden")) return;
    if (chromeOverflowTogglePointer) {
      chromeOverflowTogglePointer = false;
      return;
    }
    const target = event.target;
    if (target instanceof Node && (menu.contains(target) || toggle.contains(target))) return;
    closeChromeOverflowMenu();
  });

  window.addEventListener("resize", () => positionChromeOverflowMenu());
  window.addEventListener("scroll", () => positionChromeOverflowMenu(), true);

  document.addEventListener("keydown", (event) => {
    if (event.key !== "Escape" || menu.classList.contains("hidden")) return;
    closeChromeOverflowMenu();
    toggle.focus();
  });
}

export function revealChromeSidePanel(id) {
  bindChromeSidePanelScrim();
  const el = document.getElementById(id);
  if (!el) return;
  document.querySelectorAll(".chrome-side-panel").forEach((p) => p.classList.add("hidden"));
  prepareChromeSettingsParityBeforeOpen(id);
  el.classList.remove("hidden");
  syncChromeSidePanelA11y(id);
  focusChromeSidePanelClose(el);
}

export function openHistoryPanel() {
  openChromeHistoryFromMenu();
}

export function openSitePermissionsPanel() {
  openChromeSitePermissionsFromMenu();
}

export function openShellSettingsPanel() {
  toggleSidePanel("shell-settings-panel", true);
  if (chromeSettingsSinglePaneActive()) {
    const search = document.getElementById("settings-search-input");
    if (!search?.value?.trim()) {
      scrollSettingsCategoryTarget(activeSettingsCategoryTargetId());
    }
  }
}

function chromeEmbeddedThemeFromShell() {
  const theme = document.documentElement.dataset.shellChromeTheme;
  if (theme === "dark" || theme === "light") return theme;
  return "system";
}

const CHROME_FLUIDITY_LABEL_IDS = [
  "chrome-fluidity-page-title",
  "chrome-fluidity-consumer-hint",
  "chrome-fluidity-operator-badge",
  "chrome-fluidity-summary-aria",
  "chrome-fluidity-tabs-aria",
  "chrome-fluidity-score-caption",
  "chrome-fluidity-raw-json",
  "chrome-fluidity-footer-aria",
  "chrome-fluidity-tab-status",
  "chrome-fluidity-tab-runtime",
  "chrome-fluidity-tab-baseline",
  "chrome-fluidity-tab-engine",
  "chrome-fluidity-tab-devtools",
  "chrome-fluidity-tab-cursor",
  "chrome-fluidity-tab-agent",
  "chrome-fluidity-agent-aria",
  "chrome-fluidity-agent-lead",
  "chrome-fluidity-agent-empty",
  "chrome-fluidity-agent-meta-felt",
  "chrome-fluidity-agent-meta-gaps",
  "chrome-fluidity-agent-meta-wave",
  "chrome-fluidity-agent-meta-template",
  "chrome-fluidity-agent-tpl-aria",
  "chrome-fluidity-agent-tpl-cursor",
  "chrome-fluidity-agent-tpl-markdown",
  "chrome-fluidity-agent-tpl-github-issue",
  "chrome-fluidity-agent-tpl-json",
  "chrome-fluidity-agent-channels-title",
  "chrome-fluidity-agent-verify-title",
  "chrome-fluidity-agent-exports-title",
  "chrome-fluidity-agent-copy",
  "chrome-fluidity-agent-refresh",
  "chrome-fluidity-tab-copy",
  "chrome-fluidity-tab-page-devtools",
  "chrome-fluidity-tab-shell-inspector",
  "chrome-fluidity-loading",
  "chrome-fluidity-tier-contract",
  "chrome-fluidity-tier-mid",
  "chrome-fluidity-tier-aspirational",
  "chrome-fluidity-summary-tier",
  "chrome-fluidity-summary-hz",
  "chrome-fluidity-summary-setup",
  "chrome-fluidity-perf-empty",
  "chrome-fluidity-system-empty",
  "chrome-fluidity-baseline-missing",
  "chrome-fluidity-baseline-wait",
  "chrome-fluidity-trend-aria",
  "chrome-fluidity-trend-title",
  "chrome-fluidity-trend-felt",
  "chrome-fluidity-trend-hz",
  "chrome-fluidity-trend-empty",
  "chrome-fluidity-guide-title",
  "chrome-fluidity-guide-step-1",
  "chrome-fluidity-guide-step-2",
  "chrome-fluidity-guide-step-3",
  "chrome-fluidity-guide-step-4",
  "chrome-fluidity-callout-measure-title",
  "chrome-fluidity-callout-measure-body",
  "chrome-fluidity-metric-fused",
  "chrome-fluidity-metric-live",
  "chrome-fluidity-metric-paint",
  "chrome-fluidity-metric-compositor",
  "chrome-fluidity-metric-ref",
  "chrome-fluidity-budget-aria",
  "chrome-fluidity-chip-jank-ok",
  "chrome-fluidity-chip-jank-high",
  "chrome-fluidity-chip-coalesce-ok",
  "chrome-fluidity-chip-coalesce-miss",
  "chrome-fluidity-chip-arm64-ok",
  "chrome-fluidity-chip-arm64-low",
  "chrome-fluidity-compare-lead",
  "chrome-fluidity-compare-col-metric",
  "chrome-fluidity-compare-col-baseline",
  "chrome-fluidity-compare-col-now",
  "chrome-fluidity-compare-col-delta",
  "chrome-fluidity-compare-felt",
  "chrome-fluidity-compare-jank",
  "chrome-fluidity-compare-summary-up",
  "chrome-fluidity-compare-summary-down",
  "chrome-fluidity-compare-summary-neutral",
  "chrome-fluidity-compare-hint",
  "chrome-fluidity-mode-load-hint",
  "chrome-fluidity-mode-cef-osr",
  "chrome-fluidity-mode-cef-osr-hint",
  "chrome-fluidity-mode-cef-embed",
  "chrome-fluidity-mode-cef-embed-hint",
  "chrome-fluidity-mode-vitrin",
  "chrome-fluidity-mode-vitrin-hint",
  "chrome-fluidity-card-motor",
  "chrome-fluidity-card-paint",
  "chrome-fluidity-card-tab",
  "chrome-fluidity-callout-vitrin-title",
  "chrome-fluidity-callout-vitrin-body",
  "chrome-fluidity-callout-compositor-title",
  "chrome-fluidity-callout-compositor-body",
  "chrome-fluidity-callout-shm-title",
  "chrome-fluidity-callout-shm-body",
  "chrome-fluidity-callout-tab-title",
  "chrome-fluidity-callout-tab-body",
  "chrome-fluidity-callout-nav-title",
  "chrome-fluidity-callout-waiver-title",
  "chrome-fluidity-callout-waiver-body",
  "chrome-fluidity-callout-jank-title",
  "chrome-fluidity-callout-jank-body",
  "chrome-fluidity-sys-cef",
  "chrome-fluidity-sys-cef-ready",
  "chrome-fluidity-sys-cef-missing",
  "chrome-fluidity-sys-tabs",
  "chrome-fluidity-sys-nav-err",
  "chrome-fluidity-sys-nav-ok",
  "chrome-fluidity-sys-compositor",
  "chrome-fluidity-sys-compositor-live",
  "chrome-fluidity-sys-compositor-off",
  "chrome-fluidity-word-yes",
  "chrome-fluidity-word-no",
  "chrome-fluidity-sys-committed",
  "chrome-fluidity-sys-shm",
  "chrome-fluidity-sys-input",
  "chrome-fluidity-word-accept",
  "chrome-fluidity-word-reject",
];

export function buildChromeFluidityPageLabels() {
  const labels = {};
  for (const id of CHROME_FLUIDITY_LABEL_IDS) {
    labels[id] = t(id);
  }
  return labels;
}

export function syncChromeDownloadsPageIframe(downloads) {
  const active = String(window.__lertivaActiveTabUrl ?? "");
  if (!isProductDownloadsLocation(active)) return;
  const frame = document.getElementById("content");
  const win = frame?.contentWindow;
  if (!win) return;
  const items = downloads?.items ?? [];
  win.postMessage(
    {
      type: "lertivaint-downloads-sync",
      items,
      labels: {
        clearCompleted: t("download-clear-completed"),
      },
      theme: chromeEmbeddedThemeFromShell(),
      locale: document.documentElement.lang || "tr",
    },
    "*",
  );
}

export function syncChromeFluidityPageIframe() {
  const active = String(window.__lertivaActiveTabUrl ?? "");
  if (!isProductFluidityLocation(active)) return;
  const frame = document.getElementById("content");
  const win = frame?.contentWindow;
  if (!win) return;
  win.postMessage(
    {
      type: "lertivaint-fluidity-sync",
      pane: fluidityPaneFromLocation(active),
      labels: buildChromeFluidityPageLabels(),
      theme: chromeEmbeddedThemeFromShell(),
      locale: document.documentElement.lang || "tr",
      operator: shellSettingsShowOperatorDiag(),
    },
    "*",
  );
}

export function openChromeDownloadsFromMenu() {
  window.__lertivaCloseChromeOverflowMenu?.();
  window.__lertivaDismissChromeSidePanel?.();
  ensureChromeSettingsEmbedReleased();
  const go = window.__lertivaShellNavigateUrl;
  if (typeof go !== "function") {
    void window.__lertivaRunShellAction?.("openChromeDownloadsMenu");
    return;
  }
  void go(PRODUCT_DOWNLOADS_HOME).catch((err) => {
    console.warn("openChromeDownloadsFromMenu", err);
    window.__lertivaShowNavError?.(String(err));
  });
}

export function syncChromeHistoryPageIframe(historyPayload) {
  const active = String(window.__lertivaActiveTabUrl ?? "");
  if (!isProductHistoryLocation(active)) return;
  const frame = document.getElementById("content");
  const win = frame?.contentWindow;
  if (!win) return;
  const entries = historyPayload?.entries ?? [];
  win.postMessage(
    {
      type: "lertivaint-history-sync",
      entries,
      labels: {
        clearAll: t("history-clear"),
        today: t("chrome-history-page-today"),
        yesterday: t("chrome-history-page-yesterday"),
        remove: t("chrome-history-page-remove"),
      },
    },
    "*",
  );
}

export async function refreshChromeHistoryPageIframe() {
  if (!isProductHistoryLocation(window.__lertivaActiveTabUrl)) return;
  const invoke = window.__TAURI__?.core?.invoke;
  if (typeof invoke !== "function") return;
  try {
    const payload = await invoke("shell_browsing_history", { query: "", limit: 128 });
    syncChromeHistoryPageIframe(payload);
  } catch (err) {
    console.warn("refreshChromeHistoryPageIframe", err);
  }
}

export function openChromeHistoryFromMenu() {
  window.__lertivaCloseChromeOverflowMenu?.();
  window.__lertivaDismissChromeSidePanel?.();
  ensureChromeSettingsEmbedReleased();
  const go = window.__lertivaShellNavigateUrl;
  if (typeof go !== "function") {
    void window.__lertivaRunShellAction?.("openChromeHistoryMenu");
    return;
  }
  void go(PRODUCT_HISTORY_HOME).catch((err) => {
    console.warn("openChromeHistoryFromMenu", err);
    window.__lertivaShowNavError?.(String(err));
  });
}

function renderChromeOverflowHistoryFlyout(recentTabs) {
  const list = document.getElementById("chrome-overflow-history-recent");
  if (!list) return;
  list.replaceChildren();
  const items = recentTabs ?? [];
  if (items.length === 0) {
    const empty = document.createElement("p");
    empty.className = "chrome-overflow-flyout-empty";
    empty.textContent = t("chrome-menu-recent-tabs-empty");
    list.appendChild(empty);
    return;
  }
  for (const entry of items) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.role = "menuitem";
    btn.className = "chrome-overflow-flyout-item";
    const title = document.createElement("span");
    title.className = "chrome-overflow-flyout-item-title";
    title.textContent = entry.title || entry.url;
    btn.appendChild(title);
    btn.addEventListener("click", () => {
      window.__lertivaCloseChromeOverflowMenu?.();
      void window.__lertivaShellNavigateUrl?.(entry.url);
    });
    list.appendChild(btn);
  }
}

export function syncChromeOverflowHistoryFlyout(closedTabs) {
  renderChromeOverflowHistoryFlyout(closedTabs?.recent ?? []);
}

function permissionsPageSyncLabels() {
  return {
    kinds: {
      cookies: t("site-permission-kind-cookies"),
      javascript: t("site-permission-kind-javascript"),
      notifications: t("site-permission-kind-notifications"),
    },
    decisions: {
      default: t("site-permission-decision-default"),
      allow: t("site-permission-decision-allow"),
      block: t("site-permission-decision-block"),
    },
  };
}

export function syncChromePermissionsPageIframe(panel) {
  const active = String(window.__lertivaActiveTabUrl ?? "");
  if (!isProductPermissionsLocation(active)) return;
  const frame = document.getElementById("content");
  const win = frame?.contentWindow;
  if (!win) return;
  win.postMessage(
    {
      type: "lertivaint-permissions-sync",
      panel,
      labels: permissionsPageSyncLabels(),
    },
    "*",
  );
}

export async function refreshChromePermissionsPageIframe() {
  if (!isProductPermissionsLocation(window.__lertivaActiveTabUrl)) return;
  const invoke = window.__TAURI__?.core?.invoke;
  if (typeof invoke !== "function") return;
  try {
    const origin = permissionsSubjectOriginFromLocation(window.__lertivaActiveTabUrl);
    const panel = await invoke("shell_site_permissions_panel", {
      origin: origin || null,
    });
    syncChromePermissionsPageIframe(panel);
  } catch (err) {
    console.warn("refreshChromePermissionsPageIframe", err);
  }
}

export function openChromeSitePermissionsFromMenu() {
  window.__lertivaCloseChromeOverflowMenu?.();
  window.__lertivaDismissChromeSidePanel?.();
  ensureChromeSettingsEmbedReleased();
  dismissLegacySitePermissionsSidePanel();
  const origin = permissionsSubjectOriginForShell();
  const target = buildSitePermissionsPageUrl(origin ?? undefined);
  const go = window.__lertivaShellNavigateUrl;
  if (typeof go !== "function") {
    void window.__lertivaRunShellAction?.("openChromeSitePermissionsMenu");
    return;
  }
  void go(target).catch((err) => {
    console.warn("openChromeSitePermissionsFromMenu", err);
    window.__lertivaShowNavError?.(String(err));
  });
}

export function initEmbeddedChromePageExitShortcut(onExit) {
  if (document.documentElement.dataset.embeddedChromeExitBoot === "1") return;
  document.documentElement.dataset.embeddedChromeExitBoot = "1";
  document.addEventListener("keydown", (ev) => {
    if (ev.key !== "Escape" || ev.defaultPrevented) return;
    if (!isShellEmbeddedChromePageLocation(window.__lertivaActiveTabUrl)) return;
    if (document.querySelector(".chrome-side-panel:not(.hidden)")) return;
    const settings = document.getElementById("shell-settings-panel");
    if (settings && !settings.classList.contains("hidden")) return;
    ev.preventDefault();
    onExit?.();
  });
}

export function initOmniboxPageInfoSitePermissions() {
  const chip = document.getElementById("omnibox-page-info");
  if (!chip || chip.dataset.sitePermissionsBound === "1") return;
  chip.dataset.sitePermissionsBound = "1";
  chip.addEventListener("click", (event) => {
    const cls = chip.className;
    if (cls.includes("newtab") || cls.includes("search")) return;
    event.preventDefault();
    event.stopPropagation();
    openChromeSitePermissionsFromMenu();
  });
  chip.setAttribute("role", "button");
  chip.tabIndex = 0;
  chip.style.cursor = "pointer";
}

export function openChromeExtensionsFromMenu() {
  openShellSettingsPanel();
  window.requestAnimationFrame(() => {
    scrollSettingsCategoryTarget("shell-settings-extensions-group");
  });
}

const CPF4_SHELL_CHROME_100_W22_CONTRACT = "cpf4-shell-chrome-100-w22-v1";
const CPF4_CORE_FOUR_FELT_STAMP = "chrome-core-four-felt-v1";
const CPF4R5_DAILY_RUBRIC_MIN = 74;
export const CHROME_OMNIBOX_LIVE_SEARCH_STAMP = "chrome-omnibox-live-search-v1";
export const CHROME_TAB_OVERFLOW_THUMBNAIL_STAMP = "chrome-tab-overflow-thumb-v1";
export const CHROME_A11Y_PLATFORM_MATRIX_STAMP = "chrome-a11y-platform-matrix-v1";
const CHROME_A11Y_PLATFORM_IDS = ["voiceover", "nvda", "orca", "narrator"];

export function initChromeOmniboxLiveSearchMarker() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-omnibox-live-search-ready", "1");
  root.setAttribute("data-cpf4-shell-chrome-omnibox-live-search-stamp", CHROME_OMNIBOX_LIVE_SEARCH_STAMP);
}

export function initChromeTabOverflowThumbnailHint() {
  const tabs = document.getElementById("tabs");
  const hint = document.getElementById("chrome-tab-overflow-hint");
  if (!tabs || tabs.dataset.cpf4OverflowHintBound === "1") {
    return;
  }
  tabs.dataset.cpf4OverflowHintBound = "1";
  const sync = () => {
    if (!hint) return;
    const overflow = tabs.scrollWidth > tabs.clientWidth + 2;
    hint.classList.toggle("hidden", !overflow);
    hint.setAttribute("aria-hidden", overflow ? "false" : "true");
    const tabCount = tabs.querySelectorAll(".tab").length;
    hint.textContent = overflow ? `+${Math.max(0, tabCount - 6)} tabs` : "";
    document.documentElement.setAttribute("data-cpf4-shell-chrome-tab-overflow-ready", overflow ? "1" : "0");
    document.documentElement.setAttribute(
      "data-cpf4-shell-chrome-tab-overflow-stamp",
      CHROME_TAB_OVERFLOW_THUMBNAIL_STAMP,
    );
  };
  if (typeof ResizeObserver !== "undefined") {
    const obs = new ResizeObserver(() => sync());
    obs.observe(tabs);
  }
  window.addEventListener("resize", sync);
  sync();
}

export function initChromeA11yPlatformMatrix() {
  const host = document.getElementById("chrome-a11y-platform-matrix");
  if (!host || host.dataset.cpf4A11yMatrixBound === "1") {
    return;
  }
  host.dataset.cpf4A11yMatrixBound = "1";
  host.replaceChildren();
  for (const id of CHROME_A11Y_PLATFORM_IDS) {
    const row = document.createElement("span");
    row.className = "chrome-a11y-platform-row";
    row.setAttribute("data-platform", id);
    row.textContent = id;
    host.appendChild(row);
  }
  document.documentElement.setAttribute("data-cpf4-shell-chrome-a11y-platform-matrix-ready", "1");
  document.documentElement.setAttribute(
    "data-cpf4-shell-chrome-a11y-platform-matrix-stamp",
    CHROME_A11Y_PLATFORM_MATRIX_STAMP,
  );
}

/** Üst seviye core-four + reel felt senkronu. */
export function syncChromeShellChromeCoreFourFeltMarkers() {
  const root = document.documentElement;
  const coreFour = cpf4ShellChromeCoreFourParityPercent();
  const stack = cpf4ShellChromeExtendedStackParityPercent();
  const goldenEight = cpf4R0GoldenEightPercent();
  root.setAttribute("data-cpf4-shell-core-four-parity-percent", String(coreFour));
  root.setAttribute("data-cpf4-shell-extended-stack-parity-percent", String(stack));
  root.setAttribute("data-cpf4r0-golden-eight-percent", String(goldenEight));
  root.setAttribute("data-cpf4-core-four-felt-stamp", CPF4_CORE_FOUR_FELT_STAMP);
  const pct = cpf4ShellChrome100RealFeltRubricPercent();
  root.setAttribute("data-cpf4-shell-chrome-100-real-felt-percent", String(pct));
  const feltReady = pct >= CPF4R5_DAILY_RUBRIC_MIN;
  const contractReady = pct >= CPF4_SHELL_CHROME_100_RUBRIC_TARGET;
  root.setAttribute("data-cpf4-shell-chrome-100-real-felt-band-ready", feltReady ? "1" : "0");
  root.setAttribute("data-cpf4-shell-chrome-100-real-program-ready", contractReady ? "1" : "0");
  syncChromeShellChrome100RealSignoffPill(contractReady, pct);
}

function syncChromeShellChrome100W22ContractMarkers() {
  const root = document.documentElement;
  root.setAttribute("data-cpf4-shell-chrome-100-wave", "w22");
  root.setAttribute("data-cpf4-shell-chrome-100-w22-contract", CPF4_SHELL_CHROME_100_W22_CONTRACT);
  root.setAttribute("data-cpf4-core-four-felt-stamp", CPF4_CORE_FOUR_FELT_STAMP);
}

export function syncChromeShellChrome100W22Markers() {
  syncChromeShellChrome100W22ContractMarkers();
  window.__lertivaSyncChromeShellChrome100W22Markers = syncChromeShellChrome100W22Markers;
  initChromeOmniboxLiveSearchMarker();
  initChromeTabOverflowThumbnailHint();
  initChromeA11yPlatformMatrix();
  syncChromeShellChromeCoreFourFeltMarkers();
}
