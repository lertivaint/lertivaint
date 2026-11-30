(function () {
  const PANES = [
    { id: "runtime", label: "Runtime" },
    { id: "cursor", label: "Cursor" },
    { id: "devtools", label: "DevTools %" },
    { id: "engine", label: "Motor" },
    { id: "status", label: "Akıcılık" },
    { id: "baseline", label: "Baseline" },
    { id: "copy", label: "Kopyala" },
    { id: "page-devtools", label: "Sayfa DevTools" },
    { id: "shell-inspector", label: "Kabuk inspector" },
  ];

  const MEASURE_HINT =
    "Saha Hz (2 sn pencere): Hub kapalıyken https://example.com üzerinde 30 sn scroll → Akıcılık sekmesi.\n" +
    "Terminal cpf3-fluidity-status-last.json yalnızca son Akıcılık export'unu gösterir; ölçüm: scroll → Akıcılık → python3.\n" +
    "Ship: strings …/explorer-desktop | grep presentOsrLiveFrameFromCachedShmFast";

  const tabsEl = document.getElementById("chrome-fluidity-tabs");
  const outEl = document.getElementById("chrome-fluidity-output");
  let activePane = null;
  let pendingRuns = new Map();
  let runSeq = 0;

  function paneFromLocation() {
    try {
      return new URL(window.location.href).searchParams.get("pane");
    } catch {
      return null;
    }
  }

  function postRun(paneId) {
    const requestId = `fluidity-${++runSeq}`;
    pendingRuns.set(requestId, paneId);
    window.parent?.postMessage?.({ type: "lertivaint-fluidity-run-pane", paneId, requestId }, "*");
  }

  function setActiveTab(paneId) {
    activePane = paneId;
    tabsEl?.querySelectorAll("[data-fluidity-pane-tab]").forEach((btn) => {
      const on = btn.getAttribute("data-fluidity-pane-tab") === paneId;
      btn.classList.toggle("chrome-fluidity-tab-active", on);
      btn.setAttribute("aria-selected", on ? "true" : "false");
    });
  }

  function buildTabs() {
    if (!tabsEl) return;
    for (const pane of PANES) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "chrome-fluidity-tab";
      btn.setAttribute("role", "tab");
      btn.setAttribute("data-fluidity-pane-tab", pane.id);
      btn.setAttribute("aria-selected", "false");
      btn.textContent = pane.label;
      btn.addEventListener("click", () => {
        setActiveTab(pane.id);
        if (outEl) outEl.textContent = "Yükleniyor…";
        postRun(pane.id);
      });
      tabsEl.appendChild(btn);
    }
  }

  function bootstrap(pane) {
    if (outEl && !outEl.textContent?.trim()) {
      outEl.textContent = MEASURE_HINT;
    }
    const start = pane || paneFromLocation();
    if (start && PANES.some((p) => p.id === start)) {
      setActiveTab(start);
      if (outEl) outEl.textContent = "Yükleniyor…";
      postRun(start);
    }
  }

  window.addEventListener("message", (ev) => {
    if (ev.data?.type === "lertivaint-fluidity-sync") {
      const pane = ev.data.pane;
      if (pane) bootstrap(pane);
      return;
    }
    if (ev.data?.type === "lertivaint-fluidity-pane-result") {
      const requestId = ev.data.requestId;
      if (!requestId || !pendingRuns.has(requestId)) return;
      const paneId = pendingRuns.get(requestId);
      pendingRuns.delete(requestId);
      if (paneId) setActiveTab(paneId);
      if (outEl && typeof ev.data.text === "string") {
        outEl.textContent = ev.data.text;
      }
    }
  });

  document.addEventListener("keydown", (ev) => {
    if (ev.key !== "Escape" || ev.defaultPrevented) return;
    const target = ev.target;
    if (
      target instanceof HTMLElement &&
      (target.tagName === "INPUT" || target.tagName === "TEXTAREA") &&
      String(target.value ?? "").length > 0
    ) {
      return;
    }
    ev.preventDefault();
    window.parent?.postMessage?.({ type: "lertivaint-embedded-exit" }, "*");
  });

  buildTabs();
  window.parent?.postMessage?.({ type: "lertivaint-fluidity-ready" }, "*");
  bootstrap(paneFromLocation());
})();