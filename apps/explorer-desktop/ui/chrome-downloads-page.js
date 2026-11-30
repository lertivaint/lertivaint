(function () {
  const listEl = document.getElementById("chrome-downloads-list");
  const emptyEl = document.getElementById("chrome-downloads-empty");
  const searchEl = document.getElementById("chrome-downloads-search");
  const clearCompletedBtn = document.getElementById("chrome-downloads-clear-completed");

  let allItems = [];
  let query = "";

  function postAction(action, id) {
    window.parent?.postMessage?.({ type: "lertivaint-downloads-action", action, id }, "*");
  }

  function formatBytes(bytes) {
    const n = Number(bytes) || 0;
    if (n < 1024) return `${n} B`;
    if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`;
    if (n < 1024 * 1024 * 1024) return `${(n / (1024 * 1024)).toFixed(1)} MB`;
    return `${(n / (1024 * 1024 * 1024)).toFixed(2)} GB`;
  }

  function stateLabel(state) {
    switch (state) {
      case "complete":
        return "";
      case "failed":
        return "Başarısız — ";
      case "in_progress":
        return "İndiriliyor — ";
      case "queued":
        return "Sırada — ";
      case "cancelled":
        return "İptal — ";
      default:
        return "";
    }
  }

  function hostFromUrl(url) {
    try {
      return new URL(url).hostname.replace(/^www\./, "");
    } catch {
      return "";
    }
  }

  function filteredItems() {
    const q = query.trim().toLowerCase();
    if (!q) return allItems;
    return allItems.filter((item) => {
      const filename = String(item.filename ?? "").toLowerCase();
      const url = String(item.url ?? "").toLowerCase();
      const path = String(item.path ?? "").toLowerCase();
      return filename.includes(q) || url.includes(q) || path.includes(q);
    });
  }

  function render() {
    const rows = filteredItems();
    const hasAny = allItems.length > 0;
    emptyEl.classList.toggle("hidden", hasAny);
    listEl.classList.toggle("hidden", !hasAny);
    const completedCount = allItems.filter((d) => d.state === "complete").length;
    clearCompletedBtn.classList.toggle("hidden", completedCount === 0);
    listEl.replaceChildren();

    for (const item of rows) {
      const li = document.createElement("li");
      li.className = "chrome-downloads-item";
      li.dataset.downloadId = String(item.id);

      const fav = document.createElement("span");
      fav.className = "chrome-downloads-item-favicon";
      const host = hostFromUrl(item.url);
      fav.textContent = host ? host.slice(0, 1).toUpperCase() : "↓";

      const body = document.createElement("div");
      body.className = "chrome-downloads-item-body";

      const title = document.createElement("p");
      title.className = "chrome-downloads-item-title";
      title.textContent = `${stateLabel(item.state)}${item.filename ?? "download"}`;
      if (item.state === "complete") {
        title.classList.add("is-actionable");
        title.addEventListener("click", () => postAction("open", item.id));
      } else if (item.state === "failed") {
        title.classList.add("is-actionable");
        title.addEventListener("click", () => postAction("retry", item.id));
      }

      const meta = document.createElement("p");
      meta.className = "chrome-downloads-item-meta";
      const total = item.total_bytes ?? item.totalBytes ?? 0;
      const written = item.bytes_written ?? 0;
      if (item.state === "in_progress" || item.state === "queued") {
        if (total > 0 && written > 0) {
          meta.textContent = `${formatBytes(written)} / ${formatBytes(total)} · ${host || item.url || ""}`;
        } else if (written > 0) {
          meta.textContent = `${formatBytes(written)} · ${host || item.url || ""}`;
        } else {
          meta.textContent = host || item.url || "";
        }
      } else if (item.state === "complete") {
        const size = total || written;
        meta.textContent = size ? `${formatBytes(size)} · ${item.path || host || ""}` : item.path || host || "";
      } else if (item.error) {
        meta.textContent = String(item.error);
      } else {
        meta.textContent = host || item.url || "";
      }
      body.append(title, meta);

      if ((item.state === "in_progress" || item.state === "queued") && total > 0) {
        const progWrap = document.createElement("div");
        progWrap.className = "chrome-downloads-item-progress";
        const bar = document.createElement("span");
        const pct = Math.min(100, Math.round((written / total) * 100));
        bar.style.setProperty("--dl-pct", `${pct}%`);
        progWrap.append(bar);
        body.append(progWrap);
      }

      const actions = document.createElement("div");
      actions.className = "chrome-downloads-item-actions";

      const makeBtn = (label, glyph, action) => {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "chrome-downloads-icon-btn";
        btn.title = label;
        btn.setAttribute("aria-label", label);
        btn.textContent = glyph;
        btn.addEventListener("click", (ev) => {
          ev.stopPropagation();
          postAction(action, item.id);
        });
        return btn;
      };

      if (item.state === "complete") {
        actions.append(
          makeBtn("Klasörde göster", "📁", "reveal"),
          makeBtn("Listedeki kaydı kaldır", "×", "remove"),
        );
      } else if (item.state === "failed") {
        actions.append(
          makeBtn("Yeniden dene", "↻", "retry"),
          makeBtn("Listedeki kaydı kaldır", "×", "remove"),
        );
      } else if (item.state === "in_progress" || item.state === "queued") {
        actions.append(makeBtn("İptal", "×", "cancel"));
      } else {
        actions.append(makeBtn("Listedeki kaydı kaldır", "×", "remove"));
      }

      li.append(fav, body, actions);
      listEl.append(li);
    }
  }

  function applyEmbeddedChromeTheme(theme) {
    const root = document.documentElement;
    if (theme === "dark" || theme === "light") {
      root.dataset.shellChromeTheme = theme;
    } else {
      delete root.dataset.shellChromeTheme;
    }
  }

  window.addEventListener("message", (ev) => {
    const data = ev.data;
    if (!data || data.type !== "lertivaint-downloads-sync") return;
    allItems = Array.isArray(data.items) ? data.items : [];
    if (data.labels && typeof data.labels === "object") {
      const lbl = data.labels.clearCompleted;
      if (lbl && clearCompletedBtn) clearCompletedBtn.textContent = lbl;
    }
    if (data.locale) {
      document.documentElement.lang = data.locale === "en" ? "en" : "tr";
    }
    applyEmbeddedChromeTheme(data.theme);
    render();
  });

  searchEl?.addEventListener("input", () => {
    query = searchEl.value ?? "";
    render();
  });

  clearCompletedBtn?.addEventListener("click", () => {
    postAction("clearCompleted", null);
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

  window.parent?.postMessage?.({ type: "lertivaint-downloads-ready" }, "*");
})();