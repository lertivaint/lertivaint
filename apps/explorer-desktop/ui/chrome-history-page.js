(function () {
  const groupsEl = document.getElementById("chrome-history-groups");
  const emptyEl = document.getElementById("chrome-history-empty");
  const searchEl = document.getElementById("chrome-history-search");
  const clearAllBtn = document.getElementById("chrome-history-clear-all");

  let allEntries = [];
  let query = "";
  let labels = {};

  function postAction(action, url) {
    window.parent?.postMessage?.({ type: "lertivaint-history-action", action, url }, "*");
  }

  function hostFromUrl(url) {
    try {
      return new URL(url).hostname.replace(/^www\./, "");
    } catch {
      return "";
    }
  }

  function entryDateKey(ms) {
    const d = new Date(ms);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, "0")}-${String(d.getDate()).padStart(2, "0")}`;
  }

  function todayKey() {
    return entryDateKey(Date.now());
  }

  function yesterdayKey() {
    return entryDateKey(Date.now() - 86_400_000);
  }

  function groupLabelForKey(key) {
    if (key === todayKey()) {
      return labels.today || "Bugün";
    }
    if (key === yesterdayKey()) {
      return labels.yesterday || "Dün";
    }
    const parts = key.split("-");
    if (parts.length === 3) {
      const dt = new Date(Number(parts[0]), Number(parts[1]) - 1, Number(parts[2]));
      return dt.toLocaleDateString(document.documentElement.lang || "tr", {
        weekday: "long",
        year: "numeric",
        month: "long",
        day: "numeric",
      });
    }
    return key;
  }

  function formatTime(ms) {
    if (!ms) return "";
    return new Date(ms).toLocaleTimeString(document.documentElement.lang || "tr", {
      hour: "2-digit",
      minute: "2-digit",
    });
  }

  function filteredEntries() {
    const q = query.trim().toLowerCase();
    if (!q) return allEntries;
    return allEntries.filter((entry) => {
      const title = String(entry.title ?? "").toLowerCase();
      const url = String(entry.url ?? "").toLowerCase();
      return title.includes(q) || url.includes(q);
    });
  }

  function render() {
    const rows = filteredEntries();
    const hasAny = allEntries.length > 0;
    emptyEl.classList.toggle("hidden", hasAny);
    groupsEl.classList.toggle("hidden", !hasAny);
    clearAllBtn.classList.toggle("hidden", !hasAny);
    groupsEl.replaceChildren();

    const buckets = new Map();
    for (const entry of rows) {
      const ms = entry.last_visited_ms ?? entry.lastVisitedMs ?? 0;
      const key = ms ? entryDateKey(ms) : "unknown";
      if (!buckets.has(key)) buckets.set(key, []);
      buckets.get(key).push(entry);
    }

    const sortedKeys = [...buckets.keys()].sort((a, b) => {
      if (a === "unknown") return 1;
      if (b === "unknown") return -1;
      return a < b ? 1 : -1;
    });

    for (const key of sortedKeys) {
      const section = document.createElement("section");
      section.className = "chrome-history-group";
      section.setAttribute("role", "group");

      const heading = document.createElement("h2");
      heading.className = "chrome-history-group-title";
      heading.textContent = groupLabelForKey(key);
      section.appendChild(heading);

      const list = document.createElement("ul");
      list.className = "chrome-history-list";

      for (const entry of buckets.get(key) ?? []) {
        const li = document.createElement("li");
        li.className = "chrome-history-item";
        li.setAttribute("role", "listitem");

        const host = hostFromUrl(entry.url);
        const fav = document.createElement("span");
        fav.className = "chrome-history-item-favicon";
        fav.textContent = host ? host.slice(0, 1).toUpperCase() : "⌚";

        const body = document.createElement("div");
        body.className = "chrome-history-item-body";
        const title = document.createElement("p");
        title.className = "chrome-history-item-title";
        title.textContent = entry.title || entry.url || "";
        const url = document.createElement("p");
        url.className = "chrome-history-item-url";
        url.textContent = entry.url || "";
        body.append(title, url);

        const time = document.createElement("span");
        time.className = "chrome-history-item-time";
        time.textContent = formatTime(entry.last_visited_ms ?? entry.lastVisitedMs);

        const remove = document.createElement("button");
        remove.type = "button";
        remove.className = "chrome-history-remove";
        remove.setAttribute("aria-label", labels.remove || "Kaldır");
        remove.textContent = "×";
        remove.addEventListener("click", (ev) => {
          ev.stopPropagation();
          postAction("remove", entry.url);
        });

        li.addEventListener("click", () => postAction("open", entry.url));
        li.append(fav, body, time, remove);
        list.appendChild(li);
      }

      section.appendChild(list);
      groupsEl.appendChild(section);
    }
  }

  window.addEventListener("message", (ev) => {
    const data = ev.data;
    if (!data || data.type !== "lertivaint-history-sync") return;
    allEntries = Array.isArray(data.entries) ? data.entries : [];
    if (data.labels && typeof data.labels === "object") {
      labels = { ...labels, ...data.labels };
    }
    if (labels.clearAll && clearAllBtn) {
      clearAllBtn.textContent = labels.clearAll;
    }
    render();
  });

  searchEl?.addEventListener("input", () => {
    query = searchEl.value ?? "";
    render();
  });

  clearAllBtn?.addEventListener("click", () => {
    postAction("clearAll", null);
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

  window.parent?.postMessage?.({ type: "lertivaint-history-ready" }, "*");
})();