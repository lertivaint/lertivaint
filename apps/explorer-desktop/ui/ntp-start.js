      function navigate(url) {
        window.parent.postMessage({ type: "lertivaint-navigate", url }, "*");
      }
      document.querySelectorAll("[data-nav]").forEach((a) => {
        a.addEventListener("click", (ev) => {
          ev.preventDefault();
          navigate(a.getAttribute("data-nav"));
        });
      });
      document.getElementById("start-search-form")?.addEventListener("submit", (ev) => {
        ev.preventDefault();
        const q = document.getElementById("start-search")?.value?.trim();
        if (!q) return;
        let url = q;
        if (!/^https?:\/\//i.test(url) && !url.includes(" ")) {
          if (url.includes(".") && !url.includes(" ")) {
            url = `https://${url}`;
          } else {
            url = `https://www.bing.com/search?q=${encodeURIComponent(q)}&FORM=LERTIVAINT_NTP`;
          }
        }
        navigate(url);
      });

      const zones = [
        { city: "İstanbul", tz: "Europe/Istanbul" },
        { city: "Berlin", tz: "Europe/Berlin" },
        { city: "New York", tz: "America/New_York" },
        { city: "Sydney", tz: "Australia/Sydney" },
      ];
      function renderClocks() {
        const root = document.getElementById("world-clocks");
        if (!root) return;
        root.replaceChildren();
        for (const z of zones) {
          const row = document.createElement("div");
          row.className = "clock-row";
          const t = new Intl.DateTimeFormat("tr-TR", {
            timeZone: z.tz,
            hour: "2-digit",
            minute: "2-digit",
          }).format(new Date());
          row.innerHTML = `<span>${z.city}</span><strong>${t}</strong>`;
          root.appendChild(row);
        }
      }
      renderClocks();
      setInterval(renderClocks, 30_000);

      let pomoSec = 25 * 60;
      let pomoTimer = null;
      const pomoEl = document.getElementById("pomo-display");
      function fmtPomo(s) {
        const m = Math.floor(s / 60);
        const r = s % 60;
        return `${String(m).padStart(2, "0")}:${String(r).padStart(2, "0")}`;
      }
      function tickPomo() {
        if (pomoSec <= 0) {
          clearInterval(pomoTimer);
          pomoTimer = null;
          return;
        }
        pomoSec -= 1;
        if (pomoEl) pomoEl.textContent = fmtPomo(pomoSec);
      }
      document.getElementById("pomo-start")?.addEventListener("click", () => {
        if (pomoTimer) return;
        pomoTimer = setInterval(tickPomo, 1000);
      });
      document.getElementById("pomo-break")?.addEventListener("click", () => {
        clearInterval(pomoTimer);
        pomoTimer = null;
        pomoSec = 5 * 60;
        if (pomoEl) pomoEl.textContent = fmtPomo(pomoSec);
      });

      const TASK_KEY = "lertivaint-start-tasks";
      const taskList = document.getElementById("task-list");
      const taskInput = document.getElementById("task-input");
      function loadTasks() {
        try {
          return JSON.parse(localStorage.getItem(TASK_KEY) || "[]");
        } catch {
          return [];
        }
      }
      function saveTasks(items) {
        localStorage.setItem(TASK_KEY, JSON.stringify(items));
      }
      function renderTasks() {
        if (!taskList) return;
        taskList.replaceChildren();
        for (const text of loadTasks()) {
          const li = document.createElement("li");
          const cb = document.createElement("input");
          cb.type = "checkbox";
          cb.addEventListener("change", () => {
            const rest = loadTasks().filter((x) => x !== text);
            saveTasks(rest);
            renderTasks();
          });
          li.append(cb, document.createTextNode(text));
          taskList.appendChild(li);
        }
      }
      taskInput?.addEventListener("keydown", (ev) => {
        if (ev.key !== "Enter") return;
        const text = taskInput.value.trim();
        if (!text) return;
        const items = loadTasks();
        items.push(text);
        saveTasks(items);
        taskInput.value = "";
        renderTasks();
      });
      renderTasks();

      window.addEventListener("message", (ev) => {
        if (ev.data?.type === "lertivaint-version" && ev.data.version) {
          const el = document.getElementById("start-version-badge");
          if (el) {
            const ch = ev.data.productChannel || "Premium";
            const w = ev.data.wave ? ` · ${ev.data.wave}` : "";
            el.textContent = `${ch} · v${ev.data.version}${w}`;
          }
        }
        if (ev.data?.type === "lertivaint-engine" && ev.data.label) {
          const el = document.getElementById("start-engine-badge");
          if (el) el.textContent = ev.data.label;
        }
      });
