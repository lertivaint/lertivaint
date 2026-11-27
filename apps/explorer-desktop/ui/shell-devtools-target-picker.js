/** CPF-8 DT-8 — CDP page hedef seçici (çoklu sekme). */

export const CPF8_DT8_APPLICATION_PRIVACY_CONTRACT = "cpf8-dt8-application-privacy-panels-v1";

function targetLabel(row, translate) {
  const title = (row.title || "").trim();
  const url = (row.url || "").trim();
  if (title && url) return `${title} — ${url}`;
  return title || url || translate("devtools-target-picker-empty");
}

export function initDevToolsTargetPicker({ invoke, translate, onTargetChange }) {
  const select = document.getElementById("devtools-target-picker");
  if (!select || select.dataset.cpf8Dt8Boot === "1") return { select, refresh: async () => {} };
  select.dataset.cpf8Dt8Boot = "1";
  document.documentElement.dataset.cpf8Dt8TargetPicker = CPF8_DT8_APPLICATION_PRIVACY_CONTRACT;

  const refresh = async () => {
    try {
      const rows = await invoke("shell_devtools_page_targets");
      const prior = select.value;
      select.replaceChildren();
      const placeholder = document.createElement("option");
      placeholder.value = "";
      placeholder.textContent = translate("devtools-target-picker-auto");
      select.appendChild(placeholder);
      for (const row of rows ?? []) {
        const opt = document.createElement("option");
        opt.value = row.id;
        opt.textContent = targetLabel(row, translate);
        if (row.id === prior) opt.selected = true;
        select.appendChild(opt);
      }
    } catch {
      /* port kapalı — dock mount zaten uyarır */
    }
  };

  select.addEventListener("change", () => {
    onTargetChange?.(select.value || null);
  });

  refresh().catch(() => {});
  window.__lertivaRefreshDevToolsTargetPicker = refresh;

  return { select, refresh, selectedTargetId: () => select.value || null };
}