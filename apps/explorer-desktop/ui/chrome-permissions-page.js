(function () {
  const listEl = document.getElementById("chrome-permissions-list");
  const emptyEl = document.getElementById("chrome-permissions-empty");
  const originCard = document.getElementById("chrome-permissions-origin-card");
  const originHost = document.getElementById("chrome-permissions-origin-host");
  const originUrl = document.getElementById("chrome-permissions-origin-url");

  let panel = { active_origin: null, rows: [] };
  let labels = {
    kinds: {},
    decisions: {},
  };

  function postAction(kind, decision) {
    window.parent?.postMessage?.(
      {
        type: "lertivaint-permissions-action",
        action: "set",
        origin: panel.active_origin,
        kind,
        decision,
      },
      "*",
    );
  }

  function hostFromOrigin(origin) {
    try {
      return new URL(origin).hostname.replace(/^www\./, "");
    } catch {
      return origin || "";
    }
  }

  function render() {
    const origin = panel.active_origin;
    const rows = panel.rows ?? [];
    const hasOrigin = Boolean(origin);
    emptyEl.classList.toggle("hidden", hasOrigin);
    originCard.classList.toggle("hidden", !hasOrigin);
    listEl.classList.toggle("hidden", !hasOrigin || rows.length === 0);

    if (!hasOrigin) {
      listEl.replaceChildren();
      return;
    }

    const host = hostFromOrigin(origin);
    originHost.textContent = host || origin;
    originUrl.textContent = origin;

    listEl.replaceChildren();
    for (const row of rows) {
      const li = document.createElement("li");
      li.className = "chrome-permissions-row";
      li.setAttribute("role", "listitem");

      const label = document.createElement("span");
      label.className = "chrome-permissions-row-label";
      label.textContent = labels.kinds[row.kind] ?? row.kind;

      const select = document.createElement("select");
      select.className = "chrome-permissions-row-select";
      for (const decision of ["default", "allow", "block"]) {
        const opt = document.createElement("option");
        opt.value = decision;
        opt.textContent = labels.decisions[decision] ?? decision;
        opt.selected = row.decision === decision;
        select.appendChild(opt);
      }
      select.addEventListener("change", () => {
        postAction(row.kind, select.value);
      });

      li.append(label, select);
      listEl.appendChild(li);
    }
  }

  window.addEventListener("message", (ev) => {
    const data = ev.data;
    if (!data || data.type !== "lertivaint-permissions-sync") return;
    panel = data.panel ?? panel;
    if (data.labels && typeof data.labels === "object") {
      labels = { ...labels, ...data.labels };
    }
    render();
  });

  document.addEventListener("keydown", (ev) => {
    if (ev.key !== "Escape" || ev.defaultPrevented) return;
    ev.preventDefault();
    window.parent?.postMessage?.({ type: "lertivaint-embedded-exit" }, "*");
  });

  window.parent?.postMessage?.({ type: "lertivaint-permissions-ready" }, "*");
})();