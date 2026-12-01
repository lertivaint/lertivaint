import { initI18n, t } from "./i18n.js";
import {
  initShellChrome,
  initChromeSidePanels,
  initShellDeveloperHub,
  initShellFluidityDiagSurface,
  initChromeOverflowMenu,
  refreshHistoryPanel,
  refreshSitePermissionsPanel,
  refreshSettingsPanel,
  refreshProfileSettingsDepth,
  revealChromeSidePanel,
  initOmniboxSuggestions,
  initFindBar,
  renderShellChrome,
  prepareShellChromeView,
  fallbackShellChromeView,
  updateOmniboxPageInfo,
  showNavError,
  clearNavError,
  focusDownloadShelf,
  chromeDownloadsShelfShortcutEnabled,
  chromeHistoryKeyboardShortcutEnabled,
  chromeSitePermissionsKeyboardShortcutEnabled,
  chromeShellSettingsKeyboardShortcutEnabled,
  chromeActiveDownloadKeyboardShortcutEnabled,
  chromeTabShiftChordKeyboardShortcutEnabled,
  chromeMultiWindowKeyboardShortcutEnabled,
  openSitePermissionsPanel,
  openShellSettingsPanel,
  openChromeExtensionsFromMenu,
  applyChromeShellChrome100W4SessionBanner,
  syncChromeShellChrome100W4Markers,
  syncChromeShellChrome100W5Markers,
  syncChromeShellChrome100W6Markers,
  syncChromeShellChrome100W7Markers,
  syncChromeShellChrome100W8Markers,
  syncChromeShellChrome100W9Markers,
  syncChromeShellChrome100W10Markers,
  syncChromeShellChrome100W11Markers,
  syncChromeShellChrome100W12Markers,
  syncChromeShellChrome100W13Markers,
  syncChromeShellChrome100W14Markers,
  openChromeTabSearch,
  syncChromeShellChrome100SecondaryWindowChrome,
  syncProductShellConsumerChrome,
  cpf10DistributionFieldTier,
  cpf10DistributionCompletenessPct,
  cpf11LertivaFieldTier,
  cpf11LertivaCompletenessPct,
  cpf12MobileFieldTier,
  cpf12MobileCompletenessPct,
  flashChromeSettingsAutosaveStatus,
  resyncChromeSettingsEmbedIfOpen,
  syncChromeSettingsHardwareRelaunch,
  initChromeSettingsTreeV2ProgramSignoff,
  syncSearchProviderChromeSurfaces,
  maybeShowEuSearchChoiceDialog,
  isProductDownloadsLocation,
  isProductHistoryLocation,
  isProductPermissionsLocation,
  isProductFluidityLocation,
  syncChromeDownloadsPageIframe,
  syncChromeFluidityPageIframe,
  syncChromeHistoryPageIframe,
  refreshChromeHistoryPageIframe,
  syncChromePermissionsPageIframe,
  refreshChromePermissionsPageIframe,
  openChromeDownloadsFromMenu,
  openChromeHistoryFromMenu,
  openChromeSitePermissionsFromMenu,
  initOmniboxPageInfoSitePermissions,
  ensureChromeSettingsEmbedReleased,
  initEmbeddedChromePageExitShortcut,
  shellChromeKeydownFromIframeShortcut,
} from "./shell-chrome.js?v=0.0.156-cpf8-dt8-application-privacy-7ba5";
import { initDevToolsDock } from "./shell-devtools-dock.js";
import { initPageDevToolsShortcuts } from "./shell-page-devtools-shortcuts.js";
import { initDevToolsEntryHints } from "./shell-devtools-entry-hints.js";
import {
  SHELL_IFRAME_SHORTCUT_CONTRACT,
  SHELL_CHROME_SHORTCUT_IFRAME_CONTRACT,
  dispatchShellShortcutKey,
  initIframeShellShortcutForward,
} from "./shell-shortcut-dispatch.js";
import { registerShellDevConsoleRouting } from "./shell-dev-console-routing.js";
import {
  evaluateViewportFieldIssues,
  parseOsrShmTabId,
} from "./shell-viewport-diagnostics.js";

document.documentElement.dataset.shellMainModuleActive = "1";

/** CPF-4 R5 klavye + oturum sözleşmesi — verify-cpf4-shell-parity.mjs */
export const CPF4_CHROME_KEYBOARD_CONTRACT = "cpf4-r5-v1";
/** CPF-4R-0 Mac günlük sürücü golden akış — verify-cpf4r0-shell-mac-daily.mjs */
export const CPF4R0_DAILY_CONTRACT = "cpf4r0-daily-v1";
/** CPF-4R-1 omnibox R5 — verify-cpf4r1-omnibox.mjs */
export const CPF4R1_OMNIBOX_CONTRACT = "cpf4r1-omnibox-v1";
/** CPF-4R-2 sekme şeridi + grup — verify-cpf4r2-tabs.mjs */
export const CPF4R2_TABS_CONTRACT = "cpf4r2-tabs-v1";
/** CPF-4R-3 oturum geri yükleme — verify-cpf4r3-session.mjs */
export const CPF4R3_SESSION_CONTRACT = "cpf4r3-session-v1";
export const CPF4R3_SESSION_TELEMETRY_CONTRACT = "cpf4r3-telemetry-v1";
/** CPF-4.3 yer imi klasör DnD — verify-cpf4-bookmark-folder-dnd.mjs */
export const CPF4_BOOKMARK_FOLDER_DND_CONTRACT = "cpf4-3-bookmark-dnd-v1";
/** CPF-4.4 indirme rafı — verify-cpf4-download-shelf.mjs */
export const CPF4_DOWNLOAD_SHELF_CONTRACT = "cpf4-4-download-shelf-v1";
/** CPF-4R-4 profil + ayar derinliği — verify-cpf4r4-profiles.mjs */
export const CPF4R4_PROFILES_CONTRACT = "cpf4r4-profiles-v1";
/** CPF-4R-5 Chrome UI ince cilası — verify-cpf4r5-ui.mjs */
export const CPF4R5_UI_CONTRACT = "cpf4r5-ui-v1";
export const CPF4R5_DAILY_RUBRIC_MIN = 74;
/** CPF-4R-6 çoklu pencere — verify-cpf4r6-windows.mjs */
export const CPF4R6_WINDOWS_CONTRACT = "cpf4r6-windows-v1";
/** CPF-4R-7 program kapanışı — verify-cpf4r7-program-signoff.mjs */
export const CPF4R7_SIGNOFF_CONTRACT = "cpf4r7-signoff-v1";
/** Chrome settings tree v2 program — verify-cpf4-settings-tree-v2-program-signoff.mjs */
export const CHROME_SETTINGS_TREE_V2_PROGRAM_CONTRACT = "cpf4-settings-tree-v2-program-v1";
/** CPF-5 sandbox ürün sözleşmesi — verify-cpf5-sandbox-security.mjs */
export const CPF5_SANDBOX_SECURITY_CONTRACT = "cpf5-sandbox-v1";
/** CPF-5R-7 program kapanışı — verify-cpf5r7-program-signoff.mjs */
export const CPF5R7_SIGNOFF_CONTRACT = "cpf5r7-signoff-v1";
/** CPF-5R-0 platform sandbox matrisi — verify-cpf5r0-sandbox-platform.mjs */
export const CPF5R0_SANDBOX_CONTRACT = "cpf5r0-platform-v1";
/** CPF-5R-1 macOS CEF helper + seatbelt — verify-cpf5r1-macos-sandbox.mjs */
export const CPF5R1_MACOS_SANDBOX_CONTRACT = "cpf5r1-macos-v1";
/** CPF-5R-2 Windows stub + site-per-process — verify-cpf5r2-windows-sandbox.mjs */
export const CPF5R2_WINDOWS_SANDBOX_CONTRACT = "cpf5r2-windows-v1";
/** CPF-5R-3 site izinleri güvenlik paneli — verify-cpf5r3-security-panel.mjs */
export const CPF5R3_SECURITY_PANEL_CONTRACT = "cpf5r3-security-v1";
/** CPF-5R-4 SDL üretim gate — verify-cpf5r4-sdl-release.mjs */
export const CPF5R4_SDL_RELEASE_CONTRACT = "cpf5r4-sdl-v1";
/** CPF-6 web uyumluluk sözleşmesi — verify-cpf6-web-compat.mjs */
export const CPF6_WEB_COMPAT_CONTRACT = "cpf6-web-compat-v1";
/** CPF-6R-0 fixture kataloğu — verify-cpf6r0-web-compat-catalog.mjs */
export const CPF6R0_WEB_COMPAT_CONTRACT = "cpf6r0-catalog-v1";
/** CPF-6R-1 golden canlı smoke — verify-cpf6r1-golden-smoke.mjs */
export const CPF6R1_GOLDEN_SMOKE_CONTRACT = "cpf6r1-golden-smoke-v1";
/** CPF-6R-2 kırılma raporu — verify-cpf6r2-breakage-report.mjs */
export const CPF6R2_BREAKAGE_REPORT_CONTRACT = "cpf6r2-breakage-v1";
/** CPF-6R-3 WPT alt küme — verify-cpf6r3-wpt-subset.mjs */
export const CPF6R3_WPT_SUBSET_CONTRACT = "cpf6r3-wpt-subset-v1";
/** CPF-6R-4 golden canlı 50 — verify-cpf6r4-golden-fifty.mjs */
export const CPF6R4_GOLDEN_FIFTY_CONTRACT = "cpf6r4-golden-fifty-v1";
/** CPF-6R-7 web compat program kapanışı — verify-cpf6r7-program-signoff.mjs */
export const CPF6R7_SIGNOFF_CONTRACT = "cpf6r7-signoff-v1";
export const CPF6_BREAKAGE_REPORT_URL =
  "https://github.com/lertivaint/lertivaint/issues/new?template=web-compat-regression.yml";
/** CPF-7 MV3 uzantı sözleşmesi — verify-cpf7-extensions-mv3.mjs */
export const CPF7_EXTENSIONS_CONTRACT = "cpf7-extensions-v1";
/** CPF-7 program R0 saha baz çizgi — verify-cpf7-extensions-r0-baseline.mjs */
export const CPF7_EXTENSIONS_BASELINE_CONTRACT = "cpf7-extensions-baseline-v1";
/** CPF-7R-0 referans golden kataloğu — verify-cpf7r0-reference-catalog.mjs */
export const CPF7R0_REFERENCE_CATALOG_CONTRACT = "cpf7r0-catalog-v1";
/** CPF-7R-1 MVP runtime host smoke — verify-cpf7r1-runtime-host-smoke.mjs */
export const CPF7R1_RUNTIME_HOST_CONTRACT = "cpf7r1-runtime-host-v1";
/** CPF-7R-2 sideload + rules digest — verify-cpf7r2-sideload-signature.mjs */
export const CPF7R2_SIDELOAD_CONTRACT = "cpf7r2-sideload-v1";
/** CPF-7R-3 referans golden yeşil — verify-cpf7r3-golden-green.mjs */
export const CPF7R3_GOLDEN_GREEN_CONTRACT = "cpf7r3-golden-green-v1";
/** CPF-7R-7 extensions program kapanışı — verify-cpf7r7-program-signoff.mjs */
export const CPF7R7_SIGNOFF_CONTRACT = "cpf7r7-signoff-v1";
export const CPF7_SIDELOAD_REPORT_URL =
  "https://github.com/lertivaint/lertivaint/issues/new?template=extensions-sideload-regression.yml";
/** CPF-8 DevTools sözleşmesi — verify-cpf8-devtools.mjs */
export const CPF8_DEVTOOLS_CONTRACT = "cpf8-devtools-v1";
/** CPF-8 program R0 saha baz çizgi — verify-cpf8-devtools-r0-baseline.mjs */
export const CPF8_DEVTOOLS_BASELINE_CONTRACT = "cpf8-devtools-baseline-v1";
/** CPF-8R-0 inspect fixture kataloğu — verify-cpf8r0-devtools-catalog.mjs */
export const CPF8R0_DEVTOOLS_CATALOG_CONTRACT = "cpf8r0-catalog-v1";
/** CPF-8R-7 DevTools program kapanışı — verify-cpf8r7-program-signoff.mjs */
export const CPF8R7_SIGNOFF_CONTRACT = "cpf8r7-signoff-v1";
/** CPF-9R-7 Sync/PWA program kapanışı — verify-cpf9r7-program-signoff.mjs */
export const CPF9R7_SIGNOFF_CONTRACT = "cpf9r7-signoff-v1";
/** CPF-9 Sync/PWA sözleşmesi — verify-cpf9-sync-pwa.mjs */
export const CPF9_SYNC_PWA_CONTRACT = "cpf9-sync-pwa-v1";
/** CPF-1 motor program kapanışı — verify-cpf1-cef-motor-100-program-complete.mjs */
export const CPF1_MOTOR_PROGRAM_COMPLETE_CONTRACT = "cpf1-motor-program-complete-v1";
/** CPF-2 OSR program kapanışı — verify-cpf2-osr-100-program-complete.mjs */
export const CPF2_OSR_PROGRAM_COMPLETE_CONTRACT = "cpf2-osr-program-complete-v1";
/** CPF-2R-2 — pencere resize sırasında son kare + dim (boş loading yok). */
export const CPF2_OSR_RESIZE_GHOST_CONTRACT = "cpf2-osr-resize-ghost-v1";
/** CPF-2R-3 — DPR / visualViewport değişiminde viewport resync + son kare. */
export const CPF2_OSR_DPR_STRESS_CONTRACT = "cpf2-osr-dpr-stress-v1";
/** CPF-2R-4 — Intel CPU-OSR: LVOS blit = görünen piksel + chain probe. */
export const CPF2_OSR_INTEL_LVOS_CONTRACT = "cpf2-osr-intel-lvos-v1";
/** CPF-2R-5 — arm64 compositor attach + surface-visible signoff. */
export const CPF2_OSR_ARM64_COMPOSITOR_CONTRACT = "cpf2-osr-arm64-compositor-v1";
/** CPF-2R-6 — çoklu sekme: sekme başına LVOS, stale layout reddi. */
export const CPF2_OSR_MULTI_TAB_LVOS_CONTRACT = "cpf2-osr-multi-tab-lvos-v1";
/** CPF-3 akıcılık program kapanışı — verify-cpf3-fluidity-100-program-complete.mjs */
export const CPF3_FLUIDITY_PROGRAM_COMPLETE_CONTRACT = "cpf3-fluidity-program-complete-v1";
/** CPF-10R-7 dağıtım program kapanışı — verify-cpf10r7-program-signoff.mjs */
export const CPF10R7_SIGNOFF_CONTRACT = "cpf10r7-signoff-v1";
/** CPF-10 dağıtım sözleşmesi — verify-cpf10-distribution.mjs */
export const CPF10_DISTRIBUTION_CONTRACT = "cpf10-distribution-v1";
/** CPF-11R-7 Lertiva program kapanışı — verify-cpf11r7-program-signoff.mjs */
export const CPF11R7_SIGNOFF_CONTRACT = "cpf11r7-signoff-v1";
/** CPF-11 Lertiva sözleşmesi — verify-cpf11-lertiva-integration.mjs */
export const CPF11_LERTIVA_CONTRACT = "cpf11-lertiva-v1";
/** CPF-12R-7 mobil program kapanışı — verify-cpf12r7-program-signoff.mjs */
export const CPF12R7_SIGNOFF_CONTRACT = "cpf12r7-signoff-v1";
/** CPF-12 mobil sözleşmesi — verify-cpf12-mobile.mjs */
export const CPF12_MOBILE_CONTRACT = "cpf12-mobile-v1";
/** CPF-PROGRAM-R-7 master kapanış — verify-cpfprogramr7-program-signoff.mjs */
export const CPFPROGRAMR7_SIGNOFF_CONTRACT = "cpfprogramr7-signoff-v1";
/** CPF-4 ürün + CPF-5…12 tüketici yüzey — verify-cpf-consumer-surface-program.mjs */
export const CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT = "cpf-consumer-surface-program-v1";
/** CPF Intel saha programı — verify-cpf-intel-field-program-signoff.mjs */
export const CPF_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT = "cpf-intel-field-program-signoff-v1";
/** Shell Intel saha programı — verify-shell-intel-field-program-signoff.mjs */
export const SHELL_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT = "shell-intel-field-program-signoff-v1";
/** Intel saha suite — verify-intel-field-saha-suite.mjs */
export const INTEL_FIELD_SAHA_SUITE_CONTRACT = "intel-field-saha-suite-v1";
/** CPF-4 Intel günlük sürücü — verify-cpf4-intel-field-signoff.mjs */
export const CPF4_INTEL_FIELD_SIGNOFF_CONTRACT = "cpf4-intel-field-signoff-v1";
/** CPF-5 Intel günlük sürücü — verify-cpf5-intel-field-signoff.mjs */
export const CPF5_INTEL_FIELD_SIGNOFF_CONTRACT = "cpf5-intel-field-signoff-v1";
/** CPF-6 Intel günlük sürücü — verify-cpf6-intel-field-signoff.mjs */
export const CPF6_INTEL_FIELD_SIGNOFF_CONTRACT = "cpf6-intel-field-signoff-v1";
/** CPF-7 Intel günlük sürücü — verify-cpf7-intel-field-signoff.mjs */
export const CPF7_INTEL_FIELD_SIGNOFF_CONTRACT = "cpf7-intel-field-signoff-v1";
/** CPF-8 Intel günlük sürücü — verify-cpf8-intel-field-signoff.mjs */
export const CPF8_INTEL_FIELD_SIGNOFF_CONTRACT = "cpf8-intel-field-signoff-v1";
/** CPF-9 Intel günlük sürücü — verify-cpf9-intel-field-signoff.mjs */
export const CPF9_INTEL_FIELD_SIGNOFF_CONTRACT = "cpf9-intel-field-signoff-v1";
/** CPF-10 Intel günlük sürücü — verify-cpf10-intel-field-signoff.mjs */
export const CPF10_INTEL_FIELD_SIGNOFF_CONTRACT = "cpf10-intel-field-signoff-v1";
/** CPF-11 Intel günlük sürücü — verify-cpf11-intel-field-signoff.mjs */
export const CPF11_INTEL_FIELD_SIGNOFF_CONTRACT = "cpf11-intel-field-signoff-v1";
/** CPF-12 Intel günlük sürücü — verify-cpf12-intel-field-signoff.mjs */
export const CPF12_INTEL_FIELD_SIGNOFF_CONTRACT = "cpf12-intel-field-signoff-v1";
/** CPF-C2-PROGRAM kabuk kapanışı — verify-cpfc2program-program-signoff.mjs */
export const CPFC2PROGRAM_SIGNOFF_CONTRACT = "cpfc2program-signoff-v1";
/** CPF-SHELL-CHROME-PROGRAM (4.7) — verify-cpfshellchromeprogram-program-signoff.mjs */
export const CPFSHELLCHROMEPROGRAM_SIGNOFF_CONTRACT = "cpfshellchromeprogram-signoff-v1";
export const CPFSHELLPROGRAMKAPANIS_SIGNOFF_CONTRACT = "cpfshellprogramkapanis-signoff-v1";
/** CPF-SHELL-CHROME-PROGRAM-COMPLETE — verify-cpfshellchromeprogramcomplete-program-signoff.mjs */
export const CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT =
  "cpfshellchromeprogramcomplete-signoff-v1";
/** CPF-SHELL-REAL-COMPETITOR-PROGRAM — verify-cpfshellrealcompetitorprogram-program-signoff.mjs */
export const CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT =
  "cpfshellrealcompetitorprogram-signoff-v1";
/** CPF-SHELL-C2-PROGRAM-KAPANIS — verify-cpfshellc2programkapanis-program-signoff.mjs */
export const CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT = "cpfshellc2programkapanis-signoff-v1";
/** CPF-SHELL-B2-PROGRAM-KAPANIS — verify-cpfshellb2programkapanis-program-signoff.mjs */
export const CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT = "cpfshellb2programkapanis-signoff-v1";

try {
  if (localStorage.getItem("lertivaint_dev_panels") === "1") {
    document.documentElement.dataset.explorerDevpanels = "1";
  }
} catch {
  /* storage blocked */
}

function bindChromeLiteDialog(dialog) {
  if (!dialog || dialog.dataset.bound === "1") return;
  dialog.dataset.bound = "1";
  const sealHidden = () => dialog.setAttribute("hidden", "");
  dialog.addEventListener("close", sealHidden);
  dialog.addEventListener("cancel", sealHidden);
}

function openChromeLiteDialog(dialog, input) {
  if (typeof window.__lertivaOpenChromeLiteDialog === "function") {
    return window.__lertivaOpenChromeLiteDialog(dialog, input);
  }
  if (!dialog) return false;
  dialog.removeAttribute("hidden");
  try {
    if (typeof dialog.showModal === "function") {
      dialog.showModal();
    } else {
      dialog.show?.();
    }
  } catch {
    dialog.show?.();
  }
  dialog.style.zIndex = "2147483646";
  input?.focus();
  input?.select();
  return true;
}

/** Kabuk (+ / IPC) initI18n bitmeden bağlanmalı; NTP statik iframe ile erken dolu görünebilir. */
const i18nReady = initI18n();

const SHELL_WINDOW_LABEL_COMMANDS = new Set([
  "shell_snapshot",
  "navigate",
  "new_tab",
  "close_tab",
  "activate_tab",
  "shell_session_restore_snapshot",
]);

let cachedShellWindowLabel = null;

async function shellWindowLabel() {
  if (cachedShellWindowLabel) {
    return cachedShellWindowLabel;
  }
  const fn = window.__TAURI__?.core?.invoke;
  if (typeof fn !== "function") {
    cachedShellWindowLabel = "main";
    return cachedShellWindowLabel;
  }
  try {
    cachedShellWindowLabel = await fn("shell_current_window_label");
  } catch {
    cachedShellWindowLabel = "main";
  }
  document.documentElement.dataset.cpf4r6WindowLabel = cachedShellWindowLabel;
  if (String(cachedShellWindowLabel).startsWith("explorer-secondary-")) {
    document.documentElement.dataset.cpf4r6SecondaryWindow = "1";
  } else {
    delete document.documentElement.dataset.cpf4r6SecondaryWindow;
  }
  syncChromeShellChrome100SecondaryWindowChrome();
  return cachedShellWindowLabel;
}

function tauriInvoke(command, args = {}) {
  const fn = window.__TAURI__?.core?.invoke;
  if (typeof fn !== "function") {
    return Promise.reject(new Error("Tauri invoke unavailable"));
  }
  if (SHELL_WINDOW_LABEL_COMMANDS.has(command) && args.windowLabel === undefined) {
    return shellWindowLabel().then((windowLabel) => fn(command, { ...args, windowLabel }));
  }
  return fn(command, args);
}

const invoke = tauriInvoke;

function showChromeToast(message) {
  if (!message) return;
  let el = document.getElementById("chrome-toast");
  if (!el) {
    el = document.createElement("div");
    el.id = "chrome-toast";
    el.className = "chrome-toast hidden";
    el.setAttribute("role", "status");
    el.setAttribute("aria-live", "polite");
    document.body.appendChild(el);
  }
  el.textContent = message;
  el.classList.remove("hidden");
  window.clearTimeout(el._hideTimer);
  el._hideTimer = window.setTimeout(() => el.classList.add("hidden"), 3200);
}
window.__lertivaShowChromeToast = showChromeToast;
window.__lertivaShowNavError = showNavError;
window.__lertivaClearNavError = clearNavError;

async function shellActionAddBookmark() {
  try {
    await invoke("shell_add_bookmark");
    const shell = await invoke("shell_snapshot");
    renderShellChrome(shell);
    clearNavError();
    showChromeToast(t("bookmark-added-toast"));
  } catch (err) {
    const msg = String(err);
    if (/already exists|duplicate|BookmarkDuplicate/i.test(msg)) {
      try {
        const shell = await invoke("shell_snapshot");
        renderShellChrome(shell);
      } catch {
        /* ignore */
      }
      showChromeToast(t("bookmark-already-saved"));
    } else {
      showNavError(msg);
    }
  }
}

window.__lertivaShellCreateBookmarkFolder = shellActionCreateBookmarkFolder;

async function shellChromeAfterBookmarkFolderCreate(title, shell) {
  window.__lertivaHighlightBookmarkFolderTitle = title;
  window.setTimeout(() => {
    if (window.__lertivaHighlightBookmarkFolderTitle !== title) return;
    window.__lertivaHighlightBookmarkFolderTitle = null;
    invoke("shell_snapshot")
      .then((snap) => renderShellChrome(snap))
      .catch(() => {});
  }, 4000);

  let view = shell;
  if (shell?.settings && shell.settings.bookmark_bar_visible === false) {
    try {
      view = await invoke("shell_update_settings", {
        settings: { ...shell.settings, bookmark_bar_visible: true },
      });
    } catch (err) {
      console.warn("shell_update_settings bookmark_bar_visible", err);
    }
  }

  renderShellChrome(view);
  const bar = document.getElementById("bookmark-bar");
  bar?.scrollIntoView?.({ block: "nearest", behavior: "smooth" });
  clearNavError();
  showChromeToast(t("bookmark-folder-created-hint", { name: title }));
  return view;
}
window.__lertivaShellChromeAfterBookmarkFolderCreate = shellChromeAfterBookmarkFolderCreate;

async function shellActionCreateBookmarkFolder(title) {
  try {
    const shell = await invoke("shell_create_bookmark_folder", {
      title,
      parentId: null,
    });
    await shellChromeAfterBookmarkFolderCreate(title, shell);
  } catch (err) {
    showNavError(String(err));
  }
}

function initBookmarkFolderDialog() {
  const dialog = document.getElementById("bookmark-folder-dialog");
  const input = document.getElementById("bookmark-folder-input");
  if (!dialog || !input) return;
  bindChromeLiteDialog(dialog);

  const openFolderDialog = () => {
    input.value = t("bookmark-folder-default");
    window.__lertivaCloseChromeOverflowMenu?.();
    openChromeLiteDialog(dialog, input);
  };
  window.__lertivaOpenBookmarkFolderDialog = openFolderDialog;
  window.__lertivaRegisterShellAction?.("createBookmarkFolder", openFolderDialog);

  if (document.documentElement.dataset.chromeLiteDialogBoot === "1") {
    return;
  }
  const form = document.getElementById("bookmark-folder-form");
  if (!form) return;
  form.addEventListener("submit", async (event) => {
    const value = event.submitter?.value ?? "";
    if (value === "cancel") {
      dialog.close();
      dialog.setAttribute("hidden", "");
      return;
    }
    event.preventDefault();
    const label = input.value.trim();
    dialog.close();
    dialog.setAttribute("hidden", "");
    if (!label) return;
    await shellActionCreateBookmarkFolder(label);
  });
}

window.__lertivaShellCreateTabGroup = shellActionTabGroupCreate;
async function shellActionTabGroupCreate(label) {
  try {
    const shell = await invoke("shell_create_tab_group", { label });
    renderShellChrome(shell);
    clearNavError();
    showChromeToast(t("tab-group-created"));
  } catch (err) {
    showNavError(String(err));
  }
}

function initTabGroupDialog() {
  const dialog = document.getElementById("tab-group-dialog");
  const input = document.getElementById("tab-group-input");
  if (!dialog || !input) return;
  bindChromeLiteDialog(dialog);

  const openGroupDialog = () => {
    input.value = t("tab-group-default");
    window.__lertivaCloseChromeOverflowMenu?.();
    openChromeLiteDialog(dialog, input);
  };
  window.__lertivaOpenTabGroupDialog = openGroupDialog;
  window.__lertivaRegisterShellAction?.("tabGroupAdd", openGroupDialog);

  if (document.documentElement.dataset.chromeLiteDialogBoot === "1") {
    return;
  }
  const form = document.getElementById("tab-group-form");
  if (!form) return;
  form.addEventListener("submit", async (event) => {
    const value = event.submitter?.value ?? "";
    if (value === "cancel") {
      dialog.close();
      dialog.setAttribute("hidden", "");
      return;
    }
    event.preventDefault();
    const label = input.value.trim();
    dialog.close();
    dialog.setAttribute("hidden", "");
    if (!label) return;
    await shellActionTabGroupCreate(label);
  });
}

const PRODUCT_NEWTAB_HOME = "https://newtab.lertivaint/";

function usesLocalStartPage(location) {
  if (!location) return true;
  const lower = location.toLowerCase();
  return (
    lower.includes("newtab.lertivaint") ||
    lower === "about:newtab" ||
    lower.includes("start.html") ||
    isProductDownloadsLocation(location) ||
    isProductHistoryLocation(location) ||
    isProductPermissionsLocation(location) ||
    isProductFluidityLocation(location)
  );
}

function resolveContentFrameSrc(location) {
  if (isProductDownloadsLocation(location)) {
    return new URL("downloads.html", window.location.href).href;
  }
  if (isProductHistoryLocation(location)) {
    return new URL("history.html", window.location.href).href;
  }
  if (isProductPermissionsLocation(location)) {
    return new URL("permissions.html", window.location.href).href;
  }
  if (isProductFluidityLocation(location)) {
    return new URL("fluidity.html", window.location.href).href;
  }
  if (
    !location ||
    location.toLowerCase().includes("newtab.lertivaint") ||
    location.toLowerCase() === "about:newtab" ||
    location.toLowerCase().includes("start.html")
  ) {
    return new URL("start.html", window.location.href).href;
  }
  return location;
}

let ntpStartHtmlCache = null;

const ENGINE_GUIDE_URL = "https://lertivault.xyz/?lang=tr#engine";

function escapeHtml(value) {
  return String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

async function openExternalUrl(url) {
  const target = String(url || "").trim();
  if (!target) return;
  if (window.__TAURI__?.core) {
    try {
      await invoke("shell_open_external_url", { url: target });
      return;
    } catch (err) {
      console.warn("shell_open_external_url", err);
    }
  }
  window.open(target, "_blank", "noopener,noreferrer");
}

function applyEngineRequiredInterstitial(location) {
  osrStage.classList.add("hidden");
  osrCanvas.classList.add("hidden");
  frame.classList.remove("hidden");
  frame.removeAttribute("sandbox");
  const loc = escapeHtml(location || "");
  frame.removeAttribute("srcdoc");
  frame.onload = null;
  const interstitialHtml = `<!DOCTYPE html><html lang="tr"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><style>
body{font-family:system-ui,-apple-system,sans-serif;margin:0;padding:2rem 1.5rem;background:#130a1c;color:#f5eef8;line-height:1.55;max-width:42rem}
h1{font-size:1.2rem;margin:0 0 .75rem;font-weight:600}
p{margin:.5rem 0 .9rem;opacity:.92}
code, .url{word-break:break-all;font-size:.92rem}
a.btn{display:inline-block;margin:.35rem .5rem 0 0;padding:.55rem 1rem;border-radius:999px;background:#6d4bd8;color:#fff;text-decoration:none;font-weight:600;border:0;cursor:pointer}
a.sec{background:transparent;border:1px solid rgba(255,255,255,.35);color:#f5eef8}
</style></head><body>
<h1>CEF motoru bu kurulumda yok</h1>
<p>Adres çubuğunda <span class="url">${loc}</span> görünüyor; ancak bu DMG yalnızca <strong>WebKit vitrin</strong> modundadır. Google gibi siteler iframe içinde açılamaz — gerçek sayfa için pakete gömülü <strong>CEF (P3)</strong> gerekir.</p>
<p>Mac’te: <code>bash scripts/mac-vitrin-publish-cef-auto.sh</code> ile üretilen CEF’li build’i kurun veya vitrin sayfasından güncel CEF paketini indirin.</p>
<a class="btn" href="#" id="open-engine-guide">Motor rehberi</a>
<a class="btn sec" href="#" id="open-vitrin-download">İndirme sayfası</a>
</body></html>`;
  frame.src = URL.createObjectURL(new Blob([interstitialHtml], { type: "text/html;charset=utf-8" }));
  frame.onload = () => {
    try {
      const doc = frame.contentDocument;
      doc?.getElementById("open-engine-guide")?.addEventListener("click", (ev) => {
        ev.preventDefault();
        void openExternalUrl(ENGINE_GUIDE_URL);
      });
      doc?.getElementById("open-vitrin-download")?.addEventListener("click", (ev) => {
        ev.preventDefault();
        void openExternalUrl("https://lertivault.xyz/?lang=tr#download");
      });
    } catch {
      /* cross-origin should not happen for srcdoc */
    }
    void refreshEngineGateBanner();
  };
}

async function loadNtpStartHtml() {
  if (ntpStartHtmlCache) return ntpStartHtmlCache;
  const startUrl = new URL("start.html", window.location.href).href;
  const res = await fetch(startUrl, { cache: "no-store" });
  if (!res.ok) {
    throw new Error(`start.html ${res.status}`);
  }
  ntpStartHtmlCache = await res.text();
  return ntpStartHtmlCache;
}

function wireContentFrameShortcutBridge() {
  try {
    const childDoc = frame.contentWindow?.document;
    if (!childDoc || childDoc.readyState === "loading") return;
    initIframeShellShortcutForward(childDoc);
  } catch (err) {
    console.warn("content frame shortcut bridge", err);
  }
}

async function applyIframeWebView(view) {
  stopCpf3OsrLiveFrameRaf();
  clearCpf3OsrShmDisplayCache();
  stopNavPendingPaintPump();
  setOsrLoading(false);
  lastOsrLayoutRender = null;
  osrStage.classList.add("hidden");
  osrCanvas.classList.add("hidden");
  frame.classList.remove("hidden");
  frame.removeAttribute("sandbox");
  const onFrameReady = () => {
    wireContentFrameShortcutBridge();
    void syncProductVersionLabels();
    void postNtpIframeMeta();
    void refreshEngineGateBanner();
  };
  frame.onload = onFrameReady;
  frame.removeAttribute("srcdoc");
  frame.src = resolveContentFrameSrc(view.location);
}

function syncShellNtpState(location) {
  const root = document.documentElement;
  if (usesLocalStartPage(location)) {
    root.dataset.shellNtp = "1";
  } else {
    delete root.dataset.shellNtp;
  }
}

/** Dış web sekmesi: NTP iframe veya progressive hold asla görünür kalmasın. */
function enforceCommittedWebViewport(view) {
  const loc = String(view?.location ?? "").trim();
  if (view?.tab_kind !== "web" || view?.use_iframe || usesLocalStartPage(loc)) {
    return;
  }
  endShellProgressiveNavPaint();
  if (frame && !frame.classList.contains("hidden")) {
    frame.classList.add("hidden");
    console.warn("enforceCommittedWebViewport: stale iframe hidden", loc);
  }
  document.documentElement.dataset.shellViewportEnforce = "committed-web-v1";
}

/** Günlük sürücü: URL vs iframe/OSR/NTP hold uyumsuzluklarını html dataset’te yayınla. */
function syncShellViewportFieldDiagnostics(view) {
  const root = document.documentElement;
  const shell = lastShellChromeSnapshot;
  const committedUrl =
    view?.location ?? shell?.active_location ?? omnibox?.value ?? "";
  const frameVisible = frame && !frame.classList.contains("hidden");
  const osrVisible = osrStage && !osrStage.classList.contains("hidden");
  const banner = document.getElementById("session-restore-banner");
  const bannerVisible = banner && !banner.classList.contains("hidden");
  const report = evaluateViewportFieldIssues({
    committedUrl: committedUrl || shell?.active_location,
    frameVisible,
    osrVisible,
    progressiveHoldFrame: shellProgressiveNavHoldFrameActive(),
    shellNtp: root.dataset.shellNtp === "1",
    activeTabId: shell?.active_tab_id ?? shell?.activeTabId ?? null,
    osrShmTabId: parseOsrShmTabId(
      view?.render?.osr_full_shm_path ?? lastOsrLayoutRender?.osr_full_shm_path,
    ),
    restoreBannerVisible: bannerVisible,
    restoreBannerFixedOverlay: false,
  });
  root.dataset.shellViewportFieldOk = report.ok ? "1" : "0";
  root.dataset.shellViewportFieldIssues = report.issues.join(",") || "";
  root.dataset.shellViewportFieldContract = "shell-viewport-field-v1";
  if (report.issues.length > 0) {
    console.warn("shell viewport field", report.issues.join(", "), committedUrl);
  }
}

function omniboxDisplayLocation(location) {
  if (
    !location ||
    location.toLowerCase().includes("newtab.lertivaint") ||
    location.toLowerCase() === "about:newtab" ||
    location.toLowerCase().includes("start.html")
  ) {
    return "";
  }
  if (isProductDownloadsLocation(location)) {
    return "chrome://downloads";
  }
  if (isProductHistoryLocation(location)) {
    return "chrome://history";
  }
  if (isProductPermissionsLocation(location)) {
    return "chrome://settings/content";
  }
  if (isProductFluidityLocation(location)) {
    return "chrome://fluidity";
  }
  return location;
}

const omnibox = document.getElementById("omnibox");
const frame = document.getElementById("content");
const osrCanvas = document.getElementById("osr-canvas");
const osrStage = document.getElementById("osr-stage");
const osrCaption = document.getElementById("osr-caption");
const osrLoading = document.getElementById("osr-loading");
const OSR_DISPLAY_MAX_W = 2560;
const OSR_DISPLAY_MAX_H = 1600;
/** CPF-2: piksel titremesini birleştir — gereksiz set_view fırtınasını azaltır. */
const OSR_VIEWPORT_QUANTUM = 4;
const OSR_VIEWPORT_SYNC_MS = 200;
/** S1 — rakip seviye algı: nav sırasında tam siyah yerine NTP/son kare + dim (Madde 3 boş kare yok). */
const SHELL_PROGRESSIVE_NAV_PAINT_CONTRACT = "shell-progressive-nav-paint-v1";
/** S2 — navPending LVOS probe + ~60Hz pump (motor→ekran gecikmesi). */
const SHELL_NAV_PENDING_PAINT_S2_CONTRACT = "shell-nav-pending-paint-s2-v1";
const OSR_NAV_PENDING_PUMP_MS = 16;
const CPF1_MOTOR_EARLY_CEF_PREWARM_CONTRACT = "cpf1-motor-early-cef-prewarm-v1";
/** CPF-2R-1 — debounced viewport sync only after boot / first paint (cold nav race). */
let osrViewportPeriodicSyncEnabled = false;
/** CPF-3R-1 — wheel coalesce + refresh burst after boot (paint_tick vs navigation_committed). */
let osrFluidityCoalesceEnabled = false;

function enableOsrViewportPeriodicSync() {
  if (osrViewportPeriodicSyncEnabled) {
    return;
  }
  osrViewportPeriodicSyncEnabled = true;
  document.documentElement.dataset.cpf2OsrBootViewportDefer = "cpf2-osr-boot-viewport-defer-v1";
  scheduleOsrViewportSync({ repaint: true, force: true });
}

let cpf3OsrLiveFrameRafId = 0;
let cpf3OsrLiveFrameRafGen = 0;
/** Son başarılı LVOS blit — rAF'te `read_osr_shm_display` IPC'si olmadan Hz örnekleri. */
let cpf3OsrShmDisplayCache = null;

function updateCpf3OsrShmDisplayCache(r, shmFrame, raw) {
  const path = r?.osr_full_shm_path ?? shmFrame?.path ?? null;
  if (!path || !raw?.byteLength) {
    return;
  }
  cpf3OsrShmDisplayCache = {
    path,
    raw,
    width: shmFrame.width,
    height: shmFrame.height,
  };
}

function clearCpf3OsrShmDisplayCache() {
  cpf3OsrShmDisplayCache = null;
}

function discardStaleOsrLayoutForTab(activeTabId) {
  if (!activeTabId) {
    return;
  }
  if (
    lastOsrLayoutRender &&
    !osrShmMatchesActiveTab(lastOsrLayoutRender, activeTabId)
  ) {
    lastOsrLayoutRender = null;
    lastOsrChainHud = "";
    clearCpf3OsrShmDisplayCache();
    stopCpf3OsrLiveFrameRaf();
    if (osrLiveTimer) {
      clearTimeout(osrLiveTimer);
      osrLiveTimer = null;
    }
    osrLiveGeneration += 1;
    osrCefPaintTickCounter = 0;
    document.documentElement.dataset.cpf3FluidityTabSync =
      CPF3_FLUIDITY_TAB_SYNC_CONTRACT;
  }
}

function osrShmMatchesActiveTab(render, activeTabId) {
  const path = render?.osr_full_shm_path;
  if (!path || !activeTabId) {
    return true;
  }
  const needle = `lertivaint-osr-${activeTabId}`;
  return path.includes(needle);
}

function shellActiveTabId() {
  return (
    lastShellChromeSnapshot?.active_tab_id ??
    lastShellChromeSnapshot?.activeTabId ??
    null
  );
}

/** P13 — stale LVOS / preview reddi (applyNavigateView ile aynı kural). */
function renderMatchesActiveShellTab(render) {
  if (!render) {
    return false;
  }
  const activeTabId = shellActiveTabId();
  if (!activeTabId) {
    return true;
  }
  return osrShmMatchesActiveTab(render, activeTabId);
}

function presentOsrLiveFrameFromCachedShmFast() {
  const r = lastOsrLayoutRender;
  const cache = cpf3OsrShmDisplayCache;
  if (!r?.osr_full_shm_path || !cache || cache.path !== r.osr_full_shm_path) {
    return false;
  }
  if (!renderMatchesActiveShellTab(r)) {
    return false;
  }
  if (
    osrCompositorSession ||
    !renderMetaReadyForDisplay(r) ||
    osrStage.classList.contains("hidden") ||
    osrCanvas.classList.contains("hidden")
  ) {
    return false;
  }
  const staged = {
    ...r,
    frame_width: cache.width || r.frame_width,
    frame_height: cache.height || r.frame_height,
  };
  layoutOsrStage(staged, {
    fullRes: true,
    displayWidth: cache.width,
    displayHeight: cache.height,
  });
  osrCanvas.classList.add("osr-canvas--full");
  osrCanvas.classList.remove("osr-canvas--preview");
  blitBgraToCanvasSync(osrCanvas, cache.raw, cache.width, cache.height);
  osrStage.classList.remove("hidden");
  osrCanvas.classList.remove("hidden");
  notifyOsrFluidityLiveFrame();
  return true;
}

function stopCpf3OsrLiveFrameRaf() {
  if (cpf3OsrLiveFrameRafId) {
    cancelAnimationFrame(cpf3OsrLiveFrameRafId);
    cpf3OsrLiveFrameRafId = 0;
  }
}

/** CPF-3R-7 — display refresh Hz için LVOS blit (CEF paint_tick’ten bağımsız). */
function startCpf3OsrLiveFrameRaf() {
  stopCpf3OsrLiveFrameRaf();
  cpf3OsrLiveFrameRafGen += 1;
  const generation = cpf3OsrLiveFrameRafGen;
  const tick = () => {
    if (generation !== cpf3OsrLiveFrameRafGen || !osrFluidityCoalesceEnabled) {
      stopCpf3OsrLiveFrameRaf();
      return;
    }
    if (!document.hidden) {
      if (!presentOsrLiveFrameFromCachedShmFast()) {
        void presentOsrLiveFrameFromCachedShm();
      }
    }
    cpf3OsrLiveFrameRafId = requestAnimationFrame(tick);
  };
  cpf3OsrLiveFrameRafId = requestAnimationFrame(tick);
}

function enableOsrFluidityProductionCoalesce() {
  if (osrFluidityCoalesceEnabled) {
    return;
  }
  osrFluidityCoalesceEnabled = true;
  document.documentElement.dataset.cpf3FluidityBootPaintDefer = "cpf3-fluidity-boot-paint-defer-v1";
  document.documentElement.dataset.cpf3FluidityIntelShmLivePresent =
    CPF3_FLUIDITY_INTEL_SHM_LIVE_PRESENT_CONTRACT;
  startCpf3OsrLiveFrameRaf();
}

/** CPF-2 viewport debounce + CPF-3 wheel/burst coalesce — cold boot sonrası. */
function enableOsrProductionFluidity() {
  enableOsrViewportPeriodicSync();
  enableOsrFluidityProductionCoalesce();
}
let lastOsrLayoutRender = null;
let lastOsrViewportSyncKey = "";
let osrViewportSyncTimer = null;
let cachedShellDeviceScale = null;
let osrDprMedia = null;
const form = document.getElementById("nav-form");
const newTab = document.getElementById("new-tab");
const renderStatus = document.getElementById("render-status");
const integrationPanel = document.getElementById("integration-panel");
const integrationTitle = document.getElementById("integration-title");
const integrationArc = document.getElementById("integration-arc");
const arcProductLink = document.getElementById("arc-product-link");
const arcFormats = document.getElementById("arc-formats");
const arcGraph = document.getElementById("arc-graph");
const arcArchives = document.getElementById("arc-archives");
const integrationJson = document.getElementById("integration-json");
const integrationJsonWrap = document.getElementById("integration-json-wrap");
const integrationPresignBanner = document.getElementById("integration-presign-banner");

function renderArcGraph(preview, onOpen) {
  const nodes = preview.labels ?? [];
  const edges = preview.edges_detail ?? [];
  const cx = 210;
  const cy = 130;
  const r = Math.min(100, 40 + nodes.length * 8);
  arcGraph.replaceChildren();
  const ns = "http://www.w3.org/2000/svg";

  for (const [a, b] of edges) {
    const i = nodes.indexOf(a);
    const j = nodes.indexOf(b);
    if (i < 0 || j < 0) continue;
    const a1 = (i / nodes.length) * Math.PI * 2 - Math.PI / 2;
    const a2 = (j / nodes.length) * Math.PI * 2 - Math.PI / 2;
    const line = document.createElementNS(ns, "line");
    line.setAttribute("x1", String(cx + Math.cos(a1) * r));
    line.setAttribute("y1", String(cy + Math.sin(a1) * r));
    line.setAttribute("x2", String(cx + Math.cos(a2) * r));
    line.setAttribute("y2", String(cy + Math.sin(a2) * r));
    line.setAttribute("class", "arc-edge");
    arcGraph.appendChild(line);
  }

  nodes.forEach((label, i) => {
    const angle = (i / nodes.length) * Math.PI * 2 - Math.PI / 2;
    const x = cx + Math.cos(angle) * r;
    const y = cy + Math.sin(angle) * r;
    const circle = document.createElementNS(ns, "circle");
    circle.setAttribute("cx", String(x));
    circle.setAttribute("cy", String(y));
    circle.setAttribute("r", "14");
    circle.setAttribute("class", preview.archive_links?.some((l) => l.label === label) ? "arc-node archive" : "arc-node");
    circle.setAttribute("tabindex", "0");
    circle.setAttribute("role", "button");
    circle.setAttribute("aria-label", t("arc-node-label", { label }));
    const activate = () => {
      const link = preview.archive_links?.find((l) => l.label === label);
      if (link?.open_url) onOpen(link.open_url);
    };
    circle.addEventListener("click", activate);
    circle.addEventListener("keydown", (ev) => {
      if (ev.key === "Enter" || ev.key === " ") {
        ev.preventDefault();
        activate();
      }
    });
    arcGraph.appendChild(circle);
    const text = document.createElementNS(ns, "text");
    text.setAttribute("x", String(x));
    text.setAttribute("y", String(y + 28));
    text.setAttribute("class", "arc-label");
    text.textContent = label.length > 14 ? `${label.slice(0, 12)}…` : label;
    arcGraph.appendChild(text);
  });
}

async function updateLertivaPresignBanner() {
  if (!integrationPresignBanner) return;
  try {
    const gate = await invoke("lertiva_production_gate");
    if (!gate.object_store_presign_prod) {
      integrationPresignBanner.textContent = t("lertiva-presign-unconfigured");
      integrationPresignBanner.classList.remove("hidden");
    } else {
      integrationPresignBanner.classList.add("hidden");
    }
  } catch (err) {
    integrationPresignBanner.textContent = t("lertiva-presign-error", {
      detail: String(err),
    });
    integrationPresignBanner.classList.remove("hidden");
  }
}

function showLertivaIntegration(view) {
  integrationPanel.classList.remove("hidden");
  void updateLertivaPresignBanner();
  renderStatus.classList.add("hidden");
  let preview = {};
  try {
    preview = JSON.parse(view.preview_json ?? "{}");
  } catch {
    preview = {};
  }
  const pretty = JSON.stringify(preview, null, 2);
  integrationJson.textContent = pretty;

  if (view.lertiva_product === "lertiva-arc") {
    integrationTitle.textContent = t("integration-title-arc");
    integrationArc.classList.remove("hidden");
    integrationJsonWrap.classList.add("arc-json-collapsed");
    const product = preview.product ?? {};
    if (product.product_url) arcProductLink.href = product.product_url;
    const formats = (product.archive_formats ?? ["7z", "rar", "zip"]).join(" · ");
    arcFormats.textContent = formats;
    const blurbSuffix = document.getElementById("arc-blurb-suffix");
    if (blurbSuffix) blurbSuffix.textContent = t("arc-blurb-suffix", { formats });
    renderArcGraph(preview, (url) => navigate(url));
    arcArchives.replaceChildren();
    for (const link of preview.archive_links ?? []) {
      const li = document.createElement("li");
      const btn = document.createElement("button");
      btn.type = "button";
      btn.textContent = `${link.label} (${link.format})`;
      btn.setAttribute("aria-label", `${link.label} (${link.format})`);
      btn.addEventListener("click", () => link.open_url && navigate(link.open_url));
      li.appendChild(btn);
      arcArchives.appendChild(li);
    }
  } else {
    integrationTitle.textContent = t("integration-title");
    integrationArc.classList.add("hidden");
    integrationJsonWrap.classList.remove("arc-json-collapsed");
  }
}

function setOsrLoading(active) {
  if (!osrLoading) {
    return;
  }
  if (active) {
    osrLoading.textContent = t("nav-loading-pending");
    osrLoading.classList.remove("hidden");
    document.documentElement.dataset.osrLoading = "1";
  } else {
    osrLoading.classList.add("hidden");
    delete document.documentElement.dataset.osrLoading;
  }
}

function shellProgressiveNavHoldFrameActive() {
  return document.documentElement.dataset.shellProgressiveNavHoldFrame === "1";
}

function markShellProgressiveNavPaint({ holdFrame = false, dimOsr = false } = {}) {
  const root = document.documentElement;
  root.dataset.shellProgressiveNavPaint = SHELL_PROGRESSIVE_NAV_PAINT_CONTRACT;
  if (holdFrame) {
    root.dataset.shellProgressiveNavHoldFrame = "1";
  }
  if (dimOsr) {
    root.dataset.shellProgressiveNavDim = "1";
  }
}

function endShellProgressiveNavPaint() {
  const root = document.documentElement;
  delete root.dataset.shellProgressiveNavHoldFrame;
  delete root.dataset.shellProgressiveNavDim;
  if (root.dataset.osrLoading === "1") {
    setOsrLoading(false);
  }
}

function markOsrResizeGhostHold() {
  const root = document.documentElement;
  if (root.dataset.navPending === "1") {
    return;
  }
  if (osrStage?.classList.contains("hidden")) {
    return;
  }
  if (!renderMatchesActiveShellTab(lastOsrLayoutRender)) {
    return;
  }
  if (
    !(osrCanvas?.width > 0 || osrStage?.dataset?.osrCompositorFallback === "1")
  ) {
    return;
  }
  root.dataset.cpf2OsrResizeGhost = CPF2_OSR_RESIZE_GHOST_CONTRACT;
  root.dataset.shellProgressiveNavPaint = SHELL_PROGRESSIVE_NAV_PAINT_CONTRACT;
  root.dataset.shellProgressiveNavDim = "1";
}

function endOsrResizeGhostHold() {
  const root = document.documentElement;
  if (root.dataset.cpf2OsrResizeGhost !== CPF2_OSR_RESIZE_GHOST_CONTRACT) {
    return;
  }
  delete root.dataset.cpf2OsrResizeGhost;
  if (
    root.dataset.shellProgressiveNavHoldFrame !== "1" &&
    root.dataset.navPending !== "1"
  ) {
    delete root.dataset.shellProgressiveNavDim;
  }
}

function markShellNavPendingPaintS2() {
  document.documentElement.dataset.shellNavPendingPaintS2 =
    SHELL_NAV_PENDING_PAINT_S2_CONTRACT;
}

/** S2 — ilk geçerli kare gelince NTP hold’u bırak, OSR’yi göster (dim S1 ile). */
function revealProgressiveNavOsrSurface() {
  if (!shellProgressiveNavHoldFrameActive()) {
    return;
  }
  frame?.classList.add("hidden");
  osrStage?.classList.remove("hidden");
  osrCanvas?.classList.remove("hidden");
  document.documentElement.dataset.shellProgressiveNavDim = "1";
  delete document.documentElement.dataset.shellProgressiveNavHoldFrame;
}

const chromeNavAnnouncer = document.getElementById("chrome-side-panel-announcer");
const refreshTabBtn = document.getElementById("refresh-tab");
const chromeLinkStatus = document.getElementById("chrome-link-status");
let lastShellChromeSnapshot = null;

function displayLinkStatusUrl(url) {
  const raw = String(url ?? "").trim();
  if (!raw || usesLocalStartPage(raw)) {
    return "";
  }
  try {
    return new URL(raw).href;
  } catch {
    return raw;
  }
}

function syncChromeLinkStatus(url) {
  if (!chromeLinkStatus) {
    return;
  }
  const shown = displayLinkStatusUrl(url);
  if (!shown) {
    chromeLinkStatus.textContent = "";
    chromeLinkStatus.classList.add("hidden");
    return;
  }
  chromeLinkStatus.textContent = shown;
  chromeLinkStatus.classList.remove("hidden");
}

async function refreshChromeTabsForLoadingState() {
  const shell =
    lastShellChromeSnapshot ??
    (await invoke("shell_snapshot").catch(() => null));
  if (shell) {
    lastShellChromeSnapshot = shell;
    renderShellChrome(shell);
  }
}

function syncRefreshNavControlButton(loading) {
  if (!refreshTabBtn) {
    return;
  }
  if (loading) {
    refreshTabBtn.dataset.shellNavControl = "stop";
    refreshTabBtn.textContent = "×";
    refreshTabBtn.setAttribute("aria-label", t("nav-stop"));
    refreshTabBtn.removeAttribute("data-i18n");
    refreshTabBtn.removeAttribute("data-i18n-attr");
  } else {
    delete refreshTabBtn.dataset.shellNavControl;
    refreshTabBtn.textContent = "↻";
    refreshTabBtn.setAttribute("data-i18n", "nav-refresh");
    refreshTabBtn.setAttribute("data-i18n-attr", "aria-label");
    refreshTabBtn.setAttribute("aria-label", t("nav-refresh"));
  }
}

function isShellNavLoadingActive() {
  const root = document.documentElement;
  return root.dataset.shellNavLoading === "1" || root.dataset.navPending === "1";
}

function stopShellNavigation() {
  if (!isShellNavLoadingActive()) {
    return;
  }
  stopNavPendingPaintPump();
  delete document.documentElement.dataset.navPending;
  setOsrLoading(false);
  markOsrBlackFrameGate(false);
  syncShellNavLoadingChrome(false);
  if (chromeNavAnnouncer) {
    chromeNavAnnouncer.textContent = t("nav-stop");
  }
}

function syncShellNavLoadingChrome(active, { urlHint = "" } = {}) {
  const root = document.documentElement;
  if (active) {
    root.dataset.shellNavLoading = "1";
    syncRefreshNavControlButton(true);
    refreshTabBtn?.setAttribute("aria-busy", "true");
    if (urlHint) {
      syncChromeLinkStatus(urlHint);
    }
    if (chromeNavAnnouncer) {
      chromeNavAnnouncer.textContent = urlHint
        ? `${t("nav-loading-pending")} ${urlHint}`
        : t("nav-loading-pending");
    }
    void refreshChromeTabsForLoadingState();
  } else {
    delete root.dataset.shellNavLoading;
    syncRefreshNavControlButton(false);
    refreshTabBtn?.removeAttribute("aria-busy");
    void refreshChromeTabsForLoadingState();
  }
}

function focusOsrSurface() {
  if (osrStage.classList.contains("hidden")) {
    return;
  }
  const target = osrCanvas.classList.contains("hidden") ? osrStage : osrCanvas;
  try {
    target.focus({ preventScroll: true });
  } catch {
  }
}

let navPaintPump = null;
let osrWheelPaintGateMs = 0;
let osrPaintAfterInputTimer = null;
let lastOsrPaintTickDurationMs = null;
let lastOsrChainHud = null;
let lastOsrPaintPath = "cpu-putImageData";
let osrBlitBitmap = null;
let macosOsrR3Gate = null;
let osrMetalPrimeGeneration = 0;
let lastCompositorPrimeMs = 0;
let lastCompositorAttachLabel = "";
let osrCompositorSession = false;
let lastCompositorFrameWxH = "";
let macosOsrCompositorGate = null;
let lastCompositorAttachProbe = null;
let lastCompositorAttachProbeMs = 0;
let compositorSessionStartedMs = 0;
let lastOsrChainOneToOne = false;
let lastResolutionChainProbe = null;
let lastResolutionChainProbeMs = 0;

const OSR_COMPOSITOR_SKIP_PAINT_PATHS = new Set([
  "tauri-live-surface",
  "tauri-window-present",
  "tauri-hw-present",
]);

const OSR_COMPOSITOR_PRESENT_PAINT_PATHS = new Set([
  "tauri-window-present",
  "tauri-hw-present",
]);

function osrCompositorSkipCanvas() {
  return OSR_COMPOSITOR_SKIP_PAINT_PATHS.has(lastOsrPaintPath);
}

function resetOsrCompositorSession() {
  osrCompositorSession = false;
  lastCompositorPrimeMs = 0;
  lastCompositorFrameWxH = "";
  lastCompositorAttachProbe = null;
  lastCompositorAttachProbeMs = 0;
  compositorSessionStartedMs = 0;
  delete osrStage?.dataset.osrCompositorAttachWired;
  delete osrStage?.dataset.osrCompositorFallback;
  osrCanvas?.classList.remove("osr-canvas--compositor-fallback");
}

async function ensureMacosOsrCompositorGate() {
  if (macosOsrCompositorGate) {
    return macosOsrCompositorGate;
  }
  try {
    macosOsrCompositorGate = await invoke("shell_osr_compositor_gate");
  } catch (err) {
    console.warn("shell_osr_compositor_gate", err);
  }
  return macosOsrCompositorGate;
}

async function maybeCompositorAttachProbe(r) {
  const path = r?.osr_full_shm_path;
  if (!path || !osrCompositorSession) {
    return;
  }
  const now = performance.now();
  if (now - lastCompositorAttachProbeMs < 2000) {
    return;
  }
  try {
    lastCompositorAttachProbe = await invoke("shell_osr_compositor_attach_probe", { path });
    lastCompositorAttachProbeMs = now;
    r.osr_compositor_attach_probe = lastCompositorAttachProbe;
    const probeWired =
      lastCompositorAttachProbe?.memfd_ok &&
      lastCompositorAttachProbe.paint_path === lastOsrPaintPath &&
      (lastCompositorAttachProbe.surface_present_ready ||
        !OSR_COMPOSITOR_PRESENT_PAINT_PATHS.has(lastOsrPaintPath));
    if (probeWired) {
      osrStage.dataset.osrCompositorAttachWired = "1";
    } else {
      delete osrStage.dataset.osrCompositorAttachWired;
    }
    if (document.documentElement.dataset.explorerDevpanels === "1") {
      updateOsrChainHud({ render: r, paintPath: lastOsrPaintPath });
    }
  } catch (err) {
    console.warn("shell_osr_compositor_attach_probe", err);
  }
}

async function syncCompositorViewportForPresent() {
  await refreshShellDeviceScale();
  const { w, h } = measureOsrViewportDip();
  const deviceScale = osrDeviceScale();
  const key = `${w}x${h}@${deviceScale}`;
  if (key !== lastOsrViewportSyncKey) {
    await syncOsrViewportToShell({ repaint: false });
  }
}

function osrCompositorBootstrapEligible(r) {
  return osrMustUseFullShmDisplay(r) || Boolean(r?.osr_frame_ready);
}

function restoreCompositorPaintFromRender(r) {
  if (!r?.osr_compositor_paint_path) {
    return false;
  }
  if (!OSR_COMPOSITOR_SKIP_PAINT_PATHS.has(r.osr_compositor_paint_path)) {
    return false;
  }
  lastOsrPaintPath = r.osr_compositor_paint_path;
  if (r.osr_compositor_attach_summary) {
    lastCompositorAttachLabel = r.osr_compositor_attach_summary;
  }
  return true;
}

function compositorPrimeIntervalMs() {
  if (
    lastOsrPaintPath === "tauri-hw-present" ||
    lastOsrPaintPath === "tauri-window-present"
  ) {
    return 16;
  }
  return 32;
}

function syncOsrCompositorChrome() {
  if (!osrStage) {
    return;
  }
  if (osrCompositorSkipCanvas()) {
    osrStage.dataset.osrCompositor = lastOsrPaintPath;
    osrCanvas.classList.add("osr-canvas--compositor-live");
    if (OSR_COMPOSITOR_PRESENT_PAINT_PATHS.has(lastOsrPaintPath)) {
      osrCanvas.classList.add("osr-canvas--compositor-present");
      osrCanvas.classList.add("osr-canvas--bypass-present");
      osrStage.classList.add("osr-stage--surface-attached");
      if (lastCompositorAttachLabel) {
        osrStage.dataset.osrSurfaceAttach = lastCompositorAttachLabel.slice(0, 64);
      }
    } else {
      osrCanvas.classList.remove("osr-canvas--compositor-present");
      osrCanvas.classList.remove("osr-canvas--bypass-present");
      osrStage.classList.remove("osr-stage--surface-attached");
      delete osrStage.dataset.osrSurfaceAttach;
    }
  } else {
    delete osrStage.dataset.osrCompositor;
    osrCanvas.classList.remove("osr-canvas--compositor-live");
    osrCanvas.classList.remove("osr-canvas--compositor-present");
    osrCanvas.classList.remove("osr-canvas--bypass-present");
    osrStage.classList.remove("osr-stage--surface-attached");
    delete osrStage.dataset.osrSurfaceAttach;
  }
}

function layoutOsrCompositorWithoutBlit(width, height) {
  const key = `${width}x${height}`;
  if (key !== lastCompositorFrameWxH) {
    osrCanvas.width = width;
    osrCanvas.height = height;
    lastCompositorFrameWxH = key;
  }
  const oneToOne = fitOsrCanvasCssSize(osrCanvas, width, height);
  lastOsrChainOneToOne = oneToOne;
  updateOsrChainHud({ oneToOne, paintPath: lastOsrPaintPath });
}

function layoutCompositorViewportChain(r, fw, fh) {
  const viewPx = osrDisplayMaxPixels();
  const pixelW = fw > 0 ? fw : viewPx.w;
  const pixelH = fh > 0 ? fh : viewPx.h;
  const attachWired = osrStage?.dataset?.osrCompositorAttachWired === "1";
  const layoutW = attachWired ? viewPx.w : pixelW;
  const layoutH = attachWired ? viewPx.h : pixelH;
  layoutOsrStage(r, {
    fullRes: true,
    displayWidth: layoutW,
    displayHeight: layoutH,
  });
  if (osrCanvas.width > 0 || layoutW > 0) {
    layoutOsrCompositorWithoutBlit(layoutW, layoutH);
  }
  return lastOsrChainOneToOne;
}

async function compositorVisibleFallbackIfNeeded(r) {
  const path = r?.osr_full_shm_path;
  if (!path || !osrCompositorSession || osrStage?.dataset.osrCompositorAttachWired === "1") {
    return false;
  }
  if (osrStage.dataset.osrCompositorFallback === "1") {
    return true;
  }
  const waited = performance.now() - compositorSessionStartedMs;
  if (waited < 480) {
    return false;
  }
  try {
    const blank = await invoke("shell_osr_shm_blank_check", { path });
    if (blank?.blank_ratio != null && blank.blank_ratio > 0.92) {
      return false;
    }
    const shmFrame = await readOsrShmWithRetry(path, r, 4);
    const b64 = shmFrame.bgra_base64 ?? shmFrame.bgra;
    if (!b64) {
      return false;
    }
    const raw = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0));
    osrCanvas.classList.remove("osr-canvas--bypass-present");
    osrCanvas.classList.add("osr-canvas--compositor-fallback");
    blitBgraToCanvasSync(osrCanvas, raw, shmFrame.width, shmFrame.height);
    osrStage.dataset.osrCompositorFallback = "1";
    syncOsrCompositorChrome();
    return true;
  } catch (err) {
    console.warn("compositorVisibleFallbackIfNeeded", err);
  }
  return false;
}

async function maybeResolutionChainProbe(r) {
  const path = r?.osr_full_shm_path;
  if (!path || !r?.frame_width) {
    return;
  }
  const now = performance.now();
  if (now - lastResolutionChainProbeMs < 1500) {
    return;
  }
  try {
    const dip = measureOsrViewportDip();
    const chain = await invoke("shell_osr_resolution_chain_probe", {
      path,
      frameWidth: r.frame_width,
      frameHeight: r.frame_height,
      viewWidth: dip.w,
      viewHeight: dip.h,
      deviceScale: osrDeviceScale(),
    });
    lastResolutionChainProbe = chain;
    lastResolutionChainProbeMs = now;
    lastOsrChainOneToOne = Boolean(chain?.chain_one_to_one);
    if (chain?.black_frame_gate) {
      markOsrBlackFrameGate(true);
      if (osrFluidityCoalesceEnabled && r) {
        void kickOsrPaintBurst(
          { tab_kind: "web", use_iframe: false, render: r },
          { force: true, ticks: OSR_REFRESH_PAINT_BURST_TICKS },
        );
      }
    } else {
      markOsrBlackFrameGate(false);
      if (!document.documentElement.dataset.navPending) {
        setOsrLoading(false);
      }
    }
    if (document.documentElement.dataset.explorerDevpanels === "1") {
      updateOsrChainHud({ render: r, oneToOne: lastOsrChainOneToOne });
    }
    try {
      const smokeOn = await invoke("shell_osr_gui_smoke_enabled");
      if (smokeOn && chain?.chain_one_to_one) {
        const surfaceVisible = osrStage?.dataset?.osrSurfaceVisible === "1";
        await invoke("shell_osr_gui_smoke_hud_record", {
          chainOneToOne: true,
          surfaceVisible,
        });
        await invoke("shell_osr_gui_smoke_maybe_exit");
      }
    } catch (smokeErr) {
      console.warn("shell_osr_gui_smoke_hud_record", smokeErr);
    }
  } catch (err) {
    console.warn("shell_osr_resolution_chain_probe", err);
  }
}

async function maybeArm64CompositorSignoffAfterLvosPaint(r, shmPath) {
  let gate;
  try {
    gate = await ensureMacosOsrCompositorGate();
  } catch {
    return;
  }
  if (!gate?.production_capable) {
    return;
  }
  document.documentElement.dataset.cpf2OsrArm64Compositor =
    CPF2_OSR_ARM64_COMPOSITOR_CONTRACT;
  const meta = { ...r, osr_full_shm_path: shmPath ?? r.osr_full_shm_path };
  void maybeCompositorAttachProbe(meta);
  void confirmCompositorSurfaceVisible(meta);
}

async function confirmCompositorSurfaceVisible(r) {
  const path = r?.osr_full_shm_path;
  if (!path || osrStage?.dataset?.osrCompositorAttachWired !== "1") {
    return;
  }
  if (osrStage.dataset.osrSurfaceVisible === "1") {
    return;
  }
  try {
    if (lastOsrPaintPath === "tauri-window-present") {
      const view = await invoke("stage_osr_gpu_window_present_view", { path });
      if (view?.swapchain_present_label || view?.window_present_label) {
        osrStage.dataset.osrSurfaceVisible = "1";
      }
    } else if (lastOsrPaintPath === "tauri-hw-present") {
      const view = await invoke("stage_osr_gpu_hw_present_view", { path });
      if (view?.hw_present_hook || view?.hw_present_label) {
        osrStage.dataset.osrSurfaceVisible = "1";
      }
    } else if (lastOsrPaintPath === "tauri-live-surface") {
      const view = await invoke("stage_osr_gpu_live_surface_view", { path });
      if (view?.live_surface_label || view?.window_attach_label) {
        osrStage.dataset.osrSurfaceVisible = "1";
      }
    }
    if (document.documentElement.dataset.explorerDevpanels === "1") {
      updateOsrChainHud({ render: r });
    }
    if (osrStage.dataset.osrSurfaceVisible === "1") {
      try {
        const smokeOn = await invoke("shell_osr_gui_smoke_enabled");
        if (smokeOn) {
          await invoke("shell_osr_gui_smoke_hud_record", {
            chainOneToOne: lastOsrChainOneToOne,
            surfaceVisible: true,
          });
          await invoke("shell_osr_gui_smoke_maybe_exit");
        }
      } catch (smokeErr) {
        console.warn("confirmCompositorSurfaceVisible smoke", smokeErr);
      }
    }
  } catch (err) {
    console.warn("confirmCompositorSurfaceVisible", err);
  }
}

function stopNavPendingPaintPump() {
  if (navPaintPump != null) {
    clearInterval(navPaintPump);
    navPaintPump = null;
  }
}

let lastShellDeviceScaleRefreshMs = 0;
let osrCefPaintTickCounter = 0;

async function refreshShellDeviceScaleThrottled() {
  const now = performance.now();
  if (
    cachedShellDeviceScale != null &&
    now - lastShellDeviceScaleRefreshMs < SHELL_DEVICE_SCALE_TTL_MS
  ) {
    return;
  }
  await refreshShellDeviceScale();
  lastShellDeviceScaleRefreshMs = now;
}

/** Intel canvas OSR: disk LVOS → canvas (IPC yok); fused Hz için live_frame örnekleri. */
async function presentOsrLiveFrameFromCachedShm() {
  if (presentOsrLiveFrameFromCachedShmFast()) {
    return true;
  }
  const r = lastOsrLayoutRender;
  if (
    !r?.osr_full_shm_path ||
    osrCompositorSession ||
    !renderMetaReadyForDisplay(r) ||
    osrStage.classList.contains("hidden") ||
    osrCanvas.classList.contains("hidden")
  ) {
    return false;
  }
  if (!renderMatchesActiveShellTab(r)) {
    return false;
  }
  try {
    const { w, h } = osrShmReadCaps(r);
    const shmFrame = await invoke("read_osr_shm_display", {
      path: r.osr_full_shm_path,
      maxWidth: w,
      maxHeight: h,
      frameWidth: r.frame_width ?? 0,
      frameHeight: r.frame_height ?? 0,
    });
    if (await paintShmFrameOntoCanvas(r, shmFrame)) {
      notifyOsrFluidityLiveFrame();
      return true;
    }
  } catch (err) {
    console.warn("presentOsrLiveFrameFromCachedShm", err);
  }
  return false;
}

/** R-7: çoğu kare shm blit; arada CEF paint_tick ile güncel kare + pump. */
async function invokeOsrLivePresentLoop() {
  const liveRender = lastOsrLayoutRender;
  if (liveRender && !renderMatchesActiveShellTab(liveRender)) {
    discardStaleOsrLayoutForTab(shellActiveTabId());
    return null;
  }
  osrCefPaintTickCounter += 1;
  const forcePump =
    document.documentElement.dataset.osrBlackFrameGate === "1" ||
    document.documentElement.dataset.osrLoading === "1" ||
    document.documentElement.dataset.navPending === "1";
  const pumpCef =
    forcePump || osrCefPaintTickCounter % OSR_CEF_PAINT_TICK_INTERVAL === 0;
  if (pumpCef) {
    const render = await invokeOsrPaintTick();
    if (render) {
      await applyRenderPreview(render);
    }
    return render;
  }
  if (presentOsrLiveFrameFromCachedShmFast()) {
    return lastOsrLayoutRender;
  }
  await presentOsrLiveFrameFromCachedShm();
  return lastOsrLayoutRender;
}

/** DMG’de paint tick önce DPR + viewport (1x/2x) senkron olmalı. */
async function invokeOsrPaintTick() {
  const t0 = performance.now();
  await refreshShellDeviceScaleThrottled();
  const { w, h } = measureOsrViewportDip();
  const deviceScale = osrDeviceScale();
  const key = `${w}x${h}@${deviceScale}`;
  if (key !== lastOsrViewportSyncKey) {
    await syncOsrViewportToShell({ repaint: false });
  }
  const result = await invoke("osr_paint_tick");
  lastOsrPaintTickDurationMs = Math.round(performance.now() - t0);
  if (result) {
    updateOsrChainHud({ render: result });
  }
  return result;
}

function updateOsrChainHud({
  render = null,
  oneToOne = null,
  shmPath = null,
  paintPath = null,
} = {}) {
  const hud = document.getElementById("osr-chain-hud");
  if (!hud || document.documentElement.dataset.explorerDevpanels !== "1") {
    hud?.classList.add("hidden");
    hud?.setAttribute("hidden", "");
    return;
  }
  if (osrStage.classList.contains("hidden")) {
    hud.classList.add("hidden");
    hud.setAttribute("hidden", "");
    return;
  }
  const meta = render ?? lastOsrLayoutRender;
  const dip = measureOsrViewportDip();
  const dpr = osrDeviceScale();
  const cw = osrCanvas.width || 0;
  const ch = osrCanvas.height || 0;
  const fw = meta?.frame_width ?? 0;
  const fh = meta?.frame_height ?? 0;
  const oto =
    oneToOne != null ? oneToOne : cw > 0 && ch > 0 ? osrCanvasOneToOne(cw, ch) : false;
  const snapshot = {
    viewDip: `${dip.w}×${dip.h}`,
    dpr: Number(dpr.toFixed(2)),
    targetPx: `${Math.round(dip.w * dpr)}×${Math.round(dip.h * dpr)}`,
    frame: `${fw}×${fh}`,
    canvasPx: `${cw}×${ch}`,
    oneToOne: oto,
    tickMs: lastOsrPaintTickDurationMs,
    shm: shmPath ?? meta?.osr_full_shm_path ?? null,
    backend: meta?.paint_backend ?? "",
    paintPath: paintPath ?? lastOsrPaintPath,
  };
  const hudPaintPath = snapshot.paintPath ?? lastOsrPaintPath;
  const line = [
    `view ${snapshot.viewDip} @${snapshot.dpr} → ${snapshot.targetPx}`,
    `frame ${snapshot.frame} · canvas ${snapshot.canvasPx}`,
    `1:1 ${snapshot.oneToOne ? "yes" : "no"}`,
    lastResolutionChainProbe?.chain_one_to_one ? "chain-1:1" : "",
    lastOsrChainOneToOne && (osrCompositorSession || snapshot.oneToOne) ? "chain-ok" : "",
    `paint ${hudPaintPath}`,
    osrCompositorSession ? "compositor-only" : "",
    macosOsrCompositorGate?.production_capable ? "surface-capable" : "",
    lastCompositorAttachProbe?.memfd_ok
      ? `probe ${lastCompositorAttachProbe.paint_path ?? "?"}`
      : "",
    osrStage?.dataset.osrCompositorAttachWired === "1" ? "attach-wired" : "",
    osrStage?.dataset.osrSurfaceVisible === "1" ? "surface-visible" : "",
    lastCompositorAttachLabel ? `attach ${lastCompositorAttachLabel.slice(0, 36)}` : "",
    snapshot.tickMs != null ? `tick ${snapshot.tickMs}ms` : "tick —",
    snapshot.shm ? "shm ✓" : "shm —",
    snapshot.backend ? snapshot.backend.slice(0, 40) : "",
  ]
    .filter(Boolean)
    .join(" · ");
  if (lastOsrChainHud === line) {
    return;
  }
  lastOsrChainHud = line;
  hud.textContent = line;
  hud.classList.remove("hidden");
  hud.removeAttribute("hidden");
}

async function tryNavPendingActiveShmFastPaint() {
  if (document.documentElement.dataset.navPending !== "1") {
    return false;
  }
  let probe;
  try {
    probe = await invoke("shell_active_osr_shm_probe");
  } catch {
    return false;
  }
  if (!probe?.readable || !probe.path) {
    return false;
  }
  const blank = probe.blank_ratio ?? 1;
  if (blank > OSR_BLANK_FRAME_MAX_RATIO) {
    return false;
  }
  const renderMeta = {
    osr_full_shm_path: probe.path,
    frame_width: probe.width,
    frame_height: probe.height,
    paint_backend: "cef-embed",
    osr_frame_ready: true,
  };
  if (!renderMatchesActiveShellTab(renderMeta)) {
    return false;
  }
  try {
    const { w, h } = osrShmReadCaps(renderMeta);
    const shmFrame = await invoke("read_osr_shm_display", {
      path: probe.path,
      maxWidth: w,
      maxHeight: h,
      frameWidth: probe.width,
      frameHeight: probe.height,
    });
    revealProgressiveNavOsrSurface();
    if (await paintShmFrameOntoCanvas(renderMeta, shmFrame)) {
      notifyOsrFluidityLiveFrame();
      return true;
    }
  } catch (err) {
    console.warn("tryNavPendingActiveShmFastPaint", err);
  }
  return false;
}

async function navPendingPaintPumpTick() {
  const pending =
    document.documentElement.dataset.navPending === "1" ||
    document.documentElement.dataset.osrBlackFrameGate === "1";
  if (!pending) {
    stopNavPendingPaintPump();
    return;
  }
  try {
    if (await tryNavPendingActiveShmFastPaint()) {
      markOsrBlackFrameGate(false);
      setOsrLoading(false);
      if (document.documentElement.dataset.navPending === "1") {
        delete document.documentElement.dataset.navPending;
        syncShellNavLoadingChrome(false);
      }
      stopNavPendingPaintPump();
      return;
    }
    const render = await invokeOsrPaintTick();
    if (render && (await paintOsrFromRender(render))) {
      revealProgressiveNavOsrSurface();
      markOsrBlackFrameGate(false);
      setOsrLoading(false);
      if (document.documentElement.dataset.navPending === "1") {
        delete document.documentElement.dataset.navPending;
        syncShellNavLoadingChrome(false);
      }
      stopNavPendingPaintPump();
      return;
    }
    const view = await invoke("shell_current_navigate_view");
    if (view?.render && renderMetaReadyForDisplay(view.render)) {
      await applyNavigateView(view);
      if (
        document.documentElement.dataset.osrBlackFrameGate !== "1" &&
        !osrStage.classList.contains("hidden") &&
        osrCanvas.width > 0
      ) {
        markOsrBlackFrameGate(false);
        setOsrLoading(false);
        delete document.documentElement.dataset.navPending;
        syncShellNavLoadingChrome(false);
        stopNavPendingPaintPump();
      }
    }
  } catch (err) {
    console.warn("navPaintPump", err);
  }
}

function startNavPendingPaintPump() {
  stopNavPendingPaintPump();
  markShellNavPendingPaintS2();
  void navPendingPaintPumpTick();
  navPaintPump = setInterval(() => {
    void navPendingPaintPumpTick();
  }, OSR_NAV_PENDING_PUMP_MS);
}

async function reportWheelScrollJankSample(durationMs) {
  if (durationMs == null || durationMs <= OSR_JANK_FRAME_BUDGET_MS) {
    return;
  }
  try {
    await invoke("shell_osr_scroll_jank_sample", { durationMs });
  } catch (err) {
    console.warn("reportWheelScrollJankSample", err);
  }
}

function scheduleOsrPaintAfterInput() {
  if (!osrFluidityCoalesceEnabled) {
    return;
  }
  const now = performance.now();
  if (now - osrWheelPaintGateMs < OSR_WHEEL_COALESCE_MS) {
    return;
  }
  osrWheelPaintGateMs = now;
  if (osrPaintAfterInputTimer != null) {
    return;
  }
  osrPaintAfterInputTimer = window.setTimeout(() => {
    osrPaintAfterInputTimer = null;
    void (async () => {
      try {
        const render = await invokeOsrPaintTick();
        if (render && renderMatchesActiveShellTab(render)) {
          await applyRenderPreview(render);
        }
        await reportWheelScrollJankSample(lastOsrPaintTickDurationMs);
      } catch (err) {
        console.warn("scheduleOsrPaintAfterInput", err);
      }
    })();
  }, OSR_WHEEL_COALESCE_MS);
}

async function refreshShellDeviceScale() {
  try {
    const scale = await invoke("shell_osr_device_scale");
    const n = Number(scale);
    if (Number.isFinite(n) && n >= 1) {
      cachedShellDeviceScale = Math.min(3, n);
    }
  } catch {
    /* web vitrin / ön izleme */
  }
}

function osrDeviceScale() {
  const web = Number(window.devicePixelRatio);
  const webDpr = Number.isFinite(web) && web >= 1 ? Math.min(3, web) : 1;
  if (cachedShellDeviceScale != null && cachedShellDeviceScale >= 1) {
    const shell = cachedShellDeviceScale;
    return Math.abs(shell - webDpr) > 0.05 ? shell : webDpr;
  }
  return webDpr;
}

function markOsrDprStressViewportResync() {
  document.documentElement.dataset.cpf2OsrDprStress = CPF2_OSR_DPR_STRESS_CONTRACT;
  markOsrResizeGhostHold();
}

function watchOsrDprChanges() {
  const onDprStep = () => {
    lastOsrViewportSyncKey = "";
    cachedShellDeviceScale = null;
    markOsrDprStressViewportResync();
    void refreshShellDeviceScale().then(() => scheduleOsrViewportSync({ repaint: true }));
    armDprMediaQuery();
  };
  const armDprMediaQuery = () => {
    const dpr = window.devicePixelRatio || 1;
    const media = `(resolution: ${dpr}dppx)`;
    if (osrDprMedia?.media === media) {
      return;
    }
    osrDprMedia?.mql?.removeEventListener("change", onDprStep);
    const mql = window.matchMedia(media);
    mql.addEventListener("change", onDprStep);
    osrDprMedia = { media, mql };
  };
  armDprMediaQuery();
  if (window.visualViewport) {
    window.visualViewport.addEventListener(
      "resize",
      () => {
        markOsrDprStressViewportResync();
        scheduleOsrViewportSync({ repaint: true });
      },
      { passive: true },
    );
  }
}

function quantizeOsrDim(px) {
  const q = OSR_VIEWPORT_QUANTUM;
  return Math.max(q, Math.round(px / q) * q);
}

function measureOsrViewportDip() {
  const vp = document.querySelector(".viewport");
  if (!vp) {
    return { w: 1280, h: 720 };
  }
  const premium = document.documentElement.dataset.productShell === "premium-v2";
  const captionReserve =
    premium && document.documentElement.dataset.explorerDevpanels !== "1" ? 0 : 36;
  const pad = premium ? 0 : 16;
  return {
    w: Math.min(
      OSR_DISPLAY_MAX_W,
      quantizeOsrDim(Math.min(2560, Math.floor(vp.clientWidth - pad))),
    ),
    h: Math.min(
      OSR_DISPLAY_MAX_H,
      quantizeOsrDim(
        Math.max(240, Math.min(1600, Math.floor(vp.clientHeight - pad - captionReserve))),
      ),
    ),
  };
}

function osrDisplayMaxPixels() {
  const dip = measureOsrViewportDip();
  const dpr = osrDeviceScale();
  return {
    w: Math.min(OSR_DISPLAY_MAX_W, Math.max(320, Math.round(dip.w * dpr))),
    h: Math.min(OSR_DISPLAY_MAX_H, Math.max(240, Math.round(dip.h * dpr))),
  };
}

function osrViewportMaxSize() {
  const dip = measureOsrViewportDip();
  return {
    w: Math.min(OSR_DISPLAY_MAX_W, dip.w),
    h: Math.min(OSR_DISPLAY_MAX_H, dip.h),
  };
}

async function syncOsrViewportToShell({ repaint = false } = {}) {
  await refreshShellDeviceScale();
  const { w, h } = measureOsrViewportDip();
  const deviceScale = osrDeviceScale();
  const key = `${w}x${h}@${deviceScale}`;
  if (key === lastOsrViewportSyncKey) {
    endOsrResizeGhostHold();
    return;
  }
  lastOsrViewportSyncKey = key;
  try {
    await invoke("shell_set_osr_viewport", {
      widthDip: w,
      heightDip: h,
      deviceScale,
    });
    if (repaint && !osrStage.classList.contains("hidden")) {
      const render = await invoke("osr_paint_tick");
      if (render) {
        await paintOsrFromRender(render);
      }
    }
  } catch (err) {
    console.warn("syncOsrViewportToShell", err);
  } finally {
    endOsrResizeGhostHold();
  }
}

function scheduleOsrViewportSync({ repaint = false, force = false } = {}) {
  if (!force && !osrViewportPeriodicSyncEnabled) {
    return;
  }
  if (osrViewportSyncTimer != null) {
    clearTimeout(osrViewportSyncTimer);
  }
  osrViewportSyncTimer = setTimeout(() => {
    osrViewportSyncTimer = null;
    syncOsrViewportToShell({ repaint });
  }, OSR_VIEWPORT_SYNC_MS);
}

function layoutOsrStage(render, { fullRes = false, displayWidth = 0, displayHeight = 0 } = {}) {
  if (render) {
    lastOsrLayoutRender = render;
  }
  const meta = render ?? lastOsrLayoutRender;
  if (!meta) {
    return;
  }
  // Display pixels (canvas / SHM) drive layout — not stale CEF buffer meta when they differ.
  const fw = displayWidth > 0 ? displayWidth : meta.frame_width || 1;
  const fh = displayHeight > 0 ? displayHeight : meta.frame_height || 1;
  const premium = document.documentElement.dataset.productShell === "premium-v2";
  const { w: maxW, h: maxH } = osrViewportMaxSize();
  if (premium) {
    osrStage.style.width = "100%";
    osrStage.style.maxWidth = "100%";
    osrStage.style.height = "100%";
    osrStage.style.maxHeight = "100%";
    osrStage.style.minHeight = "0";
  } else {
    const scale = Math.min(maxW / fw, maxH / fh);
    const stageW = Math.max(1, Math.round(fw * scale));
    const stageH = Math.max(1, Math.round(fh * scale));
    osrStage.style.width = `${stageW}px`;
    osrStage.style.height = `${stageH}px`;
  }
  if (document.documentElement.dataset.explorerDevpanels === "1" && osrCaption) {
    const pw = fullRes ? fw : meta.osr_preview_width;
    const ph = fullRes ? fh : meta.osr_preview_height;
    osrCaption.textContent = t("osr-caption-frame", {
      fw,
      fh,
      pw,
      ph,
      fmt: meta.osr_pixel_format,
    });
  } else if (osrCaption) {
    osrCaption.textContent = "";
  }
  updateOsrChainHud({
    render: meta,
    shmPath: fullRes && displayWidth > 0 ? meta?.osr_full_shm_path : undefined,
  });
}

window.addEventListener(
  "resize",
  () => {
    markOsrResizeGhostHold();
    scheduleOsrViewportSync({ repaint: true });
    if (lastOsrLayoutRender && !osrStage.classList.contains("hidden")) {
      layoutOsrStage();
    }
  },
  { passive: true },
);

function isBgraFrameMostlyBlank(raw, width, height) {
  const pixels = width * height;
  if (!pixels || raw.length < pixels * 4) {
    return true;
  }
  const step = pixels > 40_000 ? 16 : 1;
  let blank = 0;
  let sampled = 0;
  for (let i = 0; i < pixels; i += step) {
    const s = i * 4;
    const b = raw[s];
    const g = raw[s + 1];
    const r = raw[s + 2];
    const a = raw[s + 3];
    sampled += 1;
    if (a < 8 || (r < 12 && g < 12 && b < 12)) {
      blank += 1;
    }
  }
  return blank / sampled > 0.92;
}

function osrCanvasOneToOne(pixelWidth, pixelHeight) {
  const dip = measureOsrViewportDip();
  const dpr = osrDeviceScale();
  const targetPxW = Math.round(dip.w * dpr);
  const targetPxH = Math.round(dip.h * dpr);
  const tol = Math.max(2, Math.round(dpr));
  const wMatch = Math.abs(pixelWidth - targetPxW) <= tol;
  const hMatch = Math.abs(pixelHeight - targetPxH) <= tol;
  return wMatch && hMatch;
}

function fitOsrCanvasCssSize(canvas, pixelWidth, pixelHeight) {
  const oneToOne = osrCanvasOneToOne(pixelWidth, pixelHeight);
  const dip = measureOsrViewportDip();
  canvas.style.width = oneToOne ? `${dip.w}px` : "100%";
  canvas.style.height = oneToOne ? `${dip.h}px` : "100%";
  canvas.style.margin = "0";
  canvas.style.alignSelf = oneToOne ? "flex-start" : "stretch";
  return oneToOne;
}

function copyBgraToRgbaImageData(raw, imageData) {
  const dest = imageData.data;
  const pixels = Math.min(raw.length / 4, dest.length / 4);
  for (let i = 0; i < pixels; i++) {
    const s = i * 4;
    dest[s] = raw[s + 2];
    dest[s + 1] = raw[s + 1];
    dest[s + 2] = raw[s];
    dest[s + 3] = raw[s + 3];
  }
}

function blitBgraToCanvasSync(canvas, raw, width, height) {
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d", { alpha: false, desynchronized: true });
  const oneToOne = fitOsrCanvasCssSize(canvas, width, height);
  lastOsrPaintPath = "cpu-putImageData";
  updateOsrChainHud({ oneToOne, paintPath: lastOsrPaintPath });
  ctx.imageSmoothingEnabled = !oneToOne;
  const imageData = ctx.createImageData(width, height);
  copyBgraToRgbaImageData(raw, imageData);
  ctx.putImageData(imageData, 0, 0);
}

async function blitBgraToCanvas(canvas, raw, width, height) {
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d", { alpha: false, desynchronized: true });
  const oneToOne = fitOsrCanvasCssSize(canvas, width, height);
  ctx.imageSmoothingEnabled = !oneToOne;
  const imageData = ctx.createImageData(width, height);
  copyBgraToRgbaImageData(raw, imageData);
  if (typeof createImageBitmap === "function" && width * height >= 40_000) {
    try {
      osrBlitBitmap?.close?.();
      osrBlitBitmap = await createImageBitmap(imageData);
      ctx.clearRect(0, 0, width, height);
      ctx.drawImage(osrBlitBitmap, 0, 0);
      lastOsrPaintPath = "cpu-bitmap";
      updateOsrChainHud({ oneToOne, paintPath: lastOsrPaintPath });
      return;
    } catch (err) {
      console.warn("createImageBitmap blit", err);
    }
  }
  lastOsrPaintPath = "cpu-putImageData";
  updateOsrChainHud({ oneToOne, paintPath: lastOsrPaintPath });
  ctx.putImageData(imageData, 0, 0);
}

async function ensureMacosOsrR3Gate() {
  if (macosOsrR3Gate != null) {
    return macosOsrR3Gate;
  }
  try {
    macosOsrR3Gate = await invoke("macos_osr_r3_status");
  } catch {
    macosOsrR3Gate = { applicable: false, r3_production_ready: false };
  }
  return macosOsrR3Gate;
}

async function primeMacosMetalOsrFromShm(path, render, { memfdOnly = false } = {}) {
  if (!path) {
    return;
  }
  const gate = await ensureMacosOsrR3Gate();
  if (!gate?.r3_production_ready) {
    return;
  }
  const gen = (osrMetalPrimeGeneration += 1);
  try {
    const cmd = memfdOnly
      ? "shell_osr_compositor_present_tick"
      : "shell_osr_external_texture_prime";
    const prime = await invoke(cmd, { path });
    if (gen !== osrMetalPrimeGeneration) {
      return;
    }
    if (prime?.paint_path) {
      lastOsrPaintPath = prime.paint_path;
      if (prime.compositor_bypass_canvas) {
        osrCanvas.classList.add("osr-canvas--bypass-present");
      }
      if (osrCompositorSkipCanvas()) {
        osrCompositorSession = true;
      }
    }
    if (prime?.attach_summary) {
      lastCompositorAttachLabel = prime.attach_summary;
    }
    if (render && prime) {
      render.osr_compositor_paint_path = prime.paint_path;
      render.osr_compositor_attach_summary =
        prime.attach_summary ?? (lastCompositorAttachLabel || null);
    }
    if (prime?.hw_present_hook) {
      lastCompositorAttachLabel = prime.hw_present_hook;
    } else if (prime?.window_present_attach_label) {
      lastCompositorAttachLabel = prime.window_present_attach_label;
    } else if (prime?.live_surface_attach_label) {
      lastCompositorAttachLabel = prime.live_surface_attach_label;
    }
    if (prime?.texture_stage) {
      if (render) {
        render.osr_macos_metal_product = {
          gate: prime.gate,
          product_path: prime.product_path,
          texture_stage: prime.texture_stage,
        };
        render.osr_gpu_texture = prime.texture_stage;
      }
      updateOsrChainHud({
        render,
        paintPath: lastOsrPaintPath,
      });
      syncOsrCompositorChrome();
    }
    lastCompositorPrimeMs = performance.now();
    return prime;
  } catch (err) {
    const msg = String(err);
    if (memfdOnly && !msg.includes("LERTIVAINT_OSR_GPU") && !msg.includes("not macOS")) {
      return primeMacosMetalOsrFromShm(path, render, { memfdOnly: false });
    }
    if (!msg.includes("LERTIVAINT_OSR_GPU") && !msg.includes("not macOS")) {
      console.warn("primeMacosMetalOsrFromShm", err);
    }
  }
  return null;
}

async function paintCompositorPresentTick(r) {
  const path = r?.osr_full_shm_path;
  if (!path) {
    return false;
  }
  restoreCompositorPaintFromRender(r);
  await ensureMacosOsrCompositorGate();
  await syncCompositorViewportForPresent();
  if (!osrCompositorSkipCanvas()) {
    if (!osrCompositorBootstrapEligible(r)) {
      return false;
    }
    const gate = await ensureMacosOsrR3Gate();
    if (!gate?.r3_production_ready || !osrCefEmbedBackend(r)) {
      return false;
    }
    const boot = await primeMacosMetalOsrFromShm(path, r);
    if (!boot || !osrCompositorSkipCanvas()) {
      return false;
    }
    void maybeCompositorAttachProbe(r);
  }
  const now = performance.now();
  const needsPrime = now - lastCompositorPrimeMs >= compositorPrimeIntervalMs();
  if (needsPrime) {
    await primeMacosMetalOsrFromShm(path, r, { memfdOnly: true });
    void maybeCompositorAttachProbe(r);
  }
  const fw = r.frame_width || osrCanvas.width || 1;
  const fh = r.frame_height || osrCanvas.height || 1;
  if (!layoutCompositorViewportChain(r, fw, fh) && needsPrime && osrCanvas.width <= 0) {
    return false;
  }
  await compositorVisibleFallbackIfNeeded(r);
  void maybeResolutionChainProbe(r);
  void confirmCompositorSurfaceVisible(r);
  syncOsrCompositorChrome();
  osrStage.classList.remove("hidden");
  osrCanvas.classList.remove("hidden");
  frame.classList.add("hidden");
  clearNavError();
  if (renderStatus) {
    renderStatus.classList.add("hidden");
  }
  setOsrLoading(false);
  focusOsrSurface();
  if (!osrCompositorSkipCanvas()) {
    osrCompositorSession = false;
    return false;
  }
  osrCompositorSession = true;
  if (!compositorSessionStartedMs) {
    compositorSessionStartedMs = performance.now();
  }
  if (osrStage) {
    osrStage.dataset.osrCompositorLiveOnly = "1";
  }
  notifyOsrFluidityLiveFrame();
  return true;
}

function paintBgraPreview(canvas, base64, width, height) {
  if (!base64) {
    return false;
  }
  const raw = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
  if (raw.length < width * height * 4) {
    return false;
  }
  blitBgraToCanvasSync(canvas, raw, width, height);
  return true;
}

function osrShmReadCaps(renderMeta) {
  const fw = Number(renderMeta?.frame_width) || 0;
  const fh = Number(renderMeta?.frame_height) || 0;
  if (fw >= 400 && fh >= 300) {
    return { w: fw, h: fh };
  }
  return osrDisplayMaxPixels();
}

async function readOsrShmWithRetry(path, renderMeta, attempts = 12) {
  let lastErr;
  for (let i = 0; i < attempts; i += 1) {
    try {
      const { w, h } = osrShmReadCaps(renderMeta);
      return await invoke("read_osr_shm_display", {
        path,
        maxWidth: w,
        maxHeight: h,
        frameWidth: renderMeta?.frame_width ?? 0,
        frameHeight: renderMeta?.frame_height ?? 0,
      });
    } catch (err) {
      lastErr = err;
      await new Promise((resolve) => setTimeout(resolve, 80 + i * 60));
    }
  }
  throw lastErr;
}

async function fetchActiveOsrDisplayWithRetry(renderMeta, attempts = 5) {
  let lastErr;
  for (let i = 0; i < attempts; i += 1) {
    try {
      const { w, h } = osrShmReadCaps(renderMeta);
      return await invoke("shell_fetch_active_osr_display", {
        maxWidth: w,
        maxHeight: h,
      });
    } catch (err) {
      lastErr = err;
      await new Promise((resolve) => setTimeout(resolve, 80 + i * 60));
    }
  }
  throw lastErr;
}

function osrCefEmbedBackend(r) {
  const backend = r?.paint_backend ?? "";
  return backend.includes("cef-embed") || backend.includes("cef");
}

/** CEF üretim: 160×120 IPC önizleme tam kareyi uzak-masaüstü gibi gerer. */
function osrMustUseFullShmDisplay(r) {
  if (!osrCefEmbedBackend(r)) {
    return false;
  }
  const fw = Number(r?.frame_width) || 0;
  const fh = Number(r?.frame_height) || 0;
  const bytes = Number(r?.osr_byte_len) || 0;
  return fw >= 400 && fh >= 300 && bytes > 200_000;
}

function osrPreviewTooBlockyForFrame(r) {
  if (
    document.documentElement.dataset.navPending === "1" &&
    r?.osr_preview_bgra_base64 &&
    osrMustUseFullShmDisplay(r)
  ) {
    return false;
  }
  if (osrMustUseFullShmDisplay(r)) {
    return true;
  }
  const fw = Number(r?.frame_width) || 0;
  const fh = Number(r?.frame_height) || 0;
  const pw = Number(r?.osr_preview_width) || 0;
  const ph = Number(r?.osr_preview_height) || 0;
  if (fw < 400 || fh < 300) {
    return false;
  }
  if (!pw || !ph) {
    return true;
  }
  return pw < fw * 0.45 || ph < fh * 0.45;
}

async function paintShmFrameOntoCanvas(r, shmFrame, { fullRes = true } = {}) {
  revealProgressiveNavOsrSurface();
  const b64 = shmFrame.bgra_base64 ?? shmFrame.bgra;
  if (!b64) {
    return false;
  }
  const raw = Uint8Array.from(atob(b64), (c) => c.charCodeAt(0));
  if (isOsrShmMostlyBlank(raw)) {
    markOsrBlackFrameGate(true);
    return false;
  }
  markOsrBlackFrameGate(false);
  updateCpf3OsrShmDisplayCache(r, shmFrame, raw);
  const staged = {
    ...r,
    frame_width: shmFrame.width || r.frame_width,
    frame_height: shmFrame.height || r.frame_height,
  };
  layoutOsrStage(staged, { fullRes, displayWidth: shmFrame.width, displayHeight: shmFrame.height });
  if (document.documentElement.dataset.explorerDevpanels === "1" && osrCaption) {
    osrCaption.textContent += ` · ${t("osr-caption-fullres")}`;
  }
  osrCanvas.classList.add("osr-canvas--full");
  osrCanvas.classList.remove("osr-canvas--preview");
  const shmPath = r.osr_full_shm_path ?? shmFrame.path ?? null;
  await primeMacosMetalOsrFromShm(shmPath, staged);
  if (osrCompositorSkipCanvas() && osrCanvas.width > 0 && osrCanvas.height > 0) {
    layoutOsrCompositorWithoutBlit(shmFrame.width, shmFrame.height);
  } else {
    await blitBgraToCanvas(osrCanvas, raw, shmFrame.width, shmFrame.height);
  }
  syncOsrCompositorChrome();
  osrStage.classList.remove("hidden");
  osrCanvas.classList.remove("hidden");
  frame.classList.add("hidden");
  endShellProgressiveNavPaint();
  clearNavError();
  if (renderStatus) {
    renderStatus.classList.add("hidden");
  }
  setOsrLoading(false);
  focusOsrSurface();
  document.documentElement.dataset.cpf2OsrIntelLvos = CPF2_OSR_INTEL_LVOS_CONTRACT;
  document.documentElement.dataset.cpf2OsrMultiTabLvos =
    CPF2_OSR_MULTI_TAB_LVOS_CONTRACT;
  void maybeResolutionChainProbe({
    ...r,
    frame_width: shmFrame.width || r.frame_width,
    frame_height: shmFrame.height || r.frame_height,
    osr_full_shm_path: shmPath ?? r.osr_full_shm_path,
  });
  void maybeArm64CompositorSignoffAfterLvosPaint(r, shmPath);
  return true;
}

let osrLiveTimer = null;
let osrLiveGeneration = 0;
const OSR_LIVE_IDLE_MS = 400;
/** CPF-3: aktif OSR ~60 Hz hedefi (Intel CPU-OSR profili). */
const OSR_LIVE_ACTIVE_MS = 16;
/** CPF-3R-7 — kabuk canlı kare → fused Hz (`shell_osr_fluidity_live_frame`). */
const CPF3_FLUIDITY_OSR_COMPOSITOR_FUSION_CONTRACT =
  "cpf3-fluidity-osr-compositor-fusion-v1";
/** CPF-3R-7 Intel x86 — LVOS shm blit Hz; tam `osr_paint_tick` IPC seyrek (CEF pump). */
const CPF3_FLUIDITY_INTEL_SHM_LIVE_PRESENT_CONTRACT =
  "cpf3-fluidity-intel-shm-live-present-v1";
/** CPF-3R-7 — çoklu sekme: stale LVOS cache / live loop Hz sıfırla. */
const CPF3_FLUIDITY_TAB_SYNC_CONTRACT = "cpf3-fluidity-tab-sync-v1";
/** Her N canlı present’te bir CEF `paint_tick` (IPC maliyeti). */
const OSR_CEF_PAINT_TICK_INTERVAL = 3;
/** `lertiva_core::osr_shm::blank_pixel_ratio` ile aynı eşik (siyah ilk kare). */
const OSR_BLANK_FRAME_MAX_RATIO = 0.92;
/** Intel CPU-OSR: siyah karede paint_tick pompalama (`verify-explorer-osr-resolution-chain.mjs`). */
const CPF3_OSR_BLACK_FRAME_PUMP_CONTRACT = "cpf3-osr-black-frame-pump-v1";
const SHELL_DEVICE_SCALE_TTL_MS = 2000;

/** Rust `blank_pixel_ratio` ile uyumlu örneklemeli boş kare tespiti. */
function bgraBytesBlankRatio(raw) {
  if (!raw?.byteLength || raw.byteLength < 4) {
    return 1;
  }
  const pixels = Math.floor(raw.byteLength / 4);
  if (pixels <= 0) {
    return 1;
  }
  const step = pixels > 40_000 ? 16 : 1;
  let blank = 0;
  let sampled = 0;
  for (let i = 0; i < pixels; i += step) {
    const o = i * 4;
    if (o + 3 >= raw.byteLength) {
      break;
    }
    sampled += 1;
    const b = raw[o];
    const g = raw[o + 1];
    const r = raw[o + 2];
    const a = raw[o + 3];
    if (a < 8 || (r < 12 && g < 12 && b < 12)) {
      blank += 1;
    }
  }
  return sampled > 0 ? blank / sampled : 1;
}

function isOsrShmMostlyBlank(raw) {
  return bgraBytesBlankRatio(raw) > OSR_BLANK_FRAME_MAX_RATIO;
}

let osrBlackFrameWatchdogTimer = null;
const OSR_BLACK_FRAME_RECOVER_MS = 8000;

function markOsrBlackFrameGate(active) {
  if (active) {
    document.documentElement.dataset.osrBlackFrameGate = "1";
    document.documentElement.dataset.cpf3OsrBlackFramePump = CPF3_OSR_BLACK_FRAME_PUMP_CONTRACT;
    setOsrLoading(true);
    scheduleOsrBlackFrameWatchdog();
    return;
  }
  delete document.documentElement.dataset.osrBlackFrameGate;
  delete document.documentElement.dataset.cpf3OsrBlackFramePump;
  if (osrBlackFrameWatchdogTimer != null) {
    window.clearTimeout(osrBlackFrameWatchdogTimer);
    osrBlackFrameWatchdogTimer = null;
  }
}

function scheduleOsrBlackFrameWatchdog() {
  if (osrBlackFrameWatchdogTimer != null) {
    return;
  }
  osrBlackFrameWatchdogTimer = window.setTimeout(() => {
    osrBlackFrameWatchdogTimer = null;
    if (document.documentElement.dataset.osrBlackFrameGate !== "1") {
      return;
    }
  void (async () => {
      const loc = omnibox?.value?.trim();
      if (!loc || usesLocalStartPage(loc)) {
        return;
      }
      console.warn("osrBlackFrameWatchdog: refresh after sustained blank LVOS");
      markOsrBlackFrameGate(true);
      try {
        await syncOsrViewportToShell({ repaint: true, force: true });
        await invoke("refresh_tab");
        await kickOsrPaintBurst(
          { tab_kind: "web", use_iframe: false, location: loc, render: lastOsrLayoutRender },
          { force: true, ticks: OSR_REFRESH_PAINT_BURST_TICKS },
        );
      } catch (err) {
        console.warn("osrBlackFrameWatchdog", err);
        try {
          await navigate(loc);
        } catch (navErr) {
          console.warn("osrBlackFrameWatchdog navigate", navErr);
        }
      }
    })();
  }, OSR_BLACK_FRAME_RECOVER_MS);
}

async function osrShmPathMostlyBlank(path) {
  if (!path) {
    return true;
  }
  try {
    const blank = await invoke("shell_osr_shm_blank_check", { path });
    return (blank?.blank_ratio ?? 1) > OSR_BLANK_FRAME_MAX_RATIO;
  } catch {
    return false;
  }
}

/** Meta var + LVOS okunabilir ve boş değil (poll / navigate “bitti” için). */
async function navigateViewDisplayReady(view) {
  if (view?.use_iframe) {
    return true;
  }
  const r = view?.render;
  if (!renderMetaReadyForDisplay(r)) {
    return false;
  }
  if (r?.osr_full_shm_path) {
    return !(await osrShmPathMostlyBlank(r.osr_full_shm_path));
  }
  return true;
}

function notifyOsrFluidityLiveFrame() {
  void invoke("shell_osr_fluidity_live_frame").catch(() => {});
}

/** CPF-3R-1 — wheel paint coalesce (~60 Hz). */
const OSR_WHEEL_COALESCE_MS = 16;
/** CPF-3R-1 — refresh_tab burst after navigate commit. */
const OSR_REFRESH_PAINT_BURST_TICKS = 56;
const OSR_REFRESH_PAINT_BURST_INTERVAL_MS = 16;
/** CPF-3R-2 — wheel paint slower than this counts as scroll jank (60 s window). */
const OSR_JANK_FRAME_BUDGET_MS = 33;
const OSR_LIVE_FAST_INTERVAL_MS = 16;

function osrLiveIntervalMs() {
  if (
    document.documentElement.dataset.navPending === "1" ||
    document.documentElement.dataset.osrLoading === "1"
  ) {
    return OSR_LIVE_FAST_INTERVAL_MS;
  }
  const osrVisible =
    !osrStage.classList.contains("hidden") &&
    !osrCanvas.classList.contains("hidden") &&
    osrCanvas.width > 0;
  if (osrVisible && !document.hidden) {
    if (osrCompositorSession && osrCompositorSkipCanvas()) {
      return compositorPrimeIntervalMs();
    }
    return OSR_LIVE_ACTIVE_MS;
  }
  return OSR_LIVE_IDLE_MS;
}

function paintOsrPreviewFromRender(r) {
  if (!r.osr_preview_bgra_base64 || r.osr_preview_width <= 0 || r.osr_preview_height <= 0) {
    return false;
  }
  layoutOsrStage(r);
  osrCanvas.classList.add("osr-canvas--preview");
  osrCanvas.classList.remove("osr-canvas--full");
  if (
    !paintBgraPreview(
      osrCanvas,
      r.osr_preview_bgra_base64,
      r.osr_preview_width,
      r.osr_preview_height,
    )
  ) {
    return false;
  }
  osrStage.classList.remove("hidden");
  osrCanvas.classList.remove("hidden");
  frame.classList.add("hidden");
  clearNavError();
  if (renderStatus) {
    renderStatus.classList.add("hidden");
  }
  setOsrLoading(false);
  focusOsrSurface();
  return true;
}

async function paintOsrFromRender(r) {
  if (!r || !renderMetaReadyForDisplay(r)) {
    return false;
  }
  if (!renderMatchesActiveShellTab(r)) {
    console.warn(
      "paintOsrFromRender: stale render",
      r.osr_full_shm_path,
      shellActiveTabId(),
    );
    return false;
  }
  restoreCompositorPaintFromRender(r);
  if (r.osr_full_shm_path) {
    if (await paintCompositorPresentTick(r)) {
      return true;
    }
    if (osrCompositorSession) {
      resetOsrCompositorSession();
      delete osrStage?.dataset.osrCompositorLiveOnly;
    }
  }
  const tryActiveShm =
    !osrCompositorSession && (osrMustUseFullShmDisplay(r) || r.osr_frame_ready);
  if (r.osr_full_shm_path) {
    try {
      const shmFrame = await readOsrShmWithRetry(r.osr_full_shm_path, r);
      if (await paintShmFrameOntoCanvas(r, shmFrame)) {
        return true;
      }
    } catch (err) {
      console.warn("read_osr_shm_display failed", err);
    }
  }
  if (tryActiveShm) {
    try {
      const shmFrame = await fetchActiveOsrDisplayWithRetry(r);
      if (shmFrame && (await paintShmFrameOntoCanvas(r, shmFrame))) {
        return true;
      }
    } catch (err) {
      console.warn("shell_fetch_active_osr_display failed", err);
    }
  }
  if (osrPreviewTooBlockyForFrame(r)) {
    setOsrLoading(true);
    const holdLastFrame =
      (osrCanvas.width > 0 && !osrCanvas.classList.contains("hidden")) ||
      osrStage?.dataset?.osrCompositorFallback === "1";
    if (holdLastFrame) {
      osrStage.classList.remove("hidden");
      osrCanvas.classList.remove("hidden");
    } else if (osrCanvas.classList.contains("osr-canvas--preview")) {
      osrCanvas.classList.remove("osr-canvas--preview");
    }
    scheduleOsrViewportSync({ repaint: true, force: true });
    return false;
  }
  if (r?.osr_full_shm_path) {
    void maybeResolutionChainProbe(r);
  }
  return paintOsrPreviewFromRender(r);
}

async function applyRenderPreview(r) {
  if (!(await paintOsrFromRender(r))) {
    return;
  }
  notifyOsrFluidityLiveFrame();
  if (renderStatus && !renderStatus.classList.contains("hidden")) {
    renderStatus.textContent = t("render-status-line", {
      backend: r.paint_backend,
      fw: r.frame_width,
      fh: r.frame_height,
      osr_fmt: r.osr_pixel_format,
      osr_bytes: r.osr_byte_len,
      osr_hash: r.osr_checksum_hex.slice(0, 8),
      pid: r.renderer_id,
      extra: "",
    });
  }
}

async function appendMacosOsrProfileHint() {
  try {
    const gate = await invoke("macos_osr_r3_status");
    if (!gate?.applicable) return;
    const hint = gate.r3_production_ready
      ? t("osr-caption-macos-metal")
      : gate.cpu_fallback
        ? t("osr-caption-macos-cpu")
        : "";
    if (hint && !osrCaption.textContent.includes(hint)) {
      osrCaption.textContent += ` · ${hint}`;
    }
  } catch (err) {
    console.warn("macos_osr_r3_status", err);
  }
}

function syncOsrLiveLoop(view) {
  if (osrLiveTimer) {
    clearTimeout(osrLiveTimer);
    osrLiveTimer = null;
  }
  osrLiveGeneration += 1;
  const liveGeneration = osrLiveGeneration;
  const navPending = document.documentElement.dataset.navPending === "1";
  const osrStaleVisible = !osrStage.classList.contains("hidden") && osrCanvas.width > 0;
  const backend = view?.render?.paint_backend ?? "";
  const hasPaintTarget = Boolean(
    view?.render?.osr_frame_ready ||
      view?.render?.osr_full_shm_path ||
      view?.render?.osr_preview_bgra_base64 ||
      (view?.render?.frame_width > 0 &&
        (backend.includes("cef-embed") || backend.includes("cef"))),
  );
  const webCef =
    view?.tab_kind === "web" &&
    !view?.use_iframe &&
    !usesLocalStartPage(view?.location);
  const renderBlocked =
    view?.render?.paint_backend?.startsWith("cef-embed-error:") ||
    view?.render?.paint_backend?.startsWith("paint-tick:skipped");
  const canPump =
    webCef &&
    document.documentElement.dataset.shellNtp !== "1" &&
    !renderBlocked &&
    (hasPaintTarget ||
      (navPending && osrStaleVisible) ||
      navPending ||
      Boolean(view?.render));
  if (!canPump) {
    stopCpf3OsrLiveFrameRaf();
    return;
  }
  if (osrFluidityCoalesceEnabled) {
    startCpf3OsrLiveFrameRaf();
  }
  const scheduleLiveTick = () => {
    osrLiveTimer = setTimeout(async () => {
      if (liveGeneration !== osrLiveGeneration) {
        return;
      }
      try {
        if (osrFluidityCoalesceEnabled) {
          await invokeOsrLivePresentLoop();
        } else {
          const render = await invokeOsrPaintTick();
          if (render) {
            await applyRenderPreview(render);
          }
        }
      } catch (err) {
        console.warn("osr_paint_tick", err);
      }
      if (liveGeneration === osrLiveGeneration) {
        scheduleLiveTick();
      }
    }, osrLiveIntervalMs());
  };
  scheduleLiveTick();
}

function applyDocumentTitle(view) {
  const base = "Lertivaint Explorer";
  if (view?.document_title) {
    document.title = `${view.document_title} — ${base}`;
  } else if (isProductDownloadsLocation(view?.location)) {
    document.title = `${t("chrome-downloads-page-title")} — ${base}`;
  } else if (isProductHistoryLocation(view?.location)) {
    document.title = `${t("chrome-history-page-title")} — ${base}`;
  } else if (isProductPermissionsLocation(view?.location)) {
    document.title = `${t("chrome-permissions-page-title")} — ${base}`;
  } else if (isProductFluidityLocation(view?.location)) {
    document.title = `${t("chrome-fluidity-page-title")} — ${base}`;
  } else if (usesLocalStartPage(view?.location)) {
    document.title = `${t("newtab-title")} — ${base}`;
  } else if (view?.location) {
    try {
      document.title = `${new URL(view.location).hostname} — ${base}`;
    } catch {
      document.title = base;
    }
  }
}

function installOsrInputHandlers() {
  if (osrStage.dataset.inputWired === "1") return;
  osrStage.dataset.inputWired = "1";
  osrStage.tabIndex = 0;
  osrCanvas.tabIndex = 0;
  osrCanvas.style.touchAction = "none";
  osrCanvas.style.cursor = "default";

  const permilleFromEvent = (ev) => {
    const rect = osrCanvas.getBoundingClientRect();
    if (!rect.width || !rect.height) return null;
    return {
      xPermille: Math.max(0, Math.min(1000, Math.round(((ev.clientX - rect.left) / rect.width) * 1000))),
      yPermille: Math.max(0, Math.min(1000, Math.round(((ev.clientY - rect.top) / rect.height) * 1000))),
    };
  };

  const sendInput = async (payload) => {
    if (
      osrStage.classList.contains("hidden") ||
      osrCanvas.classList.contains("hidden") ||
      document.documentElement.dataset.shellNtp === "1"
    ) {
      return;
    }
    try {
      const ack = await invoke("osr_input", payload);
      if (ack?.accepted) {
        frame?.classList?.add("hidden");
        const ackRender =
          ack?.render && renderMetaReadyForDisplay(ack.render)
            ? ack.render
            : null;
        if (payload.kind === "wheel") {
          scheduleOsrPaintAfterInput();
        } else if (
          ackRender &&
          renderMatchesActiveShellTab(ackRender)
        ) {
          await applyRenderPreview(ackRender);
        } else {
          const render = await invokeOsrPaintTick();
          if (render && renderMatchesActiveShellTab(render)) {
            await applyRenderPreview(render);
          }
        }
      } else {
        const reason = ack?.reject_reason || ack?.echo || "input_rejected";
        console.warn("[explorer-osr] osr_input rejected", reason, ack);
        if (typeof showChromeToast === "function") {
          showChromeToast(
            t("osr-input-rejected", { reason: String(reason).slice(0, 120) }),
          );
        }
      }
    } catch (err) {
      console.warn("osr_input", err);
    }
  };

  const onPointerDown = (ev) => {
    ev.preventDefault();
    osrCanvas.focus({ preventScroll: true });
    const p = permilleFromEvent(ev);
    if (!p) return;
    try {
      osrCanvas.setPointerCapture(ev.pointerId);
    } catch {
      /* ignore */
    }
    sendInput({ kind: "pointer_down", ...p });
  };

  const onPointerUp = (ev) => {
    const p = permilleFromEvent(ev);
    if (p) sendInput({ kind: "pointer_up", ...p });
    try {
      osrCanvas.releasePointerCapture(ev.pointerId);
    } catch {
      /* ignore */
    }
  };

  let moveGate = 0;
  const onPointerMove = (ev) => {
    if ((ev.buttons & 1) === 0) return;
    const now = performance.now();
    if (now - moveGate < 32) return;
    moveGate = now;
    const p = permilleFromEvent(ev);
    if (p) sendInput({ kind: "pointer_move", ...p });
  };

  osrCanvas.addEventListener("pointerdown", onPointerDown);
  osrCanvas.addEventListener("pointerup", onPointerUp);
  osrCanvas.addEventListener("pointermove", onPointerMove);
  osrCanvas.addEventListener(
    "wheel",
    (ev) => {
      ev.preventDefault();
      const p = permilleFromEvent(ev);
      if (!p) return;
      sendInput({
        kind: "wheel",
        xPermille: p.xPermille,
        yPermille: ev.deltaY > 0 ? 700 : 300,
      });
    },
    { passive: false },
  );
  osrCanvas.addEventListener("contextmenu", (ev) => ev.preventDefault());
  osrStage.addEventListener("contextmenu", (ev) => {
    if (ev.target === osrCanvas || ev.target === osrStage) ev.preventDefault();
  });

  const onKeyDown = (ev) => {
    if (document.activeElement !== osrStage && document.activeElement !== osrCanvas) return;
    if (ev.key === "Tab" || ev.key.startsWith("Arrow") || ev.key === "Enter" || ev.key === "Backspace" || ev.key.length === 1) {
      ev.preventDefault();
      ev.stopPropagation();
      sendInput({ kind: "key_down", key: ev.key });
    }
  };
  osrCanvas.addEventListener("keydown", onKeyDown);
  osrStage.addEventListener("keydown", onKeyDown);
}

async function ensureNavigateShell(view) {
  const shell = view?.shell;
  const tabs = shell?.tabs ?? shell?.Tabs;
  if (shell && Array.isArray(tabs) && tabs.length > 0) {
    return shell;
  }
  try {
    return await invoke("shell_snapshot");
  } catch (err) {
    console.warn("ensureNavigateShell", err);
    return shell ?? null;
  }
}

async function applyNavigateView(view) {
  ensureChromeSettingsEmbedReleased();
  clearNavError();
  const shell = await ensureNavigateShell(view);
  if (shell) {
    lastShellChromeSnapshot = shell;
    renderShellChrome(shell);
  }
  syncChromeLinkStatus(view.location);
  omnibox.value = omniboxDisplayLocation(view.location);
  updateOmniboxPageInfo(view.location);
  syncShellNtpState(view.location);
  applyDocumentTitle(view);
  enforceCommittedWebViewport(view);

  if (view.tab_kind === "lertiva") {
    frame.classList.add("hidden");
    osrStage.classList.add("hidden");
    osrCanvas.classList.add("hidden");
    showLertivaIntegration(view);
    return;
  }

  integrationPanel.classList.add("hidden");

  if (
    view.tab_kind === "web" &&
    (view.use_iframe || usesLocalStartPage(view.location))
  ) {
    if (
      view.use_iframe &&
      !usesLocalStartPage(view.location) &&
      view.cef_runtime_ready === false
    ) {
      applyEngineRequiredInterstitial(view.location);
      renderStatus.classList.add("hidden");
      syncOsrLiveLoop(view);
      void refreshEngineGateBanner();
      return;
    }
    await applyIframeWebView(view);
    renderStatus.classList.add("hidden");
    syncOsrLiveLoop(view);
    return;
  }

  const activeTabId = shell?.active_tab_id ?? shell?.activeTabId;
  let r = view.render;
  if (r && !renderMetaReadyForDisplay(r)) {
    r = null;
  }
  if (r && activeTabId && !osrShmMatchesActiveTab(r, activeTabId)) {
    console.warn(
      "applyNavigateView: render shm tab mismatch",
      r.osr_full_shm_path,
      activeTabId,
    );
    discardStaleOsrLayoutForTab(activeTabId);
    document.documentElement.dataset.cpf2OsrMultiTabLvos =
      CPF2_OSR_MULTI_TAB_LVOS_CONTRACT;
    r = null;
  }
  if (r?.paint_backend?.startsWith("cef-embed-error:")) {
    showNavError(t("nav-error-texture", { detail: r.paint_backend }));
    frame.classList.add("hidden");
    osrStage.classList.add("hidden");
    osrCanvas.classList.add("hidden");
    renderStatus.classList.add("hidden");
    return;
  }
  let paintedOsr = false;

  if (r) {
    paintedOsr = await paintOsrFromRender(r);
  }

  if (
    paintedOsr &&
    r?.osr_full_shm_path &&
    document.documentElement.dataset.explorerDevpanels === "1"
  ) {
    try {
      try {
        const metalProduct = await invoke("stage_osr_macos_metal_product", {
          path: r.osr_full_shm_path,
        });
        if (
          metalProduct?.product_path === "metal_external_texture" &&
          metalProduct.texture_stage
        ) {
          r.osr_macos_metal_product = metalProduct;
          r.osr_gpu_texture = metalProduct.texture_stage;
        }
      } catch (metalErr) {
        const msg = String(metalErr);
        if (!msg.includes("LERTIVAINT_OSR_GPU") && !msg.includes("not macOS")) {
          console.warn("stage_osr_macos_metal_product skipped", metalErr);
        }
      }
      if (r.osr_dma_buf_hint) {
        try {
          const prime = await invoke("stage_osr_dmabuf", { path: r.osr_full_shm_path });
          r.osr_dma_buf_prime = prime;
          try {
            r.osr_gpu_texture = await invoke("stage_osr_gpu_from_memfd", {
              export: prime,
            });
            try {
              r.osr_gpu_e2e_view = await invoke("stage_osr_gpu_e2e_texture_view", {
                path: r.osr_full_shm_path,
              });
            } catch (e2eErr) {
              if (!String(e2eErr).includes("CEF_SCM_WGPU_E2E")) {
                console.warn("stage_osr_gpu_e2e_texture_view skipped", e2eErr);
              }
            }
            try {
              r.osr_gpu_live_surface = await invoke("stage_osr_gpu_live_surface_view", {
                path: r.osr_full_shm_path,
              });
            } catch (liveErr) {
              if (!String(liveErr).includes("SURFACE_LIVE")) {
                console.warn("stage_osr_gpu_live_surface_view skipped", liveErr);
              }
            }
            try {
              r.osr_gpu_window_present = await invoke("stage_osr_gpu_window_present_view", {
                path: r.osr_full_shm_path,
              });
            } catch (winErr) {
              if (!String(winErr).includes("WINDOW_PRESENT")) {
                console.warn("stage_osr_gpu_window_present_view skipped", winErr);
              }
            }
            try {
              r.osr_gpu_hw_present = await invoke("stage_osr_gpu_hw_present_view", {
                path: r.osr_full_shm_path,
              });
            } catch (hwErr) {
              if (!String(hwErr).includes("HW_PRESENT")) {
                console.warn("stage_osr_gpu_hw_present_view skipped", hwErr);
              }
            }
            try {
              r.osr_gpu_vulkan_present = await invoke("stage_osr_gpu_vulkan_present_view", {
                path: r.osr_full_shm_path,
              });
            } catch (vkErr) {
              if (!String(vkErr).includes("VULKAN_PRESENT")) {
                console.warn("stage_osr_gpu_vulkan_present_view skipped", vkErr);
              }
            }
            try {
              r.osr_gpu_vk_present_khr = await invoke("stage_osr_gpu_vk_present_khr_view", {
                path: r.osr_full_shm_path,
              });
            } catch (khrErr) {
              if (!String(khrErr).includes("QUEUE_PRESENT_KHR")) {
                console.warn("stage_osr_gpu_vk_present_khr_view skipped", khrErr);
              }
            }
            try {
              r.osr_gpu_vk_loader_present = await invoke("stage_osr_gpu_vk_loader_present_view", {
                path: r.osr_full_shm_path,
              });
            } catch (ldrErr) {
              if (!String(ldrErr).includes("LOADER_PRESENT_KHR")) {
                console.warn("stage_osr_gpu_vk_loader_present_view skipped", ldrErr);
              }
            }
            try {
              r.osr_gpu_vk_dlsym_present = await invoke("stage_osr_gpu_vk_dlsym_present_view", {
                path: r.osr_full_shm_path,
              });
            } catch (dlsymErr) {
              if (!String(dlsymErr).includes("DLSYM_PRESENT_KHR")) {
                console.warn("stage_osr_gpu_vk_dlsym_present_view skipped", dlsymErr);
              }
            }
            try {
              r.osr_gpu_vk_dispatch_present = await invoke(
                "stage_osr_gpu_vk_dispatch_present_view",
                { path: r.osr_full_shm_path }
              );
            } catch (dispErr) {
              if (!String(dispErr).includes("DISPATCH_PRESENT_KHR")) {
                console.warn("stage_osr_gpu_vk_dispatch_present_view skipped", dispErr);
              }
            }
            try {
              r.osr_gpu_vk_hw_queue_submit = await invoke(
                "stage_osr_gpu_vk_hw_queue_submit_view",
                { path: r.osr_full_shm_path }
              );
            } catch (hwErr) {
              if (!String(hwErr).includes("HW_QUEUE_SUBMIT")) {
                console.warn("stage_osr_gpu_vk_hw_queue_submit_view skipped", hwErr);
              }
            }
            try {
              r.osr_gpu_vk_present_sync = await invoke("stage_osr_gpu_vk_present_sync_view", {
                path: r.osr_full_shm_path,
              });
            } catch (syncErr) {
              if (!String(syncErr).includes("PRESENT_SYNC")) {
                console.warn("stage_osr_gpu_vk_present_sync_view skipped", syncErr);
              }
            }
            try {
              r.osr_gpu_vk_acquire_next_image = await invoke(
                "stage_osr_gpu_vk_acquire_next_image_view",
                { path: r.osr_full_shm_path }
              );
            } catch (acqErr) {
              if (!String(acqErr).includes("ACQUIRE_NEXT_IMAGE")) {
                console.warn("stage_osr_gpu_vk_acquire_next_image_view skipped", acqErr);
              }
            }
            try {
              r.osr_gpu_vk_wsi_surface = await invoke("stage_osr_gpu_vk_wsi_surface_view", {
                path: r.osr_full_shm_path,
              });
            } catch (wsiErr) {
              if (!String(wsiErr).includes("WSI_SURFACE")) {
                console.warn("stage_osr_gpu_vk_wsi_surface_view skipped", wsiErr);
              }
            }
            try {
              r.osr_gpu_vk_swapchain_extent = await invoke(
                "stage_osr_gpu_vk_swapchain_extent_view",
                { path: r.osr_full_shm_path }
              );
            } catch (extErr) {
              if (!String(extErr).includes("SWAPCHAIN_EXTENT")) {
                console.warn("stage_osr_gpu_vk_swapchain_extent_view skipped", extErr);
              }
            }
            try {
              r.osr_gpu_vk_swapchain_image_count = await invoke(
                "stage_osr_gpu_vk_swapchain_image_count_view",
                { path: r.osr_full_shm_path }
              );
            } catch (imgErr) {
              if (!String(imgErr).includes("SWAPCHAIN_IMAGE_COUNT")) {
                console.warn("stage_osr_gpu_vk_swapchain_image_count_view skipped", imgErr);
              }
            }
            try {
              r.osr_gpu_vk_swapchain_recreate = await invoke(
                "stage_osr_gpu_vk_swapchain_recreate_view",
                { path: r.osr_full_shm_path }
              );
            } catch (recErr) {
              if (!String(recErr).includes("SWAPCHAIN_RECREATE")) {
                console.warn("stage_osr_gpu_vk_swapchain_recreate_view skipped", recErr);
              }
            }
            try {
              r.osr_gpu_vk_present_region = await invoke("stage_osr_gpu_vk_present_region_view", {
                path: r.osr_full_shm_path,
              });
            } catch (regErr) {
              if (!String(regErr).includes("PRESENT_REGION")) {
                console.warn("stage_osr_gpu_vk_present_region_view skipped", regErr);
              }
            }
            try {
              r.osr_gpu_vk_present_timing = await invoke("stage_osr_gpu_vk_present_timing_view", {
                path: r.osr_full_shm_path,
              });
            } catch (timErr) {
              if (!String(timErr).includes("PRESENT_TIMING")) {
                console.warn("stage_osr_gpu_vk_present_timing_view skipped", timErr);
              }
            }
            try {
              r.osr_gpu_vk_present_mode_fifo = await invoke(
                "stage_osr_gpu_vk_present_mode_fifo_view",
                { path: r.osr_full_shm_path }
              );
            } catch (fifoErr) {
              if (!String(fifoErr).includes("PRESENT_MODE_FIFO")) {
                console.warn("stage_osr_gpu_vk_present_mode_fifo_view skipped", fifoErr);
              }
            }
            try {
              r.osr_gpu_vk_present_wait_idle = await invoke(
                "stage_osr_gpu_vk_present_wait_idle_view",
                { path: r.osr_full_shm_path }
              );
            } catch (idleErr) {
              if (!String(idleErr).includes("PRESENT_WAIT_IDLE")) {
                console.warn("stage_osr_gpu_vk_present_wait_idle_view skipped", idleErr);
              }
            }
            try {
              r.osr_gpu_vk_present_fence_recycle = await invoke(
                "stage_osr_gpu_vk_present_fence_recycle_view",
                { path: r.osr_full_shm_path }
              );
            } catch (fenceErr) {
              if (!String(fenceErr).includes("PRESENT_FENCE_RECYCLE")) {
                console.warn("stage_osr_gpu_vk_present_fence_recycle_view skipped", fenceErr);
              }
            }
            try {
              r.osr_gpu_vk_present_semaphore_pool = await invoke(
                "stage_osr_gpu_vk_present_semaphore_pool_view",
                { path: r.osr_full_shm_path }
              );
            } catch (semErr) {
              if (!String(semErr).includes("PRESENT_SEMAPHORE_POOL")) {
                console.warn("stage_osr_gpu_vk_present_semaphore_pool_view skipped", semErr);
              }
            }
            try {
              r.osr_gpu_vk_present_shared_image = await invoke(
                "stage_osr_gpu_vk_present_shared_image_view",
                { path: r.osr_full_shm_path }
              );
            } catch (imgErr) {
              if (!String(imgErr).includes("PRESENT_SHARED_IMAGE")) {
                console.warn("stage_osr_gpu_vk_present_shared_image_view skipped", imgErr);
              }
            }
            try {
              r.osr_gpu_vk_present_compositor_layer = await invoke(
                "stage_osr_gpu_vk_present_compositor_layer_view",
                { path: r.osr_full_shm_path }
              );
            } catch (compErr) {
              if (!String(compErr).includes("PRESENT_COMPOSITOR_LAYER")) {
                console.warn("stage_osr_gpu_vk_present_compositor_layer_view skipped", compErr);
              }
            }
            try {
              r.osr_gpu_vk_present_hdr_metadata = await invoke(
                "stage_osr_gpu_vk_present_hdr_metadata_view",
                { path: r.osr_full_shm_path }
              );
            } catch (hdrErr) {
              if (!String(hdrErr).includes("PRESENT_HDR_METADATA")) {
                console.warn("stage_osr_gpu_vk_present_hdr_metadata_view skipped", hdrErr);
              }
            }
            try {
              r.osr_gpu_vk_present_color_space = await invoke(
                "stage_osr_gpu_vk_present_color_space_view",
                { path: r.osr_full_shm_path }
              );
            } catch (csErr) {
              if (!String(csErr).includes("PRESENT_COLOR_SPACE")) {
                console.warn("stage_osr_gpu_vk_present_color_space_view skipped", csErr);
              }
            }
            try {
              r.osr_gpu_vk_present_gamma_ramp = await invoke(
                "stage_osr_gpu_vk_present_gamma_ramp_view",
                { path: r.osr_full_shm_path }
              );
            } catch (gamErr) {
              if (!String(gamErr).includes("PRESENT_GAMMA_RAMP")) {
                console.warn("stage_osr_gpu_vk_present_gamma_ramp_view skipped", gamErr);
              }
            }
            try {
              r.osr_gpu_vk_present_eotf_curve = await invoke(
                "stage_osr_gpu_vk_present_eotf_curve_view",
                { path: r.osr_full_shm_path }
              );
            } catch (eotfErr) {
              if (!String(eotfErr).includes("PRESENT_EOTF_CURVE")) {
                console.warn("stage_osr_gpu_vk_present_eotf_curve_view skipped", eotfErr);
              }
            }
            try {
              r.osr_gpu_vk_present_tonemap_lut = await invoke(
                "stage_osr_gpu_vk_present_tonemap_lut_view",
                { path: r.osr_full_shm_path }
              );
            } catch (tmErr) {
              if (!String(tmErr).includes("PRESENT_TONEMAP_LUT")) {
                console.warn("stage_osr_gpu_vk_present_tonemap_lut_view skipped", tmErr);
              }
            }
            try {
              r.osr_gpu_vk_present_wide_gamut_matrix = await invoke(
                "stage_osr_gpu_vk_present_wide_gamut_matrix_view",
                { path: r.osr_full_shm_path }
              );
            } catch (wgErr) {
              if (!String(wgErr).includes("PRESENT_WIDE_GAMUT_MATRIX")) {
                console.warn("stage_osr_gpu_vk_present_wide_gamut_matrix_view skipped", wgErr);
              }
            }
            try {
              r.osr_gpu_vk_present_chromatic_adaptation = await invoke(
                "stage_osr_gpu_vk_present_chromatic_adaptation_view",
                { path: r.osr_full_shm_path }
              );
            } catch (catErr) {
              if (!String(catErr).includes("PRESENT_CHROMATIC_ADAPTATION")) {
                console.warn(
                  "stage_osr_gpu_vk_present_chromatic_adaptation_view skipped",
                  catErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_white_point_trim = await invoke(
                "stage_osr_gpu_vk_present_white_point_trim_view",
                { path: r.osr_full_shm_path }
              );
            } catch (wpErr) {
              if (!String(wpErr).includes("PRESENT_WHITE_POINT_TRIM")) {
                console.warn(
                  "stage_osr_gpu_vk_present_white_point_trim_view skipped",
                  wpErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_contrast_reserve = await invoke(
                "stage_osr_gpu_vk_present_contrast_reserve_view",
                { path: r.osr_full_shm_path }
              );
            } catch (crErr) {
              if (!String(crErr).includes("PRESENT_CONTRAST_RESERVE")) {
                console.warn(
                  "stage_osr_gpu_vk_present_contrast_reserve_view skipped",
                  crErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_perceptual_quantizer = await invoke(
                "stage_osr_gpu_vk_present_perceptual_quantizer_view",
                { path: r.osr_full_shm_path }
              );
            } catch (pqErr) {
              if (!String(pqErr).includes("PRESENT_PERCEPTUAL_QUANTIZER")) {
                console.warn(
                  "stage_osr_gpu_vk_present_perceptual_quantizer_view skipped",
                  pqErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_hlg_ootf = await invoke(
                "stage_osr_gpu_vk_present_hlg_ootf_view",
                { path: r.osr_full_shm_path }
              );
            } catch (hlgErr) {
              if (!String(hlgErr).includes("PRESENT_HLG_OOTF")) {
                console.warn("stage_osr_gpu_vk_present_hlg_ootf_view skipped", hlgErr);
              }
            }
            try {
              r.osr_gpu_vk_present_sdr_fallback_curve = await invoke(
                "stage_osr_gpu_vk_present_sdr_fallback_curve_view",
                { path: r.osr_full_shm_path }
              );
            } catch (sdrErr) {
              if (!String(sdrErr).includes("PRESENT_SDR_FALLBACK_CURVE")) {
                console.warn(
                  "stage_osr_gpu_vk_present_sdr_fallback_curve_view skipped",
                  sdrErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_display_mapping_lut = await invoke(
                "stage_osr_gpu_vk_present_display_mapping_lut_view",
                { path: r.osr_full_shm_path }
              );
            } catch (lutErr) {
              if (!String(lutErr).includes("PRESENT_DISPLAY_MAPPING_LUT")) {
                console.warn(
                  "stage_osr_gpu_vk_present_display_mapping_lut_view skipped",
                  lutErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_metadata_embed_tag = await invoke(
                "stage_osr_gpu_vk_present_metadata_embed_tag_view",
                { path: r.osr_full_shm_path }
              );
            } catch (metaErr) {
              if (!String(metaErr).includes("PRESENT_METADATA_EMBED_TAG")) {
                console.warn(
                  "stage_osr_gpu_vk_present_metadata_embed_tag_view skipped",
                  metaErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_frame_stamp_hash = await invoke(
                "stage_osr_gpu_vk_present_frame_stamp_hash_view",
                { path: r.osr_full_shm_path }
              );
            } catch (stampErr) {
              if (!String(stampErr).includes("PRESENT_FRAME_STAMP_HASH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_frame_stamp_hash_view skipped",
                  stampErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_overlay_blend = await invoke(
                "stage_osr_gpu_vk_present_overlay_blend_view",
                { path: r.osr_full_shm_path }
              );
            } catch (blendErr) {
              if (!String(blendErr).includes("PRESENT_OVERLAY_BLEND")) {
                console.warn(
                  "stage_osr_gpu_vk_present_overlay_blend_view skipped",
                  blendErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_damage_region_clip = await invoke(
                "stage_osr_gpu_vk_present_damage_region_clip_view",
                { path: r.osr_full_shm_path }
              );
            } catch (clipErr) {
              if (!String(clipErr).includes("PRESENT_DAMAGE_REGION_CLIP")) {
                console.warn(
                  "stage_osr_gpu_vk_present_damage_region_clip_view skipped",
                  clipErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_hdr_static_metadata_block = await invoke(
                "stage_osr_gpu_vk_present_hdr_static_metadata_block_view",
                { path: r.osr_full_shm_path }
              );
            } catch (hdrStaticErr) {
              if (!String(hdrStaticErr).includes("HDR_STATIC_METADATA_BLOCK")) {
                console.warn(
                  "stage_osr_gpu_vk_present_hdr_static_metadata_block_view skipped",
                  hdrStaticErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_wait_idle_barrier = await invoke(
                "stage_osr_gpu_vk_present_wait_idle_barrier_view",
                { path: r.osr_full_shm_path }
              );
            } catch (barrierErr) {
              if (!String(barrierErr).includes("WAIT_IDLE_BARRIER")) {
                console.warn(
                  "stage_osr_gpu_vk_present_wait_idle_barrier_view skipped",
                  barrierErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_fence_recycle_batch = await invoke(
                "stage_osr_gpu_vk_present_fence_recycle_batch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (batchErr) {
              if (!String(batchErr).includes("FENCE_RECYCLE_BATCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_fence_recycle_batch_view skipped",
                  batchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_semaphore_pool_warmup = await invoke(
                "stage_osr_gpu_vk_present_semaphore_pool_warmup_view",
                { path: r.osr_full_shm_path }
              );
            } catch (warmupErr) {
              if (!String(warmupErr).includes("SEMAPHORE_POOL_WARMUP")) {
                console.warn(
                  "stage_osr_gpu_vk_present_semaphore_pool_warmup_view skipped",
                  warmupErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_shared_image_handoff = await invoke(
                "stage_osr_gpu_vk_present_shared_image_handoff_view",
                { path: r.osr_full_shm_path }
              );
            } catch (handoffErr) {
              if (!String(handoffErr).includes("SHARED_IMAGE_HANDOFF")) {
                console.warn(
                  "stage_osr_gpu_vk_present_shared_image_handoff_view skipped",
                  handoffErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_compositor_layer_submit = await invoke(
                "stage_osr_gpu_vk_present_compositor_layer_submit_view",
                { path: r.osr_full_shm_path }
              );
            } catch (submitErr) {
              if (!String(submitErr).includes("COMPOSITOR_LAYER_SUBMIT")) {
                console.warn(
                  "stage_osr_gpu_vk_present_compositor_layer_submit_view skipped",
                  submitErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_frame_latch_signal = await invoke(
                "stage_osr_gpu_vk_present_frame_latch_signal_view",
                { path: r.osr_full_shm_path }
              );
            } catch (latchErr) {
              if (!String(latchErr).includes("FRAME_LATCH_SIGNAL")) {
                console.warn(
                  "stage_osr_gpu_vk_present_frame_latch_signal_view skipped",
                  latchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_display_refresh_tick = await invoke(
                "stage_osr_gpu_vk_present_display_refresh_tick_view",
                { path: r.osr_full_shm_path }
              );
            } catch (tickErr) {
              if (!String(tickErr).includes("DISPLAY_REFRESH_TICK")) {
                console.warn(
                  "stage_osr_gpu_vk_present_display_refresh_tick_view skipped",
                  tickErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_vsync_arm = await invoke(
                "stage_osr_gpu_vk_present_vsync_arm_view",
                { path: r.osr_full_shm_path }
              );
            } catch (vsyncErr) {
              if (!String(vsyncErr).includes("VSYNC_ARM")) {
                console.warn("stage_osr_gpu_vk_present_vsync_arm_view skipped", vsyncErr);
              }
            }
            try {
              r.osr_gpu_vk_present_swapchain_retire_handshake = await invoke(
                "stage_osr_gpu_vk_present_swapchain_retire_handshake_view",
                { path: r.osr_full_shm_path }
              );
            } catch (handshakeErr) {
              if (!String(handshakeErr).includes("SWAPCHAIN_RETIRE_HANDSHAKE")) {
                console.warn(
                  "stage_osr_gpu_vk_present_swapchain_retire_handshake_view skipped",
                  handshakeErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_drain_fence = await invoke(
                "stage_osr_gpu_vk_present_queue_drain_fence_view",
                { path: r.osr_full_shm_path }
              );
            } catch (drainErr) {
              if (!String(drainErr).includes("QUEUE_DRAIN_FENCE")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_drain_fence_view skipped",
                  drainErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_flush_barrier = await invoke(
                "stage_osr_gpu_vk_present_queue_flush_barrier_view",
                { path: r.osr_full_shm_path }
              );
            } catch (flushErr) {
              if (!String(flushErr).includes("QUEUE_FLUSH_BARRIER")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_flush_barrier_view skipped",
                  flushErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_idle_signal = await invoke(
                "stage_osr_gpu_vk_present_queue_idle_signal_view",
                { path: r.osr_full_shm_path }
              );
            } catch (idleErr) {
              if (!String(idleErr).includes("QUEUE_IDLE_SIGNAL")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_idle_signal_view skipped",
                  idleErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_completion_fence = await invoke(
                "stage_osr_gpu_vk_present_queue_completion_fence_view",
                { path: r.osr_full_shm_path }
              );
            } catch (completionErr) {
              if (!String(completionErr).includes("QUEUE_COMPLETION_FENCE")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_completion_fence_view skipped",
                  completionErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_teardown_signal = await invoke(
                "stage_osr_gpu_vk_present_queue_teardown_signal_view",
                { path: r.osr_full_shm_path }
              );
            } catch (teardownErr) {
              if (!String(teardownErr).includes("QUEUE_TEARDOWN_SIGNAL")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_teardown_signal_view skipped",
                  teardownErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_reset_barrier = await invoke(
                "stage_osr_gpu_vk_present_queue_reset_barrier_view",
                { path: r.osr_full_shm_path }
              );
            } catch (resetErr) {
              if (!String(resetErr).includes("QUEUE_RESET_BARRIER")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_reset_barrier_view skipped",
                  resetErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_reinit_handshake = await invoke(
                "stage_osr_gpu_vk_present_queue_reinit_handshake_view",
                { path: r.osr_full_shm_path }
              );
            } catch (reinitErr) {
              if (!String(reinitErr).includes("QUEUE_REINIT_HANDSHAKE")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_reinit_handshake_view skipped",
                  reinitErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_warm_resume_signal = await invoke(
                "stage_osr_gpu_vk_present_queue_warm_resume_signal_view",
                { path: r.osr_full_shm_path }
              );
            } catch (warmErr) {
              if (!String(warmErr).includes("QUEUE_WARM_RESUME_SIGNAL")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_warm_resume_signal_view skipped",
                  warmErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_device_relink_fence = await invoke(
                "stage_osr_gpu_vk_present_queue_device_relink_fence_view",
                { path: r.osr_full_shm_path }
              );
            } catch (relinkErr) {
              if (!String(relinkErr).includes("DEVICE_RELINK_FENCE")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_device_relink_fence_view skipped",
                  relinkErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_submit_relink_handshake = await invoke(
                "stage_osr_gpu_vk_present_queue_submit_relink_handshake_view",
                { path: r.osr_full_shm_path }
              );
            } catch (submitRelinkErr) {
              if (!String(submitRelinkErr).includes("SUBMIT_RELINK_HANDSHAKE")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_submit_relink_handshake_view skipped",
                  submitRelinkErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_present_resubmit_gate = await invoke(
                "stage_osr_gpu_vk_present_queue_present_resubmit_gate_view",
                { path: r.osr_full_shm_path }
              );
            } catch (resubmitErr) {
              if (!String(resubmitErr).includes("PRESENT_RESUBMIT_GATE")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_present_resubmit_gate_view skipped",
                  resubmitErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_vsync_rearm_latch = await invoke(
                "stage_osr_gpu_vk_present_queue_vsync_rearm_latch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (vsyncRearmErr) {
              if (!String(vsyncRearmErr).includes("VSYNC_REARM_LATCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_vsync_rearm_latch_view skipped",
                  vsyncRearmErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_swapchain_tick_align = await invoke(
                "stage_osr_gpu_vk_present_queue_swapchain_tick_align_view",
                { path: r.osr_full_shm_path }
              );
            } catch (tickAlignErr) {
              if (!String(tickAlignErr).includes("SWAPCHAIN_TICK_ALIGN")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_swapchain_tick_align_view skipped",
                  tickAlignErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_frame_pacing_latch = await invoke(
                "stage_osr_gpu_vk_present_queue_frame_pacing_latch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (framePacingErr) {
              if (!String(framePacingErr).includes("FRAME_PACING_LATCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_frame_pacing_latch_view skipped",
                  framePacingErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_display_phase_lock = await invoke(
                "stage_osr_gpu_vk_present_queue_display_phase_lock_view",
                { path: r.osr_full_shm_path }
              );
            } catch (displayPhaseErr) {
              if (!String(displayPhaseErr).includes("DISPLAY_PHASE_LOCK")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_display_phase_lock_view skipped",
                  displayPhaseErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_refresh_cadence_gate = await invoke(
                "stage_osr_gpu_vk_present_queue_refresh_cadence_gate_view",
                { path: r.osr_full_shm_path }
              );
            } catch (refreshCadenceErr) {
              if (!String(refreshCadenceErr).includes("REFRESH_CADENCE_GATE")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_refresh_cadence_gate_view skipped",
                  refreshCadenceErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_compositor_yield_gate = await invoke(
                "stage_osr_gpu_vk_present_queue_compositor_yield_gate_view",
                { path: r.osr_full_shm_path }
              );
            } catch (compositorYieldErr) {
              if (!String(compositorYieldErr).includes("COMPOSITOR_YIELD_GATE")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_compositor_yield_gate_view skipped",
                  compositorYieldErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_submit_throttle_gate = await invoke(
                "stage_osr_gpu_vk_present_queue_submit_throttle_gate_view",
                { path: r.osr_full_shm_path }
              );
            } catch (submitThrottleErr) {
              if (!String(submitThrottleErr).includes("SUBMIT_THROTTLE_GATE")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_submit_throttle_gate_view skipped",
                  submitThrottleErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_retire_defer_gate = await invoke(
                "stage_osr_gpu_vk_present_queue_retire_defer_gate_view",
                { path: r.osr_full_shm_path }
              );
            } catch (retireDeferErr) {
              if (!String(retireDeferErr).includes("RETIRE_DEFER_GATE")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_retire_defer_gate_view skipped",
                  retireDeferErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_swapchain_recycle_defer = await invoke(
                "stage_osr_gpu_vk_present_queue_swapchain_recycle_defer_view",
                { path: r.osr_full_shm_path }
              );
            } catch (swapchainRecycleErr) {
              if (!String(swapchainRecycleErr).includes("SWAPCHAIN_RECYCLE_DEFER")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_swapchain_recycle_defer_view skipped",
                  swapchainRecycleErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_present_idle_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_present_idle_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (presentIdleStretchErr) {
              if (!String(presentIdleStretchErr).includes("PRESENT_IDLE_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_present_idle_stretch_view skipped",
                  presentIdleStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_flush_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_flush_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (flushStretchErr) {
              if (!String(flushStretchErr).includes("FLUSH_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_flush_stretch_view skipped",
                  flushStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_drain_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_drain_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (drainStretchErr) {
              if (!String(drainStretchErr).includes("DRAIN_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_drain_stretch_view skipped",
                  drainStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_warmup_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_warmup_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (warmupStretchErr) {
              if (!String(warmupStretchErr).includes("WARMUP_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_warmup_stretch_view skipped",
                  warmupStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_barrier_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_barrier_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (barrierStretchErr) {
              if (!String(barrierStretchErr).includes("BARRIER_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_barrier_stretch_view skipped",
                  barrierStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_completion_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_completion_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (completionStretchErr) {
              if (!String(completionStretchErr).includes("COMPLETION_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_completion_stretch_view skipped",
                  completionStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_signal_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_signal_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (signalStretchErr) {
              if (!String(signalStretchErr).includes("SIGNAL_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_signal_stretch_view skipped",
                  signalStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_teardown_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_teardown_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (teardownStretchErr) {
              if (!String(teardownStretchErr).includes("TEARDOWN_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_teardown_stretch_view skipped",
                  teardownStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_reset_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_reset_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (resetStretchErr) {
              if (!String(resetStretchErr).includes("RESET_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_reset_stretch_view skipped",
                  resetStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_reinit_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_reinit_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (reinitStretchErr) {
              if (!String(reinitStretchErr).includes("REINIT_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_reinit_stretch_view skipped",
                  reinitStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_device_relink_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_device_relink_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (deviceRelinkStretchErr) {
              if (!String(deviceRelinkStretchErr).includes("DEVICE_RELINK_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_device_relink_stretch_view skipped",
                  deviceRelinkStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_warm_resume_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_warm_resume_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (warmResumeStretchErr) {
              if (!String(warmResumeStretchErr).includes("WARM_RESUME_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_warm_resume_stretch_view skipped",
                  warmResumeStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_submit_relink_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_submit_relink_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (submitRelinkStretchErr) {
              if (!String(submitRelinkStretchErr).includes("SUBMIT_RELINK_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_submit_relink_stretch_view skipped",
                  submitRelinkStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_present_resubmit_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_present_resubmit_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (presentResubmitStretchErr) {
              if (!String(presentResubmitStretchErr).includes("PRESENT_RESUBMIT_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_present_resubmit_stretch_view skipped",
                  presentResubmitStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_compositor_yield_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_compositor_yield_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (compositorYieldStretchErr) {
              if (!String(compositorYieldStretchErr).includes("COMPOSITOR_YIELD_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_compositor_yield_stretch_view skipped",
                  compositorYieldStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_refresh_cadence_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_refresh_cadence_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (refreshCadenceStretchErr) {
              if (!String(refreshCadenceStretchErr).includes("REFRESH_CADENCE_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_refresh_cadence_stretch_view skipped",
                  refreshCadenceStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_submit_throttle_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_submit_throttle_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (submitThrottleStretchErr) {
              if (!String(submitThrottleStretchErr).includes("SUBMIT_THROTTLE_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_submit_throttle_stretch_view skipped",
                  submitThrottleStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_display_phase_lock_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_display_phase_lock_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (displayPhaseLockStretchErr) {
              if (!String(displayPhaseLockStretchErr).includes("DISPLAY_PHASE_LOCK_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_display_phase_lock_stretch_view skipped",
                  displayPhaseLockStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_frame_pacing_latch_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_frame_pacing_latch_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (framePacingLatchStretchErr) {
              if (!String(framePacingLatchStretchErr).includes("FRAME_PACING_LATCH_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_frame_pacing_latch_stretch_view skipped",
                  framePacingLatchStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_swapchain_tick_align_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_swapchain_tick_align_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (swapchainTickAlignStretchErr) {
              if (!String(swapchainTickAlignStretchErr).includes("SWAPCHAIN_TICK_ALIGN_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_swapchain_tick_align_stretch_view skipped",
                  swapchainTickAlignStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_vsync_rearm_latch_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_vsync_rearm_latch_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (vsyncRearmLatchStretchErr) {
              if (!String(vsyncRearmLatchStretchErr).includes("VSYNC_REARM_LATCH_STRETCH")) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_vsync_rearm_latch_stretch_view skipped",
                  vsyncRearmLatchStretchErr
                );
              }
            }
            try {
              r.osr_gpu_vk_present_queue_present_resubmit_gate_stretch = await invoke(
                "stage_osr_gpu_vk_present_queue_present_resubmit_gate_stretch_view",
                { path: r.osr_full_shm_path }
              );
            } catch (presentResubmitGateStretchErr) {
              if (
                !String(presentResubmitGateStretchErr).includes("PRESENT_RESUBMIT_GATE_STRETCH")
              ) {
                console.warn(
                  "stage_osr_gpu_vk_present_queue_present_resubmit_gate_stretch_view skipped",
                  presentResubmitGateStretchErr
                );
              }
            }
          } catch (gpuErr) {
            try {
              r.osr_gpu_texture = await invoke("stage_osr_gpu_texture", {
                path: r.osr_full_shm_path,
              });
            } catch (fallbackErr) {
              console.warn("stage_osr_gpu_texture skipped", fallbackErr);
            }
            if (gpuErr.message?.includes("LERTIVAINT_OSR_GPU_MEMFD")) {
              console.warn("memfd GPU path disabled", gpuErr);
            }
          }
        } catch (err) {
          console.warn("stage_osr_dmabuf failed", err);
        }
      }
    } catch (err) {
      console.warn("osr_gpu_stage failed", err);
    }
  }

  if (!paintedOsr) {
    const pending = document.documentElement.dataset.navPending === "1";
    const awaitingOsrPaint =
      renderMetaReadyForDisplay(view?.render) ||
      Boolean(view?.render?.osr_full_shm_path || view?.render?.osr_frame_ready);
    if (view.use_iframe) {
      osrStage.classList.add("hidden");
      osrCanvas.classList.add("hidden");
      frame.classList.remove("hidden");
      const src = resolveContentFrameSrc(view.location);
      frame.onload = () => {
        syncProductVersionLabels();
      };
      frame.src = src;
    } else if (pending || awaitingOsrPaint) {
      const holdNtpFrame = shellProgressiveNavHoldFrameActive();
      if (!holdNtpFrame) {
        frame.classList.add("hidden");
      }
      if (view?.render) {
        layoutOsrStage(view.render);
      }
      if (!holdNtpFrame) {
        osrStage.classList.remove("hidden");
        osrCanvas.classList.remove("hidden");
        clearNavError();
        setOsrLoading(true);
        if (renderStatus && document.documentElement.dataset.explorerDevpanels === "1") {
          renderStatus.textContent = t("nav-loading-pending");
          renderStatus.classList.remove("hidden");
        }
      } else {
        clearNavError();
      }
      if (awaitingOsrPaint && view?.render) {
        void kickOsrPaintBurst(view, { force: true });
      }
    } else {
      osrStage.classList.add("hidden");
      osrCanvas.classList.add("hidden");
      frame.classList.add("hidden");
      {
        let navMsg = t("nav-error-renderer");
        try {
          const eng = await invoke("shell_engine_status");
          if (eng.last_renderer_nav_error) {
            navMsg = t("nav-error-texture", { detail: eng.last_renderer_nav_error });
          }
        } catch {
          /* shell_engine_status unavailable */
        }
        showNavError(navMsg);
      }
    }
  }

  if (r) {
    let extra = "";
    if (r.cef_api_hash != null) {
      extra += t("render-status-cef-hash", { hash: r.cef_api_hash });
    }
    if (r.osr_dma_buf_hint) {
      extra += t("render-status-dmabuf", { hint: r.osr_dma_buf_hint });
    }
    if (r.osr_dma_buf_prime) {
      const p = r.osr_dma_buf_prime;
      extra += t("render-status-prime", {
        fd: p.drm_prime_fd ?? p.cef_accelerated_fd ?? p.memfd,
        status: p.import_status,
        stride: p.stride,
      });
    }
    if (r.osr_gpu_texture) {
      const g = r.osr_gpu_texture;
      extra += t("render-status-gpu", {
        backend: g.backend,
        format: g.texture_format,
        status: g.status,
      });
      if (g.import_path) {
        extra += t("render-status-gpu-path", { path: g.import_path });
      }
      if (g.cef_scm_wgpu_e2e_bind) {
        extra += t("render-status-e2e-bind", { bind: g.cef_scm_wgpu_e2e_bind });
      }
      if (g.tauri_external_texture) {
        extra += t("render-status-tauri-external", { label: g.tauri_external_texture });
      }
      if (g.tauri_swapchain_present) {
        extra += t("render-status-tauri-swapchain", { label: g.tauri_swapchain_present });
      }
      if (g.tauri_surface_swapchain) {
        extra += t("render-status-tauri-surface", { label: g.tauri_surface_swapchain });
      }
      if (g.tauri_live_surface) {
        extra += t("render-status-tauri-live-surface", { label: g.tauri_live_surface });
      }
      if (g.tauri_window_present) {
        extra += t("render-status-tauri-window-present", { label: g.tauri_window_present });
      }
      if (g.tauri_hw_present) {
        extra += t("render-status-tauri-hw-present", { label: g.tauri_hw_present });
      }
      if (g.vulkan_present_queue) {
        extra += t("render-status-vulkan-present-queue", { label: g.vulkan_present_queue });
      }
      if (g.vk_queue_present_khr) {
        extra += t("render-status-vk-present-khr", { label: g.vk_queue_present_khr });
      }
      if (g.vk_loader_present_khr) {
        extra += t("render-status-vk-loader-present", { label: g.vk_loader_present_khr });
      }
      if (g.vk_dlsym_present_khr) {
        extra += t("render-status-vk-dlsym-present", { label: g.vk_dlsym_present_khr });
      }
      if (g.vk_dispatch_present_khr) {
        extra += t("render-status-vk-dispatch-present", { label: g.vk_dispatch_present_khr });
      }
      if (g.vk_hw_queue_submit) {
        extra += t("render-status-vk-hw-queue-submit", { label: g.vk_hw_queue_submit });
      }
      if (g.vk_present_sync) {
        extra += t("render-status-vk-present-sync", { label: g.vk_present_sync });
      }
      if (g.vk_acquire_next_image) {
        extra += t("render-status-vk-acquire-next-image", { label: g.vk_acquire_next_image });
      }
      if (g.vk_wsi_surface) {
        extra += t("render-status-vk-wsi-surface", { label: g.vk_wsi_surface });
      }
      if (g.vk_swapchain_extent) {
        extra += t("render-status-vk-swapchain-extent", { label: g.vk_swapchain_extent });
      }
      if (g.vk_swapchain_image_count) {
        extra += t("render-status-vk-swapchain-image-count", {
          label: g.vk_swapchain_image_count,
        });
      }
      if (g.vk_swapchain_recreate) {
        extra += t("render-status-vk-swapchain-recreate", { label: g.vk_swapchain_recreate });
      }
      if (g.vk_present_region) {
        extra += t("render-status-vk-present-region", { label: g.vk_present_region });
      }
      if (g.vk_present_timing) {
        extra += t("render-status-vk-present-timing", { label: g.vk_present_timing });
      }
      if (g.vk_present_mode) {
        extra += t("render-status-vk-present-mode-fifo", { label: g.vk_present_mode });
      }
      if (g.vk_present_wait_idle) {
        extra += t("render-status-vk-present-wait-idle", { label: g.vk_present_wait_idle });
      }
      if (g.vk_present_fence_recycle) {
        extra += t("render-status-vk-present-fence-recycle", { label: g.vk_present_fence_recycle });
      }
      if (g.vk_present_semaphore_pool) {
        extra += t("render-status-vk-present-semaphore-pool", {
          label: g.vk_present_semaphore_pool,
        });
      }
      if (g.vk_present_shared_image) {
        extra += t("render-status-vk-present-shared-image", {
          label: g.vk_present_shared_image,
        });
      }
      if (g.vk_present_compositor_layer) {
        extra += t("render-status-vk-present-compositor-layer", {
          label: g.vk_present_compositor_layer,
        });
      }
      if (g.vk_present_hdr_metadata) {
        extra += t("render-status-vk-present-hdr-metadata", {
          label: g.vk_present_hdr_metadata,
        });
      }
      if (g.vk_present_color_space) {
        extra += t("render-status-vk-present-color-space", {
          label: g.vk_present_color_space,
        });
      }
      if (g.vk_present_gamma_ramp) {
        extra += t("render-status-vk-present-gamma-ramp", {
          label: g.vk_present_gamma_ramp,
        });
      }
      if (g.vk_present_eotf_curve) {
        extra += t("render-status-vk-present-eotf-curve", {
          label: g.vk_present_eotf_curve,
        });
      }
      if (g.vk_present_tonemap_lut) {
        extra += t("render-status-vk-present-tonemap-lut", {
          label: g.vk_present_tonemap_lut,
        });
      }
      if (g.vk_present_wide_gamut_matrix) {
        extra += t("render-status-vk-present-wide-gamut-matrix", {
          label: g.vk_present_wide_gamut_matrix,
        });
      }
      if (g.vk_present_chromatic_adaptation) {
        extra += t("render-status-vk-present-chromatic-adaptation", {
          label: g.vk_present_chromatic_adaptation,
        });
      }
      if (g.vk_present_white_point_trim) {
        extra += t("render-status-vk-present-white-point-trim", {
          label: g.vk_present_white_point_trim,
        });
      }
      if (g.vk_present_contrast_reserve) {
        extra += t("render-status-vk-present-contrast-reserve", {
          label: g.vk_present_contrast_reserve,
        });
      }
      if (g.vk_present_perceptual_quantizer) {
        extra += t("render-status-vk-present-perceptual-quantizer", {
          label: g.vk_present_perceptual_quantizer,
        });
      }
      if (g.vk_present_hlg_ootf) {
        extra += t("render-status-vk-present-hlg-ootf", {
          label: g.vk_present_hlg_ootf,
        });
      }
      if (g.vk_present_sdr_fallback_curve) {
        extra += t("render-status-vk-present-sdr-fallback-curve", {
          label: g.vk_present_sdr_fallback_curve,
        });
      }
      if (g.vk_present_display_mapping_lut) {
        extra += t("render-status-vk-present-display-mapping-lut", {
          label: g.vk_present_display_mapping_lut,
        });
      }
      if (g.vk_present_metadata_embed_tag) {
        extra += t("render-status-vk-present-metadata-embed-tag", {
          label: g.vk_present_metadata_embed_tag,
        });
      }
      if (g.vk_present_frame_stamp_hash) {
        extra += t("render-status-vk-present-frame-stamp-hash", {
          label: g.vk_present_frame_stamp_hash,
        });
      }
      if (g.vk_present_overlay_blend) {
        extra += t("render-status-vk-present-overlay-blend", {
          label: g.vk_present_overlay_blend,
        });
      }
      if (g.vk_present_damage_region_clip) {
        extra += t("render-status-vk-present-damage-region-clip", {
          label: g.vk_present_damage_region_clip,
        });
      }
      if (g.vk_present_hdr_static_metadata_block) {
        extra += t("render-status-vk-present-hdr-static-metadata", {
          label: g.vk_present_hdr_static_metadata_block,
        });
      }
      if (g.vk_present_wait_idle_barrier) {
        extra += t("render-status-vk-present-wait-idle-barrier", {
          label: g.vk_present_wait_idle_barrier,
        });
      }
      if (g.vk_present_fence_recycle_batch) {
        extra += t("render-status-vk-present-fence-recycle-batch", {
          label: g.vk_present_fence_recycle_batch,
        });
      }
      if (g.vk_present_semaphore_pool_warmup) {
        extra += t("render-status-vk-present-semaphore-pool-warmup", {
          label: g.vk_present_semaphore_pool_warmup,
        });
      }
      if (g.vk_present_shared_image_handoff) {
        extra += t("render-status-vk-present-shared-image-handoff", {
          label: g.vk_present_shared_image_handoff,
        });
      }
      if (g.vk_present_compositor_layer_submit) {
        extra += t("render-status-vk-present-compositor-layer-submit", {
          label: g.vk_present_compositor_layer_submit,
        });
      }
      if (g.vk_present_frame_latch_signal) {
        extra += t("render-status-vk-present-frame-latch-signal", {
          label: g.vk_present_frame_latch_signal,
        });
      }
      if (g.vk_present_display_refresh_tick) {
        extra += t("render-status-vk-present-display-refresh-tick", {
          label: g.vk_present_display_refresh_tick,
        });
      }
      if (g.vk_present_vsync_arm) {
        extra += t("render-status-vk-present-vsync-arm", {
          label: g.vk_present_vsync_arm,
        });
      }
      if (g.vk_present_swapchain_retire_handshake) {
        extra += t("render-status-vk-present-swapchain-retire-handshake", {
          label: g.vk_present_swapchain_retire_handshake,
        });
      }
      if (g.vk_present_queue_drain_fence) {
        extra += t("render-status-vk-present-queue-drain-fence", {
          label: g.vk_present_queue_drain_fence,
        });
      }
      if (g.vk_present_queue_flush_barrier) {
        extra += t("render-status-vk-present-queue-flush-barrier", {
          label: g.vk_present_queue_flush_barrier,
        });
      }
      if (g.vk_present_queue_idle_signal) {
        extra += t("render-status-vk-present-queue-idle-signal", {
          label: g.vk_present_queue_idle_signal,
        });
      }
      if (g.vk_present_queue_completion_fence) {
        extra += t("render-status-vk-present-queue-completion-fence", {
          label: g.vk_present_queue_completion_fence,
        });
      }
      if (g.vk_present_queue_teardown_signal) {
        extra += t("render-status-vk-present-queue-teardown-signal", {
          label: g.vk_present_queue_teardown_signal,
        });
      }
      if (g.vk_present_queue_reset_barrier) {
        extra += t("render-status-vk-present-queue-reset-barrier", {
          label: g.vk_present_queue_reset_barrier,
        });
      }
      if (g.vk_present_queue_reinit_handshake) {
        extra += t("render-status-vk-present-queue-reinit-handshake", {
          label: g.vk_present_queue_reinit_handshake,
        });
      }
      if (g.vk_present_queue_warm_resume_signal) {
        extra += t("render-status-vk-present-queue-warm-resume-signal", {
          label: g.vk_present_queue_warm_resume_signal,
        });
      }
      if (g.vk_present_queue_device_relink_fence) {
        extra += t("render-status-vk-present-queue-device-relink-fence", {
          label: g.vk_present_queue_device_relink_fence,
        });
      }
      if (g.vk_present_queue_submit_relink_handshake) {
        extra += t("render-status-vk-present-queue-submit-relink-handshake", {
          label: g.vk_present_queue_submit_relink_handshake,
        });
      }
      if (g.vk_present_queue_present_resubmit_gate) {
        extra += t("render-status-vk-present-queue-present-resubmit-gate", {
          label: g.vk_present_queue_present_resubmit_gate,
        });
      }
      if (g.vk_present_queue_vsync_rearm_latch) {
        extra += t("render-status-vk-present-queue-vsync-rearm-latch", {
          label: g.vk_present_queue_vsync_rearm_latch,
        });
      }
      if (g.vk_present_queue_swapchain_tick_align) {
        extra += t("render-status-vk-present-queue-swapchain-tick-align", {
          label: g.vk_present_queue_swapchain_tick_align,
        });
      }
      if (g.vk_present_queue_frame_pacing_latch) {
        extra += t("render-status-vk-present-queue-frame-pacing-latch", {
          label: g.vk_present_queue_frame_pacing_latch,
        });
      }
      if (g.vk_present_queue_display_phase_lock) {
        extra += t("render-status-vk-present-queue-display-phase-lock", {
          label: g.vk_present_queue_display_phase_lock,
        });
      }
      if (g.vk_present_queue_refresh_cadence_gate) {
        extra += t("render-status-vk-present-queue-refresh-cadence-gate", {
          label: g.vk_present_queue_refresh_cadence_gate,
        });
      }
      if (g.vk_present_queue_compositor_yield_gate) {
        extra += t("render-status-vk-present-queue-compositor-yield-gate", {
          label: g.vk_present_queue_compositor_yield_gate,
        });
      }
      if (g.vk_present_queue_submit_throttle_gate) {
        extra += t("render-status-vk-present-queue-submit-throttle-gate", {
          label: g.vk_present_queue_submit_throttle_gate,
        });
      }
      if (g.vk_present_queue_retire_defer_gate) {
        extra += t("render-status-vk-present-queue-retire-defer-gate", {
          label: g.vk_present_queue_retire_defer_gate,
        });
      }
      if (g.vk_present_queue_swapchain_recycle_defer) {
        extra += t("render-status-vk-present-queue-swapchain-recycle-defer", {
          label: g.vk_present_queue_swapchain_recycle_defer,
        });
      }
      if (g.vk_present_queue_present_idle_stretch) {
        extra += t("render-status-vk-present-queue-present-idle-stretch", {
          label: g.vk_present_queue_present_idle_stretch,
        });
      }
      if (g.vk_present_queue_flush_stretch) {
        extra += t("render-status-vk-present-queue-flush-stretch", {
          label: g.vk_present_queue_flush_stretch,
        });
      }
      if (g.vk_present_queue_drain_stretch) {
        extra += t("render-status-vk-present-queue-drain-stretch", {
          label: g.vk_present_queue_drain_stretch,
        });
      }
      if (g.vk_present_queue_warmup_stretch) {
        extra += t("render-status-vk-present-queue-warmup-stretch", {
          label: g.vk_present_queue_warmup_stretch,
        });
      }
      if (g.vk_present_queue_barrier_stretch) {
        extra += t("render-status-vk-present-queue-barrier-stretch", {
          label: g.vk_present_queue_barrier_stretch,
        });
      }
      if (g.vk_present_queue_completion_stretch) {
        extra += t("render-status-vk-present-queue-completion-stretch", {
          label: g.vk_present_queue_completion_stretch,
        });
      }
      if (g.vk_present_queue_signal_stretch) {
        extra += t("render-status-vk-present-queue-signal-stretch", {
          label: g.vk_present_queue_signal_stretch,
        });
      }
      if (g.vk_present_queue_teardown_stretch) {
        extra += t("render-status-vk-present-queue-teardown-stretch", {
          label: g.vk_present_queue_teardown_stretch,
        });
      }
      if (g.vk_present_queue_reset_stretch) {
        extra += t("render-status-vk-present-queue-reset-stretch", {
          label: g.vk_present_queue_reset_stretch,
        });
      }
      if (g.vk_present_queue_reinit_stretch) {
        extra += t("render-status-vk-present-queue-reinit-stretch", {
          label: g.vk_present_queue_reinit_stretch,
        });
      }
      if (g.vk_present_queue_device_relink_stretch) {
        extra += t("render-status-vk-present-queue-device-relink-stretch", {
          label: g.vk_present_queue_device_relink_stretch,
        });
      }
      if (g.vk_present_queue_warm_resume_stretch) {
        extra += t("render-status-vk-present-queue-warm-resume-stretch", {
          label: g.vk_present_queue_warm_resume_stretch,
        });
      }
      if (g.vk_present_queue_submit_relink_stretch) {
        extra += t("render-status-vk-present-queue-submit-relink-stretch", {
          label: g.vk_present_queue_submit_relink_stretch,
        });
      }
      if (g.vk_present_queue_present_resubmit_stretch) {
        extra += t("render-status-vk-present-queue-present-resubmit-stretch", {
          label: g.vk_present_queue_present_resubmit_stretch,
        });
      }
      if (g.vk_present_queue_compositor_yield_stretch) {
        extra += t("render-status-vk-present-queue-compositor-yield-stretch", {
          label: g.vk_present_queue_compositor_yield_stretch,
        });
      }
      if (g.vk_present_queue_refresh_cadence_stretch) {
        extra += t("render-status-vk-present-queue-refresh-cadence-stretch", {
          label: g.vk_present_queue_refresh_cadence_stretch,
        });
      }
      if (g.vk_present_queue_submit_throttle_stretch) {
        extra += t("render-status-vk-present-queue-submit-throttle-stretch", {
          label: g.vk_present_queue_submit_throttle_stretch,
        });
      }
      if (g.vk_present_queue_display_phase_lock_stretch) {
        extra += t("render-status-vk-present-queue-display-phase-lock-stretch", {
          label: g.vk_present_queue_display_phase_lock_stretch,
        });
      }
      if (g.vk_present_queue_frame_pacing_latch_stretch) {
        extra += t("render-status-vk-present-queue-frame-pacing-latch-stretch", {
          label: g.vk_present_queue_frame_pacing_latch_stretch,
        });
      }
      if (g.vk_present_queue_swapchain_tick_align_stretch) {
        extra += t("render-status-vk-present-queue-swapchain-tick-align-stretch", {
          label: g.vk_present_queue_swapchain_tick_align_stretch,
        });
      }
      if (g.vk_present_queue_vsync_rearm_latch_stretch) {
        extra += t("render-status-vk-present-queue-vsync-rearm-latch-stretch", {
          label: g.vk_present_queue_vsync_rearm_latch_stretch,
        });
      }
      if (g.vk_present_queue_present_resubmit_gate_stretch) {
        extra += t("render-status-vk-present-queue-present-resubmit-gate-stretch", {
          label: g.vk_present_queue_present_resubmit_gate_stretch,
        });
      }
    }
    if (r.osr_gpu_vk_present_vsync_arm?.vsync_arm_outcome) {
      extra += t("render-status-vk-present-vsync-arm-outcome", {
        label: r.osr_gpu_vk_present_vsync_arm.vsync_arm_outcome,
      });
    }
    if (r.osr_gpu_vk_present_swapchain_retire_handshake?.swapchain_retire_handshake_outcome) {
      extra += t("render-status-vk-present-swapchain-retire-handshake-outcome", {
        label: r.osr_gpu_vk_present_swapchain_retire_handshake.swapchain_retire_handshake_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_drain_fence?.queue_drain_fence_outcome) {
      extra += t("render-status-vk-present-queue-drain-fence-outcome", {
        label: r.osr_gpu_vk_present_queue_drain_fence.queue_drain_fence_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_flush_barrier?.queue_flush_barrier_outcome) {
      extra += t("render-status-vk-present-queue-flush-barrier-outcome", {
        label: r.osr_gpu_vk_present_queue_flush_barrier.queue_flush_barrier_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_idle_signal?.queue_idle_signal_outcome) {
      extra += t("render-status-vk-present-queue-idle-signal-outcome", {
        label: r.osr_gpu_vk_present_queue_idle_signal.queue_idle_signal_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_completion_fence?.queue_completion_fence_outcome) {
      extra += t("render-status-vk-present-queue-completion-fence-outcome", {
        label: r.osr_gpu_vk_present_queue_completion_fence.queue_completion_fence_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_teardown_signal?.queue_teardown_signal_outcome) {
      extra += t("render-status-vk-present-queue-teardown-signal-outcome", {
        label: r.osr_gpu_vk_present_queue_teardown_signal.queue_teardown_signal_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_reset_barrier?.queue_reset_barrier_outcome) {
      extra += t("render-status-vk-present-queue-reset-barrier-outcome", {
        label: r.osr_gpu_vk_present_queue_reset_barrier.queue_reset_barrier_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_reinit_handshake?.queue_reinit_handshake_outcome) {
      extra += t("render-status-vk-present-queue-reinit-handshake-outcome", {
        label: r.osr_gpu_vk_present_queue_reinit_handshake.queue_reinit_handshake_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_warm_resume_signal?.queue_warm_resume_signal_outcome) {
      extra += t("render-status-vk-present-queue-warm-resume-signal-outcome", {
        label: r.osr_gpu_vk_present_queue_warm_resume_signal.queue_warm_resume_signal_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_device_relink_fence?.queue_device_relink_fence_outcome) {
      extra += t("render-status-vk-present-queue-device-relink-fence-outcome", {
        label: r.osr_gpu_vk_present_queue_device_relink_fence.queue_device_relink_fence_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_submit_relink_handshake?.queue_submit_relink_handshake_outcome) {
      extra += t("render-status-vk-present-queue-submit-relink-handshake-outcome", {
        label:
          r.osr_gpu_vk_present_queue_submit_relink_handshake.queue_submit_relink_handshake_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_present_resubmit_gate?.queue_present_resubmit_gate_outcome) {
      extra += t("render-status-vk-present-queue-present-resubmit-gate-outcome", {
        label:
          r.osr_gpu_vk_present_queue_present_resubmit_gate.queue_present_resubmit_gate_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_vsync_rearm_latch?.queue_vsync_rearm_latch_outcome) {
      extra += t("render-status-vk-present-queue-vsync-rearm-latch-outcome", {
        label: r.osr_gpu_vk_present_queue_vsync_rearm_latch.queue_vsync_rearm_latch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_swapchain_tick_align?.queue_swapchain_tick_align_outcome) {
      extra += t("render-status-vk-present-queue-swapchain-tick-align-outcome", {
        label:
          r.osr_gpu_vk_present_queue_swapchain_tick_align.queue_swapchain_tick_align_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_frame_pacing_latch?.queue_frame_pacing_latch_outcome) {
      extra += t("render-status-vk-present-queue-frame-pacing-latch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_frame_pacing_latch.queue_frame_pacing_latch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_display_phase_lock?.queue_display_phase_lock_outcome) {
      extra += t("render-status-vk-present-queue-display-phase-lock-outcome", {
        label:
          r.osr_gpu_vk_present_queue_display_phase_lock.queue_display_phase_lock_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_refresh_cadence_gate?.queue_refresh_cadence_gate_outcome) {
      extra += t("render-status-vk-present-queue-refresh-cadence-gate-outcome", {
        label:
          r.osr_gpu_vk_present_queue_refresh_cadence_gate.queue_refresh_cadence_gate_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_compositor_yield_gate?.queue_compositor_yield_gate_outcome) {
      extra += t("render-status-vk-present-queue-compositor-yield-gate-outcome", {
        label:
          r.osr_gpu_vk_present_queue_compositor_yield_gate.queue_compositor_yield_gate_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_submit_throttle_gate?.queue_submit_throttle_gate_outcome) {
      extra += t("render-status-vk-present-queue-submit-throttle-gate-outcome", {
        label:
          r.osr_gpu_vk_present_queue_submit_throttle_gate.queue_submit_throttle_gate_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_retire_defer_gate?.queue_retire_defer_gate_outcome) {
      extra += t("render-status-vk-present-queue-retire-defer-gate-outcome", {
        label: r.osr_gpu_vk_present_queue_retire_defer_gate.queue_retire_defer_gate_outcome,
      });
    }
    if (
      r.osr_gpu_vk_present_queue_swapchain_recycle_defer?.queue_swapchain_recycle_defer_outcome
    ) {
      extra += t("render-status-vk-present-queue-swapchain-recycle-defer-outcome", {
        label:
          r.osr_gpu_vk_present_queue_swapchain_recycle_defer.queue_swapchain_recycle_defer_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_present_idle_stretch?.queue_present_idle_stretch_outcome) {
      extra += t("render-status-vk-present-queue-present-idle-stretch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_present_idle_stretch.queue_present_idle_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_flush_stretch?.queue_flush_stretch_outcome) {
      extra += t("render-status-vk-present-queue-flush-stretch-outcome", {
        label: r.osr_gpu_vk_present_queue_flush_stretch.queue_flush_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_drain_stretch?.queue_drain_stretch_outcome) {
      extra += t("render-status-vk-present-queue-drain-stretch-outcome", {
        label: r.osr_gpu_vk_present_queue_drain_stretch.queue_drain_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_warmup_stretch?.queue_warmup_stretch_outcome) {
      extra += t("render-status-vk-present-queue-warmup-stretch-outcome", {
        label: r.osr_gpu_vk_present_queue_warmup_stretch.queue_warmup_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_barrier_stretch?.queue_barrier_stretch_outcome) {
      extra += t("render-status-vk-present-queue-barrier-stretch-outcome", {
        label: r.osr_gpu_vk_present_queue_barrier_stretch.queue_barrier_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_completion_stretch?.queue_completion_stretch_outcome) {
      extra += t("render-status-vk-present-queue-completion-stretch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_completion_stretch.queue_completion_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_signal_stretch?.queue_signal_stretch_outcome) {
      extra += t("render-status-vk-present-queue-signal-stretch-outcome", {
        label: r.osr_gpu_vk_present_queue_signal_stretch.queue_signal_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_teardown_stretch?.queue_teardown_stretch_outcome) {
      extra += t("render-status-vk-present-queue-teardown-stretch-outcome", {
        label: r.osr_gpu_vk_present_queue_teardown_stretch.queue_teardown_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_reset_stretch?.queue_reset_stretch_outcome) {
      extra += t("render-status-vk-present-queue-reset-stretch-outcome", {
        label: r.osr_gpu_vk_present_queue_reset_stretch.queue_reset_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_reinit_stretch?.queue_reinit_stretch_outcome) {
      extra += t("render-status-vk-present-queue-reinit-stretch-outcome", {
        label: r.osr_gpu_vk_present_queue_reinit_stretch.queue_reinit_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_device_relink_stretch?.queue_device_relink_stretch_outcome) {
      extra += t("render-status-vk-present-queue-device-relink-stretch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_device_relink_stretch.queue_device_relink_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_warm_resume_stretch?.queue_warm_resume_stretch_outcome) {
      extra += t("render-status-vk-present-queue-warm-resume-stretch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_warm_resume_stretch.queue_warm_resume_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_submit_relink_stretch?.queue_submit_relink_stretch_outcome) {
      extra += t("render-status-vk-present-queue-submit-relink-stretch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_submit_relink_stretch.queue_submit_relink_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_present_resubmit_stretch?.queue_present_resubmit_stretch_outcome) {
      extra += t("render-status-vk-present-queue-present-resubmit-stretch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_present_resubmit_stretch.queue_present_resubmit_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_compositor_yield_stretch?.queue_compositor_yield_stretch_outcome) {
      extra += t("render-status-vk-present-queue-compositor-yield-stretch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_compositor_yield_stretch.queue_compositor_yield_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_refresh_cadence_stretch?.queue_refresh_cadence_stretch_outcome) {
      extra += t("render-status-vk-present-queue-refresh-cadence-stretch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_refresh_cadence_stretch.queue_refresh_cadence_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_submit_throttle_stretch?.queue_submit_throttle_stretch_outcome) {
      extra += t("render-status-vk-present-queue-submit-throttle-stretch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_submit_throttle_stretch.queue_submit_throttle_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_display_phase_lock_stretch?.queue_display_phase_lock_stretch_outcome) {
      extra += t("render-status-vk-present-queue-display-phase-lock-stretch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_display_phase_lock_stretch.queue_display_phase_lock_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_frame_pacing_latch_stretch?.queue_frame_pacing_latch_stretch_outcome) {
      extra += t("render-status-vk-present-queue-frame-pacing-latch-stretch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_frame_pacing_latch_stretch.queue_frame_pacing_latch_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_swapchain_tick_align_stretch?.queue_swapchain_tick_align_stretch_outcome) {
      extra += t("render-status-vk-present-queue-swapchain-tick-align-stretch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_swapchain_tick_align_stretch.queue_swapchain_tick_align_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_queue_vsync_rearm_latch_stretch?.queue_vsync_rearm_latch_stretch_outcome) {
      extra += t("render-status-vk-present-queue-vsync-rearm-latch-stretch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_vsync_rearm_latch_stretch.queue_vsync_rearm_latch_stretch_outcome,
      });
    }
    if (
      r.osr_gpu_vk_present_queue_present_resubmit_gate_stretch
        ?.queue_present_resubmit_gate_stretch_outcome
    ) {
      extra += t("render-status-vk-present-queue-present-resubmit-gate-stretch-outcome", {
        label:
          r.osr_gpu_vk_present_queue_present_resubmit_gate_stretch
            .queue_present_resubmit_gate_stretch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_display_refresh_tick?.display_refresh_tick_outcome) {
      extra += t("render-status-vk-present-display-refresh-tick-outcome", {
        label: r.osr_gpu_vk_present_display_refresh_tick.display_refresh_tick_outcome,
      });
    }
    if (r.osr_gpu_vk_present_frame_latch_signal?.frame_latch_signal_outcome) {
      extra += t("render-status-vk-present-frame-latch-signal-outcome", {
        label: r.osr_gpu_vk_present_frame_latch_signal.frame_latch_signal_outcome,
      });
    }
    if (r.osr_gpu_vk_present_compositor_layer_submit?.compositor_layer_submit_outcome) {
      extra += t("render-status-vk-present-compositor-layer-submit-outcome", {
        label: r.osr_gpu_vk_present_compositor_layer_submit.compositor_layer_submit_outcome,
      });
    }
    if (r.osr_gpu_vk_present_shared_image_handoff?.shared_image_handoff_outcome) {
      extra += t("render-status-vk-present-shared-image-handoff-outcome", {
        label: r.osr_gpu_vk_present_shared_image_handoff.shared_image_handoff_outcome,
      });
    }
    if (r.osr_gpu_vk_present_semaphore_pool_warmup?.semaphore_pool_warmup_outcome) {
      extra += t("render-status-vk-present-semaphore-pool-warmup-outcome", {
        label: r.osr_gpu_vk_present_semaphore_pool_warmup.semaphore_pool_warmup_outcome,
      });
    }
    if (r.osr_gpu_vk_present_fence_recycle_batch?.fence_recycle_batch_outcome) {
      extra += t("render-status-vk-present-fence-recycle-batch-outcome", {
        label: r.osr_gpu_vk_present_fence_recycle_batch.fence_recycle_batch_outcome,
      });
    }
    if (r.osr_gpu_vk_present_wait_idle_barrier?.wait_idle_barrier_outcome) {
      extra += t("render-status-vk-present-wait-idle-barrier-outcome", {
        label: r.osr_gpu_vk_present_wait_idle_barrier.wait_idle_barrier_outcome,
      });
    }
    if (r.osr_gpu_vk_present_hdr_static_metadata_block?.hdr_static_outcome) {
      extra += t("render-status-vk-present-hdr-static-metadata-outcome", {
        label: r.osr_gpu_vk_present_hdr_static_metadata_block.hdr_static_outcome,
      });
    }
    if (r.osr_gpu_vk_present_damage_region_clip?.damage_region_outcome) {
      extra += t("render-status-vk-present-damage-region-clip-outcome", {
        label: r.osr_gpu_vk_present_damage_region_clip.damage_region_outcome,
      });
    }
    if (r.osr_gpu_vk_present_overlay_blend?.overlay_blend_outcome) {
      extra += t("render-status-vk-present-overlay-blend-outcome", {
        label: r.osr_gpu_vk_present_overlay_blend.overlay_blend_outcome,
      });
    }
    if (r.osr_gpu_vk_present_frame_stamp_hash?.frame_stamp_outcome) {
      extra += t("render-status-vk-present-frame-stamp-hash-outcome", {
        label: r.osr_gpu_vk_present_frame_stamp_hash.frame_stamp_outcome,
      });
    }
    if (r.osr_gpu_vk_present_metadata_embed_tag?.metadata_outcome) {
      extra += t("render-status-vk-present-metadata-embed-tag-outcome", {
        label: r.osr_gpu_vk_present_metadata_embed_tag.metadata_outcome,
      });
    }
    if (r.osr_gpu_vk_present_display_mapping_lut?.display_lut_outcome) {
      extra += t("render-status-vk-present-display-mapping-lut-outcome", {
        label: r.osr_gpu_vk_present_display_mapping_lut.display_lut_outcome,
      });
    }
    if (r.osr_gpu_vk_present_sdr_fallback_curve?.sdr_fallback_outcome) {
      extra += t("render-status-vk-present-sdr-fallback-curve-outcome", {
        label: r.osr_gpu_vk_present_sdr_fallback_curve.sdr_fallback_outcome,
      });
    }
    if (r.osr_gpu_vk_present_hlg_ootf?.hlg_outcome) {
      extra += t("render-status-vk-present-hlg-ootf-outcome", {
        label: r.osr_gpu_vk_present_hlg_ootf.hlg_outcome,
      });
    }
    if (r.osr_gpu_vk_present_perceptual_quantizer?.pq_outcome) {
      extra += t("render-status-vk-present-perceptual-quantizer-outcome", {
        label: r.osr_gpu_vk_present_perceptual_quantizer.pq_outcome,
      });
    }
    if (r.osr_gpu_vk_present_contrast_reserve?.contrast_outcome) {
      extra += t("render-status-vk-present-contrast-reserve-outcome", {
        label: r.osr_gpu_vk_present_contrast_reserve.contrast_outcome,
      });
    }
    if (r.osr_gpu_vk_present_white_point_trim?.white_point_outcome) {
      extra += t("render-status-vk-present-white-point-trim-outcome", {
        label: r.osr_gpu_vk_present_white_point_trim.white_point_outcome,
      });
    }
    if (r.osr_gpu_vk_present_chromatic_adaptation?.chromatic_outcome) {
      extra += t("render-status-vk-present-chromatic-adaptation-outcome", {
        label: r.osr_gpu_vk_present_chromatic_adaptation.chromatic_outcome,
      });
    }
    if (r.osr_gpu_vk_present_wide_gamut_matrix?.wide_gamut_outcome) {
      extra += t("render-status-vk-present-wide-gamut-matrix-outcome", {
        label: r.osr_gpu_vk_present_wide_gamut_matrix.wide_gamut_outcome,
      });
    }
    if (r.osr_gpu_vk_present_tonemap_lut?.tonemap_outcome) {
      extra += t("render-status-vk-present-tonemap-lut-outcome", {
        label: r.osr_gpu_vk_present_tonemap_lut.tonemap_outcome,
      });
    }
    if (r.osr_gpu_vk_present_eotf_curve?.eotf_outcome) {
      extra += t("render-status-vk-present-eotf-curve-outcome", {
        label: r.osr_gpu_vk_present_eotf_curve.eotf_outcome,
      });
    }
    if (r.osr_gpu_vk_present_gamma_ramp?.gamma_outcome) {
      extra += t("render-status-vk-present-gamma-ramp-outcome", {
        label: r.osr_gpu_vk_present_gamma_ramp.gamma_outcome,
      });
    }
    if (r.osr_gpu_vk_present_color_space?.color_space_outcome) {
      extra += t("render-status-vk-present-color-space-outcome", {
        label: r.osr_gpu_vk_present_color_space.color_space_outcome,
      });
    }
    if (r.osr_gpu_vk_present_hdr_metadata?.hdr_outcome) {
      extra += t("render-status-vk-present-hdr-metadata-outcome", {
        label: r.osr_gpu_vk_present_hdr_metadata.hdr_outcome,
      });
    }
    if (r.osr_gpu_vk_present_compositor_layer?.compositor_outcome) {
      extra += t("render-status-vk-present-compositor-layer-outcome", {
        label: r.osr_gpu_vk_present_compositor_layer.compositor_outcome,
      });
    }
    if (r.osr_gpu_vk_present_shared_image?.shared_outcome) {
      extra += t("render-status-vk-present-shared-image-outcome", {
        label: r.osr_gpu_vk_present_shared_image.shared_outcome,
      });
    }
    if (r.osr_gpu_vk_present_semaphore_pool?.pool_outcome) {
      extra += t("render-status-vk-present-semaphore-pool-outcome", {
        label: r.osr_gpu_vk_present_semaphore_pool.pool_outcome,
      });
    }
    if (r.osr_gpu_vk_present_fence_recycle?.recycle_outcome) {
      extra += t("render-status-vk-present-fence-recycle-outcome", {
        label: r.osr_gpu_vk_present_fence_recycle.recycle_outcome,
      });
    }
    if (r.osr_gpu_vk_present_wait_idle?.wait_outcome) {
      extra += t("render-status-vk-present-wait-idle-outcome", {
        label: r.osr_gpu_vk_present_wait_idle.wait_outcome,
      });
    }
    if (r.osr_gpu_vk_present_mode_fifo?.mode_outcome) {
      extra += t("render-status-vk-present-mode-fifo-outcome", {
        label: r.osr_gpu_vk_present_mode_fifo.mode_outcome,
      });
    }
    if (r.osr_gpu_vk_present_timing?.timing_outcome) {
      extra += t("render-status-vk-present-timing-outcome", {
        label: r.osr_gpu_vk_present_timing.timing_outcome,
      });
    }
    if (r.osr_gpu_vk_present_region?.region_outcome) {
      extra += t("render-status-vk-present-region-outcome", {
        label: r.osr_gpu_vk_present_region.region_outcome,
      });
    }
    if (r.osr_gpu_vk_swapchain_recreate?.recreate_outcome) {
      extra += t("render-status-vk-swapchain-recreate-outcome", {
        label: r.osr_gpu_vk_swapchain_recreate.recreate_outcome,
      });
    }
    if (r.osr_gpu_vk_swapchain_image_count?.image_count_outcome) {
      extra += t("render-status-vk-swapchain-image-count-outcome", {
        label: r.osr_gpu_vk_swapchain_image_count.image_count_outcome,
        min: r.osr_gpu_vk_swapchain_image_count.min_images ?? 0,
      });
    }
    if (r.osr_gpu_vk_swapchain_extent?.extent_outcome) {
      extra += t("render-status-vk-swapchain-extent-outcome", {
        label: r.osr_gpu_vk_swapchain_extent.extent_outcome,
      });
    }
    if (r.osr_gpu_vk_wsi_surface?.wsi_outcome) {
      extra += t("render-status-vk-wsi-outcome", {
        label: r.osr_gpu_vk_wsi_surface.wsi_outcome,
        platform: r.osr_gpu_vk_wsi_surface.wsi_platform ?? "",
      });
    }
    if (r.osr_gpu_vk_acquire_next_image?.acquire_outcome) {
      extra += t("render-status-vk-acquire-outcome", {
        label: r.osr_gpu_vk_acquire_next_image.acquire_outcome,
      });
    }
    if (r.osr_gpu_vk_present_sync?.sync_outcome) {
      extra += t("render-status-vk-present-sync-outcome", {
        label: r.osr_gpu_vk_present_sync.sync_outcome,
      });
    }
    if (r.osr_gpu_vk_hw_queue_submit?.submit_outcome) {
      extra += t("render-status-vk-hw-submit-outcome", {
        label: r.osr_gpu_vk_hw_queue_submit.submit_outcome,
      });
    }
    if (r.osr_gpu_vk_dispatch_present?.dispatch_outcome) {
      extra += t("render-status-vk-dispatch-outcome", {
        label: r.osr_gpu_vk_dispatch_present.dispatch_outcome,
      });
    }
    if (r.osr_gpu_vk_dlsym_present?.dlsym_probe) {
      extra += t("render-status-vk-dlsym-probe", {
        label: r.osr_gpu_vk_dlsym_present.dlsym_probe,
      });
    }
    if (r.osr_gpu_vk_loader_present?.loader_resolved) {
      extra += t("render-status-vk-loader-resolved", {
        label: r.osr_gpu_vk_loader_present.loader_resolved,
      });
    }
    if (r.osr_gpu_vk_present_khr?.present_khr_wired) {
      extra += t("render-status-vk-present-khr-wired", {
        label: r.osr_gpu_vk_present_khr.present_khr_wired,
      });
    }
    if (r.osr_gpu_vulkan_present?.present_queue_label) {
      extra += t("render-status-vulkan-present-wired", {
        label: r.osr_gpu_vulkan_present.present_queue_label,
      });
    }
    if (r.osr_gpu_hw_present?.hw_present_hook) {
      extra += t("render-status-tauri-hw-hook", {
        label: r.osr_gpu_hw_present.hw_present_hook,
      });
    }
    if (r.osr_gpu_window_present?.swapchain_present_label) {
      extra += t("render-status-tauri-win-swapchain", {
        label: r.osr_gpu_window_present.swapchain_present_label,
      });
    }
    if (r.osr_gpu_live_surface?.window_attach_label) {
      extra += t("render-status-tauri-live-attach", {
        label: r.osr_gpu_live_surface.window_attach_label,
      });
    }
    if (r.osr_gpu_e2e_view?.metrics) {
      const m = r.osr_gpu_e2e_view.metrics;
      extra += t("render-status-e2e-metrics", {
        sigv4: m.sigv4_presign_e2e_count,
        wired: m.e2e_wired_spike_count,
      });
    }
    renderStatus.textContent = t("render-status-line", {
      backend: r.paint_backend,
      fw: r.frame_width,
      fh: r.frame_height,
      osr_fmt: r.osr_pixel_format,
      osr_bytes: r.osr_byte_len,
      osr_hash: r.osr_checksum_hex.slice(0, 8),
      pid: r.renderer_id,
      extra,
    });
    renderStatus.classList.remove("hidden");
    if (r.osr_dma_buf_hint && paintedOsr) {
      osrCaption.textContent += r.osr_dma_buf_prime
        ? t("osr-caption-prime", { memfd: r.osr_dma_buf_prime.memfd })
        : t("osr-caption-gpu-staging", { hint: r.osr_dma_buf_hint });
    }
  } else {
    renderStatus.classList.add("hidden");
  }

  syncOsrLiveLoop(view);
  if (view.tab_kind === "web" && view.render) {
    await appendMacosOsrProfileHint();
  }
  syncShellViewportFieldDiagnostics(view);
}

let navigateQueue = Promise.resolve();

const SHELL_INVOKE_TIMEOUT_MS = 12_000;
const RENDERER_POLL_INTERVAL_MS = 500;
const RENDERER_POLL_FAST_MS = 120;
const RENDERER_POLL_MID_MS = 250;
const RENDERER_POLL_MAX_MS = 120_000;

function shellLiveMetaPaintReady(live) {
  if (!live?.paint_backend) {
    return false;
  }
  if (live.paint_backend.startsWith("cef-embed-error:")) {
    return false;
  }
  return Boolean(
    live.osr_frame_ready ||
      live.osr_full_shm_path ||
      live.osr_preview_len > 0 ||
      (live.frame_width > 0 && live.frame_height > 0 && live.osr_byte_len > 0),
  );
}

function navigateViewFromLiveMeta(view, live) {
  const render = {
    ...(view?.render ?? {}),
    paint_backend: live.paint_backend,
    cef_api_hash: view?.render?.cef_api_hash ?? null,
    renderer_id: view?.render?.renderer_id ?? 0,
    frame_width: live.frame_width,
    frame_height: live.frame_height,
    osr_pixel_format: view?.render?.osr_pixel_format ?? "bgra8_cef_onpaint",
    osr_byte_len: live.osr_byte_len,
    osr_checksum_hex: view?.render?.osr_checksum_hex ?? "live",
    osr_preview_width: view?.render?.osr_preview_width ?? 0,
    osr_preview_height: view?.render?.osr_preview_height ?? 0,
    osr_preview_bgra_base64: "",
    osr_full_shm_path: live.osr_full_shm_path ?? null,
    osr_frame_ready: true,
    osr_dma_buf_hint: view?.render?.osr_dma_buf_hint ?? null,
    osr_cef_accelerated_stub: view?.render?.osr_cef_accelerated_stub ?? false,
    osr_accelerated_fd: view?.render?.osr_accelerated_fd ?? null,
  };
  return { ...view, render };
}

async function pollNavigateViewUntilRender() {
  const deadline = Date.now() + RENDERER_POLL_MAX_MS;
  let pollAttempt = 0;
  while (Date.now() < deadline) {
    const view = await invoke("shell_current_navigate_view");
    if (await navigateViewDisplayReady(view)) {
      return view;
    }
    try {
      const live = await invoke("shell_osr_live_report");
      if (live?.last_renderer_nav_error) {
        throw new Error(
          t("nav-error-texture", { detail: live.last_renderer_nav_error }),
        );
      }
      if (shellLiveMetaPaintReady(live)) {
        return navigateViewFromLiveMeta(view, live);
      }
    } catch (liveErr) {
      if (String(liveErr).includes("nav-error-texture")) {
        throw liveErr;
      }
    }
    try {
      const eng = await invoke("shell_engine_status");
      if (eng.last_renderer_nav_error) {
        throw new Error(
          t("nav-error-texture", { detail: eng.last_renderer_nav_error }),
        );
      }
    } catch (engErr) {
      if (String(engErr).includes("nav-error-texture")) {
        throw engErr;
      }
    }
    const delay =
      pollAttempt < 40
        ? RENDERER_POLL_FAST_MS
        : pollAttempt < 100
          ? RENDERER_POLL_MID_MS
          : RENDERER_POLL_INTERVAL_MS;
    pollAttempt += 1;
    await new Promise((resolve) => setTimeout(resolve, delay));
  }
  throw new Error(t("nav-error-timeout", { detail: "CEF renderer" }));
}

async function kickOsrPaintBurst(view, { ticks = 48, intervalMs = 16, force = false } = {}) {
  if (
    !force &&
    !osrFluidityCoalesceEnabled &&
    document.documentElement.dataset.shellBootComplete !== "1"
  ) {
    return;
  }
  const r = view?.render;
  const webCef =
    view?.tab_kind === "web" &&
    !view?.use_iframe &&
    !usesLocalStartPage(view?.location);
  const backend = r?.paint_backend ?? "";
  const hasCef =
    webCef &&
    !backend.startsWith("cef-embed-error:") &&
    !backend.startsWith("paint-tick:skipped") &&
    (r?.osr_full_shm_path ||
      r?.osr_preview_bgra_base64 ||
      r?.osr_frame_ready ||
      (r?.frame_width > 0 && backend.includes("cef")));
  if (!hasCef) {
    return;
  }
  await syncOsrViewportToShell({ repaint: true });
  for (let i = 0; i < ticks; i++) {
    try {
      const render = await invokeOsrPaintTick();
      if (render && (await paintOsrFromRender(render))) {
        markOsrBlackFrameGate(false);
        return true;
      }
    } catch (err) {
      console.warn("kickOsrPaintBurst", err);
    }
    await new Promise((resolve) => setTimeout(resolve, intervalMs));
  }
  return false;
}

function startOsrRefreshPaintBurst() {
  if (!osrFluidityCoalesceEnabled) {
    return;
  }
  void kickOsrPaintBurst(
    {
      tab_kind: "web",
      use_iframe: false,
      render: { paint_backend: "cef-embed", frame_width: 1, osr_frame_ready: true },
    },
    {
      ticks: OSR_REFRESH_PAINT_BURST_TICKS,
      intervalMs: OSR_REFRESH_PAINT_BURST_INTERVAL_MS,
    },
  );
}

function withShellInvokeTimeout(promise, label) {
  return Promise.race([
    promise,
    new Promise((_, reject) => {
      window.setTimeout(
        () => reject(new Error(`${label} zaman aşımı (${SHELL_INVOKE_TIMEOUT_MS}ms)`)),
        SHELL_INVOKE_TIMEOUT_MS,
      );
    }),
  ]);
}

function viewNeedsAsyncRenderer(view) {
  return (
    view?.tab_kind === "web" &&
    !view.use_iframe &&
    !view.render &&
    !usesLocalStartPage(view.location)
  );
}

function navigateViewForApply(view) {
  if (!viewNeedsAsyncRenderer(view)) {
    return view;
  }
  return { ...view, render: null };
}

function renderMetaReadyForDisplay(render) {
  if (!render) {
    return false;
  }
  if (
    render.paint_backend?.startsWith("cef-embed-error:") ||
    render.paint_backend?.startsWith("paint-tick:skipped")
  ) {
    return false;
  }
  if (render.osr_frame_ready || render.osr_full_shm_path || render.osr_preview_bgra_base64) {
    return true;
  }
  const backend = render.paint_backend ?? "";
  return (
    render.frame_width > 0 &&
    render.frame_height > 0 &&
    render.osr_byte_len > 0 &&
    (backend.includes("cef-embed") || backend.includes("cef"))
  );
}

function runNavigate(fn, { hintUrl } = {}) {
  const task = navigateQueue.then(async () => {
    await syncOsrViewportToShell();
    const root = document.documentElement;
    root.dataset.navPending = "1";
    let holdPending = false;
    const hinted = String(hintUrl ?? "").trim();
    const hintedDisplay = hinted ? omniboxDisplayLocation(hinted) || hinted : "";
    const isTabActivateOnly = !hinted;
    // Sekme seçiminde eski OSR’yi tutma — aktif tab id henüz güncellenmeden yanlış kare kalıyordu.
    const keepOsrFrame =
      !isTabActivateOnly &&
      !osrStage.classList.contains("hidden") &&
      (osrCanvas.width > 0 || osrStage?.dataset?.osrCompositorFallback === "1") &&
      renderMatchesActiveShellTab(lastOsrLayoutRender);
    // P1 — sekme geçişi / geçiş sırasında son kareyi tut; gereksiz gri tam ekran yükleme azalır.
    if (!((isTabActivateOnly || hinted) && keepOsrFrame)) {
      clearCpf3OsrShmDisplayCache();
    }
    if (!keepOsrFrame) {
      resetOsrCompositorSession();
      delete osrStage?.dataset.osrCompositorLiveOnly;
    }
    if (hinted && usesLocalStartPage(hinted)) {
      osrStage.classList.add("hidden");
      osrCanvas.classList.add("hidden");
      frame.classList.remove("hidden");
      frame.src = resolveContentFrameSrc(hinted);
      syncShellNavLoadingChrome(false);
      omnibox.value = omniboxDisplayLocation(hinted);
      updateOmniboxPageInfo(hinted);
      syncShellNtpState(hinted);
    } else if (hinted && !usesLocalStartPage(hinted)) {
      const frameVisible = frame && !frame.classList.contains("hidden");
      const onNtpSurface =
        document.documentElement.dataset.shellNtp === "1" ||
        usesLocalStartPage(String(omnibox?.value ?? "").trim());
      const holdNtpFrame =
        !keepOsrFrame &&
        usesLocalStartPage(hinted) &&
        (frameVisible || onNtpSurface);
      syncChromeLinkStatus(hinted);
      syncShellNavLoadingChrome(true, { urlHint: hintedDisplay });
      startNavPendingPaintPump();
      markShellProgressiveNavPaint({ holdFrame: holdNtpFrame, dimOsr: keepOsrFrame });
      if (keepOsrFrame) {
        osrStage.classList.remove("hidden");
        osrCanvas.classList.remove("hidden");
        setOsrLoading(true);
      } else if (holdNtpFrame) {
        osrStage.classList.add("hidden");
        osrCanvas.classList.add("hidden");
        frame?.classList.remove("hidden");
        clearNavError();
      } else {
        frame.classList.add("hidden");
        osrStage.classList.remove("hidden");
        osrCanvas.classList.remove("hidden");
        if (renderStatus && document.documentElement.dataset.explorerDevpanels === "1") {
          clearNavError();
          renderStatus.textContent = t("nav-loading-pending");
          renderStatus.classList.remove("hidden");
        } else {
          setOsrLoading(true);
        }
      }
    }
    try {
      const view = await fn();
      await applyNavigateView(navigateViewForApply(view));
      holdPending = viewNeedsAsyncRenderer(view);
      if (isTabActivateOnly && view?.tab_kind === "web" && !view?.use_iframe) {
        void kickOsrPaintBurst(view, { force: true });
      }
      if (!holdPending && renderMetaReadyForDisplay(view?.render)) {
        enableOsrProductionFluidity();
        void kickOsrPaintBurst(view, { force: true });
      }
      if (holdPending) {
        try {
          const finalView = await pollNavigateViewUntilRender();
          await applyNavigateView(finalView);
          await kickOsrPaintBurst(finalView, { force: true });
          enableOsrProductionFluidity();
          clearNavError();
        } catch (pollErr) {
          showNavError(String(pollErr));
        } finally {
          if (document.documentElement.dataset.osrBlackFrameGate !== "1") {
            delete root.dataset.navPending;
            syncShellNavLoadingChrome(false);
          } else {
            startNavPendingPaintPump();
          }
          holdPending = false;
        }
      }
    } catch (err) {
      showNavError(String(err));
      endShellProgressiveNavPaint();
      setOsrLoading(false);
    } finally {
      const blankStuck = document.documentElement.dataset.osrBlackFrameGate === "1";
      const stillPending = root.dataset.navPending === "1";
      if (!blankStuck && !stillPending) {
        stopNavPendingPaintPump();
        syncShellNavLoadingChrome(false);
        if (!holdPending) {
          delete root.dataset.navPending;
          endShellProgressiveNavPaint();
        }
      } else {
        enableOsrProductionFluidity();
        startNavPendingPaintPump();
      }
    }
  });
  navigateQueue = task.catch(() => {});
  return task;
}

function navigateViewMatchesActiveShell(view) {
  const viewWindow =
    view?.viewport_window_label ?? view?.viewportWindowLabel;
  if (
    viewWindow != null &&
    cachedShellWindowLabel != null &&
    String(viewWindow) !== String(cachedShellWindowLabel)
  ) {
    return false;
  }
  const shellActive =
    view?.shell?.active_tab_id ?? view?.shell?.activeTabId;
  const viewport = view?.viewport_tab_id ?? view?.viewportTabId;
  if (viewport != null && shellActive != null && Number(viewport) !== Number(shellActive)) {
    return false;
  }
  const id = shellActive;
  const cur =
    lastShellChromeSnapshot?.active_tab_id ?? lastShellChromeSnapshot?.activeTabId;
  if (id == null || cur == null) {
    return true;
  }
  return Number(id) === Number(cur);
}

function initShellRendererNavigateEvents() {
  const listen = window.__TAURI__?.event?.listen;
  if (!listen || initShellRendererNavigateEvents._done) return;
  initShellRendererNavigateEvents._done = true;
  void listen("shell-navigate-rendered", (ev) => {
    void (async () => {
      let view = ev.payload;
      if (
        view?.tab_kind === "web" &&
        (view.use_iframe || usesLocalStartPage(view.location))
      ) {
        view = { ...view, render: null };
      }
      if (!navigateViewMatchesActiveShell(view)) {
        const snap =
          view?.shell?.active_tab_id ?? view?.shell?.activeTabId ?? null;
        discardStaleOsrLayoutForTab(snap);
        document.documentElement.dataset.cpf2OsrMultiTabLvos =
          CPF2_OSR_MULTI_TAB_LVOS_CONTRACT;
        const viewWin =
          view?.viewport_window_label ?? view?.viewportWindowLabel ?? "?";
        console.warn(
          `shell-navigate-rendered: stale (window/tab) want=${cachedShellWindowLabel ?? "?"} got=${viewWin}`,
        );
        return;
      }
      if (view?.shell) {
        lastShellChromeSnapshot = view.shell;
      }
      const ready = renderMetaReadyForDisplay(view?.render);
      try {
        await applyNavigateView(ready ? view : { ...view, render: null });
        if (ready) {
          await kickOsrPaintBurst(view, { force: true });
          enableOsrProductionFluidity();
          clearNavError();
          stopNavPendingPaintPump();
          syncShellNavLoadingChrome(false);
          delete document.documentElement.dataset.navPending;
        } else {
          startNavPendingPaintPump();
          void pollNavigateViewUntilRender()
            .then(async (finalView) => {
              await applyNavigateView(finalView);
              await kickOsrPaintBurst(finalView, { force: true });
              enableOsrProductionFluidity();
              clearNavError();
              stopNavPendingPaintPump();
              syncShellNavLoadingChrome(false);
              delete document.documentElement.dataset.navPending;
            })
            .catch((pollErr) => {
              console.warn("shell-navigate-rendered follow-up poll", pollErr);
            });
        }
      } catch (err) {
        console.warn("shell-navigate-rendered", err);
      }
    })();
  });
  void listen("shell-navigate-render-error", (ev) => {
    delete document.documentElement.dataset.navPending;
    stopNavPendingPaintPump();
    syncShellNavLoadingChrome(false);
    setOsrLoading(false);
    showNavError(String(ev.payload ?? t("nav-error-renderer")));
  });
  void listen("shell-deferred-nav-aborted", () => {
    delete document.documentElement.dataset.navPending;
    stopNavPendingPaintPump();
    syncShellNavLoadingChrome(false);
    setOsrLoading(false);
  });
}

async function navigate(raw) {
  window.__lertivaDismissChromeSidePanel?.();
  window.__lertivaEnsureChromeSettingsEmbedReleased?.();
  const url = String(raw ?? "").trim();
  if (url && !usesLocalStartPage(url)) {
    void prewarmCefAfterFirstWebNavIntent();
  }
  await runNavigate(() => invoke("navigate", { url: raw }), { hintUrl: raw });
}

async function navigateEmbeddedChromeExit() {
  try {
    await runNavigate(() => invoke("shell_go_back"));
  } catch (err) {
    console.warn("embedded chrome exit: shell_go_back", err);
    await navigate(PRODUCT_NEWTAB_HOME);
  }
}

window.__lertivaApplyNavigateView = (view) => applyNavigateView(view);
window.__lertivaShellNavigateUrl = (url) => navigate(url);
window.__lertivaShowNavError = showNavError;

window.addEventListener("message", (ev) => {
  if (ev.data?.type === "lertivaint-navigate-raw" && ev.data.raw != null) {
    const raw = String(ev.data.raw);
  const surface = ev.data.surface != null ? String(ev.data.surface) : "new_tab";
    void (async () => {
      try {
        const url = await invoke("shell_resolve_omnibox_input", { raw, surface });
        omnibox.value = omniboxDisplayLocation(url) || url;
        updateOmniboxPageInfo(url);
        syncShellNtpState(url);
        await navigate(url);
      } catch (err) {
        console.warn("ntp resolve search failed", err);
        await navigate(raw);
      }
    })();
    return;
  }
  if (ev.data?.type === "lertivaint-fluidity-ready") {
    syncChromeFluidityPageIframe();
    return;
  }
  if (ev.data?.type === "lertivaint-fluidity-run-pane") {
    if (ev.source !== frame.contentWindow) return;
    const paneId = String(ev.data.paneId ?? "");
    const requestId = ev.data.requestId;
    const template =
      ev.data.template != null ? String(ev.data.template) : undefined;
    void (async () => {
      try {
        const text =
          (await window.__lertivaFluidityDiagRunPane?.(paneId, {
            template,
          })) ?? "";
        ev.source?.postMessage?.(
          { type: "lertivaint-fluidity-pane-result", requestId, text },
          "*",
        );
        clearNavError();
      } catch (err) {
        ev.source?.postMessage?.(
          {
            type: "lertivaint-fluidity-pane-result",
            requestId,
            text: String(err),
            error: true,
          },
          "*",
        );
        showNavError(String(err));
      }
    })();
    return;
  }
  if (ev.data?.type === "lertivaint-downloads-ready") {
    void (async () => {
      try {
        const snap = cachedBootShellSnap ?? (await invoke("shell_snapshot"));
        const shell = prepareShellChromeView(snap);
        syncChromeDownloadsPageIframe(shell.downloads);
      } catch (err) {
        console.warn("downloads page sync", err);
      }
    })();
    return;
  }
  if (ev.data?.type === "lertivaint-history-ready") {
    void refreshChromeHistoryPageIframe();
    return;
  }
  if (ev.data?.type === "lertivaint-embedded-exit") {
    void navigateEmbeddedChromeExit();
    return;
  }
  if (ev.data?.type === "lertivaint-shell-shortcut") {
    if (ev.source !== frame.contentWindow) return;
    document.documentElement.dataset.shellIframeShortcutBridge =
      ev.data.contract ?? SHELL_IFRAME_SHORTCUT_CONTRACT;
    dispatchShellShortcutKey(ev.data);
    return;
  }
  if (ev.data?.type === "lertivaint-shell-chrome-shortcut") {
    if (ev.source !== frame.contentWindow) return;
    if (ev.data.contract !== SHELL_CHROME_SHORTCUT_IFRAME_CONTRACT) return;
    document.documentElement.dataset.shellIframeChromeShortcutBridge =
      ev.data.contract ?? SHELL_CHROME_SHORTCUT_IFRAME_CONTRACT;
    shellChromeKeydownFromIframeShortcut(ev.data);
    return;
  }
  if (ev.data?.type === "lertivaint-history-action") {
    const action = String(ev.data.action ?? "");
    const url = ev.data.url != null ? String(ev.data.url) : "";
    void (async () => {
      try {
        switch (action) {
          case "open":
            if (url) await navigate(url);
            break;
          case "remove":
            if (url) {
              await invoke("shell_remove_browsing_history", { url });
              await refreshChromeHistoryPageIframe();
            }
            break;
          case "clearAll": {
            const shell = await invoke("shell_clear_browsing_history");
            renderShellChrome(shell);
            await refreshChromeHistoryPageIframe();
            break;
          }
          default:
            break;
        }
        clearNavError();
      } catch (err) {
        showNavError(String(err));
      }
    })();
    return;
  }
  if (ev.data?.type === "lertivaint-permissions-ready") {
    void refreshChromePermissionsPageIframe();
    return;
  }
  if (ev.data?.type === "lertivaint-permissions-action") {
    const action = String(ev.data.action ?? "");
    void (async () => {
      try {
        if (action === "set") {
          const origin = ev.data.origin != null ? String(ev.data.origin) : "";
          const kind = String(ev.data.kind ?? "");
          const decision = String(ev.data.decision ?? "");
          if (!origin) {
            showNavError(t("site-permissions-no-origin"));
            return;
          }
          const shell = await invoke("shell_set_site_permission", {
            origin,
            kind,
            decision,
          });
          renderShellChrome(shell);
          await refreshSitePermissionsPanel(origin);
          await refreshChromePermissionsPageIframe();
        }
        clearNavError();
      } catch (err) {
        showNavError(String(err));
      }
    })();
    return;
  }
  if (ev.data?.type === "lertivaint-downloads-action") {
    const action = String(ev.data.action ?? "");
    const id = ev.data.id != null ? Number(ev.data.id) : null;
    void (async () => {
      try {
        switch (action) {
          case "open":
            if (Number.isFinite(id)) await invoke("shell_open_download", { id });
            break;
          case "reveal":
            if (Number.isFinite(id)) await invoke("shell_show_download_in_folder", { id });
            break;
          case "remove":
            if (Number.isFinite(id)) {
              const shell = await invoke("shell_remove_download", { id });
              renderShellChrome(shell);
            }
            break;
          case "cancel":
            if (Number.isFinite(id)) {
              const shell = await invoke("shell_cancel_download", { id });
              renderShellChrome(shell);
            }
            break;
          case "retry":
            if (Number.isFinite(id)) {
              const shell = await invoke("shell_retry_download", { id });
              renderShellChrome(shell);
            }
            break;
          case "clearCompleted": {
            const shell = await invoke("shell_clear_completed_downloads");
            renderShellChrome(shell);
            break;
          }
          default:
            break;
        }
        clearNavError();
      } catch (err) {
        showNavError(String(err));
      }
    })();
    return;
  }
  if (ev.data?.type === "lertivaint-navigate" && ev.data.url) {
    const url = String(ev.data.url);
    omnibox.value = omniboxDisplayLocation(url) || url;
    updateOmniboxPageInfo(url);
    syncShellNtpState(url);
    navigate(url);
  }
});

initOmniboxSuggestions({
  input: omnibox,
  list: document.getElementById("omnibox-suggestions"),
  onPick: (url) => navigate(url),
  fetchSuggestions: (query) =>
    invoke("shell_omnibox_suggestions", { query, limit: 12 }),
});

omnibox?.addEventListener("input", () => {
  const loc = omnibox.value || PRODUCT_NEWTAB_HOME;
  updateOmniboxPageInfo(loc);
  syncShellNtpState(loc);
});
updateOmniboxPageInfo(PRODUCT_NEWTAB_HOME);
syncShellNtpState(PRODUCT_NEWTAB_HOME);

form.addEventListener("submit", (e) => {
  e.preventDefault();
  navigate(omnibox.value);
});

let shellNewTabInFlight = false;

async function shellActionNewTab() {
  if (shellNewTabInFlight) return;
  shellNewTabInFlight = true;
  try {
    await runNavigate(() =>
      withShellInvokeTimeout(
        invoke("new_tab", { url: PRODUCT_NEWTAB_HOME }),
        "new_tab",
      ),
    );
  } finally {
    shellNewTabInFlight = false;
  }
  const count = document.documentElement.dataset.shellTabCount;
  if (count) {
    showChromeToast(t("newtab-title") + ` (${count})`);
  }
}

window.__lertivaRegisterShellAction?.("newTab", shellActionNewTab);
document.documentElement.dataset.shellActionsReady = "1";
document.getElementById("new-tab")?.addEventListener(
  "click",
  (event) => {
    event.preventDefault();
    event.stopPropagation();
    void shellActionNewTab();
  },
  true,
);

function semverTuple(v) {
  const clean = String(v ?? "")
    .trim()
    .replace(/-dev.*$/i, "");
  const parts = clean.split(".").map((n) => parseInt(n, 10));
  if (parts.length < 2 || parts.some((n) => !Number.isFinite(n))) return null;
  while (parts.length < 3) parts.push(0);
  return parts;
}

function semverGt(a, b) {
  const ta = semverTuple(a);
  const tb = semverTuple(b);
  if (!ta) return false;
  if (!tb) return true;
  for (let i = 0; i < 3; i++) {
    if (ta[i] !== tb[i]) return ta[i] > tb[i];
  }
  return false;
}

async function checkVitrinUpdate(appVersion) {
  const banner = document.getElementById("vitrin-update-banner");
  const textEl = document.getElementById("vitrin-update-banner-text");
  const linkEl = document.getElementById("vitrin-update-banner-link");
  if (!banner || !textEl || !linkEl) return;
  try {
    const origin = await invoke("vitrin_origin");
    let latest = null;
    try {
      const probe = await invoke("vitrin_latest_release_version");
      latest = probe?.latest_version ?? null;
    } catch {
      /* pre-command builds: sessizce atla */
    }
    if (!latest || !semverGt(latest, appVersion)) {
      banner.classList.add("hidden");
      return;
    }
    textEl.textContent = t("update-vitrin-banner", {
      installed: appVersion,
      latest,
    });
    linkEl.href = `${origin}/#download`;
    linkEl.textContent = t("update-vitrin-cta");
    banner.classList.remove("hidden");
  } catch (err) {
    console.warn("checkVitrinUpdate", err);
    banner.classList.add("hidden");
  }
}

function shellConsumerVersionLabels() {
  try {
    return localStorage.getItem("lertivaint-shell-developer-surface") !== "1";
  } catch {
    return true;
  }
}

async function syncProductVersionLabels() {
  try {
    const cfg = await invoke("updater_config");
    const v = cfg.app_version;
    let wave = "";
    let productChannel = "Premium";
    try {
      const id = await invoke("shell_build_identity");
      document.documentElement.dataset.shellFixWave = id?.shell_fix_wave ?? "";
      if (id?.product_channel_label) {
        productChannel = id.product_channel_label;
      }
      if (id?.release_channel) {
        document.documentElement.dataset.releaseChannel = id.release_channel;
      }
      if (!shellConsumerVersionLabels() && id?.shell_fix_wave) {
        wave = ` · ${id.shell_fix_wave}`;
      }
    } catch {
      /* pre-0.0.18 builds */
    }
    const ribbonText = `${productChannel} · v${v}${wave}`;
    const ribbon = document.querySelector(".product-ribbon");
    if (ribbon) ribbon.textContent = ribbonText;
    const overflowRibbon = document.getElementById("chrome-overflow-product-ribbon");
    if (overflowRibbon) overflowRibbon.textContent = ribbonText;
    const ver = document.querySelector(".explorer-version");
    if (ver) ver.textContent = shellConsumerVersionLabels() ? `v${v}` : `v${v}${wave}`;
    const startBadge = document.getElementById("start-version-badge");
    if (startBadge) startBadge.textContent = `${productChannel} · v${v}`;
    try {
      frame.contentWindow?.postMessage?.(
        { type: "lertivaint-version", version: v, productChannel, wave: wave.replace(/^ · /, "") },
        "*",
      );
    } catch {
      /* cross-origin */
    }
    await checkVitrinUpdate(v);
    void syncSearchProviderChromeSurfaces();
    void maybeShowEuSearchChoiceDialog();
  } catch (err) {
    console.warn("updater_config", err);
  }
}

syncProductVersionLabels();
void ensureMacosOsrR3Gate();

installOsrInputHandlers();

frame?.addEventListener("load", () => wireContentFrameShortcutBridge());
wireContentFrameShortcutBridge();

initShellChrome({
  tabs: document.getElementById("tabs"),
  navError: document.getElementById("nav-error"),
  onActivate: (tabId) => runNavigate(() => invoke("activate_tab", { tabId })),
  onClose: (tabId) => runNavigate(() => invoke("close_tab", { tabId })),
  onRefresh: () => {
    if (isShellNavLoadingActive()) {
      stopShellNavigation();
      return Promise.resolve();
    }
    return runNavigate(() => invoke("refresh_tab")).finally(() => startOsrRefreshPaintBurst());
  },
  onBack: () => runNavigate(() => invoke("shell_go_back")),
  onForward: () => runNavigate(() => invoke("shell_go_forward")),
  onHome: () => runNavigate(() => invoke("shell_navigate_home")),
  onZoomIn: () => runNavigate(() => invoke("shell_zoom_adjust", { delta: 0.1 })),
  onZoomOut: () => runNavigate(() => invoke("shell_zoom_adjust", { delta: -0.1 })),
  onZoomReset: () => runNavigate(() => invoke("shell_zoom_reset")),
  onReorderTab: async (tabId, beforeTabId) => {
    try {
      const shell = await invoke("shell_reorder_tab", {
        tabId,
        beforeTabId,
      });
      renderShellChrome(shell);
      clearNavError();
    } catch (err) {
      showNavError(String(err));
    }
  },
  onToggleTabGroupCollapsed: async (groupId) => {
    try {
      const shell = await invoke("shell_toggle_tab_group_collapsed", { groupId });
      renderShellChrome(prepareShellChromeView(shell));
      clearNavError();
    } catch (err) {
      showNavError(String(err));
    }
  },
});

/** CPF-4 — boot sırasında erken shellBootComplete OSR/fluidity defer’i kırar; watchdog ayrı uzar. */
document.documentElement.dataset.cpf4ShellBootInProgress = "cpf4-shell-boot-in-progress-v1";
clearNavError();

function initSessionRestoreBanner(restorePromptActive, meta = {}) {
  applyChromeShellChrome100W4SessionBanner(restorePromptActive, meta);
}

if (typeof window !== "undefined") {
  window.addEventListener("pagehide", () => {
    void invoke("shell_session_clean_shutdown")
      .then(() => {
        document.documentElement.dataset.cpf4r3SessionEventFlush = "flush-clean-v1";
      })
      .catch(() => {});
  });
}

/** Kritik yol: sekme/omnibox çiz + oturum banner; CPF-1R-2 erken CEF promote için. */
let cachedBootShellSnap = null;
async function bootstrapShellChromeMinimal() {
  if (cachedBootShellSnap) {
    return cachedBootShellSnap;
  }
  await shellWindowLabel();
  const snap = await invoke("shell_snapshot");
  cachedBootShellSnap = snap;
  renderShellChrome(prepareShellChromeView(snap));
  try {
    const restore = await invoke("shell_session_restore_snapshot");
    document.documentElement.dataset.cpf4SessionTabs = String(restore.tab_count ?? 0);
    document.documentElement.dataset.cpf4SessionPersistVersion = String(
      restore.persist_version ?? 0,
    );
    document.documentElement.dataset.cpf4ChromeParityContract = CPF4_CHROME_KEYBOARD_CONTRACT;
  } catch (restoreErr) {
    console.warn("bootstrapShellChromeMinimal restore", restoreErr);
  }
  try {
    const sess = await invoke("shell_session_restore_parity_status");
    const tabCount =
      sess.session_telemetry_tab_count ??
      Number(document.documentElement.dataset.cpf4SessionTabs ?? 0);
    const persistVersion = Number(
      document.documentElement.dataset.cpf4SessionPersistVersion ?? 0,
    );
    initSessionRestoreBanner(Boolean(sess.restore_prompt_active), {
      tabCount,
      persistVersion,
    });
  } catch (sessErr) {
    console.warn("bootstrapShellChromeMinimal session banner", sessErr);
  }
  return snap;
}

async function bootstrapShellSession() {
  try {
    const root = document.documentElement;
    if (root.dataset.chromeVisualParity === "1") {
      root.dataset.cpf4ChromeVisualParityReady = "1";
      root.dataset.cpf4ChromeVisualParityContract = "cpf4-chrome-visual-parity-v1";
    }
    const snap = await bootstrapShellChromeMinimal();
    const shell = prepareShellChromeView(snap);
    try {
      const chrome = await invoke("shell_chrome_parity_status");
      document.documentElement.dataset.cpf4ChromeParityContract =
        chrome.chrome_parity_contract ?? CPF4_CHROME_KEYBOARD_CONTRACT;
      document.documentElement.dataset.cpf4r0DailyContract =
        chrome.cpf4r0_daily_contract ?? CPF4R0_DAILY_CONTRACT;
      document.documentElement.dataset.cpf4r0GoldenFlows = (
        chrome.daily_driver_golden_flows ?? []
      ).join(",");
      document.documentElement.dataset.cpf4r0DailyContractReady =
        chrome.daily_driver_contract_ready ? "1" : "0";
      document.documentElement.dataset.cpf4r0MacDailyReady = chrome.daily_driver_mac_ready
        ? "1"
        : "0";
    } catch (chromeErr) {
      console.warn("bootstrapShellSession chrome parity", chromeErr);
    }
    try {
      const ob = await invoke("shell_omnibox_parity_status");
      document.documentElement.dataset.cpf4r1OmniboxContract =
        ob.cpf4r1_omnibox_contract ?? CPF4R1_OMNIBOX_CONTRACT;
      document.documentElement.dataset.cpf4r1RankingReady = ob.ranking_ready ? "1" : "0";
      document.documentElement.dataset.cpf4r1ChipModesReady = ob.chip_modes_ready ? "1" : "0";
    } catch (obErr) {
      console.warn("bootstrapShellSession omnibox parity", obErr);
    }
    try {
      const obAdv = await invoke("shell_omnibox_advanced_status");
      const root = document.documentElement;
      root.dataset.cpf4OmniboxSyncHistoryDepth = String(obAdv.sync_history_depth ?? 0);
      root.dataset.cpf4OmniboxRichSearchReady = obAdv.rich_search_ready ? "1" : "0";
      root.dataset.cpf4OmniboxLensEntityReady = obAdv.lens_entity_ready ? "1" : "0";
      window.__lertivaSyncChromeShellChrome100W16Markers?.();
    } catch (obAdvErr) {
      console.warn("bootstrapShellSession omnibox advanced", obAdvErr);
    }
    try {
      const tabsParity = await invoke("shell_tab_group_parity_status");
      document.documentElement.dataset.cpf4r2TabsContract =
        tabsParity.cpf4r2_tabs_contract ?? CPF4R2_TABS_CONTRACT;
      document.documentElement.dataset.cpf4r2GroupStripReady = tabsParity.group_color_strip_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf4r2MiddleClickReady =
        tabsParity.middle_click_close_ready ? "1" : "0";
    } catch (tabsErr) {
      console.warn("bootstrapShellSession tab group parity", tabsErr);
    }
    try {
      const sess = await invoke("shell_session_restore_parity_status");
      document.documentElement.dataset.cpf4r3SessionContract =
        sess.cpf4r3_session_contract ?? CPF4R3_SESSION_CONTRACT;
      document.documentElement.dataset.cpf4r3RestorePromptReady = sess.restore_prompt_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf4r3RestorePromptActive = sess.restore_prompt_active
        ? "1"
        : "0";
      document.documentElement.dataset.cpf4r3SessionDirtyArmed = sess.session_dirty_armed
        ? "1"
        : "0";
      document.documentElement.dataset.cpf4r3SessionTelemetryContract =
        sess.session_telemetry_contract ?? CPF4R3_SESSION_TELEMETRY_CONTRACT;
      document.documentElement.dataset.cpf4r3SessionTelemetryReady = sess.session_telemetry_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf4r3SessionEventRestore =
        sess.session_event_restore ?? "restore-boot-v1";
      document.documentElement.dataset.cpf4r3SessionEventCrash =
        sess.session_event_crash ?? "crash-clean-prior-v1";
      document.documentElement.dataset.cpf4r3SessionEventFlush =
        sess.session_event_flush ?? "flush-pending-v1";
      document.documentElement.dataset.cpf4r3SessionTelemetryTabs = String(
        sess.session_telemetry_tab_count ?? 0,
      );
      const tabCount =
        sess.session_telemetry_tab_count ??
        Number(document.documentElement.dataset.cpf4SessionTabs ?? 0);
      const persistVersion = Number(
        document.documentElement.dataset.cpf4SessionPersistVersion ?? 0,
      );
      initSessionRestoreBanner(Boolean(sess.restore_prompt_active), {
        tabCount,
        persistVersion,
      });
      syncChromeShellChrome100W4Markers({
        restore_prompt_ready: Boolean(sess.restore_prompt_ready),
        session_telemetry_ready: Boolean(sess.session_telemetry_ready),
        session_dirty_armed: Boolean(sess.session_dirty_armed),
      });
    } catch (sessErr) {
      console.warn("bootstrapShellSession session restore", sessErr);
    }
    try {
      const sessAdv = await invoke("shell_session_advanced_status");
      const root = document.documentElement;
      root.dataset.cpf4SessionKillRestoreReady = sessAdv.kill_restore_roundtrip_ready ? "1" : "0";
      root.dataset.cpf4SessionMacKillRestoreReady = sessAdv.mac_kill_restore_smoke_ready
        ? "1"
        : "0";
      if (sessAdv.kill_restore_roundtrip_ready) {
        root.setAttribute("data-cpf4-shell-chrome-session-kill-restore-ready", "1");
      }
      window.__lertivaSyncChromeShellChrome100W17Markers?.();
    } catch (sessAdvErr) {
      console.warn("bootstrapShellSession session advanced", sessAdvErr);
    }
    try {
      const a11yAdv = await invoke("shell_a11y_advanced_status");
      const root = document.documentElement;
      root.dataset.cpf4A11yWcagReady = a11yAdv.wcag_audit_ready ? "1" : "0";
      root.dataset.cpf4A11yVoiceoverReady = a11yAdv.voiceover_tour_ready ? "1" : "0";
      root.dataset.cpf4A11ySidePanelReady = a11yAdv.side_panel_a11y_ready ? "1" : "0";
      root.dataset.cpf4A11yFocusMapReady = a11yAdv.focus_visible_map_ready ? "1" : "0";
      if (a11yAdv.wcag_audit_ready) {
        root.setAttribute("data-cpf4-shell-chrome-a11y-wcag-ready", "1");
      }
      window.__lertivaSyncChromeShellChrome100W18Markers?.({
        wcag_audit_ready: Boolean(a11yAdv.wcag_audit_ready),
      });
    } catch (a11yAdvErr) {
      console.warn("bootstrapShellSession a11y advanced", a11yAdvErr);
    }
    let settingsProfBridge = {};
    try {
      const prof = await invoke("shell_profiles_parity_status");
      document.documentElement.dataset.cpf4r4ProfilesContract =
        prof.cpf4r4_profiles_contract ?? CPF4R4_PROFILES_CONTRACT;
      document.documentElement.dataset.cpf4r4ProfileIsolationReady =
        prof.profile_directory_isolation_ready ? "1" : "0";
      document.documentElement.dataset.cpf4r4StartupModeReady = prof.startup_mode_persistence_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf4r4ActiveProfile =
        prof.active_profile_id ?? "default";
      document.documentElement.dataset.cpf4r4SettingsSearchReady = prof.settings_search_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf4r4SettingsHubReady = prof.settings_security_hub_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf4r4StartupMode = prof.startup_mode ?? "restore_last_session";
      if (prof.active_profile_persist_relpath) {
        document.documentElement.dataset.cpf4r4ProfilePersistRelpath =
          prof.active_profile_persist_relpath;
      }
      syncChromeShellChrome100W5Markers({
        settings_search_ready: Boolean(prof.settings_search_ready),
        profile_directory_isolation_ready: Boolean(prof.profile_directory_isolation_ready),
        settings_security_hub_ready: Boolean(prof.settings_security_hub_ready),
      });
      syncChromeShellChrome100W9Markers({
        settings_search_ready: Boolean(prof.settings_search_ready),
        profile_directory_isolation_ready: Boolean(prof.profile_directory_isolation_ready),
        startup_mode_persistence_ready: Boolean(prof.startup_mode_persistence_ready),
        settings_security_hub_ready: Boolean(prof.settings_security_hub_ready),
        active_profile_persist_relpath: prof.active_profile_persist_relpath ?? undefined,
      });
      settingsProfBridge = {
        settings_search_ready: Boolean(prof.settings_search_ready),
        profile_directory_isolation_ready: Boolean(prof.profile_directory_isolation_ready),
        startup_mode_persistence_ready: Boolean(prof.startup_mode_persistence_ready),
        settings_security_hub_ready: Boolean(prof.settings_security_hub_ready),
        active_profile_persist_relpath: prof.active_profile_persist_relpath ?? undefined,
      };
    } catch (profErr) {
      console.warn("bootstrapShellSession profiles parity", profErr);
    }
    try {
      const settingsAdv = await invoke("shell_settings_advanced_status");
      window.__lertivaSyncChromeShellChrome100W19Markers?.(settingsAdv, settingsProfBridge);
    } catch (settingsAdvErr) {
      console.warn("bootstrapShellSession settings advanced", settingsAdvErr);
    }
    try {
      const treeV2 = await invoke("shell_cpf4_settings_tree_v2_program_status");
      document.documentElement.dataset.cpf4SettingsTreeV2ProgramContract =
        treeV2.contract ?? CHROME_SETTINGS_TREE_V2_PROGRAM_CONTRACT;
      document.documentElement.dataset.cpf4SettingsTreeV2ProgramReady =
        treeV2.settings_tree_v2_program_ready ? "1" : "0";
      document.documentElement.dataset.cpf4SettingsTreeV2ProgramLastWave =
        treeV2.settings_tree_v2_program_last_wave ?? "";
      document.documentElement.dataset.cpf4SettingsTreeV2PhaseCount = String(
        treeV2.settings_tree_v2_phase_count ?? 7,
      );
      initChromeSettingsTreeV2ProgramSignoff(treeV2);
    } catch (treeV2Err) {
      console.warn("bootstrapShellSession settings tree v2 program", treeV2Err);
      initChromeSettingsTreeV2ProgramSignoff();
    }
    let chrome100W7Parity = {};
    try {
      const dl = await invoke("shell_download_shelf_parity_status");
      document.documentElement.dataset.cpf4DownloadShelfContract =
        dl.cpf4_download_shelf_contract ?? CPF4_DOWNLOAD_SHELF_CONTRACT;
      document.documentElement.dataset.cpf4DownloadProgressReady = dl.progress_bar_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf4DownloadCancelReady = dl.cancel_in_flight_ready
        ? "1"
        : "0";
      chrome100W7Parity = {
        ...chrome100W7Parity,
        progress_bar_ready: Boolean(dl.progress_bar_ready),
        cancel_in_flight_ready: Boolean(dl.cancel_in_flight_ready),
        open_complete_ready: Boolean(dl.open_complete_ready),
      };
    } catch (dlErr) {
      console.warn("bootstrapShellSession download shelf", dlErr);
    }
    try {
      const bnd = await invoke("shell_bookmark_dnd_parity_status");
      document.documentElement.dataset.cpf4BookmarkDndContract =
        bnd.cpf4_bookmark_dnd_contract ?? CPF4_BOOKMARK_FOLDER_DND_CONTRACT;
      document.documentElement.dataset.cpf4BookmarkBarReorderReady = bnd.bar_reorder_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf4BookmarkFolderDropReady = bnd.drop_into_folder_ready
        ? "1"
        : "0";
      chrome100W7Parity = {
        ...chrome100W7Parity,
        bar_reorder_ready: Boolean(bnd.bar_reorder_ready),
        drop_into_folder_ready: Boolean(bnd.drop_into_folder_ready),
      };
    } catch (bndErr) {
      console.warn("bootstrapShellSession bookmark dnd", bndErr);
    }
    syncChromeShellChrome100W7Markers(chrome100W7Parity);
    try {
      const fieldAdv = await invoke("shell_downloads_bookmarks_advanced_status");
      window.__lertivaSyncChromeShellChrome100W21Markers?.(fieldAdv, chrome100W7Parity);
    } catch (fieldAdvErr) {
      console.warn("bootstrapShellSession downloads/bookmarks advanced", fieldAdvErr);
    }
    try {
      const felt = await invoke("shell_core_felt_w22_status");
      const root = document.documentElement;
      root.dataset.cpf4r0GoldenEightPercent = String(felt.golden_eight_percent ?? 0);
      root.dataset.cpf4r0GoldenEightStampReady = felt.golden_eight_stamp_ready ? "1" : "0";
      root.dataset.cpf4CoreFourMacSignoffReady = felt.mac_core_four_signoff_ready
        ? "1"
        : "0";
      root.dataset.cpf4r0GoldenFlowsAuto =
        "ntp,nav_https,tab_new_close,persist_reload,omnibox_nav,history_back_forward,download_shelf";
      if (felt.golden_eight_stamp_ready) {
        root.dataset.cpf4r0GoldenFlowsAuto =
          "ntp,nav_https,tab_new_close,persist_reload,omnibox_nav,history_back_forward,download_shelf,multi_window";
      }
      window.__lertivaSyncChromeShellChrome100W22Markers?.();
    } catch (feltErr) {
      console.warn("bootstrapShellSession core felt w22", feltErr);
    }
    try {
      const ui = await invoke("shell_ui_parity_status");
      document.documentElement.dataset.cpf4r5UiContract =
        ui.cpf4r5_ui_contract ?? CPF4R5_UI_CONTRACT;
      document.documentElement.dataset.cpf4r5TabCloseHoverReady =
        ui.tab_close_hover_reveal_ready ? "1" : "0";
      document.documentElement.dataset.cpf4r5SidePanelScrimReady =
        ui.side_panel_backdrop_scrim_ready ? "1" : "0";
      document.documentElement.dataset.cpf4r5ToolbarDensity =
        ui.toolbar_density_token ?? "compact-v1";
      document.documentElement.dataset.cpf4r5OmniboxFocusSelectReady =
        ui.omnibox_focus_select_url_ready ? "1" : "0";
      document.documentElement.dataset.cpf4r5ActiveTabSurfaceReady =
        ui.active_tab_surface_elevated_ready ? "1" : "0";
      document.documentElement.dataset.cpf4r5ToolbarCompactReady =
        ui.toolbar_compact_tokens_ready ? "1" : "0";
      document.documentElement.dataset.cpf4r5DailyRubricMin = String(
        ui.daily_rubric_min ?? CPF4R5_DAILY_RUBRIC_MIN,
      );
      document.documentElement.dataset.cpf4r5DailyRubricPercent = String(
        ui.daily_rubric_percent ?? 0,
      );
      document.documentElement.dataset.cpf4r5DailyRubricReady = ui.daily_rubric_ready ? "1" : "0";
    } catch (uiErr) {
      console.warn("bootstrapShellSession ui parity", uiErr);
    }
    let mwBridge = {};
    try {
      const mw = await invoke("shell_multi_window_parity_status");
      document.documentElement.dataset.cpf4r6WindowsContract =
        mw.cpf4r6_windows_contract ?? CPF4R6_WINDOWS_CONTRACT;
      document.documentElement.dataset.cpf4r6WindowCount = String(mw.window_count ?? 1);
      document.documentElement.dataset.cpf4r6WindowLabel = mw.current_window_label ?? "main";
      document.documentElement.dataset.cpf4r6NewWindowShortcutReady =
        mw.keyboard_new_window_shortcut_ready ? "1" : "0";
      document.documentElement.dataset.cpf4r6SecondarySpawnReady =
        mw.secondary_window_spawn_ready ? "1" : "0";
      document.documentElement.dataset.cpf4r6SecondaryPersistIsolatedReady =
        mw.secondary_persist_isolated_ready ? "1" : "0";
      document.documentElement.dataset.cpf4r6SecondaryPersistRelpath =
        mw.secondary_persist_relpath ?? "";
      document.documentElement.dataset.cpf4r6SecondaryTabSessionReady =
        mw.secondary_fresh_tab_session_ready ? "1" : "0";
      if (String(mw.current_window_label ?? "").startsWith("explorer-secondary-")) {
        document.documentElement.dataset.cpf4r6SecondaryWindow = "1";
      } else {
        delete document.documentElement.dataset.cpf4r6SecondaryWindow;
      }
      document.documentElement.dataset.cpf4r6LabeledSecondaryReady =
        mw.labeled_secondary_windows_ready ? "1" : "0";
      document.documentElement.dataset.cpf4r6MaxWindowCapReady = mw.max_window_cap_enforced_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf4r6PrimaryWindowLabelReady = mw.primary_window_label_ready
        ? "1"
        : "0";
      syncChromeShellChrome100W6Markers({
        secondary_window_spawn_ready: Boolean(mw.secondary_window_spawn_ready),
        secondary_persist_isolated_ready: Boolean(mw.secondary_persist_isolated_ready),
        keyboard_new_window_shortcut_ready: Boolean(mw.keyboard_new_window_shortcut_ready),
        new_window_chord: mw.new_window_chord ?? "Ctrl+Shift+N",
        window_count: mw.window_count ?? 1,
      });
      syncChromeShellChrome100W10Markers({
        secondary_window_spawn_ready: Boolean(mw.secondary_window_spawn_ready),
        secondary_persist_isolated_ready: Boolean(mw.secondary_persist_isolated_ready),
        keyboard_new_window_shortcut_ready: Boolean(mw.keyboard_new_window_shortcut_ready),
        labeled_secondary_windows_ready: Boolean(mw.labeled_secondary_windows_ready),
        secondary_fresh_tab_session_ready: Boolean(mw.secondary_fresh_tab_session_ready),
        max_window_cap_enforced_ready: Boolean(mw.max_window_cap_enforced_ready),
        primary_window_label_ready: Boolean(mw.primary_window_label_ready),
        window_count: mw.window_count ?? 1,
        max_window_cap: mw.max_window_cap ?? 8,
        current_window_label: mw.current_window_label ?? "main",
        secondary_persist_relpath: mw.secondary_persist_relpath ?? "",
      });
      mwBridge = {
        secondary_window_spawn_ready: Boolean(mw.secondary_window_spawn_ready),
        secondary_persist_isolated_ready: Boolean(mw.secondary_persist_isolated_ready),
        keyboard_new_window_shortcut_ready: Boolean(mw.keyboard_new_window_shortcut_ready),
        labeled_secondary_windows_ready: Boolean(mw.labeled_secondary_windows_ready),
        secondary_fresh_tab_session_ready: Boolean(mw.secondary_fresh_tab_session_ready),
        max_window_cap_enforced_ready: Boolean(mw.max_window_cap_enforced_ready),
        primary_window_label_ready: Boolean(mw.primary_window_label_ready),
        window_count: mw.window_count ?? 1,
        max_window_cap: mw.max_window_cap ?? 8,
        current_window_label: mw.current_window_label ?? "main",
        secondary_persist_relpath: mw.secondary_persist_relpath ?? "",
      };
    } catch (mwErr) {
      console.warn("bootstrapShellSession multi-window parity", mwErr);
    }
    try {
      const mwAdv = await invoke("shell_multi_window_advanced_status");
      window.__lertivaSyncChromeShellChrome100W20Markers?.(mwAdv, mwBridge);
    } catch (mwAdvErr) {
      console.warn("bootstrapShellSession multi-window advanced", mwAdvErr);
    }
    syncChromeShellChrome100W8Markers({
      daily_rubric_percent:
        document.documentElement.dataset.cpf4r5DailyRubricPercent != null
          ? Number(document.documentElement.dataset.cpf4r5DailyRubricPercent)
          : undefined,
    });
    syncChromeShellChrome100W11Markers();
    syncChromeShellChrome100W12Markers();
    syncChromeShellChrome100W13Markers();
    syncChromeShellChrome100W14Markers({
      ui: {
        daily_rubric_percent:
          document.documentElement.dataset.cpf4r5DailyRubricPercent != null
            ? Number(document.documentElement.dataset.cpf4r5DailyRubricPercent)
            : undefined,
      },
    });
    try {
      const program = await invoke("shell_cpf4r_program_parity_status");
      document.documentElement.dataset.cpf4r7SignoffContract =
        program.cpf4r7_signoff_contract ?? CPF4R7_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf4rProgramReady = program.cpf4r_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf4rPhaseCount = String(
        program.cpf4r_phase_count ?? 7,
      );
      document.documentElement.dataset.cpf4rProgramLastWave =
        program.cpf4r_program_last_wave ?? "";
      document.documentElement.dataset.cpf43BookmarkDndReady =
        program.cpf4_3_bookmark_dnd_ready ? "1" : "0";
      document.documentElement.dataset.cpf44DownloadShelfReady =
        program.cpf4_4_download_shelf_ready ? "1" : "0";
      document.documentElement.dataset.realCompetitorR5Ready =
        program.real_competitor_r5_ready ? "1" : "0";
    } catch (programErr) {
      console.warn("bootstrapShellSession cpf4r program parity", programErr);
    }
    try {
      const sandbox = await invoke("shell_sandbox_parity_status");
      document.documentElement.dataset.cpf5SandboxPhase = sandbox.platform_phase ?? "";
      document.documentElement.dataset.cpf5SandboxContract = CPF5_SANDBOX_SECURITY_CONTRACT;
      document.documentElement.dataset.cpf5r0PlatformContract =
        sandbox.cpf5r0_platform_contract ?? CPF5R0_SANDBOX_CONTRACT;
      document.documentElement.dataset.cpf5LinuxMatrixReady =
        sandbox.linux_capability_matrix_ready ? "1" : "0";
      document.documentElement.dataset.cpf5StubGateReady = sandbox.platform_stub_gate_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf5SeccompProfile =
        sandbox.linux_seccomp_profile ?? "capability-only";
      document.documentElement.dataset.cpf5r1MacosContract =
        sandbox.cpf5r1_macos_contract ?? CPF5R1_MACOS_SANDBOX_CONTRACT;
      document.documentElement.dataset.cpf5CefHelperReady = sandbox.cef_subprocess_helper_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf5MacosSeatbeltProfileReady =
        sandbox.macos_seatbelt_profile_ready ? "1" : "0";
      document.documentElement.dataset.cpf5FieldTier = sandbox.field_tier ?? "";
      document.documentElement.dataset.cpf5FieldCompleteness = String(
        sandbox.field_completeness_percent ?? 0,
      );
      document.documentElement.dataset.cpf5SandboxEnforceEffective =
        sandbox.sandbox_enforce_effective ? "1" : "0";
      document.documentElement.dataset.cpf5MacosSeatbeltEffective =
        sandbox.macos_seatbelt_effective ? "1" : "0";
      if (sandbox.baseline_contract) {
        document.documentElement.dataset.cpf5BaselineContract = sandbox.baseline_contract;
      }
      document.documentElement.dataset.cpf5r2WindowsContract =
        sandbox.cpf5r2_windows_contract ?? CPF5R2_WINDOWS_SANDBOX_CONTRACT;
      document.documentElement.dataset.cpf5WindowsStubReady = sandbox.windows_stub_roadmap_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf5ActiveSiteSlots = String(
        sandbox.active_site_slots ?? 0,
      );
      document.documentElement.dataset.cpf5r3SecurityContract =
        sandbox.cpf5r3_security_contract ?? CPF5R3_SECURITY_PANEL_CONTRACT;
      document.documentElement.dataset.cpf5PermissionCatalogReady =
        sandbox.site_permission_catalog_ready ? "1" : "0";
      document.documentElement.dataset.cpf5PermissionKindCount = String(
        sandbox.permission_kind_count ?? 3,
      );
      document.documentElement.dataset.cpf5SettingsHubEmbedReady =
        sandbox.settings_hub_embed_ready ? "1" : "0";
      document.documentElement.dataset.cpf5r4SdlContract =
        sandbox.cpf5r4_sdl_contract ?? CPF5R4_SDL_RELEASE_CONTRACT;
      document.documentElement.dataset.cpf5SdlProductionReady = sandbox.sdl_production_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf5SdlThreatReview = sandbox.sdl_threat_review_recorded
        ? "1"
        : "0";
    } catch (sandboxErr) {
      console.warn("bootstrapShellSession sandbox", sandboxErr);
    }
    try {
      const cpf5program = await invoke("shell_cpf5r_program_parity_status");
      document.documentElement.dataset.cpf5r7SignoffContract =
        cpf5program.cpf5r7_signoff_contract ?? CPF5R7_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf5rProgramReady = cpf5program.cpf5r_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf5rPhaseCount = String(
        cpf5program.cpf5r_phase_count ?? 5,
      );
      document.documentElement.dataset.cpf5rProgramLastWave =
        cpf5program.cpf5r_program_last_wave ?? "";
      document.documentElement.dataset.cpf5SandboxSecurityReady =
        cpf5program.cpf5_sandbox_security_ready ? "1" : "0";
      document.documentElement.dataset.c4SandboxCompetitorReady =
        cpf5program.c4_sandbox_competitor_ready ? "1" : "0";
    } catch (cpf5programErr) {
      console.warn("bootstrapShellSession cpf5r program", cpf5programErr);
    }
    try {
      const wc = await invoke("shell_web_compat_parity_status");
      document.documentElement.dataset.cpf6FixtureCount = String(wc.fixture_count ?? 0);
      document.documentElement.dataset.cpf6WebCompatContract = CPF6_WEB_COMPAT_CONTRACT;
      document.documentElement.dataset.cpf6FieldTier = wc.field_tier ?? "";
      document.documentElement.dataset.cpf6FieldCompleteness = String(
        wc.field_completeness_percent ?? 0,
      );
      if (wc.baseline_contract) {
        document.documentElement.dataset.cpf6BaselineContract = wc.baseline_contract;
      }
      if (wc.field_tier) {
        document.documentElement.dataset.cpf6WebCompatFieldR1 = "1";
        document.documentElement.dataset.cpf6WebCompatProgramR6 = "1";
      }
      document.documentElement.dataset.cpf6r0CatalogContract =
        wc.cpf6r0_catalog_contract ?? CPF6R0_WEB_COMPAT_CONTRACT;
      document.documentElement.dataset.cpf6FixtureCatalogReady = wc.fixture_catalog_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf6C9FixtureFloorReady = wc.c9_fixture_floor_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf6GoldenLiveUrlCount = String(
        wc.golden_live_url_count ?? 0,
      );
      document.documentElement.dataset.cpf6r1GoldenSmokeContract =
        wc.cpf6r1_golden_smoke_contract ?? CPF6R1_GOLDEN_SMOKE_CONTRACT;
      document.documentElement.dataset.cpf6GoldenSmokeScriptReady = wc.golden_smoke_script_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf6GoldenSmokeAnchorReady = wc.golden_smoke_anchor_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf6GoldenSmokeUrlCount = String(
        wc.golden_smoke_url_count ?? 0,
      );
      document.documentElement.dataset.cpf6r2BreakageReportContract =
        wc.cpf6r2_breakage_report_contract ?? CPF6R2_BREAKAGE_REPORT_CONTRACT;
      document.documentElement.dataset.cpf6BreakageReportReady =
        wc.breakage_report_template_ready && wc.settings_breakage_report_surface_ready ? "1" : "0";
      document.documentElement.dataset.cpf6BreakageReportUrl =
        wc.breakage_report_url ?? CPF6_BREAKAGE_REPORT_URL;
      document.documentElement.dataset.cpf6r3WptSubsetContract =
        wc.cpf6r3_wpt_subset_contract ?? CPF6R3_WPT_SUBSET_CONTRACT;
      document.documentElement.dataset.cpf6WptSubsetReady =
        wc.wpt_subset_manifest_ready && wc.wpt_subset_ci_ready ? "1" : "0";
      document.documentElement.dataset.cpf6WptSubsetCount = String(wc.wpt_subset_count ?? 0);
      document.documentElement.dataset.cpf6GoldenSmokeFieldR2 = wc.golden_smoke_script_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf6WptFieldR3 = wc.settings_wpt_subset_surface_ready
        ? "1"
        : "0";
      if (wc.settings_wpt_subset_surface_ready) {
        document.documentElement.dataset.cpf6r3SettingsSurface = "1";
      }
      document.documentElement.dataset.cpf6GoldenFiftyFieldR4 = wc.golden_fifty_catalog_ready
        ? "1"
        : "0";
      if (wc.golden_fifty_catalog_ready) {
        document.documentElement.dataset.cpf6r4SettingsSurface = "1";
      }
      document.documentElement.dataset.cpf6BreakageFieldR5 =
        wc.settings_breakage_report_surface_ready &&
        wc.breakage_report_template_ready
          ? "1"
          : "0";
      if (wc.settings_breakage_report_surface_ready) {
        document.documentElement.dataset.cpf6r2SettingsSurface = "1";
      }
      document.documentElement.dataset.cpf6r4GoldenFiftyContract =
        wc.cpf6r4_golden_fifty_contract ?? CPF6R4_GOLDEN_FIFTY_CONTRACT;
      document.documentElement.dataset.cpf6GoldenFiftyReady = wc.golden_fifty_catalog_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf6GoldenLiveTarget = String(wc.golden_live_target ?? 50);
    } catch (wcErr) {
      console.warn("bootstrapShellSession web-compat", wcErr);
    }
    try {
      const cpf6program = await invoke("shell_cpf6r_program_parity_status");
      document.documentElement.dataset.cpf6r7SignoffContract =
        cpf6program.cpf6r7_signoff_contract ?? CPF6R7_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf6rProgramReady = cpf6program.cpf6r_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf6rPhaseCount = String(
        cpf6program.cpf6r_phase_count ?? 5,
      );
      document.documentElement.dataset.cpf6rProgramLastWave =
        cpf6program.cpf6r_program_last_wave ?? "";
      document.documentElement.dataset.cpf6WebCompatReady = cpf6program.cpf6_web_compat_ready
        ? "1"
        : "0";
      document.documentElement.dataset.c9WebCompatCompetitorReady =
        cpf6program.c9_web_compat_competitor_ready ? "1" : "0";
    } catch (cpf6programErr) {
      console.warn("bootstrapShellSession cpf6r program", cpf6programErr);
    }
    try {
      const ext = await invoke("shell_extensions_parity_status");
      document.documentElement.dataset.cpf7ExtensionsContract = CPF7_EXTENSIONS_CONTRACT;
      document.documentElement.dataset.cpf7BaselineContract =
        ext.baseline_contract ?? CPF7_EXTENSIONS_BASELINE_CONTRACT;
      document.documentElement.dataset.cpf7FieldTier = ext.field_tier ?? "unknown";
      document.documentElement.dataset.cpf7FieldCompleteness = String(
        ext.field_completeness_percent ?? 0,
      );
      document.documentElement.dataset.cpf7ExtensionsFieldR1 = "1";
      document.documentElement.dataset.cpf7RuntimeHostFieldR2 =
        ext.mvp_smoke_script_ready && ext.runtime_host_ipc_ready ? "1" : "0";
      document.documentElement.dataset.cpf7SideloadFieldR3 =
        ext.settings_sideload_surface_ready &&
        ext.sideload_report_template_ready &&
        ext.rules_digest_gate_ready
          ? "1"
          : "0";
      document.documentElement.dataset.cpf7GoldenGreenFieldR4 = ext.golden_five_manifests_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf7ExtensionsProgramR6 = "1";
      document.documentElement.dataset.cpf7r0CatalogContract =
        ext.cpf7r0_catalog_contract ?? CPF7R0_REFERENCE_CATALOG_CONTRACT;
      document.documentElement.dataset.cpf7MvpApiCount = String(ext.mvp_api_count ?? 0);
      document.documentElement.dataset.cpf7ReferenceGoldenCount = String(
        ext.reference_golden_count ?? 0,
      );
      document.documentElement.dataset.cpf7ReferenceGoldenTarget = String(
        ext.reference_golden_target ?? 5,
      );
      document.documentElement.dataset.cpf7ReferenceGoldenFiveReady = ext.reference_golden_five_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf7Mv3MvpApiFloorReady = ext.mv3_mvp_api_floor_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf7Mv3ApiSubsetReady = ext.mv3_api_subset_ready ? "1" : "0";
      document.documentElement.dataset.cpf7r1RuntimeHostContract =
        ext.cpf7r1_runtime_host_contract ?? CPF7R1_RUNTIME_HOST_CONTRACT;
      document.documentElement.dataset.cpf7MvpSmokeScriptReady = ext.mvp_smoke_script_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf7RuntimeHostIpcReady = ext.runtime_host_ipc_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf7SideloadAckFlowReady = ext.sideload_ack_flow_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf7RuntimeHostReady = ext.runtime_host_ready ? "1" : "0";
      document.documentElement.dataset.cpf7r2SideloadContract =
        ext.cpf7r2_sideload_contract ?? CPF7R2_SIDELOAD_CONTRACT;
      document.documentElement.dataset.cpf7RulesDigestGateReady = ext.rules_digest_gate_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf7SideloadPanelReady = ext.sideload_panel_bindings_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf7SideloadReportReady =
        ext.sideload_report_template_ready && ext.settings_sideload_surface_ready ? "1" : "0";
      document.documentElement.dataset.cpf7SideloadReportUrl =
        ext.sideload_report_url ?? CPF7_SIDELOAD_REPORT_URL;
      document.documentElement.dataset.cpf7SignatureValid = ext.signature_valid ? "1" : "0";
      document.documentElement.dataset.cpf7r3GoldenGreenContract =
        ext.cpf7r3_golden_green_contract ?? CPF7R3_GOLDEN_GREEN_CONTRACT;
      document.documentElement.dataset.cpf7GoldenFiveManifestsReady = ext.golden_five_manifests_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf7ReferenceGoldenSmokeReady =
        ext.reference_golden_smoke_script_ready ? "1" : "0";
      document.documentElement.dataset.cpf7ReferenceGoldenManifestCount = String(
        ext.reference_golden_manifest_count ?? 0,
      );
    } catch (extErr) {
      console.warn("bootstrapShellSession extensions", extErr);
    }
    try {
      const cpf7program = await invoke("shell_cpf7r_program_parity_status");
      document.documentElement.dataset.cpf7r7SignoffContract =
        cpf7program.cpf7r7_signoff_contract ?? CPF7R7_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf7rProgramReady = cpf7program.cpf7r_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf7rPhaseCount = String(
        cpf7program.cpf7r_phase_count ?? 4,
      );
      document.documentElement.dataset.cpf7rProgramLastWave =
        cpf7program.cpf7r_program_last_wave ?? "";
      document.documentElement.dataset.cpf7ExtensionsMv3Ready =
        cpf7program.cpf7_extensions_mv3_ready ? "1" : "0";
      document.documentElement.dataset.c10ExtensionsCompetitorReady =
        cpf7program.c10_extensions_competitor_ready ? "1" : "0";
    } catch (cpf7programErr) {
      console.warn("bootstrapShellSession cpf7r program", cpf7programErr);
    }
    try {
      const cpf8program = await invoke("shell_cpf8r_program_parity_status");
      document.documentElement.dataset.cpf8r7SignoffContract =
        cpf8program.cpf8r7_signoff_contract ?? CPF8R7_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf8rProgramReady = cpf8program.cpf8r_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf8rPhaseCount = String(
        cpf8program.cpf8r_phase_count ?? 1,
      );
      document.documentElement.dataset.cpf8rProgramLastWave =
        cpf8program.cpf8r_program_last_wave ?? "";
      document.documentElement.dataset.cpf8DevtoolsReady = cpf8program.cpf8_devtools_ready
        ? "1"
        : "0";
      document.documentElement.dataset.c11DevtoolsCompetitorReady =
        cpf8program.c11_devtools_competitor_ready ? "1" : "0";
    } catch (cpf8programErr) {
      console.warn("bootstrapShellSession cpf8r program", cpf8programErr);
    }
    try {
      const dt = await invoke("shell_devtools_parity_status");
      document.documentElement.dataset.cpf8DevToolsContract = CPF8_DEVTOOLS_CONTRACT;
      document.documentElement.dataset.cpf8BaselineContract =
        dt.baseline_contract ?? CPF8_DEVTOOLS_BASELINE_CONTRACT;
      document.documentElement.dataset.cpf8FieldTier = dt.field_tier ?? "unknown";
      document.documentElement.dataset.cpf8FieldCompleteness = String(
        dt.field_completeness_percent ?? 0,
      );
      document.documentElement.dataset.cpf8DevToolsFieldR1 = "1";
      document.documentElement.dataset.cpf8DevToolsProgramR6 = "1";
      document.documentElement.dataset.cpf8B11FieldR2 =
        dt.inspect_fixture_catalog_ready &&
        dt.c11_fixture_floor_ready &&
        dt.settings_engine_surface_ready
          ? "1"
          : "0";
      document.documentElement.dataset.cpf8E11FieldR3 =
        dt.inspect_fixture_catalog_ready &&
        dt.secure_defaults_floor_ready &&
        dt.defaults_secure_when_off
          ? "1"
          : "0";
      document.documentElement.dataset.cpf8C11FieldR4 =
        dt.c11_fixture_floor_ready && dt.settings_engine_surface_ready ? "1" : "0";
      document.documentElement.dataset.cpf8ProductionGateFieldR5 =
        dt.defaults_secure_when_off && dt.localhost_only ? "1" : "0";
      document.documentElement.dataset.cpf8ElementsDomEd0 =
        dt.elements_dom_plan_contract ? "1" : "0";
      document.documentElement.dataset.cpf8ElementsCompetitorUx = String(
        dt.elements_competitor_ux_percent ?? 0,
      );
      document.documentElement.dataset.cpf8ElementsInApp = String(dt.elements_in_app_percent ?? 0);
      document.documentElement.dataset.cpf8ElementsDockEd2 = dt.page_inspector_dock_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf8ElementsDomEd3 =
        dt.page_inspector_depth_ready && dt.elements_dom_smoke_ready ? "1" : "0";
      document.documentElement.dataset.cpf8ElementsDomEd4 =
        dt.page_inspector_shortcut_ready && (dt.elements_in_app_percent ?? 0) >= 100 ? "1" : "0";
      document.documentElement.dataset.cpf8ElementsDomSignoff = dt.elements_dom_signoff_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf8ConsoleInApp = String(dt.console_in_app_percent ?? 0);
      document.documentElement.dataset.cpf8ConsoleCompetitorUx = String(
        dt.console_competitor_ux_percent ?? 0,
      );
      document.documentElement.dataset.cpf8PageConsoleCn4 =
        dt.page_console_shortcut_ready && (dt.console_in_app_percent ?? 0) >= 100 ? "1" : "0";
      document.documentElement.dataset.cpf8SourcesInApp = String(dt.sources_in_app_percent ?? 0);
      document.documentElement.dataset.cpf8SourcesCompetitorUx = String(
        dt.sources_competitor_ux_percent ?? 0,
      );
      document.documentElement.dataset.cpf8PageSourcesSb4 =
        dt.page_sources_shortcut_ready && (dt.sources_in_app_percent ?? 0) >= 100 ? "1" : "0";
      document.documentElement.dataset.cpf8NetworkInApp = String(dt.network_in_app_percent ?? 0);
      document.documentElement.dataset.cpf8NetworkCompetitorUx = String(
        dt.network_competitor_ux_percent ?? 0,
      );
      document.documentElement.dataset.cpf8PageNetworkNw4 =
        dt.page_network_shortcut_ready && (dt.network_in_app_percent ?? 0) >= 100 ? "1" : "0";
      document.documentElement.dataset.cpf8PmlInApp = String(dt.pml_in_app_percent ?? 0);
      document.documentElement.dataset.cpf8PmlCompetitorUx = String(
        dt.pml_competitor_ux_percent ?? 0,
      );
      document.documentElement.dataset.cpf8PmlSignoff = dt.pml_signoff_ready ? "1" : "0";
      document.documentElement.dataset.cpf8LighthouseEmbeddedPanel = dt
        .lighthouse_embedded_panel_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf8LighthouseShortcut = dt.lighthouse_shortcut_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf8LighthouseRemotePartial = dt.lighthouse_remote_partial_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf8r0CatalogContract =
        dt.cpf8r0_catalog_contract ?? CPF8R0_DEVTOOLS_CATALOG_CONTRACT;
      document.documentElement.dataset.cpf8InspectFixtureCatalogReady =
        dt.inspect_fixture_catalog_ready ? "1" : "0";
      document.documentElement.dataset.cpf8SecureDefaultsFloorReady = dt.secure_defaults_floor_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf8C11FixtureFloorReady = dt.c11_fixture_floor_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf8DefaultDevtoolsPort = String(dt.default_port ?? 9222);
      document.documentElement.dataset.cpf8DevToolsSecureDefault = dt.defaults_secure_when_off
        ? "1"
        : "0";
    } catch (dtErr) {
      console.warn("bootstrapShellSession devtools", dtErr);
    }
    try {
      const sync = await invoke("shell_sync_pwa_parity_status");
      document.documentElement.dataset.cpf9SyncPwaContract = CPF9_SYNC_PWA_CONTRACT;
      document.documentElement.dataset.cpf9LocalFirstDefault = sync.local_first_default
        ? "1"
        : "0";
      document.documentElement.dataset.cpf9RoundtripReady = sync.two_device_roundtrip_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf9FieldTier = sync.field_tier ?? "unknown";
      document.documentElement.dataset.cpf9FieldCompleteness = String(
        sync.field_completeness_percent ?? 0,
      );
      document.documentElement.dataset.cpf9SyncFieldR1 = "1";
    } catch (syncErr) {
      console.warn("bootstrapShellSession sync-pwa", syncErr);
    }
    try {
      const cpf9program = await invoke("shell_cpf9r_program_parity_status");
      document.documentElement.dataset.cpf9r7SignoffContract =
        cpf9program.cpf9r7_signoff_contract ?? CPF9R7_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf9rProgramReady = cpf9program.cpf9r_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf9rPhaseCount = String(
        cpf9program.cpf9r_phase_count ?? 1,
      );
      document.documentElement.dataset.cpf9rProgramLastWave =
        cpf9program.cpf9r_program_last_wave ?? "";
      document.documentElement.dataset.cpf9SyncPwaReady = cpf9program.cpf9_sync_pwa_ready
        ? "1"
        : "0";
      document.documentElement.dataset.c13SyncCompetitorReady =
        cpf9program.c13_sync_competitor_ready ? "1" : "0";
      document.documentElement.dataset.cpf9r0RoundtripReady = cpf9program.cpf9r0_roundtrip_ready
        ? "1"
        : "0";
    } catch (cpf9programErr) {
      console.warn("bootstrapShellSession cpf9r program", cpf9programErr);
    }
    try {
      const cpf1motor = await invoke("shell_cpf1_motor_program_parity_status");
      document.documentElement.dataset.cpf1MotorProgramCompleteContract =
        cpf1motor.cpf1_motor_program_complete_contract ?? CPF1_MOTOR_PROGRAM_COMPLETE_CONTRACT;
      document.documentElement.dataset.cpf1MotorProgramReady = cpf1motor.cpf1_motor_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf1MotorPhaseCount = String(
        cpf1motor.cpf1_motor_phase_count ?? 9,
      );
      document.documentElement.dataset.cpf1CefMotorGoldenPercent = String(
        cpf1motor.golden_percent ?? 0,
      );
      document.documentElement.dataset.cpf1CefMotorPlatformParityPercent = String(
        cpf1motor.platform_parity_percent ?? 0,
      );
      document.documentElement.dataset.cpf1CefMotorStabilityPercent = String(
        cpf1motor.stability_percent ?? 0,
      );
      document.documentElement.dataset.c3CefCompetitorReady = cpf1motor.c3_cef_competitor_ready
        ? "1"
        : "0";
    } catch (cpf1motorErr) {
      console.warn("bootstrapShellSession cpf1 motor program", cpf1motorErr);
    }
    try {
      const cpf2osr = await invoke("shell_cpf2_osr_program_parity_status");
      document.documentElement.dataset.cpf2OsrProgramCompleteContract =
        cpf2osr.cpf2_osr_program_complete_contract ?? CPF2_OSR_PROGRAM_COMPLETE_CONTRACT;
      document.documentElement.dataset.cpf2OsrProgramReady = cpf2osr.cpf2_osr_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf2OsrPhaseCount = String(
        cpf2osr.cpf2_osr_phase_count ?? 10,
      );
      document.documentElement.dataset.cpf2OsrP100ParityPercent = String(
        cpf2osr.p100_parity_percent ?? 0,
      );
      document.documentElement.dataset.cpf2OsrPlatformRosterPercent = String(
        cpf2osr.platform_roster_percent ?? 0,
      );
      document.documentElement.dataset.cpf2OsrChainContractPercent = String(
        cpf2osr.chain_contract_percent ?? 0,
      );
      document.documentElement.dataset.cpf2OsrFeltChainTargetPercent = String(
        cpf2osr.felt_chain_target_percent ?? 0,
      );
      document.documentElement.dataset.c5OsrCompetitorReady = cpf2osr.c5_osr_competitor_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf2OsrMultiTabLvosContract =
        cpf2osr.cpf2_osr_multi_tab_lvos_contract ?? CPF2_OSR_MULTI_TAB_LVOS_CONTRACT;
      document.documentElement.dataset.cpf2OsrMultiTabLvosReady =
        cpf2osr.multi_tab_fluidity_bridge_ready ? "1" : "0";
      document.documentElement.dataset.cpf2OsrTabSyncBridgeContract =
        cpf2osr.cpf3_fluidity_tab_sync_bridge_contract ?? "cpf3-fluidity-tab-sync-v1";
    } catch (cpf2osrErr) {
      console.warn("bootstrapShellSession cpf2 osr program", cpf2osrErr);
    }
    try {
      const cpf3fluid = await invoke("shell_cpf3_fluidity_program_parity_status");
      document.documentElement.dataset.cpf3FluidityProgramCompleteContract =
        cpf3fluid.cpf3_fluidity_program_complete_contract ??
        CPF3_FLUIDITY_PROGRAM_COMPLETE_CONTRACT;
      document.documentElement.dataset.cpf3FluidityChromePremiumContract =
        cpf3fluid.cpf3_fluidity_chrome_premium_contract ?? "cpf3-fluidity-chrome-premium-v1";
      document.documentElement.dataset.cpf3FluidityProgramReady = cpf3fluid.cpf3_fluidity_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf3FluidityPhaseCount = String(
        cpf3fluid.cpf3_fluidity_phase_count ?? 5,
      );
      document.documentElement.dataset.cpf3FluidityIntelHzPercent = String(
        cpf3fluid.intel_hz_percent ?? 0,
      );
      document.documentElement.dataset.cpf3FluidityScrollJankPercent = String(
        cpf3fluid.scroll_jank_percent ?? 0,
      );
      document.documentElement.dataset.cpf3FluidityArm64PresentPercent = String(
        cpf3fluid.arm64_present_percent ?? 0,
      );
      document.documentElement.dataset.cpf3FluidityFeltTargetPercent = String(
        cpf3fluid.felt_fluidity_target_percent ?? 0,
      );
      document.documentElement.dataset.b5OsrCompetitorReady = cpf3fluid.b5_osr_competitor_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf3FluidityTabSyncContract =
        cpf3fluid.cpf3_fluidity_tab_sync_contract ?? CPF3_FLUIDITY_TAB_SYNC_CONTRACT;
      document.documentElement.dataset.cpf3FluidityTabSyncReady = cpf3fluid.tab_sync_ready
        ? "1"
        : "0";
    } catch (cpf3fluidErr) {
      console.warn("bootstrapShellSession cpf3 fluidity program", cpf3fluidErr);
    }
    try {
      const dist = await invoke("shell_distribution_parity_status");
      document.documentElement.dataset.cpf10DistributionContract =
        CPF10_DISTRIBUTION_CONTRACT;
      document.documentElement.dataset.cpf10VitrinOrigin = dist.prod_origin ?? "";
      document.documentElement.dataset.cpf10DistributionReady = dist.distribution_contract_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf10FieldTier = cpf10DistributionFieldTier(dist);
      document.documentElement.dataset.cpf10FieldCompleteness = String(
        cpf10DistributionCompletenessPct(dist),
      );
      document.documentElement.dataset.cpf10DistributionFieldR1 = "1";
    } catch (distErr) {
      console.warn("bootstrapShellSession distribution", distErr);
    }
    try {
      const cpf10program = await invoke("shell_cpf10r_program_parity_status");
      document.documentElement.dataset.cpf10r7SignoffContract =
        cpf10program.cpf10r7_signoff_contract ?? CPF10R7_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf10rProgramReady = cpf10program.cpf10r_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf10rPhaseCount = String(
        cpf10program.cpf10r_phase_count ?? 1,
      );
      document.documentElement.dataset.cpf10rProgramLastWave =
        cpf10program.cpf10r_program_last_wave ?? "";
      document.documentElement.dataset.cpf10DistributionProgramReady =
        cpf10program.cpf10_distribution_ready ? "1" : "0";
      document.documentElement.dataset.c7DistributionCompetitorReady =
        cpf10program.c7_distribution_competitor_ready ? "1" : "0";
      document.documentElement.dataset.cpf10r0DistributionReady =
        cpf10program.cpf10r0_distribution_ready ? "1" : "0";
    } catch (cpf10programErr) {
      console.warn("bootstrapShellSession cpf10r program", cpf10programErr);
    }
    try {
      const lv = await invoke("shell_lertiva_parity_status");
      document.documentElement.dataset.cpf11LertivaContract = CPF11_LERTIVA_CONTRACT;
      document.documentElement.dataset.cpf11HandlerCount = String(
        lv.registered_handler_count ?? 0,
      );
      document.documentElement.dataset.cpf11ZipArcPageReady = lv.zip_arc_page_contract_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf11FieldTier = cpf11LertivaFieldTier(lv);
      document.documentElement.dataset.cpf11FieldCompleteness = String(
        cpf11LertivaCompletenessPct(lv),
      );
      document.documentElement.dataset.cpf11LertivaFieldR1 = "1";
    } catch (lvErr) {
      console.warn("bootstrapShellSession lertiva", lvErr);
    }
    try {
      const cpf11program = await invoke("shell_cpf11r_program_parity_status");
      document.documentElement.dataset.cpf11r7SignoffContract =
        cpf11program.cpf11r7_signoff_contract ?? CPF11R7_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf11rProgramReady = cpf11program.cpf11r_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf11rPhaseCount = String(
        cpf11program.cpf11r_phase_count ?? 1,
      );
      document.documentElement.dataset.cpf11rProgramLastWave =
        cpf11program.cpf11r_program_last_wave ?? "";
      document.documentElement.dataset.cpf11LertivaIntegrationReady = cpf11program.cpf11_lertiva_ready
        ? "1"
        : "0";
      document.documentElement.dataset.c6LertivaCompetitorReady =
        cpf11program.c6_lertiva_competitor_ready ? "1" : "0";
      document.documentElement.dataset.cpf11r0ZipArcPageReady =
        cpf11program.cpf11r0_zip_arc_page_ready ? "1" : "0";
    } catch (cpf11programErr) {
      console.warn("bootstrapShellSession cpf11r program", cpf11programErr);
    }
    try {
      const mob = await invoke("shell_mobile_parity_status");
      document.documentElement.dataset.cpf12MobileContract = CPF12_MOBILE_CONTRACT;
      document.documentElement.dataset.cpf12MvpPlatform = mob.mvp_platform ?? "";
      document.documentElement.dataset.cpf12CompetitorReady = mob.competitor_contract_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf12FieldTier = cpf12MobileFieldTier(mob);
      document.documentElement.dataset.cpf12FieldCompleteness = String(
        cpf12MobileCompletenessPct(mob),
      );
      document.documentElement.dataset.cpf12MobileFieldR1 = "1";
    } catch (mobErr) {
      console.warn("bootstrapShellSession mobile", mobErr);
    }
    try {
      const cpf12program = await invoke("shell_cpf12r_program_parity_status");
      document.documentElement.dataset.cpf12r7SignoffContract =
        cpf12program.cpf12r7_signoff_contract ?? CPF12R7_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf12rProgramReady = cpf12program.cpf12r_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf12rPhaseCount = String(
        cpf12program.cpf12r_phase_count ?? 1,
      );
      document.documentElement.dataset.cpf12rProgramLastWave =
        cpf12program.cpf12r_program_last_wave ?? "";
      document.documentElement.dataset.cpf12MobileProgramReady = cpf12program.cpf12_mobile_ready
        ? "1"
        : "0";
      document.documentElement.dataset.c12MobileCompetitorReady =
        cpf12program.c12_mobile_competitor_ready ? "1" : "0";
      document.documentElement.dataset.cpf12r0ShipReady = cpf12program.cpf12r0_ship_ready
        ? "1"
        : "0";
    } catch (cpf12programErr) {
      console.warn("bootstrapShellSession cpf12r program", cpf12programErr);
    }
    try {
      const cpfprogram = await invoke("shell_cpf_program_r7_parity_status");
      document.documentElement.dataset.cpfprogramr7SignoffContract =
        cpfprogram.cpfprogramr7_signoff_contract ?? CPFPROGRAMR7_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpfProgramR7Ready = cpfprogram.cpf_program_r7_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpfProgramR7TargetCount = String(
        cpfprogram.cpf_program_r7_target_count ?? 9,
      );
      document.documentElement.dataset.cpfProgramR7LastWave =
        cpfprogram.cpf_program_r7_last_wave ?? "";
      document.documentElement.dataset.cpfProgramR7AggregatesReady =
        cpfprogram.aggregates_cpf4_through_cpf12_ready ? "1" : "0";
    } catch (cpfprogramErr) {
      console.warn("bootstrapShellSession cpf program R-7", cpfprogramErr);
    }
    try {
      const consumer = await invoke("shell_cpf_consumer_surface_parity_status");
      document.documentElement.dataset.cpfConsumerSurfaceProgramContract =
        consumer.cpf_consumer_surface_program_contract ?? CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT;
      document.documentElement.dataset.cpfConsumerSurfaceProgramReady =
        consumer.consumer_surface_program_ready ? "1" : "0";
      document.documentElement.dataset.cpfConsumerSurfacePhaseCount = String(
        consumer.consumer_surface_phase_count ?? 9,
      );
      document.documentElement.dataset.cpfConsumerSurfaceLastWave =
        consumer.consumer_surface_last_wave ?? "";
    } catch (consumerErr) {
      console.warn("bootstrapShellSession cpf consumer surface", consumerErr);
    }
    try {
      const intelProgram = await invoke("shell_cpf_intel_field_program_parity_status");
      document.documentElement.dataset.cpfIntelFieldProgramContract =
        intelProgram.cpf_intel_field_program_contract ?? CPF_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpfIntelFieldProgramReady = intelProgram
        .cpf_intel_field_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpfIntelFieldProgramChain =
        intelProgram.intel_field_program_chain_contract ?? "cpf-intel-field-program-chain-v1";
    } catch (intelProgramErr) {
      console.warn("bootstrapShellSession cpf intel field program", intelProgramErr);
    }
    try {
      const shellIntel = await invoke("shell_intel_field_program_parity_status");
      document.documentElement.dataset.shellIntelFieldProgramContract =
        shellIntel.shell_intel_field_program_contract ?? SHELL_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT;
      document.documentElement.dataset.shellIntelFieldProgramReady = shellIntel
        .shell_intel_field_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.shellIntelFieldProgramChain =
        shellIntel.shell_intel_field_program_chain_contract ??
        "shell-intel-field-program-chain-v1";
    } catch (shellIntelErr) {
      console.warn("bootstrapShellSession shell intel field program", shellIntelErr);
    }
    try {
      const sahaSuite = await invoke("shell_intel_field_saha_suite_parity_status");
      document.documentElement.dataset.intelFieldSahaSuiteContract =
        sahaSuite.intel_field_saha_suite_contract ?? INTEL_FIELD_SAHA_SUITE_CONTRACT;
      document.documentElement.dataset.intelFieldSahaSuiteReady = sahaSuite.intel_field_saha_suite_ready
        ? "1"
        : "0";
      document.documentElement.dataset.intelFieldSahaSuiteModes = (
        sahaSuite.suite_modes ?? ["fast", "full", "mac"]
      ).join(",");
    } catch (sahaSuiteErr) {
      console.warn("bootstrapShellSession intel field saha suite", sahaSuiteErr);
    }
    try {
      const cpf4Intel = await invoke("shell_cpf4_intel_field_signoff_parity_status");
      document.documentElement.dataset.cpf4IntelFieldSignoffContract =
        cpf4Intel.cpf4_intel_field_signoff_contract ?? CPF4_INTEL_FIELD_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf4IntelFieldSignoffReady = cpf4Intel.cpf4_intel_field_signoff_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf4IntelFieldChain =
        cpf4Intel.cpf4_intel_field_chain_contract ?? "cpf4-intel-field-chain-v1";
    } catch (cpf4IntelErr) {
      console.warn("bootstrapShellSession cpf4 intel field signoff", cpf4IntelErr);
    }
    try {
      const cpf5Intel = await invoke("shell_cpf5_intel_field_signoff_parity_status");
      document.documentElement.dataset.cpf5IntelFieldSignoffContract =
        cpf5Intel.cpf5_intel_field_signoff_contract ?? CPF5_INTEL_FIELD_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf5IntelFieldSignoffReady = cpf5Intel.cpf5_intel_field_signoff_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf5IntelFieldChain =
        cpf5Intel.cpf5_intel_field_chain_contract ?? "cpf5-intel-field-chain-v1";
    } catch (cpf5IntelErr) {
      console.warn("bootstrapShellSession cpf5 intel field signoff", cpf5IntelErr);
    }
    try {
      const cpf6Intel = await invoke("shell_cpf6_intel_field_signoff_parity_status");
      document.documentElement.dataset.cpf6IntelFieldSignoffContract =
        cpf6Intel.cpf6_intel_field_signoff_contract ?? CPF6_INTEL_FIELD_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf6IntelFieldSignoffReady = cpf6Intel.cpf6_intel_field_signoff_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf6IntelFieldChain =
        cpf6Intel.cpf6_intel_field_chain_contract ?? "cpf6-intel-field-chain-v1";
    } catch (cpf6IntelErr) {
      console.warn("bootstrapShellSession cpf6 intel field signoff", cpf6IntelErr);
    }
    try {
      const cpf7Intel = await invoke("shell_cpf7_intel_field_signoff_parity_status");
      document.documentElement.dataset.cpf7IntelFieldSignoffContract =
        cpf7Intel.cpf7_intel_field_signoff_contract ?? CPF7_INTEL_FIELD_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf7IntelFieldSignoffReady = cpf7Intel.cpf7_intel_field_signoff_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf7IntelFieldChain =
        cpf7Intel.cpf7_intel_field_chain_contract ?? "cpf7-intel-field-chain-v1";
    } catch (cpf7IntelErr) {
      console.warn("bootstrapShellSession cpf7 intel field signoff", cpf7IntelErr);
    }
    try {
      const cpf8Intel = await invoke("shell_cpf8_intel_field_signoff_parity_status");
      document.documentElement.dataset.cpf8IntelFieldSignoffContract =
        cpf8Intel.cpf8_intel_field_signoff_contract ?? CPF8_INTEL_FIELD_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf8IntelFieldSignoffReady = cpf8Intel.cpf8_intel_field_signoff_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf8IntelFieldChain =
        cpf8Intel.cpf8_intel_field_chain_contract ?? "cpf8-intel-field-chain-v1";
    } catch (cpf8IntelErr) {
      console.warn("bootstrapShellSession cpf8 intel field signoff", cpf8IntelErr);
    }
    try {
      const cpf9Intel = await invoke("shell_cpf9_intel_field_signoff_parity_status");
      document.documentElement.dataset.cpf9IntelFieldSignoffContract =
        cpf9Intel.cpf9_intel_field_signoff_contract ?? CPF9_INTEL_FIELD_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf9IntelFieldSignoffReady = cpf9Intel.cpf9_intel_field_signoff_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf9IntelFieldChain =
        cpf9Intel.cpf9_intel_field_chain_contract ?? "cpf9-intel-field-chain-v1";
    } catch (cpf9IntelErr) {
      console.warn("bootstrapShellSession cpf9 intel field signoff", cpf9IntelErr);
    }
    try {
      const cpf10Intel = await invoke("shell_cpf10_intel_field_signoff_parity_status");
      document.documentElement.dataset.cpf10IntelFieldSignoffContract =
        cpf10Intel.cpf10_intel_field_signoff_contract ?? CPF10_INTEL_FIELD_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf10IntelFieldSignoffReady = cpf10Intel.cpf10_intel_field_signoff_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf10IntelFieldChain =
        cpf10Intel.cpf10_intel_field_chain_contract ?? "cpf10-intel-field-chain-v1";
    } catch (cpf10IntelErr) {
      console.warn("bootstrapShellSession cpf10 intel field signoff", cpf10IntelErr);
    }
    try {
      const cpf11Intel = await invoke("shell_cpf11_intel_field_signoff_parity_status");
      document.documentElement.dataset.cpf11IntelFieldSignoffContract =
        cpf11Intel.cpf11_intel_field_signoff_contract ?? CPF11_INTEL_FIELD_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf11IntelFieldSignoffReady = cpf11Intel.cpf11_intel_field_signoff_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf11IntelFieldChain =
        cpf11Intel.cpf11_intel_field_chain_contract ?? "cpf11-intel-field-chain-v1";
    } catch (cpf11IntelErr) {
      console.warn("bootstrapShellSession cpf11 intel field signoff", cpf11IntelErr);
    }
    try {
      const cpf12Intel = await invoke("shell_cpf12_intel_field_signoff_parity_status");
      document.documentElement.dataset.cpf12IntelFieldSignoffContract =
        cpf12Intel.cpf12_intel_field_signoff_contract ?? CPF12_INTEL_FIELD_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpf12IntelFieldSignoffReady = cpf12Intel.cpf12_intel_field_signoff_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpf12IntelFieldChain =
        cpf12Intel.cpf12_intel_field_chain_contract ?? "cpf12-intel-field-chain-v1";
    } catch (cpf12IntelErr) {
      console.warn("bootstrapShellSession cpf12 intel field signoff", cpf12IntelErr);
    }
    try {
      const cpfc2program = await invoke("shell_cpf_c2_program_parity_status");
      document.documentElement.dataset.cpfc2programSignoffContract =
        cpfc2program.cpfc2program_signoff_contract ?? CPFC2PROGRAM_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpfC2ProgramReady = cpfc2program.cpf_c2_program_ready
        ? "1"
        : "0";
      document.documentElement.dataset.cpfC2ProgramLastWave =
        cpfc2program.cpf_c2_program_last_wave ?? "";
      document.documentElement.dataset.c2ShellCompetitorReady =
        cpfc2program.c2_shell_competitor_ready ? "1" : "0";
      document.documentElement.dataset.realCompetitorR7ProgramReady =
        cpfc2program.real_competitor_r7_program_ready ? "1" : "0";
    } catch (cpfc2Err) {
      console.warn("bootstrapShellSession cpf C2 program", cpfc2Err);
    }
    try {
      const chromeProgram = await invoke("shell_cpf_shell_chrome_program_parity_status");
      document.documentElement.dataset.cpfshellchromeprogramSignoffContract =
        chromeProgram.cpfshellchromeprogram_signoff_contract ??
        CPFSHELLCHROMEPROGRAM_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpfShellChromeProgramReady =
        chromeProgram.cpf_shell_chrome_program_ready ? "1" : "0";
      document.documentElement.dataset.cpfShellChromeProgramLastWave =
        chromeProgram.cpf_shell_chrome_program_last_wave ?? "";
      document.documentElement.dataset.shellChromeProgramCompleteReady =
        chromeProgram.shell_chrome_program_complete_ready ? "1" : "0";
    } catch (chromeProgramErr) {
      console.warn("bootstrapShellSession shell chrome program", chromeProgramErr);
    }
    try {
      const kapanis = await invoke("shell_cpf_shell_program_kapanis_parity_status");
      document.documentElement.dataset.cpfshellprogramkapanisSignoffContract =
        kapanis.cpfshellprogramkapanis_signoff_contract ?? CPFSHELLPROGRAMKAPANIS_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpfShellProgramKapanisReady =
        kapanis.cpf_shell_program_kapanis_ready ? "1" : "0";
      document.documentElement.dataset.cpfShellProgramKapanisLastWave =
        kapanis.cpf_shell_program_kapanis_last_wave ?? "";
      document.documentElement.dataset.shipLockProgramStackReady =
        kapanis.ship_lock_program_stack_ready ? "1" : "0";
    } catch (kapanisErr) {
      console.warn("bootstrapShellSession shell program kapanis", kapanisErr);
    }
    try {
      const programComplete = await invoke("shell_cpf_shell_chrome_program_complete_parity_status");
      document.documentElement.dataset.cpfshellchromeprogramcompleteSignoffContract =
        programComplete.cpfshellchromeprogramcomplete_signoff_contract ??
        CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpfShellChromeProgramCompleteReady =
        programComplete.cpf_shell_chrome_program_complete_ready ? "1" : "0";
      document.documentElement.dataset.cpfShellChromeProgramCompleteLastWave =
        programComplete.cpf_shell_chrome_program_complete_last_wave ?? "";
      document.documentElement.dataset.verifyShellChromeProgramCompleteReady =
        programComplete.verify_shell_chrome_program_complete_ready ? "1" : "0";
    } catch (programCompleteErr) {
      console.warn("bootstrapShellSession shell chrome program complete", programCompleteErr);
    }
    try {
      const realCompetitor = await invoke("shell_cpf_shell_real_competitor_program_parity_status");
      document.documentElement.dataset.cpfshellrealcompetitorprogramSignoffContract =
        realCompetitor.cpfshellrealcompetitorprogram_signoff_contract ??
        CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpfShellRealCompetitorProgramReady =
        realCompetitor.cpf_shell_real_competitor_program_ready ? "1" : "0";
      document.documentElement.dataset.cpfShellRealCompetitorProgramLastWave =
        realCompetitor.cpf_shell_real_competitor_program_last_wave ?? "";
      document.documentElement.dataset.verifyRealCompetitorUxReady =
        realCompetitor.verify_real_competitor_ux_ready ? "1" : "0";
      document.documentElement.dataset.shellProgramStackShipLockReady =
        realCompetitor.shell_program_stack_ship_lock_ready ? "1" : "0";
    } catch (realCompetitorErr) {
      console.warn("bootstrapShellSession shell real competitor program", realCompetitorErr);
    }
    try {
      const c2Kapanis = await invoke("shell_cpf_shell_c2_program_kapanis_parity_status");
      document.documentElement.dataset.cpfshellc2programkapanisSignoffContract =
        c2Kapanis.cpfshellc2programkapanis_signoff_contract ??
        CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpfShellC2ProgramKapanisReady =
        c2Kapanis.cpf_shell_c2_program_kapanis_ready ? "1" : "0";
      document.documentElement.dataset.cpfShellC2ProgramKapanisLastWave =
        c2Kapanis.cpf_shell_c2_program_kapanis_last_wave ?? "";
      document.documentElement.dataset.c2ShellCompetitorReady = c2Kapanis.c2_shell_competitor_ready
        ? "1"
        : "0";
      document.documentElement.dataset.shellCompetitorParityKapanisFooterReady =
        c2Kapanis.shell_competitor_parity_kapanis_footer_ready ? "1" : "0";
    } catch (c2KapanisErr) {
      console.warn("bootstrapShellSession shell C2 program kapanis", c2KapanisErr);
    }
    try {
      const b2Kapanis = await invoke("shell_cpf_shell_b2_program_kapanis_parity_status");
      document.documentElement.dataset.cpfshellb2programkapanisSignoffContract =
        b2Kapanis.cpfshellb2programkapanis_signoff_contract ??
        CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT;
      document.documentElement.dataset.cpfShellB2ProgramKapanisReady =
        b2Kapanis.cpf_shell_b2_program_kapanis_ready ? "1" : "0";
      document.documentElement.dataset.cpfShellB2ProgramKapanisLastWave =
        b2Kapanis.cpf_shell_b2_program_kapanis_last_wave ?? "";
      document.documentElement.dataset.b2ShellE2eReady = b2Kapanis.b2_shell_e2e_ready ? "1" : "0";
      document.documentElement.dataset.competitorUxPlanKapanisReady =
        b2Kapanis.competitor_ux_plan_kapanis_ready ? "1" : "0";
    } catch (b2KapanisErr) {
      console.warn("bootstrapShellSession shell B2 program kapanis", b2KapanisErr);
    }
    const loc = shell.active_location || PRODUCT_NEWTAB_HOME;
    omnibox.value = omniboxDisplayLocation(loc);
    updateOmniboxPageInfo(loc);
    syncShellNtpState(loc);
    if (engineGateCefPromoted) {
      try {
        const lateView = await invoke("shell_current_navigate_view");
        if (renderMetaReadyForDisplay(lateView?.render)) {
          await applyNavigateView(lateView);
        } else if (viewNeedsAsyncRenderer(lateView)) {
          const finalView = await pollNavigateViewUntilRender();
          await applyNavigateView(finalView);
        }
      } catch (lateErr) {
        console.warn("bootstrapShellSession late cef view", lateErr);
      }
      clearNavError();
      return;
    }
    let view;
    try {
      view = await invoke("shell_current_navigate_view");
    } catch {
      view = {
        location: loc,
        document_title: t("newtab-title"),
        tab_kind: "web",
        use_iframe: true,
      };
    }
    await applyNavigateView(view);
    clearNavError();
  } catch (err) {
    console.warn("bootstrapShellSession", err);
    const shell = fallbackShellChromeView();
    renderShellChrome(shell);
    const loc = PRODUCT_NEWTAB_HOME;
    omnibox.value = omniboxDisplayLocation(loc);
    updateOmniboxPageInfo(loc);
    syncShellNtpState(loc);
    showNavError(String(err));
    try {
      await applyNavigateView({
        location: loc,
        document_title: t("newtab-title"),
        tab_kind: "web",
        use_iframe: true,
      });
    } catch (frameErr) {
      console.warn("bootstrapShellSession frame", frameErr);
    }
  }
}

/** Fluent yüklendikten sonra çalıştır — aksi halde `t(id)` ham anahtar döner (engine-gate banner). */
async function initLocaleDependentUi() {
  await initEngineGateBanner();
  await initExtensionsV2Panel();
  await initMobileV2Panel();
  await initPwaSyncSettings();
  await initDevToolsSettings();
  await initFeaturePanelsHub();
}

async function bootGuiOsrSmokePump() {
  try {
    const smokeOn = await invoke("shell_osr_gui_smoke_enabled");
    if (!smokeOn) {
      return;
    }
  } catch {
    return;
  }
  for (let attempt = 0; attempt < 50; attempt += 1) {
    try {
      const r = await invokeOsrPaintTick();
      if (r) {
        await paintOsrFromRender(r);
        await maybeResolutionChainProbe(r);
        if (lastResolutionChainProbe?.chain_one_to_one) {
          const surfaceVisible = osrStage?.dataset?.osrSurfaceVisible === "1";
          await invoke("shell_osr_gui_smoke_hud_record", {
            chainOneToOne: true,
            surfaceVisible,
          });
          await invoke("shell_osr_gui_smoke_maybe_exit");
          return;
        }
      }
    } catch (err) {
      console.warn("bootGuiOsrSmokePump", err);
    }
    await new Promise((resolve) => setTimeout(resolve, 400));
  }
}

function markCpfConsumerSurfaceBootReady() {
  const phases = [5, 6, 7, 8, 9, 10, 11, 12];
  const allBoot = phases.every(
    (n) => document.documentElement.dataset[`cpf${n}ShellBootParityReady`],
  );
  if (
    allBoot &&
    document.documentElement.dataset.cpf4ShellBootChainReady === "cpf4-shell-boot-chain-v1"
  ) {
    document.documentElement.dataset.cpfConsumerSurfaceBootReady =
      "cpf-consumer-surface-boot-v1";
  }
}

/** Big Sur (WKWebView / Safari 14): üst düzey `await` modülü parse edemez — IIFE kullan. */
async function bootstrapShellSessionWithTimeout(ms) {
  return Promise.race([
    bootstrapShellSession(),
    new Promise((_, reject) => {
      window.setTimeout(() => reject(new Error(`shell bootstrap timeout ${ms}ms`)), ms);
    }),
  ]);
}

/** NTP/boot: CEF sıcaklığı — `shell_promote_cef_osr` NTP’yi siyah OSR’ye çevirir (S1 regres); ertelenir. */
async function prewarmCefOnNewTabBoot() {
  if (
    document.documentElement.dataset.cpf1MotorEarlyCefPrewarm ===
    CPF1_MOTOR_EARLY_CEF_PREWARM_CONTRACT
  ) {
    return;
  }
  document.documentElement.dataset.cpf1MotorEarlyCefPrewarm =
    CPF1_MOTOR_EARLY_CEF_PREWARM_CONTRACT;
  document.documentElement.dataset.cpf1MotorEarlyCefPrewarmDeferred =
    "cpf1-motor-early-cef-prewarm-deferred-v1";
}

async function prewarmCefAfterFirstWebNavIntent() {
  if (document.documentElement.dataset.cpf1MotorEarlyCefPrewarmRan === "1") {
    return;
  }
  try {
    const eng = await invoke("shell_engine_status");
    const cefReady = eng.cef_runtime_ready === true || eng.cef_bundle_staged === true;
    if (!cefReady) {
      return;
    }
    document.documentElement.dataset.cpf1MotorEarlyCefPrewarmRan = "1";
    await invoke("shell_promote_cef_osr");
  } catch (err) {
    document.documentElement.dataset.cpf1MotorEarlyCefPrewarmRan = "0";
    console.warn("prewarmCefAfterFirstWebNavIntent", err);
  }
}

/** Persist edilmiş https sekmesi: engine gate’ten önce bootstrap’ta CEF navigate tetikle. */
async function promotePersistedWebTabAfterBoot() {
  if (engineGateCefPromoted) {
    return;
  }
  try {
    const eng = await invoke("shell_engine_status");
    const cefReady = eng.cef_runtime_ready === true || eng.cef_bundle_staged === true;
    if (!cefReady) {
      return;
    }
    const snap = await invoke("shell_snapshot");
    const loc = snap?.active_location || "";
    if (!loc || usesLocalStartPage(loc)) {
      return;
    }
    await syncOsrViewportToShell();
    engineGateCefPromoted = true;
    await runNavigate(() => invoke("shell_promote_cef_osr"), { hintUrl: loc });
    document.documentElement.dataset.cpf1MotorEarlyCefPromote = "cpf1-motor-early-cef-promote-v1";
    clearNavError();
  } catch (err) {
    engineGateCefPromoted = false;
    console.warn("promotePersistedWebTabAfterBoot", err);
  }
}

void (async () => {
  try {
    initShellRendererNavigateEvents();
    await i18nReady;
    watchOsrDprChanges();
    await refreshShellDeviceScale();
    await syncOsrViewportToShell();
    await bootstrapShellChromeMinimal();
    syncProductShellConsumerChrome();
    void prewarmCefOnNewTabBoot();
    await promotePersistedWebTabAfterBoot();
    await bootstrapShellSessionWithTimeout(25000);
    syncProductShellConsumerChrome();
    document.documentElement.dataset.shellBootComplete = "1";
    delete document.documentElement.dataset.cpf4ShellBootInProgress;
    document.documentElement.dataset.cpf4ShellBootChainReady = "cpf4-shell-boot-chain-v1";
    if (document.documentElement.dataset.cpf5FieldTier) {
      document.documentElement.dataset.cpf5ShellBootParityReady = "cpf5-shell-boot-parity-v1";
    }
    if (document.documentElement.dataset.cpf6FieldTier) {
      document.documentElement.dataset.cpf6ShellBootParityReady = "cpf6-shell-boot-parity-v1";
    }
    if (document.documentElement.dataset.cpf7FieldTier) {
      document.documentElement.dataset.cpf7ShellBootParityReady = "cpf7-shell-boot-parity-v1";
    }
    if (document.documentElement.dataset.cpf8FieldTier) {
      document.documentElement.dataset.cpf8ShellBootParityReady = "cpf8-shell-boot-parity-v1";
    }
    if (document.documentElement.dataset.cpf9FieldTier) {
      document.documentElement.dataset.cpf9ShellBootParityReady = "cpf9-shell-boot-parity-v1";
    }
    if (document.documentElement.dataset.cpf10FieldTier) {
      document.documentElement.dataset.cpf10ShellBootParityReady =
        "cpf10-shell-boot-parity-v1";
    }
    if (document.documentElement.dataset.cpf11FieldTier) {
      document.documentElement.dataset.cpf11ShellBootParityReady = "cpf11-shell-boot-parity-v1";
    }
    if (document.documentElement.dataset.cpf12FieldTier) {
      document.documentElement.dataset.cpf12ShellBootParityReady = "cpf12-shell-boot-parity-v1";
    }
    markCpfConsumerSurfaceBootReady();
    enableOsrProductionFluidity();
    clearNavError();
    syncProductShellConsumerChrome();
    const settingsPanel = document.getElementById("shell-settings-panel");
    if (settingsPanel && !settingsPanel.classList.contains("hidden")) {
      void refreshSettingsPanel();
    }
    void bootGuiOsrSmokePump();
    try {
      await initLocaleDependentUi();
      window.setTimeout(() => {
        void postNtpIframeMeta();
        void refreshEngineGateBanner();
      }, 200);
    } catch (localeErr) {
      console.warn("initLocaleDependentUi", localeErr);
    }
  } catch (err) {
    console.warn("shellBoot", err);
    showNavError(String(err));
    document.documentElement.dataset.shellBootComplete = "1";
    delete document.documentElement.dataset.cpf4ShellBootInProgress;
    document.documentElement.dataset.shellBootDegraded = "1";
    enableOsrProductionFluidity();
  }
})();

initFindBar({
  onFind: async (query, forward) => {
    try {
      const res = await invoke("shell_find_in_page", { query, forward });
      renderShellChrome(res.shell);
      clearNavError();
    } catch (err) {
      showNavError(String(err));
    }
  },
  onClose: async () => {
    try {
      const shell = await invoke("shell_find_close");
      renderShellChrome(shell);
    } catch (err) {
      showNavError(String(err));
    }
  },
});

initChromeSidePanels({
  onHistoryRefresh: () => refreshHistoryPanel(),
  onPermissionsRefresh: () => refreshSitePermissionsPanel(),
  onSettingsRefresh: () => refreshSettingsPanel(),
});
initShellDeveloperHub();
initShellFluidityDiagSurface();
initChromeOverflowMenu();
initOmniboxPageInfoSitePermissions();
initEmbeddedChromePageExitShortcut(() => {
  void navigateEmbeddedChromeExit();
});
initBookmarkFolderDialog();
initTabGroupDialog();
window.__lertivaRegisterShellAction?.("addBookmark", shellActionAddBookmark);

window.__lertivaShellSwitchProfileTo = async (profileId) => {
  if (!profileId) return;
  const select = document.getElementById("settings-profile");
  if (select) select.value = profileId;
  await window.__lertivaShellSwitchProfile?.();
};

window.__lertivaShellSwitchProfile = async () => {
  const profileId = document.getElementById("settings-profile")?.value;
  if (!profileId) return;
  try {
    const view = await invoke("shell_switch_profile", { profile_id: profileId });
    if (view?.shell) renderShellChrome(view.shell);
    if (view?.location && document.getElementById("url-input")) {
      document.getElementById("url-input").value = view.location;
    }
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellCreateProfile = async () => {
  const label = window.prompt(t("shell-settings-profile-create-prompt"), "Work");
  if (label == null || !label.trim()) return;
  try {
    const view = await invoke("shell_create_profile", { label: label.trim() });
    await refreshSettingsPanel();
    if (view?.shell) renderShellChrome(view.shell);
    if (view?.location && document.getElementById("url-input")) {
      document.getElementById("url-input").value = view.location;
    }
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellRenameProfile = async () => {
  const profileId = document.getElementById("settings-profile")?.value;
  if (!profileId) return;
  const current = document.getElementById("settings-profile-identity-label")?.textContent ?? "";
  const label = window.prompt(t("shell-settings-profile-rename-prompt"), current);
  if (label == null || !label.trim()) return;
  try {
    const status = await invoke("shell_rename_profile", {
      profileId,
      label: label.trim(),
    });
    await refreshSettingsPanel();
    const shell = await invoke("shell_snapshot");
    if (shell) renderShellChrome({ ...shell, shell_profiles: status });
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellSetProfileColor = async (profileId, color) => {
  if (!profileId || !color) return;
  try {
    const status = await invoke("shell_set_profile_color", { profileId, color });
    await refreshProfileSettingsDepth(profileId);
    const shell = await invoke("shell_snapshot");
    if (shell) renderShellChrome({ ...shell, shell_profiles: status });
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellDeleteProfile = async () => {
  const profileId = document.getElementById("settings-profile")?.value;
  if (!profileId || profileId === "default") return;
  const name = document.getElementById("settings-profile-identity-label")?.textContent ?? profileId;
  if (!window.confirm(t("shell-settings-profile-delete-confirm", { name }))) return;
  try {
    const view = await invoke("shell_delete_profile", { profileId });
    await refreshSettingsPanel();
    if (view?.shell) renderShellChrome(view.shell);
    if (view?.location && document.getElementById("url-input")) {
      document.getElementById("url-input").value = view.location;
    }
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellExportProfileBundle = async () => {
  const profileId = document.getElementById("settings-profile")?.value;
  if (!profileId) return;
  try {
    const bundlePath = await invoke("shell_export_profile_bundle", { profileId });
    clearNavError();
    window.alert(t("shell-settings-profile-export-done", { path: bundlePath }));
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellRevealProfileFolder = async () => {
  const profileId = document.getElementById("settings-profile")?.value;
  if (!profileId) return;
  try {
    await invoke("shell_reveal_profile_data_folder", { profileId });
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellSaveSettings = async (opts = {}) => {
  const auto = opts.auto === true;
  const uiLanguageEl = document.getElementById("settings-ui-language");
  const priorLocale =
    document.documentElement.lang === "en"
      ? "en"
      : document.documentElement.lang === "tr"
        ? "tr"
        : "system";
  const homepage = document.getElementById("settings-homepage")?.value?.trim() ?? "";
  const searchEngine = document.getElementById("settings-search-engine")?.value ?? "default_host";
  const bookmarkBarVisible = document.getElementById("settings-bookmark-bar")?.checked ?? true;
  const downloadDirectory =
    document.getElementById("settings-download-dir")?.value?.trim() ?? "";
  const startupMode =
    document.getElementById("settings-startup-mode")?.value ?? "restore_last_session";
  const startupPagesRaw = document.getElementById("settings-startup-pages")?.value ?? "";
  const startupPages = startupPagesRaw
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter(Boolean);
  const defaultZoom = Number.parseFloat(
    document.getElementById("settings-default-zoom")?.value ?? "1",
  );
  try {
    const shell = await invoke("shell_update_settings", {
      settings: {
        homepage_url: homepage,
        search_engine: searchEngine,
        bookmark_bar_visible: bookmarkBarVisible,
        download_directory: downloadDirectory,
        startup_mode: startupMode,
        startup_pages: startupPages,
        default_zoom_factor: Number.isFinite(defaultZoom) ? defaultZoom : 1,
        remember_site_zoom:
          document.getElementById("settings-remember-site-zoom")?.checked !== false,
        show_home_button:
          document.getElementById("settings-show-home-button")?.checked !== false,
        ask_where_to_save_each_time:
          document.getElementById("settings-ask-where-save")?.checked === true,
        home_keyboard_shortcut:
          document.getElementById("settings-home-keyboard-shortcut")?.checked !== false,
        downloads_shelf_keyboard_shortcut:
          document.getElementById("settings-downloads-shelf-shortcut")?.checked !== false,
        history_keyboard_shortcut:
          document.getElementById("settings-history-keyboard-shortcut")?.checked !== false,
        site_permissions_keyboard_shortcut:
          document.getElementById("settings-site-permissions-keyboard-shortcut")
            ?.checked !== false,
        shell_settings_keyboard_shortcut:
          document.getElementById("settings-shell-settings-keyboard-shortcut")
            ?.checked !== false,
        download_failed_enter_retries:
          document.getElementById("settings-download-failed-enter-retries")
            ?.checked !== false,
        active_download_keyboard_shortcut:
          document.getElementById("settings-active-download-shortcut")?.checked !== false,
        find_in_page_keyboard_shortcut:
          document.getElementById("settings-find-in-page-shortcut")?.checked !== false,
        omnibox_keyboard_shortcut:
          document.getElementById("settings-omnibox-shortcut")?.checked !== false,
        refresh_keyboard_shortcut:
          document.getElementById("settings-refresh-shortcut")?.checked !== false,
        close_tab_keyboard_shortcut:
          document.getElementById("settings-close-tab-shortcut")?.checked !== false,
        history_navigation_keyboard_shortcut:
          document.getElementById("settings-history-navigation-shortcut")
            ?.checked !== false,
        zoom_keyboard_shortcut:
          document.getElementById("settings-zoom-shortcut")?.checked !== false,
        tab_shift_chord_keyboard_shortcut:
          document.getElementById("settings-tab-shift-chord-shortcut")
            ?.checked !== false,
        production_sandbox_enabled:
          document.getElementById("settings-production-sandbox")?.checked !== false,
        production_web_compat_enabled:
          document.getElementById("settings-production-web-compat")?.checked !== false,
        production_extensions_enabled:
          document.getElementById("settings-production-extensions")?.checked !== false,
        hardware_acceleration_enabled:
          document.getElementById("settings-hardware-accel")?.checked !== false,
        continue_running_in_background:
          document.getElementById("settings-continue-background")?.checked !== false,
        third_party_cookies_policy:
          document.getElementById("settings-third-party-cookies-policy")?.value ??
          "block_third_party",
        send_do_not_track:
          document.getElementById("settings-send-do-not-track")?.checked === true,
        clear_cookies_on_exit:
          document.getElementById("settings-clear-cookies-on-exit")?.checked === true,
        autofill_enabled:
          document.getElementById("settings-autofill-enabled")?.checked !== false,
        offer_to_save_passwords:
          document.getElementById("settings-offer-save-passwords")?.checked !== false,
        autofill_addresses:
          document.getElementById("settings-autofill-addresses")?.checked !== false,
        autofill_payment_methods:
          document.getElementById("settings-autofill-payment-methods")?.checked === true,
        memory_saver_enabled:
          document.getElementById("settings-memory-saver")?.checked === true,
        preload_pages_enabled:
          document.getElementById("settings-preload-pages")?.checked !== false,
        enhanced_focus_rings_enabled:
          document.getElementById("settings-enhanced-focus-rings")?.checked !== false,
        force_reduced_motion:
          document.getElementById("settings-force-reduced-motion")?.checked === true,
        ui_locale_preference: (() => {
          const v = uiLanguageEl?.value ?? "system";
          if (v === "en") return "en";
          if (v === "tr") return "tr";
          return "match_system";
        })(),
        spellcheck_enabled: document.getElementById("settings-spellcheck")?.checked !== false,
      },
    });
    renderShellChrome(shell);
    resyncChromeSettingsEmbedIfOpen();
    requestAnimationFrame(() => {
      resyncChromeSettingsEmbedIfOpen();
    });
    const nextLocale = uiLanguageEl?.value ?? "system";
    try {
      if (nextLocale === "system") {
        localStorage.removeItem("lertivaint.locale");
      } else if (nextLocale === "en" || nextLocale === "tr") {
        localStorage.setItem("lertivaint.locale", nextLocale);
      }
      const spellOn = document.getElementById("settings-spellcheck")?.checked !== false;
      localStorage.setItem("lertivaint.spellcheck", spellOn ? "1" : "0");
    } catch {
      /* private mode */
    }
    const saveStatus = document.getElementById("shell-settings-save-status");
    syncChromeSettingsHardwareRelaunch();
    if (auto) {
      flashChromeSettingsAutosaveStatus();
    } else if (saveStatus) {
      saveStatus.textContent = t("shell-settings-saved-status");
    }
    if (
      auto &&
      nextLocale !== "system" &&
      (nextLocale === "en" || nextLocale === "tr") &&
      nextLocale !== priorLocale
    ) {
      window.location.reload();
      return;
    }
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellOpenHistoryUrl = (url) =>
  runNavigate(() => invoke("navigate", { url }));

window.__lertivaShellRemoveHistory = async (url) => {
  try {
    const shell = await invoke("shell_remove_browsing_history", { url });
    renderShellChrome(shell);
    await refreshHistoryPanel();
    await refreshChromeHistoryPageIframe();
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellClearHistory = async () => {
  try {
    const shell = await invoke("shell_clear_browsing_history");
    renderShellChrome(shell);
    await refreshHistoryPanel();
    await refreshChromeHistoryPageIframe();
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellSetSitePermission = async (origin, kind, decision) => {
  if (!origin) {
    showNavError(t("site-permissions-no-origin"));
    return;
  }
  try {
    const shell = await invoke("shell_set_site_permission", {
      origin,
      kind,
      decision,
    });
    renderShellChrome(shell);
    await refreshSitePermissionsPanel(origin);
    await refreshChromePermissionsPageIframe();
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellOpenBookmark = (index) =>
  runNavigate(() => invoke("shell_open_bookmark", { index }));

window.__lertivaShellOpenBookmarkById = (id) =>
  runNavigate(() => invoke("shell_open_bookmark_by_id", { id }));

window.__lertivaShellRemoveBookmark = async (index) => {
  try {
    const shell = await invoke("shell_remove_bookmark", { index });
    renderShellChrome(shell);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellReorderBookmarkBar = async (fromIndex, toIndex) => {
  try {
    const shell = await invoke("shell_reorder_bookmark_bar", {
      fromIndex,
      toIndex,
    });
    renderShellChrome(shell);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellMoveBookmarkToFolder = async (barIndex, folderId) => {
  try {
    const shell = await invoke("shell_move_bookmark_to_folder", {
      barIndex,
      folderId,
    });
    renderShellChrome(shell);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellRenameBookmark = async (index, currentTitle) => {
  const next = window.prompt(t("bookmark-rename-prompt"), currentTitle);
  if (next == null) return;
  try {
    const shell = await invoke("shell_rename_bookmark", { index, title: next });
    renderShellChrome(shell);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellRemoveDownload = async (id) => {
  try {
    const shell = await invoke("shell_remove_download", { id });
    renderShellChrome(shell);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellCancelDownload = async (id) => {
  try {
    const shell = await invoke("shell_cancel_download", { id });
    renderShellChrome(shell);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

document.getElementById("download-clear-completed")?.addEventListener("click", async () => {
  try {
    const shell = await invoke("shell_clear_completed_downloads");
    renderShellChrome(shell);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
});

document.getElementById("download-clear-failed")?.addEventListener("click", async () => {
  try {
    const shell = await invoke("shell_clear_failed_downloads");
    renderShellChrome(shell);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
});

document.getElementById("download-clear-pending")?.addEventListener("click", async () => {
  try {
    const shell = await invoke("shell_clear_pending_downloads");
    renderShellChrome(shell);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
});

window.__lertivaShellRetryDownload = async (id) => {
  try {
    const shell = await invoke("shell_retry_download", { id });
    renderShellChrome(shell);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

document.getElementById("download-clear-all")?.addEventListener("click", async () => {
  try {
    const shell = await invoke("shell_clear_all_downloads");
    renderShellChrome(shell);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
});

window.__lertivaShellOpenDownload = async (id) => {
  try {
    await invoke("shell_open_download", { id });
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellShowDownloadInFolder = async (id) => {
  try {
    await invoke("shell_show_download_in_folder", { id });
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellCopyDownloadPath = async (id) => {
  try {
    const path = await invoke("shell_copyable_download_path", { id });
    if (!navigator.clipboard?.writeText) {
      showNavError(t("download-copy-path-unavailable"));
      return;
    }
    await navigator.clipboard.writeText(path);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

async function shellActionPinTab() {
  try {
    const shell = await invoke("shell_toggle_pin_tab", { tabId: null });
    renderShellChrome(shell);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
}

async function shellActionDownloadActive() {
  try {
    const snap = await invoke("shell_snapshot");
    const settings = snap?.settings ?? {};
    let destinationPath = null;
    if (settings.ask_where_to_save_each_time) {
      const fallbackDir = settings.download_directory?.trim() || "/tmp";
      const suggested = `${fallbackDir}/download.bin`;
      const picked = window.prompt(t("download-save-path-prompt"), suggested);
      if (picked == null || !picked.trim()) {
        return;
      }
      destinationPath = picked.trim();
    }
    const shell = await invoke("shell_download_active_tab", {
      filename: null,
      destinationPath,
    });
    renderShellChrome(shell);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
}

document.getElementById("tab-pin-active")?.addEventListener("click", () => shellActionPinTab());
document.getElementById("download-active")?.addEventListener("click", () =>
  shellActionDownloadActive(),
);
document.getElementById("tab-group-add")?.addEventListener("click", () =>
  window.__lertivaRunShellAction?.("tabGroupAdd"),
);

window.__lertivaRegisterShellAction?.("tabPinActive", shellActionPinTab);
window.__lertivaRegisterShellAction?.("downloadActive", shellActionDownloadActive);

async function shellActionOpenNewWindow() {
  const label = await invoke("shell_open_secondary_window");
  document.documentElement.dataset.cpf4r6LastSecondaryLabel = String(label);
  document.documentElement.dataset.cpf4r6LastSecondaryOpen = "1";
  clearNavError();
}

window.__lertivaRegisterShellAction?.("openNewWindow", shellActionOpenNewWindow);
window.__lertivaShellOpenSecondaryWindow = shellActionOpenNewWindow;

async function shellActionOpenChromeTabSearch() {
  try {
    const snap = await invoke("shell_snapshot");
    openChromeTabSearch(snap?.tabs ?? []);
  } catch {
    openChromeTabSearch([]);
  }
}

window.__lertivaRegisterShellAction?.("openChromeTabSearch", shellActionOpenChromeTabSearch);

window.__lertivaShellDetachTabToNewWindow = async (tabId) => {
  const id = Number(tabId);
  if (!Number.isFinite(id)) return;
  try {
    const result = await invoke("shell_detach_tab_to_new_window", { tabId: id });
    if (result?.shell) {
      renderShellChrome(result.shell);
    }
    if (result?.secondary_window_label) {
      document.documentElement.dataset.cpf4ShellChrome100LastDetachWindow =
        result.secondary_window_label;
    }
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellDetachTabToWindow = async (tabId, targetWindowLabel) => {
  const id = Number(tabId);
  const label = String(targetWindowLabel ?? "").trim();
  if (!Number.isFinite(id) || !label) return;
  try {
    const result = await invoke("shell_detach_tab_to_window", {
      tabId: id,
      targetWindowLabel: label,
    });
    if (result?.shell) {
      renderShellChrome(result.shell);
    }
    if (result?.secondary_window_label) {
      document.documentElement.dataset.cpf4ShellChrome100LastDetachWindow =
        result.secondary_window_label;
    }
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellToggleTabAudioMute = async (tabId) => {
  const id = Number(tabId);
  if (!Number.isFinite(id)) return;
  try {
    const shell = await invoke("shell_toggle_tab_audio_mute", { tabId: id });
    renderShellChrome(shell);
    clearNavError();
  } catch (err) {
    showNavError(String(err));
  }
};

window.__lertivaShellTabContextAction = async (action, tabId) => {
  const id = Number(tabId);
  if (!Number.isFinite(id)) return;
  try {
    if (action === "close") {
      await runNavigate(() => invoke("close_tab", { tabId: id }));
      return;
    }
    if (action === "closeOthers") {
      const snap = await invoke("shell_snapshot");
      const others = (snap.tabs ?? [])
        .map((row) => row.id)
        .filter((tid) => tid !== id)
        .sort((a, b) => b - a);
      for (const tid of others) {
        await runNavigate(() => invoke("close_tab", { tabId: tid }));
      }
      return;
    }
    if (action === "pin") {
      const shell = await invoke("shell_toggle_pin_tab", { tabId: id });
      renderShellChrome(shell);
      clearNavError();
      return;
    }
    if (action === "reload") {
      await runNavigate(() => invoke("activate_tab", { tabId: id }));
      await runNavigate(() => invoke("refresh_tab")).finally(() => startOsrRefreshPaintBurst());
      return;
    }
    if (action === "moveToNewWindow") {
      await window.__lertivaShellDetachTabToNewWindow?.(id);
    }
  } catch (err) {
    showNavError(String(err));
  }
};

document.getElementById("bookmark-folder-add")?.addEventListener("click", () =>
  window.__lertivaRunShellAction?.("createBookmarkFolder"),
);

document.addEventListener("keydown", (ev) => {
  if (document.documentElement.dataset.shellChromeSettingsReady !== "1") return;
  const mod = ev.ctrlKey || ev.metaKey;
  const shift = ev.shiftKey;
  if (mod && shift && ev.key.toLowerCase() === "n") {
    if (!chromeMultiWindowKeyboardShortcutEnabled()) return;
    ev.preventDefault();
    shellActionOpenNewWindow().catch((err) => showNavError(String(err)));
    return;
  }
  if (mod && shift && ev.key.toLowerCase() === "a") {
    ev.preventDefault();
    invoke("shell_snapshot")
      .then((snap) => openChromeTabSearch(snap?.tabs ?? []))
      .catch(() => openChromeTabSearch([]));
    return;
  }
  if (mod && shift && ev.key.toLowerCase() === "t") {
    if (!chromeTabShiftChordKeyboardShortcutEnabled()) return;
    ev.preventDefault();
    invoke("shell_reopen_closed_tab")
      .then((view) => {
        applyNavigateView(view);
        clearNavError();
      })
      .catch((err) => showNavError(String(err)));
    return;
  }
  if (mod && shift && ev.key.toLowerCase() === "p") {
    if (!chromeTabShiftChordKeyboardShortcutEnabled()) return;
    ev.preventDefault();
    invoke("shell_toggle_pin_tab", { tabId: null })
      .then((shell) => {
        renderShellChrome(shell);
        clearNavError();
      })
      .catch((err) => showNavError(String(err)));
    return;
  }
  if (mod && shift && ev.key.toLowerCase() === "j") {
    if (!chromeActiveDownloadKeyboardShortcutEnabled()) return;
    ev.preventDefault();
    document.getElementById("download-active")?.click();
    return;
  }
  if (mod && !shift && ev.key.toLowerCase() === "j") {
    if (!chromeDownloadsShelfShortcutEnabled()) return;
    ev.preventDefault();
    focusDownloadShelf();
    return;
  }
  if (mod && ev.key.toLowerCase() === "h") {
    if (!chromeHistoryKeyboardShortcutEnabled()) return;
    ev.preventDefault();
    revealChromeSidePanel("history-panel");
    void refreshHistoryPanel();
    return;
  }
  if (mod && shift && ev.key.toLowerCase() === "e") {
    if (!chromeSitePermissionsKeyboardShortcutEnabled()) return;
    ev.preventDefault();
    revealChromeSidePanel("site-permissions-panel");
    void refreshSitePermissionsPanel();
    return;
  }
  if (mod && !shift && ev.key === ",") {
    if (!chromeShellSettingsKeyboardShortcutEnabled()) return;
    ev.preventDefault();
    openShellSettingsPanel();
    refreshSettingsPanel();
    return;
  }
  if (mod && shift && ev.key.toLowerCase() === "g") {
    if (!chromeTabShiftChordKeyboardShortcutEnabled()) return;
    ev.preventDefault();
    invoke("shell_ungroup_active_tab")
      .then((shell) => {
        renderShellChrome(shell);
        clearNavError();
      })
      .catch((err) => showNavError(String(err)));
  }
});

async function registerPwaServiceWorkerStub() {
  if (!("serviceWorker" in navigator)) return false;
  if (localStorage.getItem("lertivaint-pwa-opt-in") !== "1") return false;
  try {
    await navigator.serviceWorker.register("./service-worker.js", { scope: "./" });
    return true;
  } catch {
    return false;
  }
}

async function initExtensionsV2Panel() {
  const applyBtn = document.getElementById("extensions-apply");
  const ack = document.getElementById("extensions-ack");
  const listEl = document.getElementById("extensions-policy-list");
  const statusEl = document.getElementById("extensions-status");
  const runtimeEl = document.getElementById("extensions-runtime-host");
  if (!applyBtn || !listEl || !statusEl || !runtimeEl || !window.__TAURI__?.core) return;

  const refresh = async () => {
    const entries = await invoke("policy_list_extension_entries");
    listEl.replaceChildren();
    for (const row of entries) {
      const li = document.createElement("li");
      li.textContent = `${row.host} → ${row.action}`;
      listEl.appendChild(li);
    }
    const gate = await invoke("extensions_production_gate");
    statusEl.textContent = gate.sideload_acknowledged
      ? t("extensions-status-ready")
      : t("extensions-status-idle");
    const host = await invoke("extension_runtime_host_status");
    if (!host.sideload_acknowledged) {
      runtimeEl.textContent = t("extensions-runtime-host-idle");
    } else if (!host.host_ready) {
      runtimeEl.textContent = host.error || "runtime host error";
    } else {
      const tabSrc = host.tabs_from_shell ? "shell" : "fixture";
      runtimeEl.textContent = t("extensions-runtime-host-line", {
        id: host.extension_id || "?",
        runtime: host.runtime_on_load || "?",
        storage: `${host.storage_key}=${host.storage_value}`,
        tab: `#${host.tabs_id ?? "?"} ${host.tabs_url} (active=${host.tabs_active}, ${tabSrc})`,
      });
    }
  };

  applyBtn.addEventListener("click", async () => {
    if (!ack?.checked) {
      showNavError(t("extensions-ack-label"));
      return;
    }
    try {
      await invoke("set_extensions_sideload_ack", { acknowledged: true });
      clearNavError();
      await refresh();
      window.__lertivaRefreshFeaturePanelsHub?.();
    } catch (err) {
      showNavError(String(err));
    }
  });

  await refresh();
}

async function initFeaturePanelsHub() {
  const list = document.getElementById("feature-panels-pills");
  if (!list || !window.__TAURI__?.core) return;
  const pillKey = {
    extensions: "feature-panels-pill-extensions",
    devtools: "feature-panels-pill-devtools",
    pwa_sync: "feature-panels-pill-pwa_sync",
    mobile: "feature-panels-pill-mobile",
  };
  const refresh = async () => {
    try {
      const status = await invoke("feature_panels_status");
      list.replaceChildren();
      for (const row of status.panels ?? []) {
        const li = document.createElement("li");
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = `feature-panels-pill${row.ready ? " ready" : ""}`;
        const label = t(pillKey[row.id] ?? row.id);
        const state = row.ready ? t("feature-panels-ready") : t("feature-panels-pending");
        btn.textContent = `${label} · ${state}`;
        btn.title = row.detail;
        btn.addEventListener("click", () => {
          if (row.id === "extensions") {
            openChromeExtensionsFromMenu();
            return;
          }
          const panelMap = {
            devtools: "devtools-panel",
            pwa_sync: "pwa-sync-panel",
            mobile: "mobile-panel",
          };
          const id = panelMap[row.id];
          const panel = id ? document.getElementById(id) : null;
          if (panel && typeof panel.open === "boolean") {
            panel.open = true;
            panel.scrollIntoView({ block: "nearest", behavior: "smooth" });
          }
        });
        li.append(btn);
        list.appendChild(li);
      }
    } catch (err) {
      console.warn("feature_panels_status", err);
    }
  };
  await refresh();
  window.__lertivaRefreshFeaturePanelsHub = refresh;
}

let engineGateCefPromoted = false;
let lastCefRuntimeReady = false;
let lastEngineGateLabel = "";

async function postNtpIframeMeta() {
  if (!frame || frame.classList.contains("hidden")) return;
  try {
    const win = frame.contentWindow;
    if (!win) return;
    const cfg = await invoke("updater_config");
    const id = await invoke("shell_build_identity");
    win.postMessage(
      {
        type: "lertivaint-version",
        version: cfg.app_version,
        wave: id?.shell_fix_wave ?? "",
        productChannel: id?.product_channel_label ?? "",
      },
      "*",
    );
    if (lastEngineGateLabel) {
      win.postMessage({ type: "lertivaint-engine", label: lastEngineGateLabel }, "*");
    }
  } catch {
    /* iframe not ready */
  }
}

async function refreshEngineGateBanner() {
  const banner = document.getElementById("engine-gate-banner");
  const textEl = document.getElementById("engine-gate-banner-text");
  const frame = document.getElementById("content");
  if (!banner || !textEl || !window.__TAURI__?.core) return false;
  try {
    const eng = await invoke("shell_engine_status");
    const cefReady = eng.cef_runtime_ready === true || eng.cef_bundle_staged === true;
    lastCefRuntimeReady = cefReady;
    const vitrinIframe = eng.content_mode === "iframe_preview";
    const label = cefReady
      ? t("engine-gate-ready")
      : vitrinIframe
        ? t("engine-gate-vitrin-iframe-short")
        : t("engine-gate-placeholder");
    lastEngineGateLabel = label;
    await postNtpIframeMeta();
    frame?.contentWindow?.postMessage?.({ type: "lertivaint-engine", label }, "*");
    if (cefReady) {
      banner.classList.add("hidden");
      const loc = omnibox?.value || PRODUCT_NEWTAB_HOME;
      if (!engineGateCefPromoted && !usesLocalStartPage(loc)) {
        engineGateCefPromoted = true;
        try {
          await syncOsrViewportToShell();
          await runNavigate(() => invoke("shell_promote_cef_osr"), { hintUrl: loc });
          clearNavError();
        } catch {
          engineGateCefPromoted = false;
        }
      }
    } else if (vitrinIframe) {
      banner.classList.remove("hidden");
      textEl.textContent = t("engine-gate-vitrin-iframe");
    } else {
      banner.classList.remove("hidden");
      textEl.textContent = t("engine-gate-banner-text");
    }
    return cefReady;
  } catch {
    textEl.textContent = t("engine-gate-vitrin-iframe");
    banner.classList.remove("hidden");
    return false;
  }
}

async function initEngineGateBanner() {
  const link = document.getElementById("engine-gate-banner-link");
  link?.addEventListener("click", (ev) => {
    ev.preventDefault();
    void openExternalUrl(link.getAttribute("href") || ENGINE_GUIDE_URL);
  });
  await refreshEngineGateBanner();
  window.__lertivaRefreshEngineGate = refreshEngineGateBanner;
}

async function initMobileV2Panel() {
  const gateEl = document.getElementById("mobile-gate-line");
  const listEl = document.getElementById("mobile-parity-list");
  if (!gateEl || !listEl || !window.__TAURI__?.core) return;

  const gate = await invoke("mobile_production_gate");
  gateEl.textContent = t("mobile-gate-status", {
    ratio: Math.round((gate.parity_done_ratio ?? 0) * 100),
    ready: gate.parity_ship_ready ? "yes" : "no",
  });

  const rows = await invoke("mobile_parity_table");
  listEl.replaceChildren();
  for (const row of rows.slice(0, 12)) {
    const li = document.createElement("li");
    li.textContent = `${row.capability}: ${row.status}`;
    listEl.appendChild(li);
  }
}

async function initPwaSyncSettings() {
  const statusEl = document.getElementById("pwa-sync-status");
  const authEl = document.getElementById("sync-auth-status");
  const localFirstEl = document.getElementById("sync-local-first-line");
  const ack = document.getElementById("pwa-ack");
  const installBtn = document.getElementById("pwa-install");
  const exportBtn = document.getElementById("reading-export");
  const importBtn = document.getElementById("reading-import");
  const profileInput = document.getElementById("sync-profile-id");
  const cloudAck = document.getElementById("sync-cloud-ack");
  const cloudEnable = document.getElementById("sync-cloud-enable");
  const cloudApply = document.getElementById("sync-cloud-apply");
  if (!statusEl || !window.__TAURI__?.core) return;

  const refreshSyncMeta = async () => {
    const gate = await invoke("sync_pwa_production_gate");
    const auth = await invoke("auth_stub_status");
    if (cloudEnable) {
      cloudEnable.checked = Boolean(gate.cloud_sync_enabled);
    }
    const cloudOn = Boolean(gate.cloud_sync_enabled);
    if (localFirstEl) {
      localFirstEl.classList.toggle("hidden", cloudOn);
    }
    if (authEl) {
      if (cloudOn && auth.ui_visible !== false) {
        authEl.classList.remove("hidden");
        authEl.textContent = t("sync-auth-line", {
          provider: auth.provider,
          local: auth.local_only_default ? "local" : "cloud",
        });
      } else {
        authEl.classList.add("hidden");
        authEl.textContent = "";
      }
    }
  };

  if (localStorage.getItem("lertivaint-pwa-opt-in") === "1" && ack) {
    ack.checked = true;
  }

  installBtn?.addEventListener("click", async () => {
    if (!ack?.checked) {
      showNavError(t("pwa-ack-label"));
      return;
    }
    try {
      await invoke("set_user_pwa_opt_in", { enable: true, ack: true });
      localStorage.setItem("lertivaint-pwa-opt-in", "1");
      const ok = await registerPwaServiceWorkerStub();
      statusEl.textContent = ok ? t("pwa-status-installed") : t("pwa-status-idle");
      await refreshSyncMeta();
      window.__lertivaRefreshFeaturePanelsHub?.();
    } catch (err) {
      showNavError(String(err));
    }
  });

  cloudApply?.addEventListener("click", async () => {
    try {
      const [gate] = await invoke("set_user_cloud_sync", {
        enable: Boolean(cloudEnable?.checked),
        ack: Boolean(cloudAck?.checked),
      });
      statusEl.textContent = gate.cloud_sync_enabled
        ? t("sync-status-cloud-on")
        : t("sync-status-cloud-off");
      await refreshSyncMeta();
      window.__lertivaRefreshFeaturePanelsHub?.();
      clearNavError();
    } catch (err) {
      showNavError(String(err));
    }
  });

  exportBtn?.addEventListener("click", async () => {
    const profile = profileInput?.value?.trim() || "device-a";
    try {
      const json = await invoke("reading_list_export", { profile_id: profile });
      localStorage.setItem("lertivaint-reading-export", json);
      const count = JSON.parse(json).entries?.length ?? 0;
      statusEl.textContent = t("pwa-status-export", { count });
    } catch (err) {
      showNavError(String(err));
    }
  });

  importBtn?.addEventListener("click", async () => {
    const json =
      localStorage.getItem("lertivaint-reading-export") ||
      (await invoke("reading_list_export", { profile_id: "device-a" }).catch(() => ""));
    if (!json) {
      showNavError("no export payload");
      return;
    }
    try {
      const count = await invoke("reading_list_import", { json, merge: false });
      statusEl.textContent = t("pwa-status-import", { count });
    } catch (err) {
      showNavError(String(err));
    }
  });

  await refreshSyncMeta();
}

async function initDevToolsSettings() {
  const applyBtn = document.getElementById("devtools-apply");
  const healthBtn = document.getElementById("devtools-health");
  const openPageBtn = document.getElementById("devtools-open-page");
  const domSmokeBtn = document.getElementById("devtools-dom-smoke-fixture");
  const domSmokeLine = document.getElementById("devtools-dom-smoke-line");
  const statusEl = document.getElementById("devtools-status-line");
  const toggle = document.getElementById("devtools-enable");
  const ack = document.getElementById("devtools-ack");
  const portInput = document.getElementById("devtools-port");
  const portRow = document.getElementById("devtools-port-row");
  const bindLine = document.getElementById("devtools-bind-line");
  if (!applyBtn || !statusEl || !toggle || !window.__TAURI__?.core) return;

  const openSettingsDevToolsPanel = () => {
    const panel = document.getElementById("devtools-panel");
    if (panel) {
      panel.open = true;
      panel.scrollIntoView({ block: "nearest", behavior: "smooth" });
    }
  };

  initDevToolsEntryHints({
    translate: t,
    showNavError,
    openSettingsDevToolsPanel,
  });

  const syncOptInUi = (acknowledged) => {
    toggle.disabled = !acknowledged;
    if (portInput) portInput.disabled = !acknowledged;
    if (portRow) portRow.classList.toggle("hidden", !acknowledged);
    if (!acknowledged) {
      toggle.checked = false;
      if (bindLine) bindLine.classList.add("hidden");
    }
  };

  ack?.addEventListener("change", () => syncOptInUi(Boolean(ack.checked)));
  syncOptInUi(Boolean(ack?.checked));

  const formatHealth = (h) => {
    const labels = {
      disabled: t("devtools-status-off"),
      inspector_port_open: t("devtools-health-open"),
      configured_pending_listener: t("devtools-health-pending"),
      bind_not_allowed: t("devtools-status-blocked"),
    };
    let msg = labels[h.message] ?? h.message;
    if (h.inspector_url) msg += ` · ${h.inspector_url}`;
    if (h.tcp_reachable) msg += " (tcp)";
    return msg;
  };

  const refreshStatus = async () => {
    const s = await invoke("devtools_status");
    toggle.checked = Boolean(s.enabled);
    if (portInput && typeof s.port === "number") {
      portInput.value = String(s.port);
    }
    if (bindLine) {
      if (s.enabled && s.bind_host) {
        bindLine.textContent = t("devtools-bind-line", { host: s.bind_host, port: s.port });
        bindLine.classList.remove("hidden");
      } else {
        bindLine.classList.add("hidden");
      }
    }
    if (!s.enabled) {
      statusEl.textContent = t("devtools-status-off");
      return;
    }
    statusEl.textContent = s.inspector_url
      ? t("devtools-status-on", { url: s.inspector_url })
      : t("devtools-status-blocked");
    await syncOpenPageInspectorUi();
    await window.__lertivaSyncDevToolsDockButtons?.();
    await window.__lertivaSyncToolbarDevToolsBtn?.();
  };

  applyBtn.addEventListener("click", async () => {
    try {
      if (toggle.checked && !ack?.checked) {
        showNavError(t("devtools-ack-label"));
        return;
      }
      const portVal = portInput ? Number.parseInt(portInput.value, 10) : NaN;
      const port = Number.isFinite(portVal) ? portVal : null;
      const applied = await invoke("set_devtools_user_enabled", {
        enable: toggle.checked,
        security_ack: Boolean(ack?.checked),
        port,
      });
      clearNavError();
      if (applied.renderer_restarted) {
        statusEl.textContent = t("devtools-renderer-restarted");
      }
      await refreshStatus();
      window.__lertivaRefreshFeaturePanelsHub?.();
      await refreshSettingsPanel();
      window.__lertivaRefreshDeveloperHub?.();
    } catch (err) {
      showNavError(String(err));
    }
  });

  const syncOpenPageInspectorUi = async () => {
    if (!openPageBtn) return;
    try {
      const s = await invoke("devtools_status");
      openPageBtn.disabled = !s.enabled;
      if (domSmokeBtn) domSmokeBtn.disabled = !s.enabled;
    } catch {
      openPageBtn.disabled = true;
      if (domSmokeBtn) domSmokeBtn.disabled = true;
    }
  };

  const refreshDomSmokeLine = async () => {
    if (!domSmokeLine) return;
    try {
      const dt = await invoke("shell_devtools_parity_status");
      if (dt.elements_dom_smoke_ready) {
        domSmokeLine.textContent = t("devtools-dom-smoke-line", {
          shadow: dt.inspect_fixture_shadow_selector || "—",
          iframe: dt.inspect_fixture_iframe_selector || "—",
        });
        domSmokeLine.classList.remove("hidden");
      } else {
        domSmokeLine.classList.add("hidden");
      }
    } catch {
      domSmokeLine.classList.add("hidden");
    }
  };

  healthBtn?.addEventListener("click", async () => {
    try {
      const h = await invoke("devtools_health_check");
      statusEl.textContent = formatHealth(h);
      await refreshSettingsPanel();
      window.__lertivaRefreshDeveloperHub?.();
    } catch (err) {
      showNavError(String(err));
    }
  });

  const dockApi = initDevToolsDock({
    invoke,
    translate: t,
    showNavError,
    clearNavError,
    navigateToUrl: (url) => navigate(url),
  });

  const mountPageDevToolsDock = () => dockApi.mountDock?.();
  window.__lertivaMountPageDevToolsDock = mountPageDevToolsDock;
  document.documentElement.dataset.cpf8UnifiedDockUd0 = "1";

  openPageBtn?.addEventListener("click", () => {
    mountPageDevToolsDock()
      ?.then(() => {
        clearNavError();
        statusEl.textContent = t("devtools-open-page-opened");
        refreshSettingsPanel().catch(() => {});
        window.__lertivaRefreshDeveloperHub?.();
      })
      .catch((err) => showNavError(String(err)));
  });

  const openPageDevToolsDock = () =>
    mountPageDevToolsDock()?.catch((err) => showNavError(String(err)));

  const toolbarDevToolsBtn = document.getElementById("shell-page-devtools-toolbar");
  toolbarDevToolsBtn?.addEventListener("click", () => {
    void openPageDevToolsDock();
  });

  window.__lertivaRegisterShellAction?.("openPageDevToolsDock", openPageDevToolsDock);

  initPageDevToolsShortcuts({
    invoke,
    mountPageInspector: () => dockApi.mountDock?.(),
    mountPageConsole: () => dockApi.mountDock?.("console"),
    mountPageSources: () => dockApi.mountDock?.("sources"),
    mountPageNetwork: () => dockApi.mountDock?.("network"),
    mountPagePerformance: () => dockApi.mountDock?.("performance"),
    mountPageMemory: () => dockApi.mountDock?.("memory"),
    mountPageLighthouse: () => dockApi.mountDock?.("lighthouse"),
    mountPageApplication: () => dockApi.mountDock?.("application"),
    mountPagePrivacy: () => dockApi.mountDock?.("privacy"),
    mountPageRecorder: () => dockApi.mountDock?.("recorder"),
    showNavError,
  });

  domSmokeBtn?.addEventListener("click", () => {
    dockApi.openSmokeFixture?.().catch((err) => showNavError(String(err)));
  });

  const fluidityOut = document.getElementById("shell-fluidity-diag-output");
  const shellDevConsole = registerShellDevConsoleRouting({
    invoke,
    showNavError,
    translate: t,
    writeStatus: (text) => {
      if (fluidityOut) fluidityOut.textContent = text;
    },
  });

  const syncInspectorChrome = async () => {
    await syncOpenPageInspectorUi();
    await dockApi.syncDockButtons?.();
    await refreshDomSmokeLine();
    await dockApi.applyDomSmokeMeta?.();
    await shellDevConsole.syncPageDevToolsButton?.();
  };

  await refreshStatus();
  await syncInspectorChrome();
}
