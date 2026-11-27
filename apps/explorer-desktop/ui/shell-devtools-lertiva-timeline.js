/** CPF-8 DT-10 — Lertiva-only DevTools timeline (OSR / IPC / sandbox). */

export const CPF8_DT10_LERTIVA_ONLY_OVERLAYS_CONTRACT =
  "cpf8-dt10-lertiva-only-overlays-v1";

function renderLanes(listEl, lanes) {
  if (!listEl) return;
  listEl.replaceChildren();
  for (const lane of lanes ?? []) {
    const li = document.createElement("li");
    li.className = "devtools-lertiva-timeline-row";
    li.dataset.lane = lane.id;
    const badge = document.createElement("span");
    badge.className = "devtools-lertiva-timeline-badge";
    badge.textContent = lane.label;
    const value = document.createElement("span");
    value.className = "devtools-lertiva-timeline-value";
    value.textContent = lane.value;
    li.append(badge, value);
    listEl.append(li);
  }
}

export function initDevToolsLertivaTimeline({ invoke, translate, showNavError }) {
  const panel = document.getElementById("devtools-lertiva-timeline");
  const list = document.getElementById("devtools-lertiva-timeline-rows");
  const toggle = document.getElementById("devtools-lertiva-timeline-toggle");
  if (!panel || !list || !toggle || panel.dataset.cpf8Dt10Boot === "1") {
    return { refresh: async () => {}, setOpen: () => {} };
  }
  panel.dataset.cpf8Dt10Boot = "1";
  document.documentElement.dataset.cpf8Dt10LertivaTimeline =
    CPF8_DT10_LERTIVA_ONLY_OVERLAYS_CONTRACT;

  const setOpen = (open) => {
    panel.classList.toggle("hidden", !open);
    toggle.setAttribute("aria-pressed", open ? "true" : "false");
    document.documentElement.dataset.cpf8DevToolsLertivaTimelineOpen = open ? "1" : "0";
  };

  const refresh = async () => {
    if (panel.classList.contains("hidden")) return;
    try {
      const snap = await invoke("shell_devtools_lertiva_timeline_snapshot");
      renderLanes(list, snap.lanes);
      const meta = document.getElementById("devtools-lertiva-timeline-meta");
      if (meta) {
        meta.textContent = translate("devtools-lertiva-timeline-meta", {
          count: snap.lertiva_only_lane_count ?? snap.lanes?.length ?? 0,
        });
      }
    } catch (err) {
      showNavError?.(String(err));
    }
  };

  toggle.addEventListener("click", () => {
    const open = panel.classList.contains("hidden");
    setOpen(open);
    if (open) void refresh();
  });

  window.__lertivaToggleDevToolsLertivaTimeline = () => {
    const open = panel.classList.contains("hidden");
    setOpen(open);
    if (open) void refresh();
    return open;
  };
  window.__lertivaRefreshDevToolsLertivaTimeline = refresh;

  return { refresh, setOpen };
}