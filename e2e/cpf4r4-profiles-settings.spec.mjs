/**
 * CPF-4R-4 — profil rozeti + ayarlar panelinde başlangıç modu.
 */
import { test, expect } from "@playwright/test";

const BASE_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Home",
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
  settings: { startup_mode: "restore_last_session" },
  shell_profiles: {
    active_profile_id: "default",
    profiles: [{ id: "default", label: "Default" }],
  },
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
          if (cmd === "shell_profiles_parity_status") {
            return {
              cpf4r4_profiles_contract: "cpf4r4-profiles-v1",
              profile_directory_isolation_ready: true,
              registry_persistence_ready: true,
              per_profile_shell_state_ready: true,
              startup_mode_persistence_ready: true,
              profile_switch_reload_ready: true,
              toolbar_profile_badge_ready: true,
              settings_search_ready: true,
              settings_security_hub_ready: true,
              active_profile_id: "default",
              profile_count: 1,
              startup_mode: "restore_last_session",
            };
          }
          if (cmd === "shell_profiles_status") {
            return shell.shell_profiles;
          }
          if (cmd === "shell_site_permissions_panel") {
            return {
              active_origin: "https://example.com",
              rows: [{ kind: "cookies", decision: "default" }],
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
          if (cmd === "shell_session_restore_parity_status") {
            return {
              cpf4r3_session_contract: "cpf4r3-session-v1",
              dirty_shutdown_flag_ready: true,
              restore_prompt_ready: true,
              cef_flush_on_exit_ready: true,
              persist_flush_on_clean_exit_ready: true,
              restore_prompt_active: false,
              session_dirty_armed: false,
              session_telemetry_ready: true,
              session_telemetry_contract: "cpf4r3-telemetry-v1",
              session_event_restore: "restore-boot-v1",
              session_event_crash: "crash-clean-prior-v1",
              session_event_flush: "flush-pending-v1",
              session_telemetry_tab_count: 1,
            };
          }
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-4R-4 profile badge and startup settings", async ({ page }) => {
  await page.goto("/");
  const badge = page.locator("#shell-profile-badge");
  await expect(badge).toBeVisible({ timeout: 15_000 });
  await expect(badge).toHaveAttribute("data-cpf4r4-profile-badge", "1");
  await expect(page.locator("#shell-profile-badge-label")).toHaveText("default");
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r4-profiles-contract", "cpf4r4-profiles-v1");
  await badge.click();
  const startup = page.locator("#settings-startup-mode");
  await expect(startup).toBeVisible({ timeout: 10_000 });
  await expect(startup).toHaveValue("restore_last_session");
  await expect(page.locator("#settings-profile")).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r4-settings-search-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r4-settings-hub-ready", "1");
});

test("CPF-4R-4 settings search filters to site permissions hub", async ({ page }) => {
  await page.goto("/");
  await page.locator("#shell-profile-badge").click();
  await expect(page.locator("#settings-search-input")).toBeVisible({ timeout: 10_000 });
  await page.locator("#settings-search-input").fill("permission");
  await expect(page.locator("#shell-settings-privacy-group")).toBeVisible();
  await expect(page.locator("#shell-settings-profile-group")).toBeHidden();
  await expect(page.locator("#settings-site-permissions-rows")).toBeVisible();
});