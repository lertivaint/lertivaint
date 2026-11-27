/** CPF-8 ED-2 — sayfa Elements inspector dock (verify-cpf8-ed2-devtools-dock.mjs). */

import { initDevToolsTargetPicker } from "./shell-devtools-target-picker.js";
import { initDevToolsDeviceToolbar } from "./shell-devtools-device-toolbar.js";
import { initDevToolsLertivaTimeline } from "./shell-devtools-lertiva-timeline.js";

let dockState = {
  targetUrl: "",
  targetTitle: "",
  frontendUrl: "",
};

function dockEls() {
  return {
    dock: document.getElementById("devtools-dock"),
    frame: document.getElementById("devtools-dock-frame"),
    target: document.getElementById("devtools-dock-target"),
    mismatch: document.getElementById("devtools-dock-mismatch"),
    viewport: document.getElementById("viewport-main"),
  };
}

function setDockOpen(open) {
  const { dock, viewport } = dockEls();
  if (!dock) return;
  dock.classList.toggle("hidden", !open);
  document.documentElement.dataset.cpf8DevToolsDockOpen = open ? "1" : "0";
  viewport?.classList.toggle("viewport--devtools-dock", open);
}

function showDockTarget(view, translate) {
  const { target, frame } = dockEls();
  if (target) {
    const label = view.target_title || view.target_url || "—";
    target.textContent = translate("devtools-dock-target-line", { label });
  }
  if (frame && view.frontend_url) {
    frame.src = view.frontend_url;
  }
  dockState = {
    targetUrl: view.target_url || "",
    targetTitle: view.target_title || "",
    frontendUrl: view.frontend_url || "",
  };
  syncDevToolsDockTabMismatch(translate, null);
}

export function syncDevToolsDockTabMismatch(translate, activeTabUrl) {
  const { dock, mismatch } = dockEls();
  if (!dock || dock.classList.contains("hidden") || !mismatch) return;
  const active = (activeTabUrl ?? window.__lertivaActiveTabUrl ?? "").trim();
  if (!active || !dockState.targetUrl) {
    mismatch.classList.add("hidden");
    return;
  }
  const norm = (u) => u.replace(/\/$/, "").toLowerCase();
  const differ = norm(active) !== norm(dockState.targetUrl);
  mismatch.classList.toggle("hidden", !differ);
  if (differ) {
    mismatch.textContent = translate("devtools-dock-tab-mismatch", {
      tab: active,
      target: dockState.targetUrl,
    });
  }
}

function localSmokeFixtureUrl(relativePath) {
  const rel = (relativePath || "fixtures/cpf8-dom-inspect-smoke.html").trim();
  return new URL(rel, window.location.href).href;
}

export function initDevToolsDock({
  invoke,
  translate,
  showNavError,
  clearNavError,
  navigateToUrl,
}) {
  const dockBtn = document.getElementById("devtools-dock-page");
  const consoleDockBtn = document.getElementById("devtools-dock-console");
  const sourcesDockBtn = document.getElementById("devtools-dock-sources");
  const networkDockBtn = document.getElementById("devtools-dock-network");
  const performanceDockBtn = document.getElementById("devtools-dock-performance");
  const memoryDockBtn = document.getElementById("devtools-dock-memory");
  const lighthouseDockBtn = document.getElementById("devtools-dock-lighthouse");
  const applicationDockBtn = document.getElementById("devtools-dock-application");
  const privacyDockBtn = document.getElementById("devtools-dock-privacy");
  const recorderDockBtn = document.getElementById("devtools-dock-recorder");
  const reattachBtn = document.getElementById("devtools-dock-reattach");
  const popoutBtn = document.getElementById("devtools-dock-popout");
  const closeBtn = document.getElementById("devtools-dock-close");
  const smokeBtn = document.getElementById("devtools-dock-smoke-fixture");
  const inspectHint = document.getElementById("devtools-dock-inspect-hint");

  const gateDisabled = async () => {
    try {
      const s = await invoke("devtools_status");
      return !s.enabled;
    } catch {
      return true;
    }
  };

  const syncDockButtons = async () => {
    const disabled = await gateDisabled();
    if (dockBtn) dockBtn.disabled = disabled;
    if (consoleDockBtn) consoleDockBtn.disabled = disabled;
    if (sourcesDockBtn) sourcesDockBtn.disabled = disabled;
    if (networkDockBtn) networkDockBtn.disabled = disabled;
    if (performanceDockBtn) performanceDockBtn.disabled = disabled;
    if (memoryDockBtn) memoryDockBtn.disabled = disabled;
    if (lighthouseDockBtn) lighthouseDockBtn.disabled = disabled;
    if (applicationDockBtn) applicationDockBtn.disabled = disabled;
    if (privacyDockBtn) privacyDockBtn.disabled = disabled;
    if (recorderDockBtn) recorderDockBtn.disabled = disabled;
  };

  const targetPicker = initDevToolsTargetPicker({
    invoke,
    translate,
    onTargetChange: () => {},
  });
  initDevToolsDeviceToolbar({ translate });
  const lertivaTimeline = initDevToolsLertivaTimeline({
    invoke,
    translate,
    showNavError,
  });

  const selectedTargetId = () => {
    const raw = targetPicker?.select?.value;
    return raw ? raw : null;
  };

  const mountDock = async (panel) => {
    if (await gateDisabled()) {
      if (typeof window.__lertivaNotifyPageDevToolsDisabled === "function") {
        window.__lertivaNotifyPageDevToolsDisabled();
      } else {
        showNavError(translate("devtools-open-page-disabled"));
      }
      return;
    }
    await targetPicker.refresh?.();
    const targetId = selectedTargetId();
    const targetArg = { targetId: targetId ?? null };
    let view;
    if (panel === "console") {
      view = await invoke("shell_page_console_frontend");
    } else if (panel === "sources") {
      view = await invoke("shell_page_sources_frontend");
    } else if (panel === "network") {
      view = await invoke("shell_page_network_frontend");
    } else if (panel === "performance") {
      view = await invoke("shell_page_performance_frontend");
    } else if (panel === "memory") {
      view = await invoke("shell_page_memory_frontend");
    } else if (panel === "lighthouse") {
      view = await invoke("shell_page_lighthouse_frontend");
    } else if (panel === "application") {
      view = await invoke("shell_page_application_frontend", targetArg);
    } else if (panel === "privacy") {
      view = await invoke("shell_page_privacy_frontend", targetArg);
    } else if (panel === "recorder") {
      view = await invoke("shell_page_recorder_frontend", targetArg);
    } else {
      view = await invoke("shell_page_devtools_frontend", {
        panel: panel ?? null,
        targetId: targetId ?? null,
      });
    }
    clearNavError();
    setDockOpen(true);
    window.__lertivaMarkDevToolsSurface?.("page");
    showDockTarget(view, translate);
    document.documentElement.dataset.cpf8ElementsDockEd2 = "1";
    if (panel === "console") {
      document.documentElement.dataset.cpf8ConsoleDockCn1 = "1";
    }
    if (panel === "sources") {
      document.documentElement.dataset.cpf8SourcesDockSb1 = "1";
    }
    if (panel === "network") {
      document.documentElement.dataset.cpf8NetworkDockNw1 = "1";
    }
    if (panel === "performance") {
      document.documentElement.dataset.cpf8PmlDockPerf = "1";
    }
    if (panel === "memory") {
      document.documentElement.dataset.cpf8PmlDockMemory = "1";
    }
    if (panel === "lighthouse") {
      document.documentElement.dataset.cpf8PmlDockLighthouse = "1";
    }
    if (panel === "application") {
      document.documentElement.dataset.cpf8Dt8ApplicationDock = "1";
    }
    if (panel === "privacy") {
      document.documentElement.dataset.cpf8Dt8PrivacyDock = "1";
    }
    if (panel === "recorder") {
      document.documentElement.dataset.cpf8Dt11RecorderDock = "1";
    }
    if (inspectHint?.dataset.inspectHint) {
      inspectHint.textContent = translate("devtools-dock-inspect-hint", {
        hint: inspectHint.dataset.inspectHint,
      });
      inspectHint.classList.remove("hidden");
    }
    await syncDockButtons();
    await syncToolbarDevToolsBtn();
    await lertivaTimeline.refresh?.();
  };

  const applyDomSmokeMeta = async () => {
    try {
      const dt = await invoke("shell_devtools_parity_status");
      const rel = dt.inspect_fixture_local_smoke_path || "";
      if (rel) {
        smokeBtn?.setAttribute("data-smoke-path", rel);
      }
      if (dt.inspect_mode_hint && inspectHint) {
        inspectHint.dataset.inspectHint = dt.inspect_mode_hint;
      }
      document.documentElement.dataset.cpf8ElementsDomEd3 =
        dt.page_inspector_depth_ready && dt.elements_dom_smoke_ready ? "1" : "0";
    } catch {
      /* parity optional */
    }
  };

  const openSmokeFixture = async () => {
    if (await gateDisabled()) {
      if (typeof window.__lertivaNotifyPageDevToolsDisabled === "function") {
        window.__lertivaNotifyPageDevToolsDisabled();
      } else {
        showNavError(translate("devtools-open-page-disabled"));
      }
      return;
    }
    const rel =
      smokeBtn?.getAttribute("data-smoke-path") || "fixtures/cpf8-dom-inspect-smoke.html";
    const url = localSmokeFixtureUrl(rel);
    if (typeof navigateToUrl === "function") {
      await navigateToUrl(url);
    } else if (window.__lertivaShellNavigateUrl) {
      await window.__lertivaShellNavigateUrl(url);
    } else {
      showNavError(translate("devtools-dock-smoke-nav-missing"));
      return;
    }
    clearNavError();
    document.documentElement.dataset.cpf8DomSmokeOpened = "1";
    await mountDock();
  };

  dockBtn?.addEventListener("click", () => {
    mountDock().catch((err) => showNavError(String(err)));
  });

  consoleDockBtn?.addEventListener("click", () => {
    mountDock("console").catch((err) => showNavError(String(err)));
  });

  sourcesDockBtn?.addEventListener("click", () => {
    mountDock("sources").catch((err) => showNavError(String(err)));
  });

  networkDockBtn?.addEventListener("click", () => {
    mountDock("network").catch((err) => showNavError(String(err)));
  });

  performanceDockBtn?.addEventListener("click", () => {
    mountDock("performance").catch((err) => showNavError(String(err)));
  });

  memoryDockBtn?.addEventListener("click", () => {
    mountDock("memory").catch((err) => showNavError(String(err)));
  });

  lighthouseDockBtn?.addEventListener("click", () => {
    mountDock("lighthouse").catch((err) => showNavError(String(err)));
  });

  applicationDockBtn?.addEventListener("click", () => {
    mountDock("application").catch((err) => showNavError(String(err)));
  });

  privacyDockBtn?.addEventListener("click", () => {
    mountDock("privacy").catch((err) => showNavError(String(err)));
  });

  recorderDockBtn?.addEventListener("click", () => {
    mountDock("recorder").catch((err) => showNavError(String(err)));
  });

  smokeBtn?.addEventListener("click", () => {
    openSmokeFixture().catch((err) => showNavError(String(err)));
  });

  reattachBtn?.addEventListener("click", () => {
    mountDock().catch((err) => showNavError(String(err)));
  });

  popoutBtn?.addEventListener("click", () => {
    invoke("shell_open_page_devtools")
      .then(() => {
        setDockOpen(false);
        const { frame } = dockEls();
        if (frame) frame.removeAttribute("src");
      })
      .catch((err) => showNavError(String(err)));
  });

  closeBtn?.addEventListener("click", () => {
    setDockOpen(false);
    const { frame } = dockEls();
    if (frame) frame.removeAttribute("src");
    dockState = { targetUrl: "", targetTitle: "", frontendUrl: "" };
    document.documentElement.dataset.cpf8DevToolsDockOpen = "0";
  });

  window.__lertivaDevToolsDockOnTabChange = (activeUrl) => {
    syncDevToolsDockTabMismatch(translate, activeUrl);
  };

  window.__lertivaSyncDevToolsDockButtons = syncDockButtons;
  window.__lertivaMountPageDevToolsDock = mountDock;

  const syncToolbarDevToolsBtn = async () => {
    const toolbarBtn = document.getElementById("shell-page-devtools-toolbar");
    if (!toolbarBtn) return;
    toolbarBtn.disabled = await gateDisabled();
  };
  syncToolbarDevToolsBtn().catch(() => {});
  window.__lertivaSyncToolbarDevToolsBtn = syncToolbarDevToolsBtn;

  applyDomSmokeMeta().catch(() => {});

  return { mountDock, syncDockButtons, applyDomSmokeMeta, openSmokeFixture, syncToolbarDevToolsBtn };
}