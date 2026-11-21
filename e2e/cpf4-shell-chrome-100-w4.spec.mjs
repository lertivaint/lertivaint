/**
 * CPF-4 Chrome %100 — W4 session restore banner + operatör yeşili.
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
  session_telemetry_tab_count: 3,
  session_event_restore: "restore-boot-v1",
  session_event_crash: "crash-prior-dirty-v1",
  session_event_flush: "flush-pending-v1",
};

const MOCK_RESTORE_SNAP = {
  tab_count: 3,
  persist_version: 39,
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript(({ shell, sessionParity, restoreSnap }) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_session_restore_snapshot") return restoreSnap;
          if (cmd === "shell_session_restore_parity_status") return sessionParity;
          if (cmd === "shell_current_window_label") return "main";
          return shell;
        },
      },
    };
  }, {
    shell: MOCK_SHELL,
    sessionParity: MOCK_SESSION_PARITY,
    restoreSnap: MOCK_RESTORE_SNAP,
  });
});

test("CPF-4 Chrome 100 W4 session restore operator green", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => typeof window.__lertivaApplyW4SessionBanner === "function",
    null,
    { timeout: 20_000 },
  );

  const banner = page.locator("#session-restore-banner");
  await expect(banner).toBeVisible({ timeout: 15_000 });
  await expect(banner).toHaveAttribute("data-cpf4-shell-chrome-100-w4-banner", "1");
  await expect(banner).toHaveAttribute("data-cpf4-shell-chrome-100-session-tabs", "3");

  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w4-contract",
    "cpf4-shell-chrome-100-w4-v1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-session-operator-green",
    "1",
  );

  await page.locator("#session-restore-banner-dismiss").click();
  await expect(banner).toBeHidden();
});