(function () {
  const DEFAULT_PANE = "status";

  /** P5 — günlük sürücü: yalnızca performans + sistem özeti. */
  const CONSUMER_PANE_IDS = new Set(["status", "runtime"]);

  const PANE_DEFS = [
    { id: "status", labelKey: "chrome-fluidity-tab-status" },
    { id: "runtime", labelKey: "chrome-fluidity-tab-runtime" },
    { id: "baseline", labelKey: "chrome-fluidity-tab-baseline" },
    { id: "engine", labelKey: "chrome-fluidity-tab-engine" },
    { id: "devtools", labelKey: "chrome-fluidity-tab-devtools" },
    { id: "cursor", labelKey: "chrome-fluidity-tab-cursor" },
    { id: "agent", labelKey: "chrome-fluidity-tab-agent" },
    { id: "copy", labelKey: "chrome-fluidity-tab-copy" },
    { id: "page-devtools", labelKey: "chrome-fluidity-tab-page-devtools" },
    { id: "shell-inspector", labelKey: "chrome-fluidity-tab-shell-inspector" },
  ];

  let pageLabels = {};
  let lastStatusTail = "";

  const tabsEl = document.getElementById("chrome-fluidity-tabs");
  const richEl = document.getElementById("chrome-fluidity-rich");
  const outEl = document.getElementById("chrome-fluidity-output");
  const rawWrap = document.getElementById("chrome-fluidity-raw-wrap");
  const scoreEl = document.getElementById("chrome-fluidity-score-value");
  const tierLine = document.getElementById("chrome-fluidity-tier-line");
  const hzLine = document.getElementById("chrome-fluidity-hz-line");
  const modeLine = document.getElementById("chrome-fluidity-mode-line");
  const footerEl = document.getElementById("chrome-fluidity-footer");
  const consumerHintEl = document.getElementById("chrome-fluidity-consumer-hint");
  const operatorBadgeEl = document.getElementById("chrome-fluidity-operator-badge");

  let activePane = DEFAULT_PANE;
  let pendingRuns = new Map();
  let runSeq = 0;
  let lastStatus = null;
  let lastRuntime = null;
  let lastBaseline = null;
  let lastHistory = null;
  let lastRawText = "";
  let lastAgentReport = null;
  let agentTemplate = "cursor";

  function L(id, vars = {}) {
    let msg = pageLabels[id] ?? id;
    for (const [k, v] of Object.entries(vars)) {
      msg = msg.replace(new RegExp(`\\{\\s*\\$${k}\\s*\\}`, "g"), String(v));
    }
    return msg;
  }

  function applyEmbeddedChromeTheme(theme) {
    const root = document.documentElement;
    if (theme === "dark" || theme === "light") {
      root.dataset.shellChromeTheme = theme;
    } else {
      delete root.dataset.shellChromeTheme;
    }
  }

  function mergeLabels(next) {
    if (next && typeof next === "object") {
      pageLabels = { ...pageLabels, ...next };
    }
  }

  function isOperatorSurface() {
    return document.documentElement.dataset.fluidityOperatorSurface === "1";
  }

  function applySurfaceMode(operator) {
    document.documentElement.dataset.fluidityOperatorSurface = operator ? "1" : "0";
    consumerHintEl?.classList.toggle("hidden", Boolean(operator));
    operatorBadgeEl?.classList.toggle("hidden", !operator);
    if (consumerHintEl && !operator) {
      consumerHintEl.textContent = L("chrome-fluidity-consumer-hint");
    }
    if (operatorBadgeEl && operator) {
      operatorBadgeEl.textContent = L("chrome-fluidity-operator-badge");
    }
  }

  function visiblePaneDefs() {
    return isOperatorSurface()
      ? PANE_DEFS
      : PANE_DEFS.filter((p) => CONSUMER_PANE_IDS.has(p.id));
  }

  function ensureConsumerPane() {
    if (isOperatorSurface()) return;
    if (!CONSUMER_PANE_IDS.has(activePane)) {
      setActiveTab(DEFAULT_PANE);
      if (richEl && lastStatus) {
        richEl.innerHTML = renderPerformance(lastStatus, "");
      } else {
        showLoading();
      }
    }
  }

  function tierLabelForKey(key) {
    const k = String(key ?? "").toLowerCase();
    if (k === "contract") return L("chrome-fluidity-tier-contract");
    if (k === "mid") return L("chrome-fluidity-tier-mid");
    if (k === "aspirational") return L("chrome-fluidity-tier-aspirational");
    return key || "—";
  }

  function applyStaticDomLabels() {
    const summary = document.getElementById("chrome-fluidity-summary");
    if (summary) summary.setAttribute("aria-label", L("chrome-fluidity-summary-aria"));
    const tabs = document.getElementById("chrome-fluidity-tabs");
    if (tabs) tabs.setAttribute("aria-label", L("chrome-fluidity-tabs-aria"));
    const caption = document.querySelector(".chrome-fluidity-score-caption");
    if (caption) caption.textContent = L("chrome-fluidity-score-caption");
    const rawSummary = document.querySelector("#chrome-fluidity-raw-wrap summary");
    if (rawSummary) rawSummary.textContent = L("chrome-fluidity-raw-json");
    const footer = document.getElementById("chrome-fluidity-footer");
    if (footer) footer.setAttribute("aria-label", L("chrome-fluidity-footer-aria"));
    document.title = L("chrome-fluidity-page-title");
  }

  function syncTabButtonLabels() {
    tabsEl?.querySelectorAll("[data-fluidity-pane-tab]").forEach((btn) => {
      const paneId = btn.getAttribute("data-fluidity-pane-tab");
      const def = visiblePaneDefs().find((p) => p.id === paneId);
      if (def) btn.textContent = L(def.labelKey);
    });
  }

  function rebuildTabs() {
    if (!tabsEl) return;
    tabsEl.replaceChildren();
    buildTabs();
  }

  function refreshLocalizedViews() {
    applyStaticDomLabels();
    syncTabButtonLabels();
    applySummary();
    if (!richEl) return;
    if (activePane === "baseline" && lastBaseline) {
      richEl.innerHTML = renderCompare(lastBaseline, lastStatus);
    } else if (activePane === "runtime" && lastRuntime) {
      richEl.innerHTML = renderSystem(lastRuntime);
    } else if (activePane === "status" && lastStatus) {
      richEl.innerHTML = renderPerformance(lastStatus, lastStatusTail);
    }
  }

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
      const loc = document.documentElement.lang === "en" ? "en-US" : "tr-TR";
      return new Date(n).toLocaleString(loc, {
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
          L("chrome-fluidity-callout-vitrin-title"),
          L("chrome-fluidity-callout-vitrin-body"),
        ),
      );
    } else if (!data.osr_compositor_surface_live) {
      parts.push(
        renderCallout(
          "info",
          L("chrome-fluidity-callout-compositor-title"),
          L("chrome-fluidity-callout-compositor-body"),
        ),
      );
    }
    if (data.osr_shm_matches_active_tab === false && data.cef_runtime_ready) {
      parts.push(
        renderCallout(
          "warn",
          L("chrome-fluidity-callout-shm-title"),
          L("chrome-fluidity-callout-shm-body"),
        ),
      );
    }
    if (data.osr_active_matches_committed === false) {
      parts.push(
        renderCallout(
          "warn",
          L("chrome-fluidity-callout-tab-title"),
          L("chrome-fluidity-callout-tab-body"),
        ),
      );
    }
    if (data.last_renderer_nav_error) {
      parts.push(
        renderCallout(
          "warn",
          L("chrome-fluidity-callout-nav-title"),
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
          L("chrome-fluidity-callout-waiver-title"),
          L("chrome-fluidity-callout-waiver-body"),
        ),
      );
    }
    if (data.scroll_jank_within_budget === false) {
      parts.push(
        renderCallout(
          "warn",
          L("chrome-fluidity-callout-jank-title"),
          L("chrome-fluidity-callout-jank-body", {
            count: data.scroll_jank_count_60s ?? "?",
            max: data.intel_scroll_jank_max ?? 24,
            coalesce: data.wheel_coalesce_ms ?? 16,
          }),
        ),
      );
    }
    const fused = Number(data.fused_hz_estimate);
    const live = Number(data.live_frame_sample_count);
    const intelMin = Number(data.intel_min_hz) || 12;
    if (
      isOperatorSurface() &&
      (live < 2 || !Number.isFinite(fused) || fused < intelMin)
    ) {
      parts.push(
        renderCallout(
          "warn",
          L("chrome-fluidity-callout-measure-title"),
          L("chrome-fluidity-callout-measure-body"),
        ),
      );
    }
    return parts.length ? `<div class="chrome-fluidity-callouts">${parts.join("")}</div>` : "";
  }

  function renderCompare(baselineRoot, current) {
    const snap = baselineRoot;
    const base = snap?.fluidity ?? null;
    if (!base) {
      return `<p class="chrome-fluidity-muted">${escapeHtml(L("chrome-fluidity-baseline-missing"))}</p>`;
    }
    if (!current) {
      return `<p class="chrome-fluidity-muted">${escapeHtml(L("chrome-fluidity-baseline-wait"))}</p>`;
    }

    const scenarios = Array.isArray(snap.rubric_scenario_ids)
      ? snap.rubric_scenario_ids.join(", ")
      : "—";

    const metrics = [
      {
        label: L("chrome-fluidity-compare-felt"),
        base: base.felt_fluidity_estimate_percent,
        now: current.felt_fluidity_estimate_percent,
        fmt: fmtPct,
        higher: true,
      },
      {
        label: L("chrome-fluidity-metric-fused"),
        base: base.fused_hz_estimate,
        now: current.fused_hz_estimate,
        fmt: fmtHz,
        higher: true,
      },
      {
        label: L("chrome-fluidity-metric-live"),
        base: base.live_frame_hz_estimate,
        now: current.live_frame_hz_estimate,
        fmt: fmtHz,
        higher: true,
      },
      {
        label: L("chrome-fluidity-metric-paint"),
        base: base.paint_tick_hz_estimate,
        now: current.paint_tick_hz_estimate,
        fmt: fmtHz,
        higher: true,
      },
      {
        label: L("chrome-fluidity-compare-jank"),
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
        ? L("chrome-fluidity-compare-summary-up")
        : feltDelta < -2
          ? L("chrome-fluidity-compare-summary-down")
          : L("chrome-fluidity-compare-summary-neutral");

    return `
      <p class="chrome-fluidity-lead">
        ${escapeHtml(
          L("chrome-fluidity-compare-lead", {
            ts: fmtTs(snap.ts_unix_ms),
            scenarios,
          }),
        )}
      </p>
      <p class="chrome-fluidity-compare-summary chrome-fluidity-compare-${summaryTone}">${escapeHtml(summaryText)}</p>
      <div class="chrome-fluidity-table-wrap">
        <table class="chrome-fluidity-compare-table">
          <thead>
            <tr>
              <th scope="col">${escapeHtml(L("chrome-fluidity-compare-col-metric"))}</th>
              <th scope="col">${escapeHtml(L("chrome-fluidity-compare-col-baseline"))}</th>
              <th scope="col">${escapeHtml(L("chrome-fluidity-compare-col-now"))}</th>
              <th scope="col">${escapeHtml(L("chrome-fluidity-compare-col-delta"))}</th>
            </tr>
          </thead>
          <tbody>${rows}</tbody>
        </table>
      </div>
      <p class="chrome-fluidity-muted">${escapeHtml(L("chrome-fluidity-compare-hint"))}</p>`;
  }

  function refreshComparePanel() {
    if (activePane !== "baseline" || !lastBaseline || !richEl) return;
    richEl.innerHTML = renderCompare(lastBaseline, lastStatus);
  }

  function deriveShellMode(runtime) {
    if (!runtime) {
      return { label: "—", hint: L("chrome-fluidity-mode-load-hint") };
    }
    if (runtime.cef_runtime_ready && runtime.osr_compositor_surface_live) {
      return {
        label: L("chrome-fluidity-mode-cef-osr"),
        hint: L("chrome-fluidity-mode-cef-osr-hint"),
      };
    }
    if (runtime.cef_runtime_ready) {
      return {
        label: L("chrome-fluidity-mode-cef-embed"),
        hint: L("chrome-fluidity-mode-cef-embed-hint"),
      };
    }
    return {
      label: L("chrome-fluidity-mode-vitrin"),
      hint: L("chrome-fluidity-mode-vitrin-hint"),
    };
  }

  function applySummary() {
    if (lastStatus) {
      const pct = lastStatus.felt_fluidity_estimate_percent;
      scoreEl.textContent = pct != null ? `${pct}` : "—";
      const tierKey = String(lastStatus.intel_felt_tier ?? "").toLowerCase();
      const tierLabel = tierLabelForKey(tierKey) || lastStatus.intel_felt_tier || "—";
      tierLine.textContent = L("chrome-fluidity-summary-tier", {
        tier: tierLabel,
        arch: lastStatus.arch ?? "—",
        profile: lastStatus.matrix_profile ?? "",
      }).trim();
      hzLine.textContent = L("chrome-fluidity-summary-hz", {
        fused: fmtHz(lastStatus.fused_hz_estimate),
        live: fmtHz(lastStatus.live_frame_hz_estimate),
        paint: fmtHz(lastStatus.paint_tick_hz_estimate),
      });
    }
    const mode = deriveShellMode(lastRuntime);
    modeLine.textContent = L("chrome-fluidity-summary-setup", { label: mode.label });
    modeLine.title = mode.hint;

    const wave = lastRuntime?.shell_fix_wave ?? lastStatus?.shell_fix_wave ?? "";
    const ver = lastRuntime?.app_version ?? "";
    footerEl.textContent = [ver && `v${ver}`, wave].filter(Boolean).join(" · ");
  }

  function showRaw(text, visible) {
    lastRawText = text;
    if (outEl) outEl.textContent = text;
    const show = Boolean(visible) && isOperatorSurface();
    rawWrap?.classList.toggle("hidden", !show);
  }

  function showLoading() {
    if (richEl) {
      richEl.innerHTML = `<p class="chrome-fluidity-muted">${escapeHtml(L("chrome-fluidity-loading"))}</p>`;
    }
    rawWrap?.classList.add("hidden");
  }

  function historyEntries(data) {
    if (!data || !Array.isArray(data.entries)) return [];
    return data.entries;
  }

  function sparkBars(values, maxVal, barClass) {
    if (!values.length) {
      return `<p class="chrome-fluidity-muted">${escapeHtml(L("chrome-fluidity-trend-empty"))}</p>`;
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
      <section class="chrome-fluidity-trend" aria-label="${escapeHtml(L("chrome-fluidity-trend-aria"))}">
        <h2 class="chrome-fluidity-section-title">${escapeHtml(L("chrome-fluidity-trend-title", { count: entries.length }))}</h2>
        <p class="chrome-fluidity-trend-meta">${fmtTs(oldest.ts_unix_ms)} → ${fmtTs(newest.ts_unix_ms)}</p>
        <div class="chrome-fluidity-trend-grid">
          <div class="chrome-fluidity-trend-block">
            <span class="chrome-fluidity-trend-label">${escapeHtml(L("chrome-fluidity-trend-felt"))}</span>
            ${sparkBars(felt, 100, "chrome-fluidity-spark-felt")}
          </div>
          <div class="chrome-fluidity-trend-block">
            <span class="chrome-fluidity-trend-label">${escapeHtml(L("chrome-fluidity-trend-hz"))}</span>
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

  const AGENT_TEMPLATE_IDS = ["cursor", "markdown", "github_issue", "json"];

  function agentTemplateLabel(id) {
    const key = `chrome-fluidity-agent-tpl-${id.replace(/_/g, "-")}`;
    return L(key);
  }

  function renderAgentReport(data, tail) {
    if (!data || typeof data !== "object") {
      return `<p class="chrome-fluidity-muted">${escapeHtml(L("chrome-fluidity-agent-empty"))}</p>`;
    }
    const channels = Array.isArray(data.cursor_channels) ? data.cursor_channels : [];
    const verifies = Array.isArray(data.verify_commands) ? data.verify_commands : [];
    const exports = Array.isArray(data.support_export_filenames) ? data.support_export_filenames : [];
    const body = String(data.body ?? "");
    const preview = body.length > 6000 ? `${body.slice(0, 6000)}\n\n…` : body;
    const tplButtons = AGENT_TEMPLATE_IDS.map((tid) => {
      const active = tid === agentTemplate ? " chrome-fluidity-agent-tpl-active" : "";
      return `<button type="button" class="chrome-fluidity-agent-tpl${active}" data-agent-template="${escapeHtml(tid)}">${escapeHtml(agentTemplateLabel(tid))}</button>`;
    }).join("");
    return `
      <section class="chrome-fluidity-agent" aria-label="${escapeHtml(L("chrome-fluidity-agent-aria"))}">
        <p class="chrome-fluidity-lead">${escapeHtml(L("chrome-fluidity-agent-lead"))}</p>
        <dl class="chrome-fluidity-agent-meta">
          <div><dt>${escapeHtml(L("chrome-fluidity-agent-meta-felt"))}</dt><dd>${fmtPct(data.fluidity_felt_percent)}%</dd></div>
          <div><dt>${escapeHtml(L("chrome-fluidity-agent-meta-gaps"))}</dt><dd>${escapeHtml(String(data.parity_gap_count ?? "—"))}</dd></div>
          <div><dt>${escapeHtml(L("chrome-fluidity-agent-meta-wave"))}</dt><dd>${escapeHtml(String(data.shell_fix_wave ?? "—"))}</dd></div>
          <div><dt>${escapeHtml(L("chrome-fluidity-agent-meta-template"))}</dt><dd>${escapeHtml(String(data.template_id ?? agentTemplate))}</dd></div>
        </dl>
        <div class="chrome-fluidity-agent-tpl-row" role="group" aria-label="${escapeHtml(L("chrome-fluidity-agent-tpl-aria"))}">
          ${tplButtons}
        </div>
        <div class="chrome-fluidity-agent-cols">
          <article class="chrome-fluidity-agent-card">
            <h2 class="chrome-fluidity-section-title">${escapeHtml(L("chrome-fluidity-agent-channels-title"))}</h2>
            <ul class="chrome-fluidity-agent-list">${channels.map((c) => `<li>${escapeHtml(c)}</li>`).join("")}</ul>
          </article>
          <article class="chrome-fluidity-agent-card">
            <h2 class="chrome-fluidity-section-title">${escapeHtml(L("chrome-fluidity-agent-verify-title"))}</h2>
            <ul class="chrome-fluidity-agent-list chrome-fluidity-agent-mono">${verifies.slice(0, 8).map((c) => `<li><code>${escapeHtml(c)}</code></li>`).join("")}</ul>
          </article>
        </div>
        <details class="chrome-fluidity-agent-exports">
          <summary>${escapeHtml(L("chrome-fluidity-agent-exports-title"))}</summary>
          <ul class="chrome-fluidity-agent-list">${exports.map((f) => `<li><code>${escapeHtml(f)}</code></li>`).join("")}</ul>
        </details>
        <div class="chrome-fluidity-agent-actions">
          <button type="button" class="chrome-fluidity-agent-btn" data-agent-action="copy">${escapeHtml(L("chrome-fluidity-agent-copy"))}</button>
          <button type="button" class="chrome-fluidity-agent-btn chrome-fluidity-agent-btn-secondary" data-agent-action="refresh">${escapeHtml(L("chrome-fluidity-agent-refresh"))}</button>
        </div>
        <pre class="chrome-fluidity-agent-body" data-agent-body="1">${escapeHtml(preview)}</pre>
        ${
          tail
            ? `<p class="chrome-fluidity-muted chrome-fluidity-tail">${escapeHtml(tail)}</p>`
            : ""
        }
      </section>`;
  }

  function wireAgentPanelActions() {
    if (!richEl) return;
    richEl.querySelectorAll("[data-agent-template]").forEach((btn) => {
      btn.addEventListener("click", () => {
        const tid = btn.getAttribute("data-agent-template");
        if (!tid || tid === agentTemplate) return;
        agentTemplate = tid;
        showLoading();
        postRun("agent");
      });
    });
    richEl.querySelector("[data-agent-action='copy']")?.addEventListener("click", async () => {
      const text = lastAgentReport?.body ?? richEl.querySelector("[data-agent-body]")?.textContent ?? "";
      if (!text) return;
      try {
        await navigator.clipboard?.writeText?.(text);
      } catch {
        /* ignore */
      }
    });
    richEl.querySelector("[data-agent-action='refresh']")?.addEventListener("click", () => {
      showLoading();
      postRun("agent");
    });
  }

  function renderMeasureGuide() {
    if (!isOperatorSurface()) {
      return "";
    }
    return `
      <div class="chrome-fluidity-guide">
        <h2 class="chrome-fluidity-section-title">${escapeHtml(L("chrome-fluidity-guide-title"))}</h2>
        <ol class="chrome-fluidity-steps">
          <li>${escapeHtml(L("chrome-fluidity-guide-step-1"))}</li>
          <li>${escapeHtml(L("chrome-fluidity-guide-step-2"))}</li>
          <li>${escapeHtml(L("chrome-fluidity-guide-step-3"))}</li>
          <li>${escapeHtml(L("chrome-fluidity-guide-step-4"))}</li>
        </ol>
      </div>`;
  }

  function renderPerformance(data, rawTail) {
    if (!data) {
      return `<p class="chrome-fluidity-muted">${escapeHtml(L("chrome-fluidity-perf-empty"))}</p>`;
    }
    lastStatus = data;
    applySummary();

  const chromeRef = Number(data.chrome_reference_hz) || 60;
    const rows = [
      [L("chrome-fluidity-metric-fused"), data.fused_hz_estimate, chromeRef],
      [L("chrome-fluidity-metric-live"), data.live_frame_hz_estimate, chromeRef],
      [L("chrome-fluidity-metric-paint"), data.paint_tick_hz_estimate, chromeRef],
      [L("chrome-fluidity-metric-compositor"), data.compositor_present_hz_estimate, data.arm64_chrome_target_hz || 60],
    ];

    const hzCards = rows
      .map(([label, val, ref]) => {
        const v = Number(val);
        const ok = Number.isFinite(v) && v >= ref * 0.92;
        return `<div class="chrome-fluidity-metric">
          <span class="chrome-fluidity-metric-label">${label}</span>
          <span class="chrome-fluidity-metric-value">${fmtHz(val)}</span>
          <span class="chrome-fluidity-metric-ref">${escapeHtml(L("chrome-fluidity-metric-ref", { hz: fmtHz(ref) }))}</span>
          <span class="chrome-fluidity-metric-bar" style="--pct:${Math.min(100, (v / ref) * 100) || 0}%; --ok:${ok ? 1 : 0}"></span>
        </div>`;
      })
      .join("");

    const chips = [
      boolChip(
        data.scroll_jank_within_budget,
        L("chrome-fluidity-chip-jank-ok"),
        L("chrome-fluidity-chip-jank-high"),
      ),
      boolChip(
        data.production_coalesce_ready,
        L("chrome-fluidity-chip-coalesce-ok"),
        L("chrome-fluidity-chip-coalesce-miss"),
      ),
      boolChip(
        data.arm64_chrome_hz_within_budget || data.intel_arm64_present_field_waiver,
        L("chrome-fluidity-chip-arm64-ok"),
        L("chrome-fluidity-chip-arm64-low"),
      ),
    ].join("");

    return `
      <div data-fluidity-trend-host class="chrome-fluidity-trend-host">${renderTrend(lastHistory)}</div>
      ${renderPerformanceCallouts(data)}
      <div class="chrome-fluidity-grid-metrics">${hzCards}</div>
      <p class="chrome-fluidity-chips" aria-label="${escapeHtml(L("chrome-fluidity-budget-aria"))}">${chips}</p>
      ${renderMeasureGuide()}
      ${
        isOperatorSurface() && rawTail
          ? `<p class="chrome-fluidity-muted chrome-fluidity-tail">${escapeHtml(rawTail)}</p>`
          : ""
      }
    `;
  }

  function renderSystem(data) {
    if (!data) {
      return `<p class="chrome-fluidity-muted">${escapeHtml(L("chrome-fluidity-system-empty"))}</p>`;
    }
    lastRuntime = data;
    applySummary();

    const mode = deriveShellMode(data);
    const yes = L("chrome-fluidity-word-yes");
    const no = L("chrome-fluidity-word-no");
    const cards = [
      {
        title: L("chrome-fluidity-card-motor"),
        lines: [
          L("chrome-fluidity-sys-cef", {
            state: data.cef_runtime_ready
              ? L("chrome-fluidity-sys-cef-ready")
              : L("chrome-fluidity-sys-cef-missing"),
          }),
          L("chrome-fluidity-sys-tabs", {
            count: data.tab_count ?? "—",
            active: data.active_tab_id ?? "—",
          }),
          data.last_renderer_nav_error
            ? L("chrome-fluidity-sys-nav-err", { err: data.last_renderer_nav_error })
            : L("chrome-fluidity-sys-nav-ok"),
        ],
      },
      {
        title: L("chrome-fluidity-card-paint"),
        lines: [
          mode.label,
          mode.hint,
          L("chrome-fluidity-sys-compositor", {
            live: data.osr_compositor_surface_live
              ? L("chrome-fluidity-sys-compositor-live")
              : L("chrome-fluidity-sys-compositor-off"),
            hw: data.osr_compositor_hw_present ? yes : no,
          }),
        ],
      },
      {
        title: L("chrome-fluidity-card-tab"),
        lines: [
          L("chrome-fluidity-sys-committed", {
            id: data.osr_renderer_committed_tab_id ?? "—",
            match: data.osr_active_matches_committed ? yes : no,
          }),
          L("chrome-fluidity-sys-shm", {
            match: data.osr_shm_matches_active_tab ? yes : no,
          }),
          L("chrome-fluidity-sys-input", {
            tab: data.last_osr_input_tab_id ?? "—",
            accept: data.last_osr_input_accepted
              ? L("chrome-fluidity-word-accept")
              : L("chrome-fluidity-word-reject"),
          }),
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
      lastStatusTail = tail;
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
    if (paneId === "agent" && kind.includes("shell_operator_agent_report")) {
      lastAgentReport = json;
      if (json?.template_id) {
        agentTemplate = String(json.template_id);
      }
      richEl.innerHTML = renderAgentReport(json, tail);
      wireAgentPanelActions();
      showRaw(text, true);
      return;
    }

    richEl.innerHTML = `<pre class="chrome-fluidity-plain">${escapeHtml(text)}</pre>`;
    showRaw(text, false);
  }

  function postRun(paneId) {
    const requestId = `fluidity-${++runSeq}`;
    pendingRuns.set(requestId, paneId);
    const payload = { type: "lertivaint-fluidity-run-pane", paneId, requestId };
    if (paneId === "agent") {
      payload.template = agentTemplate;
    }
    window.parent?.postMessage?.(payload, "*");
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
    for (const pane of visiblePaneDefs()) {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.className = "chrome-fluidity-tab";
      btn.setAttribute("role", "tab");
      btn.setAttribute("data-fluidity-pane-tab", pane.id);
      btn.setAttribute("aria-selected", pane.id === DEFAULT_PANE ? "true" : "false");
      if (pane.id === DEFAULT_PANE) btn.classList.add("chrome-fluidity-tab-active");
      btn.textContent = L(pane.labelKey);
      btn.addEventListener("click", () => {
        setActiveTab(pane.id);
        showLoading();
        postRun(pane.id);
      });
      tabsEl.appendChild(btn);
    }
  }

  function bootstrap(pane) {
    let start = pane || paneFromLocation() || DEFAULT_PANE;
    if (!isOperatorSurface() && !CONSUMER_PANE_IDS.has(start)) {
      start = DEFAULT_PANE;
    }
    if (visiblePaneDefs().some((p) => p.id === start)) {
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
      mergeLabels(ev.data.labels);
      if (ev.data.locale) {
        document.documentElement.lang = ev.data.locale === "en" ? "en" : "tr";
      }
      applyEmbeddedChromeTheme(ev.data.theme);
      applySurfaceMode(Boolean(ev.data.operator));
      rebuildTabs();
      ensureConsumerPane();
      refreshLocalizedViews();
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

  applySurfaceMode(false);
  buildTabs();
  applyStaticDomLabels();
  applySummary();
  window.parent?.postMessage?.({ type: "lertivaint-fluidity-ready" }, "*");
  bootstrap(null);
})();