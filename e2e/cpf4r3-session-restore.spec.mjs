/**
 * CPF-4R-3 — kirli kapanış sonrası restore banner.
 */
import { test, expect } from "@playwright/test";

const BASE_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Restored",
      location: "https://restored.example/",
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
  active_location: "https://restored.example/",
  bookmarks: [],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: { item_count: 0, items: [] },
  settings: {},
};

test.beforeEach(async ({ page }) => {
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_session_restore_snapshot") {
            return { tab_count: shell.tabs.length, persist_version: 39 };
          }
          if (cmd === "shell_session_restore_acknowledge") {
            return null;
          }
          if (cmd === "shell_session_restore_parity_status") {
            return {
              cpf4r3_session_contract: "cpf4r3-session-v1",
              dirty_shutdown_flag_ready: true,
              restore_prompt_ready: true,
              cef_flush_on_exit_ready: true,
              persist_flush_on_clean_exit_ready: true,
              restore_prompt_active: true,
              session_dirty_armed: true,
              session_telemetry_ready: true,
              session_telemetry_contract: "cpf4r3-telemetry-v1",
              session_event_restore: "restore-boot-v1",
              session_event_crash: "crash-prior-dirty-v1",
              session_event_flush: "flush-dirty-armed-v1",
              session_telemetry_tab_count: 1,
            };
          }
          if (cmd === "shell_chrome_parity_status") {
            return {
              chrome_parity_contract: "cpf4-r5-v1",
              cpf4r0_daily_contract: "cpf4r0-daily-v1",
              daily_driver_contract_ready: true,
              daily_driver_mac_ready: false,
              daily_driver_golden_flows: [],
            };
          }
          if (cmd === "shell_omnibox_parity_status") {
            return {
              cpf4r1_omnibox_contract: "cpf4r1-omnibox-v1",
              ranking_ready: true,
              chip_modes_ready: true,
            };
          }
          if (cmd === "shell_tab_group_parity_status") {
            return {
              cpf4r2_tabs_contract: "cpf4r2-tabs-v1",
              group_color_strip_ready: true,
              group_collapse_ready: true,
              pinned_strip_ready: true,
              middle_click_close_ready: true,
              horizontal_wheel_ready: true,
              middle_click_button: 1,
              group_colors: ["blue"],
            };
          }
          if (cmd === "shell_session_clean_shutdown") return null;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-4R-3 session restore banner", async ({ page }) => {
  await page.goto("/");
  const banner = page.locator("#session-restore-banner");
  await expect(banner).toBeVisible({ timeout: 15_000 });
  await expect(banner).not.toHaveClass(/hidden/);
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r3-restore-prompt-active", "1");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4r3-session-event-restore",
    "restore-boot-v1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4r3-session-event-crash",
    "crash-prior-dirty-v1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4r3-session-event-flush",
    "flush-dirty-armed-v1",
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r3-session-telemetry-ready", "1");
  await page.locator("#session-restore-banner-dismiss").click();
  await expect(banner).toHaveClass(/hidden/);
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r3-restore-dismissed", "1");
});