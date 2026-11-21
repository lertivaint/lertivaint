/**
 * CPF-4 Chrome %100 — W19 settings advanced parity.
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

const MOCK_PROFILES = {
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
  active_profile_persist_relpath: "lertivaint/profiles/default/shell-state.json",
};

const MOCK_SETTINGS_ADVANCED = {
  contract: "chrome-settings-advanced-v1",
  chrome_sync_scale_ready: true,
  appearance_chrome_scale_ready: true,
  settings_tree_manifest_ready: true,
  w5_w9_bundle_ready: true,
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript((shell, prof, settingsAdv) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_profiles_parity_status") return prof;
          if (cmd === "shell_settings_advanced_status") return settingsAdv;
          if (cmd === "shell_a11y_advanced_status") {
            return {
              contract: "chrome-a11y-advanced-v1",
              wcag_audit_ready: true,
              voiceover_tour_ready: true,
              side_panel_a11y_ready: true,
              focus_visible_map_ready: true,
            };
          }
          if (cmd === "shell_current_window_label") return "main";
          return shell;
        },
      },
    };
  }, MOCK_SHELL, MOCK_PROFILES, MOCK_SETTINGS_ADVANCED);
});

test("CPF-4 Chrome 100 W19 settings depth parity", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => typeof window.__lertivaSyncShellChromeView === "function",
    null,
    { timeout: 20_000 },
  );
  await page.evaluate(async (prof, settingsAdv) => {
    const shell = await window.__TAURI__.core.invoke("shell_snapshot");
    window.__lertivaSyncShellChromeView(shell);
    window.__lertivaSyncChromeShellChrome100W19Markers?.(settingsAdv, {
      settings_search_ready: Boolean(prof.settings_search_ready),
      profile_directory_isolation_ready: Boolean(prof.profile_directory_isolation_ready),
      startup_mode_persistence_ready: Boolean(prof.startup_mode_persistence_ready),
      settings_security_hub_ready: Boolean(prof.settings_security_hub_ready),
      active_profile_persist_relpath: prof.active_profile_persist_relpath ?? undefined,
    });
  }, MOCK_PROFILES, MOCK_SETTINGS_ADVANCED);
  await page.locator("#shell-settings-toggle").click();
  await expect(page.locator("#shell-settings-sync-group")).toBeVisible();
  await expect(page.locator("#settings-chrome-ui-scale")).toBeAttached();
  await expect(page.locator("#shell-settings-tree-manifest")).toBeAttached();
  const pct = await page.evaluate(() =>
    document.documentElement.getAttribute("data-cpf4-shell-chrome-settings-advanced-parity-percent"),
  );
  expect(Number(pct)).toBeGreaterThanOrEqual(100);
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w19-contract",
    "cpf4-shell-chrome-100-w19-v1",
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf4-shell-chrome-settings-tree-ready", "1");
});