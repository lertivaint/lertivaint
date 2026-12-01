/**
 * CPF-4 Chrome %100 — W17 persist + session telemetry advanced parity.
 */
import { test, expect } from "@playwright/test";

const MOCK_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Example",
      location: "https://example.com/",
      is_active: true,
      pinned: false,
      audible: false,
      audio_muted: false,
      group_id: null,
      group_label: null,
      group_color: null,
      group_collapsed: null,
    },
    {
      id: 2,
      title: "Org",
      location: "https://example.org/",
      is_active: false,
      pinned: false,
      audible: false,
      audio_muted: false,
      group_id: null,
      group_label: null,
      group_color: null,
      group_collapsed: null,
    },
  ],
  active_tab_id: 1,
  can_go_back: false,
  can_go_forward: false,
  active_location: "https://example.com/",
  bookmarks: [],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: { item_count: 0, items: [] },
  settings: {},
};

const MOCK_SESSION_PARITY = {
  cpf4r3_session_contract: "cpf4r3-session-v1",
  restore_prompt_ready: true,
  restore_prompt_active: true,
  session_dirty_armed: true,
  session_telemetry_ready: true,
  session_telemetry_contract: "cpf4r3-telemetry-v1",
  session_telemetry_tab_count: 2,
  session_event_restore: "restore-boot-v1",
  session_event_crash: "crash-prior-dirty-v1",
  session_event_flush: "flush-dirty-armed-v1",
};

const MOCK_SESSION_ADVANCED = {
  contract: "chrome-session-advanced-v1",
  kill_restore_roundtrip_ready: true,
  kill_telemetry_ready: true,
  persist_reload_golden_ready: true,
  mac_kill_restore_smoke_ready: true,
};

const MOCK_RESTORE_SNAP = {
  tab_count: 2,
  persist_version: 39,
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript(
    ({ shell, sessionParity, sessionAdvanced, restoreSnap }) => {
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            if (cmd === "shell_snapshot") return shell;
            if (cmd === "shell_session_restore_snapshot") return restoreSnap;
            if (cmd === "shell_session_restore_parity_status") return sessionParity;
            if (cmd === "shell_session_advanced_status") return sessionAdvanced;
            if (cmd === "shell_session_restore_acknowledge") return null;
            if (cmd === "refresh_tab") return shell;
            if (cmd === "shell_current_window_label") return "main";
            return shell;
          },
        },
      };
    },
    {
      shell: MOCK_SHELL,
      sessionParity: MOCK_SESSION_PARITY,
      sessionAdvanced: MOCK_SESSION_ADVANCED,
      restoreSnap: MOCK_RESTORE_SNAP,
    },
  );
});

test("CPF-4 Chrome 100 W17 session advanced parity", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => document.documentElement.dataset.shellBootComplete === "1",
    null,
    { timeout: 45000 },
  );
  await expect(page.locator("#session-restore-banner")).toBeVisible();
  await expect(page.locator("#session-kill-telemetry-chip")).toBeVisible();
  await expect(page.locator("#session-restore-banner-restore")).toBeAttached();
  await page.locator("#session-restore-banner-restore").click();
  await expect(page.locator("#session-restore-banner")).toBeHidden();
  const pct = await page.evaluate(() =>
    document.documentElement.getAttribute("data-cpf4-shell-chrome-session-advanced-parity-percent"),
  );
  expect(Number(pct)).toBeGreaterThanOrEqual(100);
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w17-contract",
    "cpf4-shell-chrome-100-w17-v1",
  );
});