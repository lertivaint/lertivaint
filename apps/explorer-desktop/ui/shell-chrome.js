import { t } from "./i18n.js";

let tabsEl;
let navErrorEl;

export function initShellChrome({
  tabs,
  navError,
  onActivate,
  onClose,
  onRefresh,
  onBack,
  onForward,
}) {
  tabsEl = tabs;
  navErrorEl = navError;

  window.__lertivaShellActivateTab = onActivate;
  window.__lertivaShellCloseTab = onClose;

  const refreshBtn = document.getElementById("refresh-tab");
  refreshBtn?.addEventListener("click", () => onRefresh());

  const backBtn = document.getElementById("nav-back");
  const forwardBtn = document.getElementById("nav-forward");
  backBtn?.addEventListener("click", () => onBack?.());
  forwardBtn?.addEventListener("click", () => onForward?.());

  document.addEventListener("keydown", (ev) => {
    if (ev.defaultPrevented) return;
    const mod = ev.ctrlKey || ev.metaKey;
    if (mod && ev.key === "ArrowLeft") {
      ev.preventDefault();
      onBack?.();
    } else if (mod && ev.key === "ArrowRight") {
      ev.preventDefault();
      onForward?.();
    } else if (mod && ev.key.toLowerCase() === "l") {
      ev.preventDefault();
      const omnibox = document.getElementById("omnibox");
      omnibox?.focus();
      omnibox?.select();
    } else if (mod && ev.key.toLowerCase() === "r") {
      ev.preventDefault();
      onRefresh();
    } else if (mod && ev.key.toLowerCase() === "w") {
      ev.preventDefault();
      const active = tabsEl?.querySelector(".tab.active[data-tab-id]");
      const id = active?.dataset?.tabId;
      if (id) onClose(Number(id));
    }
  });
}

export function updateHistoryButtons(shell) {
  const backBtn = document.getElementById("nav-back");
  const forwardBtn = document.getElementById("nav-forward");
  if (backBtn) {
    backBtn.disabled = !shell?.can_go_back;
  }
  if (forwardBtn) {
    forwardBtn.disabled = !shell?.can_go_forward;
  }
}

function buildBookmarkChip(bm, index) {
  const wrap = document.createElement("div");
  wrap.className = "bookmark-chip-wrap";

  const btn = document.createElement("button");
  btn.type = "button";
  btn.className = "bookmark-chip";
  btn.title = bm.url;
  btn.textContent = bm.title || bm.url;
  btn.addEventListener("click", (ev) => {
    if (ev.shiftKey) {
      ev.preventDefault();
      window.__lertivaShellRenameBookmark?.(index, bm.title || bm.url);
      return;
    }
    window.__lertivaShellOpenBookmark?.(index);
  });

  const close = document.createElement("button");
  close.type = "button";
  close.className = "bookmark-chip-close";
  close.setAttribute(
    "aria-label",
    t("bookmark-remove-label", { title: bm.title || bm.url }),
  );
  close.textContent = "×";
  close.addEventListener("click", (ev) => {
    ev.stopPropagation();
    window.__lertivaShellRemoveBookmark?.(index);
  });

  wrap.append(btn, close);
  return wrap;
}

export function renderBookmarkBar(shell) {
  const bar = document.getElementById("bookmark-bar");
  if (!bar) return;
  bar.replaceChildren();
  const items = shell?.bookmarks ?? [];
  for (let i = 0; i < items.length; i += 1) {
    bar.appendChild(buildBookmarkChip(items[i], i));
  }
}

export function renderShellChrome(shell) {
  if (!tabsEl || !shell?.tabs) return;

  updateHistoryButtons(shell);
  renderBookmarkBar(shell);

  tabsEl.replaceChildren();

  for (const tab of shell.tabs) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = `tab${tab.is_active ? " active" : ""}`;
    btn.dataset.tabId = String(tab.id);
    btn.setAttribute("role", "tab");
    btn.setAttribute("aria-selected", tab.is_active ? "true" : "false");
    btn.setAttribute("id", `tab-${tab.id}`);

    const label = document.createElement("span");
    label.className = "tab-label";
    label.textContent = tab.title || tab.location;

    const close = document.createElement("button");
    close.type = "button";
    close.className = "tab-close";
    close.setAttribute("aria-label", t("tab-close-label", { title: label.textContent }));
    close.textContent = "×";
    close.addEventListener("click", (ev) => {
      ev.stopPropagation();
      window.__lertivaShellCloseTab?.(tab.id);
    });

    btn.append(label, close);
    btn.addEventListener("click", () => window.__lertivaShellActivateTab?.(tab.id));
    tabsEl.appendChild(btn);
  }
}

export function showNavError(message) {
  if (!navErrorEl) return;
  navErrorEl.textContent = message || t("nav-error-generic");
  navErrorEl.classList.remove("hidden");
}

export function clearNavError() {
  navErrorEl?.classList.add("hidden");
}
