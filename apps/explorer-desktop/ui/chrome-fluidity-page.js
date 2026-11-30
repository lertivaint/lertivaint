(function () {
  const DEFAULT_PANE = "status";

  const PANES = [
    { id: "status", label: "Performans" },
    { id: "runtime", label: "Sistem özeti" },
    { id: "baseline", label: "Karşılaştır" },
    { id: "engine", label: "Motor" },
    { id: "devtools", label: "DevTools %" },
    { id: "cursor", label: "Cursor" },
    { id: "copy", label: "Paylaş" },
    { id: "page-devtools", label: "Sayfa DevTools" },
    { id: "shell-inspector", label: "Kabuk inspector" },
  ];

  const tabsEl = document.getElementById("chrome-fluidity-tabs");
  const richEl = document.getElementById("chrome-fluidity-rich");
  const outEl = document.getElementById("chrome-fluidity-output");
  const rawWrap = document.getElementById("chrome-fluidity-raw-wrap");
  const scoreEl = document.getElementById("chrome-fluidity-score-value");
  const tierLine = document.getElementById("chrome-fluidity-tier-line");
  const hzLine = document.getElementById("chrome-fluidity-hz-line");
  const modeLine = document.getElementById("chrome-fluidity-mode-line");
  const footerEl = document.getElementById("chrome-fluidity-footer");

  let activePane = DEFAULT_PANE;
  let pendingRuns = new Map();
  let runSeq = 0;
  let lastStatus = null;
  let lastRuntime = null;
  let lastBaseline = null;
  let lastHistory = null;
  let lastRawText = "";

  const TIER_LABEL = {
    contract: "Kontrat",
    mid: "Orta",
    aspirational: "Üst",
  };

  function paneFromLocation() {
    try {
      return new URL(window.location.href).searchParams.get("pane");
    } catch {
      return null;
    }
  }

  function parseLeadingJson(text) {
    const start = String(text ?? "").indexOf("{");
    if (start < 0) return null;
    let depth = 0;
    const s = String(text);
    for (let i = start; i < s.length; i += 1) {
      if (s[i] === "{") depth += 1;
      else if (s[i] === "}") {
        depth -= 1;
        if (depth === 0) {
          try {
            return JSON.parse(s.slice(start, i + 1));
          } catch {
            return null;
          }
        }
      }
    }
    return null;
  }

  function diagKind(text) {
    const line = String(text ?? "").split("\n", 1)[0]?.trim() ?? "";
    return line;
  }

  function fmtHz(n) {
    const v = Number(n);
    if (!Number.isFinite(v)) return "—";
    return v < 10 ? v.toFixed(1) : String(Math.round(v));
  }

  function boolChip(ok, yes, no) {
    const cls = ok ? "chrome-fluidity-chip-ok" : "chrome-fluidity-chip-warn";
    return `<span class="chrome-fluidity-chip ${cls}">${ok ? yes : no}</span>`;
  }

  function fmtPct(n) {
    const v = Number(n);
    if (!Number.isFinite(v)) return "—";
    return `${Math.round(v)}`;
  }

  function fmtTs(ms) {
    const n = Number(ms);
    if (!Number.isFinite(n) || n <= 0) return "—";
    try {
      return new Date(n).toLocaleString("tr-TR", {
        dateStyle: "medium",
        timeStyle: "short",
      });
    } catch {
      return String(n);
    }
  }

  function deltaCell(base, now, higherBetter = true) {
    const b = Number(base);
    const n = Number(now);
    if (!Number.isFinite(b) || !Number.isFinite(n)) {
      return { delta: "—", cls: "delta-neutral" };
    }
    const d = n - b;
    const improved = higherBetter ? d >= 0 : d <= 0;
    const cls = d === 0 ? "delta-neutral" : improved ? "delta-better" : "delta-worse";
    const sign = d > 0 ? "+" : "";
    const deltaText =
      Math.abs(d) < 10 && d % 1 !== 0 ? `${sign}${d.toFixed(1)}` : `${sign}${Math.round(d)}`;
    return { delta: deltaText, cls };
  }

  function renderCallout(tone, title, body) {
    return `<aside class="chrome-fluidity-callout chrome-fluidity-callout-${tone}">
      <strong class="chrome-fluidity-callout-title">${escapeHtml(title)}</strong>
      <p class="chrome-fluidity-callout-body">${escapeHtml(body)}</p>
    </aside>`;
  }

  function renderSystemCallouts(data) {
    if (!data) return "";
    const parts = [];
    if (!data.cef_runtime_ready) {
      parts.push(
        renderCallout(
          "info",
          "Vitrin modu (normal)",
          "Bu kurulumda CEF paketi yok; tarayıcı WebKit vitrin ile çalışır. OSR compositor kırmızı görünmesi hata değildir. Tam motor için CEF’li DMG: scripts/mac-vitrin-publish-cef-auto.sh",
        ),
      );
    } else if (!data.osr_compositor_surface_live) {
      parts.push(
        renderCallout(
          "info",
          "Compositor henüz canlı değil",
          "CEF motoru hazır ama OSR yüzeyi aktif değil. Web içeriği iframe ile; canlı Hz ölçümü CEF OSR sekmesinde anlamlıdır.",
        ),
      );
    }
    if (data.osr_shm_matches_active_tab === false && data.cef_runtime_ready) {
      parts.push(
        renderCallout(
          "warn",
          "SHM aktif sekme ile uyuşmuyor",
          "Paylaşımlı bellek başka sekmeye ait olabilir. Aktif sekmeye geçin, sayfayı yenileyin veya yeni OSR sekmesi açın.",
        ),
      );
    }
    if (data.osr_active_matches_committed === false) {
      parts.push(
        renderCallout(
          "warn",
          "Renderer committed tab farklı",
          "Kabuk ile renderer sekme kimliği eşleşmiyor. Bir kez nav yapın veya sekmeyi kapatıp açın.",
        ),
      );
    }
    if (data.last_renderer_nav_error) {
      parts.push(
        renderCallout(
          "warn",
          "Son renderer nav hatası",
          String(data.last_renderer_nav_error),
        ),
      );
    }
    return parts.length ? `<div class="chrome-fluidity-callouts">${parts.join("")}</div>` : "";
  }

  function renderPerformanceCallouts(data) {
    if (!data) return "";
    const parts = [];
    if (data.intel_arm64_present_field_waiver) {
      parts.push(
        renderCallout(
          "info",
          "Intel x86 saha muafiyeti",
          "Bu makinede arm64 compositor Hz rubriği waiver ile işaretlenir; skor his ve paint/live Hz ile hesaplanır.",
        ),
      );
    }
    if (data.scroll_jank_within_budget === false) {
      parts.push(
        renderCallout(
          "warn",
          "Scroll jank yüksek",
          `${data.scroll_jank_count_60s ?? "?"} olay / 60 sn (limit ${data.intel_scroll_jank_max ?? 24}). Yavaş scroll deneyin; coalesce ${data.wheel_coalesce_ms ?? 16} ms.`,
        ),
      );
    }
    return parts.length ? `<div class="chrome-fluidity-callouts">${parts.join("")}</div>` : "";
  }

  function renderCompare(baselineRoot, current) {
    const snap = baselineRoot;
    const base = snap?.fluidity ?? null;
    if (!base) {
      return `<p class="chrome-fluidity-muted">Baseline snapshot okunamadı.</p>`;
    }
  if (!current) {
      return `<p class="chrome-fluidity-muted">Şimdiki ölçüm yükleniyor… Performans sekmesini açın veya bekleyin.</p>`;
    }

    const scenarios = Array.isArray(snap.rubric_scenario_ids)
      ? snap.rubric_scenario_ids.join(", ")
      : "—";

    const metrics = [
      {
        label: "Hissedilen %",
        base: base.felt_fluidity_estimate_percent,
        now: current.felt_fluidity_estimate_percent,
        fmt: fmtPct,
        higher: true,
      },
      { label: "Birleşik Hz", base: base.fused_hz_estimate, now: current.fused_hz_estimate, fmt: fmtHz, higher: true },
      { label: "Canlı Hz", base: base.live_frame_hz_estimate, now: current.live_frame_hz_estimate, fmt: fmtHz, higher: true },
      { label: "Paint Hz", base: base.paint_tick_hz_estimate, now: current.paint_tick_hz_estimate, fmt: fmtHz, higher: true },
      {
        label: "Jank (60 sn)",
        base: base.scroll_jank_count_60s,
        now: current.scroll_jank_count_60s,
        fmt: (v) => String(v ?? "—"),
        higher: false,
      },
    ];

    const rows = metrics
      .map((m) => {
        const cell = deltaCell(m.base, m.now, m.higher);
        return `<tr>
          <th scope="row">${escapeHtml(m.label)}</th>
          <td class="chrome-fluidity-td-num">${escapeHtml(m.fmt(m.base))}</td>
          <td class="chrome-fluidity-td-num">${escapeHtml(m.fmt(m.now))}</td>
          <td class="chrome-fluidity-td-delta ${cell.cls}">${escapeHtml(cell.delta)}</td>
        </tr>`;
      })
      .join("");

    const feltDelta = Number(current.felt_fluidity_estimate_percent) - Number(base.felt_fluidity_estimate_percent);
    const summaryTone =
      feltDelta > 2 ? "better" : feltDelta < -2 ? "worse" : "neutral";
    const summaryText =
      feltDelta > 2
        ? "Baseline’a göre hissedilen skor yükseldi."
        : feltDelta < -2
          ? "Baseline’a göre hissedilen skor düştü — son scroll ölçümünü tekrarlayın."
          : "Baseline ile şimdiki ölçüm yakın.";

    return `
      <p class="chrome-fluidity-lead">
        Baseline: <strong>${escapeHtml(fmtTs(snap.ts_unix_ms))}</strong>
        · senaryolar: ${escapeHtml(scenarios)}
      </p>
      <p class="chrome-fluidity-compare-summary chrome-fluidity-compare-${summaryTone}">${escapeHtml(summaryText)}</p>
      <div class="chrome-fluidity-table-wrap">
        <table class="chrome-fluidity-compare-table">
          <thead>
            <tr>
              <th scope="col">Metrik</th>
              <th scope="col">Baseline</th>
              <th scope="col">Şimdi</th>
              <th scope="col">Δ</th>
            </tr>
          </thead>
          <tbody>${rows}</tbody>
        </table>
      </div>
      <p class="chrome-fluidity-muted">Baseline almak: terminal <code>shell_osr_fluidity_baseline_snapshot</code> veya program snapshot adımı.</p>`;
  }

  function refreshComparePanel() {
    if (activePane !== "baseline" || !lastBaseline || !richEl) return;
    richEl.innerHTML = renderCompare(lastBaseline, lastStatus);
  }

  function deriveShellMode(runtime) {
    if (!runtime) {
      return { label: "—", hint: "Sistem özeti sekmesinden yükleyin." };
    }
    if (runtime.cef_runtime_ready && runtime.osr_compositor_surface_live) {
      return {
        label: "CEF OSR canlı",
        hint: "Üretim hattı compositor + paylaşımlı bellek aktif.",
      };
    }
    if (runtime.cef_runtime_ready) {
      return {
        label: "CEF gömülü",
        hint: "Motor hazır; OSR yüzeyi henüz canlı değil.",
      };
    }
    return {
      label: "WebKit vitrin",
      hint: "Günlük sürüş vitrin modunda; CEF DMG ile tam motor.",
    };
  }

  function applySummary() {
    if (lastStatus) {
      const pct = lastStatus.felt_fluidity_estimate_percent;
      scoreEl.textContent = pct != null ? `${pct}` : "—";
      const tierKey = String(lastStatus.intel_felt_tier ?? "").toLowerCase();
      const tierLabel = TIER_LABEL[tierKey] ?? lastStatus.intel_felt_tier ?? "—";
      tierLine.textContent = `Katman: ${tierLabel} · ${lastStatus.arch ?? "—"} · ${lastStatus.matrix_profile ?? ""}`.trim();
      hzLine.textContent = `Birleşik Hz: ${fmtHz(lastStatus.fused_hz_estimate)} (canlı ${fmtHz(
        lastStatus.live_frame_hz_estimate,
      )} · paint ${fmtHz(lastStatus.paint_tick_hz_estimate)})`;
    }
    const mode = deriveShellMode(lastRuntime);
    modeLine.textContent = `Kurulum: ${mode.label}`;
    modeLine.title = mode.hint;

    const wave = lastRuntime?.shell_fix_wave ?? lastStatus?.shell_fix_wave ?? "";
    const ver = lastRuntime?.app_version ?? "";
    footerEl.textContent = [ver && `v${ver}`, wave].filter(Boolean).join(" · ");
  }

  function showRaw(text, visible) {
    lastRawText = text;
    if (outEl) outEl.textContent = text;
    rawWrap?.classList.toggle("hidden", !visible);
  }

  function showLoading() {
    if (richEl) {
      richEl.innerHTML = '<p class="chrome-fluidity-muted">Yükleniyor…</p>';
    }
    rawWrap?.classList.add("hidden");
  }

  function historyEntries(data) {
    if (!data || !Array.isArray(data.entries)) return [];
    return data.entries;
  }

  function sparkBars(values, maxVal, barClass) {
    if (!values.length) {
      return '<p class="chrome-fluidity-muted">Henüz export yok — Durum yenileyince trend dolacak.</p>';
    }
    const max = Math.max(maxVal, ...values.filter((v) => Number.isFinite(v)), 1);
    return `<div class="chrome-fluidity-spark ${barClass}" role="img" aria-hidden="true">${values
      .map((v) => {
        const n = Number(v);
        const pct = Number.isFinite(n) ? Math.min(100, Math.max(4, (n / max) * 100)) : 4;
        return `<span class="chrome-fluidity-spark-bar" style="--h:${pct}%"></span>`;
      })
      .join("")}</div>`;
  }

  function renderTrend(data) {
    const entries = historyEntries(data);
    if (!entries.length) {
      return "";
    }
    const felt = entries.map((e) => e.felt_fluidity_estimate_percent);
    const fused = entries.map((e) => e.fused_hz_estimate);
    const newest = entries[entries.length - 1];
  const oldest = entries[0];
    return `
      <section class="chrome-fluidity-trend" aria-label="Son export trendi">
        <h2 class="chrome-fluidity-section-title">Trend (son ${entries.length} export)</h2>
        <p class="chrome-fluidity-trend-meta">${fmtTs(oldest.ts_unix_ms)} → ${fmtTs(newest.ts_unix_ms)}</p>
        <div class="chrome-fluidity-trend-grid">
          <div class="chrome-fluidity-trend-block">
            <span class="chrome-fluidity-trend-label">Hissedilen %</span>
            ${sparkBars(felt, 100, "chrome-fluidity-spark-felt")}
          </div>
          <div class="chrome-fluidity-trend-block">
            <span class="chrome-fluidity-trend-label">Birleşik Hz</span>
            ${sparkBars(fused, 60, "chrome-fluidity-spark-hz")}
          </div>
        </div>
      </section>`;
  }

  function mountTrendInPanel() {
    const host = richEl?.querySelector("[data-fluidity-trend-host]");
    if (!host) return;
    host.innerHTML = renderTrend(lastHistory);
  }

  function postTrendFetch() {
    postRun("history");
  }

  function renderMeasureGuide() {
    return `
      <div class="chrome-fluidity-guide">
        <h2 class="chrome-fluidity-section-title">Saha ölçümü</h2>
        <ol class="chrome-fluidity-steps">
          <li>Developer Hub kapalıyken <strong>example.com</strong> sekmesinde 30 sn scroll yapın.</li>
          <li>Bu sayfada <strong>Yenile</strong> (Akıcılık export) veya sekmeyi tekrar açın.</li>
          <li>Terminal: <code>cpf3-fluidity-status-last.json</code> son export ile doğrulayın.</li>
        </ol>
      </div>`;
  }

  function renderPerformance(data, rawTail) {
    if (!data) {
      return `<p class="chrome-fluidity-muted">Performans verisi yok.</p>`;
    }
    lastStatus = data;
    applySummary();

  const chromeRef = Number(data.chrome_reference_hz) || 60;
    const rows = [
      ["Birleşik Hz", data.fused_hz_estimate, chromeRef],
      ["Canlı kare", data.live_frame_hz_estimate, chromeRef],
      ["Paint tick", data.paint_tick_hz_estimate, chromeRef],
      ["Compositor", data.compositor_present_hz_estimate, data.arm64_chrome_target_hz || 60],
    ];

    const hzCards = rows
      .map(([label, val, ref]) => {
        const v = Number(val);
        const ok = Number.isFinite(v) && v >= ref * 0.92;
        return `<div class="chrome-fluidity-metric">
          <span class="chrome-fluidity-metric-label">${label}</span>
          <span class="chrome-fluidity-metric-value">${fmtHz(val)}</span>
          <span class="chrome-fluidity-metric-ref">ref ${fmtHz(ref)} Hz</span>
          <span class="chrome-fluidity-metric-bar" style="--pct:${Math.min(100, (v / ref) * 100) || 0}%; --ok:${ok ? 1 : 0}"></span>
        </div>`;
      })
      .join("");

    const chips = [
      boolChip(data.scroll_jank_within_budget, "Jank bütçe OK", "Jank yüksek"),
      boolChip(data.production_coalesce_ready, "Coalesce hazır", "Coalesce eksik"),
      boolChip(
        data.arm64_chrome_hz_within_budget || data.intel_arm64_present_field_waiver,
        "Arm64 Hz OK",
        "Arm64 Hz düşük",
      ),
    ].join("");

    return `
      <div data-fluidity-trend-host class="chrome-fluidity-trend-host">${renderTrend(lastHistory)}</div>
      ${renderPerformanceCallouts(data)}
      <div class="chrome-fluidity-grid-metrics">${hzCards}</div>
      <p class="chrome-fluidity-chips" aria-label="Bütçe">${chips}</p>
      ${renderMeasureGuide()}
      ${rawTail ? `<p class="chrome-fluidity-muted chrome-fluidity-tail">${escapeHtml(rawTail)}</p>` : ""}
    `;
  }

  function renderSystem(data) {
    if (!data) {
      return `<p class="chrome-fluidity-muted">Sistem verisi yok.</p>`;
    }
    lastRuntime = data;
    applySummary();

    const mode = deriveShellMode(data);
    const cards = [
      {
        title: "Motor",
        lines: [
          `CEF runtime: ${data.cef_runtime_ready ? "hazır" : "yok"}`,
          `Sekmeler: ${data.tab_count ?? "—"} (aktif ${data.active_tab_id ?? "—"})`,
          data.last_renderer_nav_error
            ? `Son nav hatası: ${data.last_renderer_nav_error}`
            : "Son nav: sorunsuz",
        ],
      },
      {
        title: "Çizim yolu",
        lines: [
          mode.label,
          mode.hint,
          `Compositor: ${data.osr_compositor_surface_live ? "canlı" : "kapalı"} · HW present: ${
            data.osr_compositor_hw_present ? "evet" : "hayır"
          }`,
        ],
      },
      {
        title: "Sekme & input",
        lines: [
          `Committed tab: ${data.osr_renderer_committed_tab_id ?? "—"} · eşleşme: ${
            data.osr_active_matches_committed ? "evet" : "hayır"
          }`,
          `SHM aktif tab: ${data.osr_shm_matches_active_tab ? "evet" : "hayır"}`,
          `Son input: tab ${data.last_osr_input_tab_id ?? "—"} · ${
            data.last_osr_input_accepted ? "kabul" : "red"
          }`,
        ],
      },
    ];

    return `
      ${renderSystemCallouts(data)}
      <p class="chrome-fluidity-lead">${escapeHtml(mode.hint)}</p>
      <div class="chrome-fluidity-card-grid">
        ${cards
          .map(
            (c) => `
          <article class="chrome-fluidity-card">
            <h2 class="chrome-fluidity-card-title">${escapeHtml(c.title)}</h2>
            ${c.lines.map((l) => `<p class="chrome-fluidity-card-line">${escapeHtml(l)}</p>`).join("")}
          </article>`,
          )
          .join("")}
      </div>`;
  }

  function escapeHtml(s) {
    return String(s)
      .replaceAll("&", "&amp;")
      .replaceAll("<", "&lt;")
      .replaceAll(">", "&gt;")
      .replaceAll('"', "&quot;");
  }

  function splitJsonTail(text) {
    const json = parseLeadingJson(text);
    if (!json) return { json: null, tail: "" };
    const start = text.indexOf("{");
    let depth = 0;
    let end = start;
    for (let i = start; i < text.length; i += 1) {
      if (text[i] === "{") depth += 1;
      else if (text[i] === "}") {
        depth -= 1;
        if (depth === 0) {
          end = i + 1;
          break;
        }
      }
    }
    const tail = text.slice(end).trim();
    return { json, tail };
  }

  function renderPaneResult(paneId, text) {
    const kind = diagKind(text);
    const { json, tail } = splitJsonTail(text);

    if (paneId === "status" && kind.includes("osr_fluidity")) {
      richEl.innerHTML = renderPerformance(json, tail);
      showRaw(text, true);
      postTrendFetch();
      return;
    }
    if (paneId === "history" && kind.includes("fluidity_status_history")) {
      lastHistory = json;
      mountTrendInPanel();
      return;
    }
    if (paneId === "runtime" && kind.includes("runtime_diag")) {
      richEl.innerHTML = renderSystem(json);
      showRaw(text, true);
      return;
    }
    if (paneId === "baseline" && kind.includes("baseline")) {
      lastBaseline = json;
      if (!lastStatus) {
        postRun("status");
      }
      richEl.innerHTML = renderCompare(lastBaseline, lastStatus);
      showRaw(text, true);
      return;
    }

    richEl.innerHTML = `<pre class="chrome-fluidity-plain">${escapeHtml(text)}</pre>`;
    showRaw(text, false);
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
      btn.setAttribute("aria-selected", pane.id === DEFAULT_PANE ? "true" : "false");
      if (pane.id === DEFAULT_PANE) btn.classList.add("chrome-fluidity-tab-active");
      btn.textContent = pane.label;
      btn.addEventListener("click", () => {
        setActiveTab(pane.id);
        showLoading();
        postRun(pane.id);
      });
      tabsEl.appendChild(btn);
    }
  }

  function bootstrap(pane) {
    const start = pane || paneFromLocation() || DEFAULT_PANE;
    if (PANES.some((p) => p.id === start)) {
      setActiveTab(start);
      showLoading();
      postRun(start);
    }
    if (start !== "runtime" && !lastRuntime) {
      postRun("runtime");
    }
    if (start !== "status" && !lastStatus) {
      postRun("status");
    }
  }

  window.addEventListener("message", (ev) => {
    if (ev.data?.type === "lertivaint-fluidity-sync") {
      const pane = ev.data.pane;
      bootstrap(pane || null);
      return;
    }
    if (ev.data?.type === "lertivaint-fluidity-pane-result") {
      const requestId = ev.data.requestId;
      if (!requestId || !pendingRuns.has(requestId)) return;
      const paneId = pendingRuns.get(requestId);
      pendingRuns.delete(requestId);

      const text = typeof ev.data.text === "string" ? ev.data.text : "";

      if (paneId === "runtime" && diagKind(text).includes("runtime_diag")) {
        const json = parseLeadingJson(text);
        if (json) {
          lastRuntime = json;
          applySummary();
        }
        if (activePane !== "runtime") return;
      }
      if (paneId === "status" && diagKind(text).includes("osr_fluidity")) {
        const json = parseLeadingJson(text);
        if (json) {
          lastStatus = json;
          applySummary();
          refreshComparePanel();
          postTrendFetch();
        }
        if (activePane !== "status") return;
      }
      if (paneId === "history" && diagKind(text).includes("fluidity_status_history")) {
        lastHistory = parseLeadingJson(text);
        mountTrendInPanel();
        return;
      }
      if (paneId === "baseline" && diagKind(text).includes("baseline")) {
        const json = parseLeadingJson(text);
        if (json) {
          lastBaseline = json;
        }
        if (activePane !== "baseline") return;
      }

      if (paneId !== activePane) return;
      renderPaneResult(paneId, text);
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
  applySummary();
  window.parent?.postMessage?.({ type: "lertivaint-fluidity-ready" }, "*");
  bootstrap(null);
})();