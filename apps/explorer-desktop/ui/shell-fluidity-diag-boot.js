/**
 * CPF-3 akıcılık diagnostik — main.js / Ayarlar beklemeden Tauri invoke.
 */
(function () {
  const CONTRACT = "shell-fluidity-diag-v1";
  /** Ship WKWebView — Inspector açılır ama konsol satırına yazı yok; invoke Hz panelinden. */
  const INSPECTOR_CONSOLE_READONLY_HINT =
    "Inspector konsolu salt okunur (Tauri/WebKit ship). invoke kullanmak için Durum veya Kopyala.";

  const FLUIDITY_PANES = [
    { id: "runtime", label: "Runtime", tabId: "shell-fluidity-diag-overlay-runtime" },
    { id: "cursor", label: "Cursor", tabId: "shell-fluidity-diag-overlay-cursor" },
    { id: "devtools", label: "DevTools %", tabId: "shell-fluidity-diag-overlay-devtools" },
    { id: "engine", label: "Motor", tabId: "shell-fluidity-diag-overlay-engine" },
    { id: "status", label: "Akıcılık", tabId: "shell-fluidity-diag-overlay-status" },
    { id: "baseline", label: "Baseline", tabId: "shell-fluidity-diag-overlay-baseline" },
    { id: "copy", label: "Kopyala", tabId: "shell-fluidity-diag-overlay-copy" },
    { id: "page-devtools", label: "Sayfa DevTools", tabId: "shell-fluidity-diag-overlay-page-devtools" },
    { id: "shell-inspector", label: "Kabuk inspector", tabId: "shell-fluidity-diag-overlay-shell-inspector" },
  ];

  let lastDiagClipboard = "";
  let overlayPaneHandlers = null;

  function tauriInvoke(cmd, args) {
    const fn = window.__TAURI__?.core?.invoke;
    if (typeof fn !== "function") {
      throw new Error("Tauri invoke yok — Explorer kabuğu değil");
    }
    return fn(cmd, args);
  }

  function closeChromeOverflowMenu() {
    const menu = document.getElementById("chrome-overflow-menu");
    const toggle = document.getElementById("chrome-overflow-toggle");
    menu?.classList.add("hidden");
    menu?.setAttribute("data-menu-open", "false");
    toggle?.setAttribute("aria-expanded", "false");
  }

  async function copyLastDiagText(body) {
    const text = lastDiagClipboard.trim();
    if (!text) {
      if (body) body.textContent = "Önce Durum veya Baseline ile JSON alın.";
      return;
    }
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(text);
      } else {
        const ta = document.createElement("textarea");
        ta.value = text;
        document.body.appendChild(ta);
        ta.select();
        document.execCommand("copy");
        ta.remove();
      }
      if (body) body.textContent += "\n\n(panoya kopyalandı)";
    } catch (err) {
      if (body) body.textContent += `\n\n(kopya hatası: ${err})`;
    }
  }

  function buildOverlayPaneHandlers(root, body, showJson) {
    return {
      runtime: async () => {
        const runtime = await tauriInvoke("shell_runtime_diag");
        showJson("shell_runtime_diag", runtime);
        const path = await tauriInvoke("shell_export_runtime_diag_json");
        const suffix = `\n\n(dosya: ${path})`;
        lastDiagClipboard += suffix;
        if (body) body.textContent += suffix;
      },
      cursor: async () => {
        let block = "";
        try {
          showJson("shell_developer_cursor_bundle", await tauriInvoke("shell_developer_cursor_bundle"));
          block = body?.textContent ?? "";
        } catch (err) {
          block = `shell_developer_cursor_bundle hata: ${err}\n`;
          if (body) body.textContent = block;
        }
        try {
          const path = await tauriInvoke("shell_export_developer_cursor_bundle_json");
          const suffix = `\n\n(dosya: ${path})`;
          lastDiagClipboard = block + suffix;
          if (body) body.textContent = block + suffix;
        } catch (err) {
          const suffix = `\n\n(export hata: ${err})`;
          lastDiagClipboard = block + suffix;
          if (body) body.textContent = block + suffix;
        }
      },
      devtools: async () => {
        let block = "";
        try {
          showJson("shell_devtools_parity_status", await tauriInvoke("shell_devtools_parity_status"));
          block = body?.textContent ?? "";
        } catch (err) {
          block = `shell_devtools_parity_status hata: ${err}\n`;
          if (body) body.textContent = block;
        }
        try {
          const path = await tauriInvoke("shell_export_devtools_parity_status_json");
          const suffix = `\n\n(dosya: ${path})`;
          lastDiagClipboard = block + suffix;
          if (body) body.textContent = block + suffix;
        } catch (err) {
          const suffix = `\n\n(export hata: ${err})`;
          lastDiagClipboard = block + suffix;
          if (body) body.textContent = block + suffix;
        }
      },
      engine: async () => {
        showJson("shell_engine_status", await tauriInvoke("shell_engine_status"));
      },
      status: async () => {
        const ex = await tauriInvoke("shell_export_osr_fluidity_status_json");
        const st = ex?.status ?? ex;
        showJson("shell_osr_fluidity_status", st);
        const suffix =
          `\n\n(dosya: ${ex.path})\n` +
          `(yazılan live=${ex.live_frame_sample_count} fused=${ex.fused_hz_estimate})`;
        lastDiagClipboard += suffix;
        if (body) body.textContent += suffix;
      },
      baseline: async () => {
        showJson(
          "shell_osr_fluidity_baseline_snapshot",
          await tauriInvoke("shell_osr_fluidity_baseline_snapshot"),
        );
      },
      copy: async () => {
        copyLastDiagText(body);
      },
      "shell-inspector": async () => {
        if (typeof window.__lertivaOpenShellWebInspector === "function") {
          await window.__lertivaOpenShellWebInspector();
        } else {
          await tauriInvoke("shell_open_web_inspector");
        }
        if (body) {
          body.textContent += `\n\n${INSPECTOR_CONSOLE_READONLY_HINT}`;
          lastDiagClipboard += `\n\n${INSPECTOR_CONSOLE_READONLY_HINT}`;
        }
      },
      "page-devtools": async () => {
        if (typeof window.__lertivaOpenFluidityPageDevTools === "function") {
          await window.__lertivaOpenFluidityPageDevTools();
        } else if (body) {
          body.textContent += "\n\n(sayfa DevTools henüz hazır değil — inspector portunu açın)";
        }
      },
    };
  }

  function setActiveFluidityTab(root, paneId) {
    root.querySelectorAll("[data-fluidity-pane-tab]").forEach((btn) => {
      const active = btn.getAttribute("data-fluidity-pane-tab") === paneId;
      btn.classList.toggle("shell-fluidity-diag-tab-active", active);
      btn.setAttribute("aria-selected", active ? "true" : "false");
    });
  }

  async function runFluidityPane(root, paneId) {
    const body = root.querySelector("#shell-fluidity-diag-overlay-body");
    if (!overlayPaneHandlers) return;
    const fn = overlayPaneHandlers[paneId];
    if (!fn) return;
    setActiveFluidityTab(root, paneId);
    try {
      await fn();
    } catch (err) {
      if (body) body.textContent = String(err);
    }
  }

  function ensureOverlay() {
    let root = document.getElementById("shell-fluidity-diag-overlay");
    if (root) return root;

    root = document.createElement("div");
    root.id = "shell-fluidity-diag-overlay";
    root.className = "shell-fluidity-diag-overlay hidden";
    root.setAttribute("role", "dialog");
    root.setAttribute("aria-modal", "true");

    const tabButtons = FLUIDITY_PANES.map(
      (p) =>
        `<button type="button" role="tab" class="chrome-action shell-fluidity-diag-tab" data-fluidity-pane-tab="${p.id}" id="${p.tabId}" aria-selected="false">${p.label}</button>`,
    ).join("");

    root.innerHTML =
      '<div class="shell-fluidity-diag-overlay-card">' +
      '<div class="shell-fluidity-diag-overlay-header">' +
      "<strong>CPF-3 akıcılık</strong>" +
      '<button type="button" id="shell-fluidity-diag-overlay-close" class="chrome-action">×</button>' +
      "</div>" +
      `<div class="shell-fluidity-diag-overlay-tabs" role="tablist" aria-label="Akıcılık alt sekmeler">${tabButtons}</div>` +
      '<pre id="shell-fluidity-diag-overlay-body" class="shell-fluidity-diag-output"></pre>' +
      "</div>";
    document.body.appendChild(root);

    const body = root.querySelector("#shell-fluidity-diag-overlay-body");
    const showJson = (title, data) => {
      const block = `${title}\n${JSON.stringify(data, null, 2)}`;
      lastDiagClipboard = block;
      if (body) body.textContent = block;
    };

    overlayPaneHandlers = buildOverlayPaneHandlers(root, body, showJson);

    root.querySelector("#shell-fluidity-diag-overlay-close")?.addEventListener("click", () => {
      root.classList.add("hidden");
    });
    root.addEventListener("click", (ev) => {
      if (ev.target === root) root.classList.add("hidden");
    });

    for (const pane of FLUIDITY_PANES) {
      const tabBtn = root.querySelector(`[data-fluidity-pane-tab="${pane.id}"]`);
      tabBtn?.addEventListener("click", () => {
        runFluidityPane(root, pane.id);
      });
    }

    window.__lertivaSyncFluidityPageDevToolsButtons?.().catch(() => {});

    return root;
  }

  const FLUIDITY_MEASURE_HINT =
    "Saha Hz (2 sn pencere): Hub kapalıyken https://example.com üzerinde 30 sn scroll → bu panelde Akıcılık.\n" +
    "Terminal cpf3-fluidity-status-last.json yalnızca son Akıcılık export’unu gösterir; ölçüm sırası: scroll → Akıcılık → python3.\n" +
    "Ship: strings …/explorer-desktop | grep presentOsrLiveFrameFromCachedShmFast";

  function openOverlay(options = {}) {
    const pane = typeof options === "string" ? options : options?.pane;
    const preferRuntime = options?.preferRuntime === true;
    const root = ensureOverlay();
    root.classList.remove("hidden");
    const body = root.querySelector("#shell-fluidity-diag-overlay-body");
    if (body && !body.textContent?.trim()) {
      body.textContent = FLUIDITY_MEASURE_HINT;
    }
    if (pane) {
      runFluidityPane(root, pane);
    } else if (preferRuntime) {
      runFluidityPane(root, "runtime");
    }
  }

  function initChromeOverflowFluidityFlyout() {
    const host = document.querySelector('[data-chrome-overflow-flyout="fluidity"]');
    const flyout = document.getElementById("chrome-overflow-fluidity-flyout");
    const trigger = document.getElementById("shell-fluidity-diag-overflow");
    if (!host || !flyout || host.dataset.bound === "1") return;
    host.dataset.bound = "1";
    flyout.removeAttribute("hidden");
    const show = () => {
      flyout.style.display = "block";
      trigger?.setAttribute("aria-expanded", "true");
    };
    const hide = () => {
      flyout.style.display = "";
      trigger?.setAttribute("aria-expanded", "false");
    };
    host.addEventListener("mouseenter", show);
    host.addEventListener("mouseleave", hide);
    host.addEventListener("focusin", show);
    host.addEventListener("focusout", (ev) => {
      if (host.contains(ev.relatedTarget)) return;
      hide();
    });
    flyout.querySelectorAll("[data-fluidity-pane]").forEach((btn) => {
      btn.addEventListener("click", (ev) => {
        ev.preventDefault();
        ev.stopPropagation();
        const pane = btn.getAttribute("data-fluidity-pane");
        closeChromeOverflowMenu();
        hide();
        if (pane) openOverlay({ pane });
      });
    });
    trigger?.addEventListener("click", (ev) => {
      if (ev.target?.closest?.("#chrome-overflow-fluidity-flyout")) return;
      ev.preventDefault();
      ev.stopPropagation();
      closeChromeOverflowMenu();
      openOverlay();
    });
  }

  function operatorSurfaceEnabled() {
    return document.documentElement.dataset.shellDeveloperSurface === "1";
  }

  function syncToolbarVisibility(btn) {
    if (!btn) return;
    if (!operatorSurfaceEnabled()) {
      btn.classList.add("hidden");
      btn.setAttribute("aria-hidden", "true");
      return;
    }
    btn.classList.remove("hidden");
    btn.removeAttribute("aria-hidden");
  }

  function syncOverflowFluidityVisibility() {
    const host = document.querySelector('[data-chrome-overflow-flyout="fluidity"]');
    const trigger = document.getElementById("shell-fluidity-diag-overflow");
    if (!host || !trigger) return;
    host.classList.remove("hidden");
    host.removeAttribute("aria-hidden");
    trigger.classList.remove("hidden");
    trigger.removeAttribute("aria-hidden");
  }

  function wireToolbar() {
    const wire = (btn) => {
      if (!btn) return;
      if (btn.dataset.wired !== "1") {
        btn.dataset.wired = "1";
        btn.addEventListener("click", (ev) => {
          ev.preventDefault();
          ev.stopPropagation();
          openOverlay();
        });
      }
      syncToolbarVisibility(btn);
    };
    wire(document.getElementById("shell-fluidity-diag-toolbar"));
    syncToolbarVisibility(document.getElementById("shell-fluidity-diag-toolbar"));
    syncOverflowFluidityVisibility();
    initChromeOverflowFluidityFlyout();
  }

  document.documentElement.dataset.shellFluidityDiagContract = CONTRACT;

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", wireToolbar);
  } else {
    wireToolbar();
  }

  window.__lertivaOpenFluidityDiag = openOverlay;
  window.__lertivaWireFluidityDiagToolbar = wireToolbar;
})();