/**
 * CPF-8 DT-7…DT-11 — Chrome surpass roadmap Playwright smoke (mock Tauri).
 */
import { test, expect } from "@playwright/test";

export const CPF8_DT12_CHROME_SURPASS_E2E_CONTRACT = "cpf8-dt12-chrome-surpass-signoff-v1";
/** Rubrik: cpf8-dt10-lertiva-only-overlays-v1 · cpf8-dt11-recorder-cdp-v1 */

const BASE_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Active",
      location: "https://newtab.lertivaint/",
      is_active: true,
      pinned: false,
      group_id: null,
      group_label: null,
      group_color: null,
      group_collapsed: null,
    },
  ],
  active_tab_id: 1,
  can_go_back: false,
  can_go_forward: false,
  active_location: "https://newtab.lertivaint/",
  bookmarks: [],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: { item_count: 0, items: [] },
  settings: {},
  shell_profiles: { active_profile_id: "default", profiles: [{ id: "default", label: "Default" }] },
};

function mockPayload(devtoolsEnabled) {
  return { shell: BASE_SHELL, devtoolsEnabled };
}

async function waitForShellBoot(page) {
  await expect(page.locator("html")).toHaveAttribute("data-shell-boot-complete", "1", {
    timeout: 30_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf8-dt7-p0-shell-page-labels", /.+-v1/, {
    timeout: 15_000,
  });
}

async function installSurpassMock(page, devtoolsEnabled) {
  await page.addInitScript(() => {
    try {
      localStorage.setItem("lertivaint-shell-developer-surface", "1");
    } catch {
      /* private mode */
    }
  });
  await page.addInitScript(({ shell, devtoolsEnabled: enabled }) => {
    const pageView = {
      target_url: "https://active.example/",
      target_title: "Active",
      frontend_url: "about:blank",
    };
    const timeline = {
      contract: "cpf8-dt10-lertiva-only-overlays-v1",
      lertiva_only_lane_count: 3,
      lanes: [
        { id: "osr", label: "OSR paint", value: "fused 60.0 Hz", chrome_has_equivalent: false },
        { id: "ipc", label: "Shell IPC", value: "tabs 1", chrome_has_equivalent: false },
        { id: "sandbox", label: "Sandbox", value: "enforce on", chrome_has_equivalent: false },
      ],
    };
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "devtools_status") {
            return {
              enabled: enabled,
              port: 9222,
              bind_host: "127.0.0.1",
              inspector_url: enabled ? "http://127.0.0.1:9222" : null,
            };
          }
          if (cmd === "shell_devtools_lertiva_timeline_snapshot") return timeline;
          if (cmd === "shell_page_recorder_frontend") return pageView;
          if (cmd === "shell_devtools_page_targets") {
            return {
              targets: [{ id: "t1", title: "Active", url: "https://active.example/", type: "page" }],
            };
          }
          if (cmd === "shell_devtools_parity_status") {
            return {
              elements_dom_smoke_ready: true,
              page_inspector_depth_ready: true,
              field_completeness_percent: 75,
              enabled: enabled,
            };
          }
          if (cmd === "shell_current_navigate_view") {
            return {
              location: shell.active_location,
              document_title: "New Tab",
              tab_kind: "web",
              use_iframe: true,
            };
          }
          if (cmd === "shell_engine_status") {
            return { app_version: "0.0.158", content_mode: "iframe", cef_runtime_ready: false };
          }
          if (cmd === "shell_current_window_label") return "main";
          if (cmd === "shell_osr_gui_smoke_enabled") return false;
          if (cmd === "mobile_parity_table") return [];
          if (cmd === "mobile_production_gate") {
            return { parity_done_ratio: 0, parity_ship_ready: false };
          }
          if (cmd === "policy_list_extension_entries") return [];
          if (cmd === "extensions_production_gate") return { sideload_acknowledged: false };
          if (cmd === "extension_runtime_host_status") return { sideload_acknowledged: false };
          if (cmd === "sync_pwa_production_gate") return { cloud_sync_enabled: false };
          if (cmd === "auth_stub_status") {
            return { provider: "stub", local_only_default: true, ui_visible: false };
          }
          if (cmd === "updater_config") return { app_version: "0.0.158" };
          if (cmd === "shell_build_identity") return { shell_fix_wave: "mock", product_channel_label: "Premium" };
          if (cmd === "devtools_health_check") {
            return {
              ok: enabled,
              message: enabled ? "inspector_port_open" : "disabled",
              tcp_reachable: enabled,
              enabled: enabled,
            };
          }
          if (cmd === "shell_snapshot") return structuredClone(shell);
          if (
            cmd.startsWith("shell_") ||
            cmd.startsWith("osr_") ||
            cmd.startsWith("sync_") ||
            cmd.startsWith("init_") ||
            cmd.startsWith("publish_")
          ) {
            return structuredClone(shell);
          }
          return structuredClone(shell);
        },
      },
    };
  }, mockPayload(devtoolsEnabled));
}

test("DT-7 shell vs page labels boot", async ({ page }) => {
  await installSurpassMock(page, false);
  await page.goto("/");
  await waitForShellBoot(page);
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf8-dt7-p0-shell-page-labels",
    "cpf8-dt7-p0-shell-page-labels-v1",
    { timeout: 15_000 },
  );
});

test("DT-7 port kapalı — ⌥⌘R Ayarlar DevTools paneline yönlendirir", async ({ page }) => {
  await installSurpassMock(page, false);
  await page.goto("/");
  await waitForShellBoot(page);
  await page.keyboard.press("Alt+Meta+r");
  const panel = page.locator("#devtools-panel");
  await expect(panel).toHaveJSProperty("open", true, { timeout: 10_000 });
});

test("DT-10 Lertiva timeline ⌥⌘T", async ({ page }) => {
  await installSurpassMock(page, true);
  await page.goto("/");
  await waitForShellBoot(page);
  await page.keyboard.press("Alt+Meta+t");
  await expect(page.locator("html")).toHaveAttribute("data-cpf8-dev-tools-lertiva-timeline-open", "1");
  await expect(page.locator("#devtools-lertiva-timeline-rows li")).toHaveCount(3);
});

test("DT-11 Recorder dock ⌥⌘R", async ({ page }) => {
  await installSurpassMock(page, true);
  await page.goto("/");
  await waitForShellBoot(page);
  await page.keyboard.press("Alt+Meta+r");
  await expect(page.locator("html")).toHaveAttribute("data-cpf8-dt11-recorder-shortcut", "1", {
    timeout: 25_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf8-dt11-recorder-dock", "1");
  await expect(page.locator("#devtools-dock")).not.toHaveClass(/hidden/);
});