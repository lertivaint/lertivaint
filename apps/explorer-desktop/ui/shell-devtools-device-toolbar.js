/** CPF-8 DT-8 — dock iframe genişlik ön ayarları (device toolbar). */

import { CPF8_DT8_APPLICATION_PRIVACY_CONTRACT } from "./shell-devtools-target-picker.js";

const PRESETS = [
  { id: "responsive", width: null },
  { id: "mobile", width: 390 },
  { id: "tablet", width: 768 },
  { id: "desktop", width: 1280 },
];

export function initDevToolsDeviceToolbar({ translate }) {
  const bar = document.getElementById("devtools-device-toolbar");
  const frame = document.getElementById("devtools-dock-frame");
  if (!bar || !frame || bar.dataset.cpf8Dt8Boot === "1") return;
  bar.dataset.cpf8Dt8Boot = "1";
  document.documentElement.dataset.cpf8Dt8DeviceToolbar = CPF8_DT8_APPLICATION_PRIVACY_CONTRACT;

  const applyWidth = (width) => {
    frame.classList.toggle("devtools-dock-frame--constrained", width != null);
    if (width == null) {
      frame.style.removeProperty("max-width");
      frame.style.removeProperty("margin-inline");
      document.documentElement.dataset.cpf8DevToolsDeviceWidth = "";
    } else {
      frame.style.maxWidth = `${width}px`;
      frame.style.marginInline = "auto";
      document.documentElement.dataset.cpf8DevToolsDeviceWidth = String(width);
    }
  };

  for (const preset of PRESETS) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "devtools-device-preset";
    btn.textContent = translate(`devtools-device-preset-${preset.id}`);
    if (preset.id === "responsive") btn.classList.add("active");
    btn.addEventListener("click", () => {
      bar.querySelectorAll(".devtools-device-preset").forEach((el) => el.classList.remove("active"));
      btn.classList.add("active");
      applyWidth(preset.width);
      document.documentElement.dataset.cpf8DevToolsDevicePreset = preset.id;
    });
    bar.appendChild(btn);
  }
}