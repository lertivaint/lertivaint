/** CPF-8 ED-2 — sayfa Elements inspector dock (verify-cpf8-ed2-devtools-dock.mjs). */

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

export function initDevToolsDock({ invoke, translate, showNavError, clearNavError }) {
  const dockBtn = document.getElementById("devtools-dock-page");
  const reattachBtn = document.getElementById("devtools-dock-reattach");
  const popoutBtn = document.getElementById("devtools-dock-popout");
  const closeBtn = document.getElementById("devtools-dock-close");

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
  };

  const mountDock = async () => {
    if (await gateDisabled()) {
      showNavError(translate("devtools-open-page-disabled"));
      return;
    }
    const view = await invoke("shell_page_devtools_frontend");
    clearNavError();
    setDockOpen(true);
    showDockTarget(view, translate);
    document.documentElement.dataset.cpf8ElementsDockEd2 = "1";
    await syncDockButtons();
  };

  dockBtn?.addEventListener("click", () => {
    mountDock().catch((err) => showNavError(String(err)));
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

  return { mountDock, syncDockButtons };
}