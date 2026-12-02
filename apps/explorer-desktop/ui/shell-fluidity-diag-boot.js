/**
 * CPF-3 akıcılık diagnostik — chrome://fluidity iç sayfa (indirme geçmişi gibi sekme).
 */
(function () {
  const CONTRACT = "shell-fluidity-diag-v1";
  const PRODUCT_FLUIDITY_HOME = "https://fluidity.lertivaint/";
  /** Ship WKWebView — Inspector açılır ama konsol satırına yazı yok; invoke Hz panelinden. */
  const INSPECTOR_CONSOLE_READONLY_HINT =
    "Inspector konsolu salt okunur (Tauri/WebKit ship). Hz export için kabuk Durum/Yenile; invoke yalnızca kabuk sayfası Inspector’unda — zsh terminaline yapıştırmayın.";
  const FLUIDITY_HZ_FIELD_HINT =
    "Saha Hz: example.com OSR canlıyken scroll → export (≈2 sn pencere). fused<12 ise Motor sekmesine bakın.";

  let lastDiagClipboard = "";

  function tauriInvoke(cmd, args) {
    const fn = window.__TAURI__?.core?.invoke;
    if (typeof fn !== "function") {
      throw new Error("Tauri invoke yok — Explorer kabuğu değil");
    }
    return fn(cmd, args);
  }

  function closeChromeOverflowMenu() {
    window.__lertivaCloseAllChromeOverflowFlyouts?.();
    const menu = document.getElementById("chrome-overflow-menu");
    const toggle = document.getElementById("chrome-overflow-toggle");
    menu?.classList.add("hidden");
    menu?.setAttribute("data-menu-open", "false");
    toggle?.setAttribute("aria-expanded", "false");
  }

  function buildFluidityPageUrl(pane) {
    if (!pane) return PRODUCT_FLUIDITY_HOME;
    const join = PRODUCT_FLUIDITY_HOME.includes("?") ? "&" : "?";
    return `${PRODUCT_FLUIDITY_HOME}${join}pane=${encodeURIComponent(pane)}`;
  }

  function createTextSink() {
    const parts = [];
    return {
      set block(value) {
        parts.length = 0;
        parts.push(String(value ?? ""));
      },
      append(value) {
        parts.push(String(value ?? ""));
      },
      showJson(title, data) {
        const block = `${title}\n${JSON.stringify(data, null, 2)}`;
        lastDiagClipboard = block;
        parts.length = 0;
        parts.push(block);
      },
      text() {
        return parts.join("");
      },
    };
  }

  async function copyLastDiagText(sink) {
    const text = lastDiagClipboard.trim();
    if (!text) {
      sink.block = "Önce Durum veya Baseline ile JSON alın.";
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
      sink.append("\n\n(panoya kopyalandı)");
    } catch (err) {
      sink.append(`\n\n(kopya hatası: ${err})`);
    }
  }

  function buildPaneHandlers(sink) {
    return {
      runtime: async () => {
        sink.showJson("shell_runtime_diag", await tauriInvoke("shell_runtime_diag"));
        const path = await tauriInvoke("shell_export_runtime_diag_json");
        const suffix = `\n\n(dosya: ${path})`;
        lastDiagClipboard += suffix;
        sink.append(suffix);
      },
      cursor: async () => {
        let block = "";
        try {
          sink.showJson("shell_developer_cursor_bundle", await tauriInvoke("shell_developer_cursor_bundle"));
          block = sink.text();
        } catch (err) {
          block = `shell_developer_cursor_bundle hata: ${err}\n`;
          sink.block = block;
        }
        try {
          const path = await tauriInvoke("shell_export_developer_cursor_bundle_json");
          const suffix = `\n\n(dosya: ${path})`;
          lastDiagClipboard = block + suffix;
          sink.block = block + suffix;
        } catch (err) {
          const suffix = `\n\n(export hata: ${err})`;
          lastDiagClipboard = block + suffix;
          sink.block = block + suffix;
        }
      },
      devtools: async () => {
        let block = "";
        try {
          sink.showJson("shell_devtools_parity_status", await tauriInvoke("shell_devtools_parity_status"));
          block = sink.text();
        } catch (err) {
          block = `shell_devtools_parity_status hata: ${err}\n`;
          sink.block = block;
        }
        try {
          const path = await tauriInvoke("shell_export_devtools_parity_status_json");
          const suffix = `\n\n(dosya: ${path})`;
          lastDiagClipboard = block + suffix;
          sink.block = block + suffix;
        } catch (err) {
          const suffix = `\n\n(export hata: ${err})`;
          lastDiagClipboard = block + suffix;
          sink.block = block + suffix;
        }
      },
      engine: async () => {
        sink.showJson("shell_engine_status", await tauriInvoke("shell_engine_status"));
      },
      status: async () => {
        const ex = await tauriInvoke("shell_export_osr_fluidity_status_json");
        const st = ex?.status ?? ex;
        sink.showJson("shell_osr_fluidity_status", st);
        const suffix =
          `\n\n(dosya: ${ex.path})\n` +
          `(yazılan live=${ex.live_frame_sample_count} fused=${ex.fused_hz_estimate})\n` +
          FLUIDITY_HZ_FIELD_HINT;
        lastDiagClipboard += suffix;
        sink.append(suffix);
      },
      history: async () => {
        sink.showJson("shell_fluidity_status_history", await tauriInvoke("shell_fluidity_status_history"));
      },
      baseline: async () => {
        sink.showJson(
          "shell_osr_fluidity_baseline_snapshot",
          await tauriInvoke("shell_osr_fluidity_baseline_snapshot"),
        );
      },
      copy: async () => {
        await copyLastDiagText(sink);
      },
      "shell-inspector": async () => {
        if (typeof window.__lertivaOpenShellWebInspector === "function") {
          await window.__lertivaOpenShellWebInspector();
        } else {
          await tauriInvoke("shell_open_web_inspector");
        }
        sink.append(`\n\n${INSPECTOR_CONSOLE_READONLY_HINT}`);
        lastDiagClipboard += `\n\n${INSPECTOR_CONSOLE_READONLY_HINT}`;
      },
      "page-devtools": async () => {
        if (typeof window.__lertivaOpenFluidityPageDevTools === "function") {
          await window.__lertivaOpenFluidityPageDevTools();
        } else {
          sink.append("\n\n(sayfa DevTools henüz hazır değil — inspector portunu açın)");
        }
      },
      agent: async (options = {}) => {
        const template = String(options.template ?? "cursor");
        let block = "";
        try {
          const report = await tauriInvoke("shell_operator_agent_report", { template });
          sink.showJson("shell_operator_agent_report", report);
          block = report?.body ? String(report.body) : sink.text();
          lastDiagClipboard = block;
        } catch (err) {
          block = `shell_operator_agent_report hata: ${err}\n`;
          sink.block = block;
          lastDiagClipboard = block;
        }
        try {
          const path = await tauriInvoke("shell_export_operator_agent_report", { template });
          const suffix = `\n\n(dosya: ${path})`;
          lastDiagClipboard = block + suffix;
          sink.block = block + suffix;
        } catch (err) {
          const suffix = `\n\n(export hata: ${err})`;
          lastDiagClipboard = block + suffix;
          sink.block = block + suffix;
        }
      },
    };
  }

  async function runFluidityDiagPane(paneId, options = {}) {
    const sink = createTextSink();
    const wired = buildPaneHandlers(sink);
    const fn = wired[paneId];
    if (!fn) {
      throw new Error(`Bilinmeyen akıcılık paneli: ${paneId}`);
    }
    try {
      await fn(options);
      return sink.text();
    } catch (err) {
      return String(err);
    }
  }

  function openFluidityDiag(options = {}) {
    const pane = typeof options === "string" ? options : options?.pane;
    const preferRuntime = options?.preferRuntime === true;
    closeChromeOverflowMenu();
    const url = buildFluidityPageUrl(preferRuntime ? "runtime" : pane);
    const go = window.__lertivaShellNavigateUrl;
    if (typeof go === "function") {
      void go(url);
      return;
    }
    window.location.hash = "";
    console.warn("fluidity diag: shell navigate yok", url);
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
          openFluidityDiag();
        });
      }
      syncToolbarVisibility(btn);
    };
    wire(document.getElementById("shell-fluidity-diag-toolbar"));
    syncToolbarVisibility(document.getElementById("shell-fluidity-diag-toolbar"));
    syncOverflowFluidityVisibility();
  }

  document.documentElement.dataset.shellFluidityDiagContract = CONTRACT;

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", wireToolbar);
  } else {
    wireToolbar();
  }

  window.__lertivaOpenFluidityDiag = openFluidityDiag;
  window.__lertivaWireFluidityDiagToolbar = wireToolbar;
  window.__lertivaFluidityDiagRunPane = runFluidityDiagPane;
  window.__lertivaBuildFluidityPageUrl = buildFluidityPageUrl;
})();