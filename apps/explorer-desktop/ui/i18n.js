/** Minimal Fluent (.ftl) loader for static chrome (no bundler). */

const bundle = new Map();
let activeLocale = "tr";

function parseFtl(text) {
  const out = new Map();
  let key = null;
  let valueLines = [];

  const flush = () => {
    if (!key) return;
    const value = valueLines.join("\n").trim();
    if (value) out.set(key, value);
    key = null;
    valueLines = [];
  };

  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trimEnd();
    if (!line || line.startsWith("#")) continue;
    const def = line.match(/^([a-z0-9-]+)\s*=\s*(.*)$/i);
    if (def) {
      flush();
      key = def[1];
      const rest = def[2].trim();
      if (rest) valueLines.push(rest);
      continue;
    }
    if (key && /^\s/.test(raw)) {
      valueLines.push(line.trim());
    }
  }
  flush();
  return out;
}

function applyDom(getMessage) {
  for (const el of document.querySelectorAll("[data-i18n]")) {
    const id = el.getAttribute("data-i18n");
    const attr = el.getAttribute("data-i18n-attr");
    const msg = getMessage(id);
    if (!msg) continue;
    if (attr === "aria-label" || attr === "title" || attr === "placeholder") {
      el.setAttribute(attr, msg);
    } else if (attr === "text") {
      el.textContent = msg;
    } else if (!attr) {
      el.textContent = msg;
    }
  }
}

function resolveFluentPluralSelect(msg, vars) {
  const trimmed = msg.trim();
  if (!trimmed.startsWith("{") || !trimmed.includes("->")) return msg;
  const count = Number(vars.count);
  if (!Number.isFinite(count)) return msg;
  const one = trimmed.match(/\[one\]\s*([\s\S]*?)(?=\s*\*?\[other\])/);
  const other = trimmed.match(/\*\[other\]\s*([\s\S]*?)\}\s*$/);
  const template = count === 1 ? one?.[1] : other?.[1];
  if (!template) return msg;
  return template.trim();
}

export function t(id, vars = {}) {
  let msg = bundle.get(id) ?? id;
  if (msg.includes("->") && vars.count !== undefined) {
    msg = resolveFluentPluralSelect(msg, vars);
  }
  for (const [k, v] of Object.entries(vars)) {
    msg = msg.replace(new RegExp(`\\{\\s*\\$${k}\\s*\\}`, "g"), String(v));
  }
  return msg;
}

export function locale() {
  return activeLocale;
}

export async function initI18n() {
  let locale = "tr";
  try {
    if (window.__TAURI__?.core) {
      const { invoke } = window.__TAURI__.core;
      const UI_LOCALE_TIMEOUT_MS = 2000;
      locale = await Promise.race([
        invoke("ui_locale"),
        new Promise((_, reject) => {
          window.setTimeout(
            () => reject(new Error("ui_locale timeout")),
            UI_LOCALE_TIMEOUT_MS,
          );
        }),
      ]);
    }
  } catch {
    /* static preview / IPC yavaş — varsayılan tr */
  }

  const stored = localStorage.getItem("lertivaint.locale");
  if (stored === "tr" || stored === "en") {
    locale = stored;
  }

  const tryLoad = async (code) => {
    const res = await fetch(`./locales/${code}.ftl`);
    if (!res.ok) return null;
    return parseFtl(await res.text());
  };

  let parsed = await tryLoad(locale);
  if (!parsed?.size) {
    locale = "tr";
    parsed = await tryLoad("tr");
  }
  bundle.clear();
  for (const [k, v] of parsed ?? []) {
    bundle.set(k, v);
  }
  activeLocale = locale;
  document.documentElement.lang = locale === "en" ? "en" : "tr";
  localStorage.setItem("lertivaint.locale", locale);
  applyDom(t);
  return locale;
}
