/**
 * CPF-4R-6 — overflow “Yeni pencere” + Ctrl+Shift+N sözleşme işaretleri.
 */
import { test, expect } from "@playwright/test";

const BASE_SHELL = {
  tabs: [
    {
      id: 1,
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
  active_tab_id: 1,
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
    window.__cpf4r6SecondaryOpens = 0;
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          const parity = (c) => {
            if (c === "shell_current_window_label") {
            return "main";
          }
          if (c === "shell_multi_window_parity_status") {
              return {
                cpf4r6_windows_contract: "cpf4r6-windows-v1",
                secondary_window_spawn_ready: true,
                labeled_secondary_windows_ready: true,
                keyboard_new_window_shortcut_ready: true,
                max_window_cap_enforced_ready: true,
                primary_window_label_ready: true,
                secondary_persist_isolated_ready: true,
                secondary_fresh_tab_session_ready: true,
                secondary_persist_relpath: "profiles/default/windows/explorer-secondary-1/shell-state.json",
                window_count: 1,
                current_window_label: "main",
                primary_window_label: "main",
                max_window_cap: 8,
                new_window_chord: "Ctrl+Shift+N",
              };
            }
            if (c === "shell_ui_parity_status") {
              return {
                cpf4r5_ui_contract: "cpf4r5-ui-v1",
                tab_close_hover_reveal_ready: true,
                side_panel_backdrop_scrim_ready: true,
                toolbar_density_token: "compact-v1",
                omnibox_focus_select_url_ready: true,
              };
            }
            if (c === "shell_session_restore_parity_status") {
              return {
                cpf4r3_session_contract: "cpf4r3-session-v1",
                restore_prompt_ready: true,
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
                active_profile_id: "default",
                startup_mode: "restore_last_session",
              };
            }
            if (c === "shell_chrome_parity_status") {
              return { chrome_parity_contract: "cpf4-r5-v1", daily_driver_contract_ready: true };
            }
            return null;
          };
          const mock = parity(cmd);
          if (mock) return mock;
          if (cmd === "shell_open_secondary_window") {
            window.__cpf4r6SecondaryOpens += 1;
            return `explorer-secondary-${window.__cpf4r6SecondaryOpens}`;
          }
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

test("overflow openNewWindow sets parity dataset", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r6-windows-contract", "cpf4r6-windows-v1", {
    timeout: 15_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r6-window-label", "main");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4r6-secondary-persist-isolated-ready",
    "1",
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r6-secondary-tab-session-ready", "1");

  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openNewWindow"]').click();
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r6-last-secondary-open", "1");
  const overflowLabel = await page.locator("html").getAttribute("data-cpf4r6-last-secondary-label");
  expect(overflowLabel).toMatch(/^explorer-secondary-\d+$/);
});

test("Ctrl+Shift+N opens secondary window (mock)", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r6-windows-contract", "cpf4r6-windows-v1", {
    timeout: 15_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf4r6-new-window-shortcut-ready", "1");
  await page.locator("body").click({ position: { x: 8, y: 8 } });
  await page.evaluate(() => {
    document.dispatchEvent(
      new KeyboardEvent("keydown", {
        key: "n",
        ctrlKey: true,
        shiftKey: true,
        bubbles: true,
        cancelable: true,
      }),
    );
  });
  const chordLabel = await page.locator("html").getAttribute("data-cpf4r6-last-secondary-label");
  expect(chordLabel).toMatch(/^explorer-secondary-\d+$/);
});