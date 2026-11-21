/**
 * CPF-4R-5 — sekme kapat hover, yan panel scrim, omnibox odak seçimi.
 */
import { test, expect } from "@playwright/test";

const BASE_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Idle",
      location: "https://idle.example/",
      is_active: false,
      pinned: false,
      group_id: null,
      group_label: null,
      group_color: null,
      group_collapsed: null,
    },
    {
      id: 2,
      title: "Active",
      location: "https://active.example/",
      is_active: true,
      pinned: false,
      group_id: null,
      group_label: null,
      group_color: null,
      group_collapsed: null,
    },
  ],
  active_tab_id: 2,
  can_go_back: false,
  can_go_forward: false,
  active_location: "https://active.example/",
  bookmarks: [],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: { item_count: 0, items: [] },
  settings: {},
  shell_profiles: { active_profile_id: "default", profiles: [{ id: "default", label: "Default" }] },
};

test.beforeEach(async ({ page }) => {
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          const parity = (c) => {
            if (c === "shell_ui_parity_status") {
              return {
                cpf4r5_ui_contract: "cpf4r5-ui-v1",
                tab_close_hover_reveal_ready: true,
                active_tab_surface_elevated_ready: true,
                omnibox_focus_select_url_ready: true,
                side_panel_backdrop_scrim_ready: true,
                toolbar_compact_tokens_ready: true,
                toolbar_density_token: "compact-v1",
                active_tab_surface_token: "elevated-v1",
                side_panel_scrim_id: "chrome-side-panel-scrim",
                daily_rubric_min: 74,
                daily_rubric_percent: 100,
                daily_rubric_ready: true,
              };
            }
            if (c === "shell_session_restore_parity_status") {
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
            if (c === "shell_profiles_parity_status") {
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
            if (c === "shell_chrome_parity_status") {
              return {
                chrome_parity_contract: "cpf4-r5-v1",
                cpf4r0_daily_contract: "cpf4r0-daily-v1",
                daily_driver_contract_ready: true,
                daily_driver_mac_ready: false,
                daily_driver_golden_flows: [],
              };
            }
            if (c === "shell_omnibox_parity_status") {
              return {
                cpf4r1_omnibox_contract: "cpf4r1-omnibox-v1",
                ranking_ready: true,
                chip_modes_ready: true,
              };
            }
            if (c === "shell_tab_group_parity_status") {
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
            return null;
          };
          const mock = parity(cmd);
          if (mock) return mock;
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_session_restore_snapshot") {
            return { tab_count: shell.tabs.length, persist_version: 39 };
          }
          if (cmd === "shell_profiles_status") return shell.shell_profiles;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-4R-5 UI polish markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r5-ui-contract", "cpf4r5-ui-v1", {
    timeout: 15_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r5-daily-rubric-percent", "100");
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r5-daily-rubric-ready", "1");
  const tabs = page.locator("#tabs");
  await expect(tabs).toHaveAttribute("data-cpf4r5-tab-close-hover", "1");
  await expect(tabs).toHaveAttribute("data-cpf4r5-active-tab-surface", "elevated-v1");

  const idleClose = page.locator('.tab[data-tab-id="1"] .tab-close');
  await expect(idleClose).toBeHidden();

  const omnibox = page.locator("#omnibox");
  await omnibox.fill("https://example.com/path");
  await omnibox.focus();
  const selection = await omnibox.evaluate((el) => {
    const start = el.selectionStart ?? 0;
    const end = el.selectionEnd ?? 0;
    return { start, end, value: el.value };
  });
  expect(selection.start).toBeGreaterThanOrEqual(8);
  expect(selection.end).toBe(selection.value.length);

  await page.locator("#shell-profile-badge").click();
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r5-side-panel-scrim", "1");
  const scrim = page.locator("#chrome-side-panel-scrim");
  await expect(scrim).not.toHaveClass(/hidden/);
  await page.evaluate(() => {
    document.getElementById("chrome-side-panel-scrim")?.dispatchEvent(
      new MouseEvent("click", { bubbles: true }),
    );
  });
  await expect(page.locator("#shell-settings-panel")).toHaveClass(/hidden/);
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r5-side-panel-scrim", "0");
});