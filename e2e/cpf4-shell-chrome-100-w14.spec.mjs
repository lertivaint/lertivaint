/**
 * CPF-4 Chrome %100 — W14 reel rubrik + signoff.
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
    {
      id: 2,
      title: "Two",
      location: "https://two.example/",
      is_active: false,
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
  bookmark_bar: [{ id: 1, kind: "url", title: "Docs", url: "https://docs.example/", bar_index: 0 }],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: { item_count: 0, items: [] },
  settings: { bookmark_bar_visible: true },
  shell_profiles: { active_profile_id: "work", profiles: [{ id: "work", label: "Work" }] },
};

const MOCK_UI = {
  cpf4r5_ui_contract: "cpf4r5-ui-v1",
  tab_close_hover_reveal_ready: true,
  side_panel_backdrop_scrim_ready: true,
  toolbar_density_token: "compact-v1",
  omnibox_focus_select_url_ready: true,
  daily_rubric_min: 74,
  daily_rubric_percent: 100,
  daily_rubric_ready: true,
};

const MOCK_SESSION = {
  cpf4r3_session_contract: "cpf4r3-session-v1",
  restore_prompt_ready: true,
  restore_prompt_active: true,
  session_dirty_armed: true,
  session_telemetry_ready: true,
  session_telemetry_contract: "cpf4r3-telemetry-v1",
  session_telemetry_tab_count: 2,
  session_event_restore: "restore-boot-v1",
};

const MOCK_RESTORE_SNAP = {
  tab_count: 2,
  persist_version: 8,
};

const MOCK_PROFILES = {
  cpf4r4_profiles_contract: "cpf4r4-profiles-v1",
  settings_search_ready: true,
  profile_directory_isolation_ready: true,
  settings_security_hub_ready: true,
  startup_mode_persistence_ready: true,
  active_profile_persist_relpath: "lertivaint/explorer/profiles/work/shell-state.json",
};

const MOCK_MULTI_WINDOW = {
  cpf4r6_windows_contract: "cpf4r6-windows-v1",
  secondary_window_spawn_ready: true,
  labeled_secondary_windows_ready: true,
  keyboard_new_window_shortcut_ready: true,
  max_window_cap_enforced_ready: true,
  primary_window_label_ready: true,
  secondary_persist_isolated_ready: true,
  secondary_fresh_tab_session_ready: true,
  window_count: 2,
  current_window_label: "main",
  primary_window_label: "main",
  max_window_cap: 8,
  new_window_chord: "Ctrl+Shift+N",
  secondary_persist_relpath: "profiles/default/windows/explorer-secondary-1/shell-state.json",
};

const MOCK_DOWNLOAD = {
  progress_bar_ready: true,
  cancel_in_flight_ready: true,
  open_complete_ready: true,
};

const MOCK_BOOKMARK = {
  bar_reorder_ready: true,
  drop_into_folder_ready: true,
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript(
    ({ shell, ui, session, restoreSnap, profiles, multiWindow, download, bookmark }) => {
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            if (cmd === "shell_snapshot") return shell;
            if (cmd === "shell_ui_parity_status") return ui;
            if (cmd === "shell_session_restore_snapshot") return restoreSnap;
            if (cmd === "shell_session_restore_parity_status") return session;
            if (cmd === "shell_profiles_parity_status") return profiles;
            if (cmd === "shell_multi_window_parity_status") return multiWindow;
            if (cmd === "shell_download_shelf_parity_status") return download;
            if (cmd === "shell_bookmark_dnd_parity_status") return bookmark;
            if (cmd === "shell_current_window_label") return "main";
            return shell;
          },
        },
      };
    },
    {
      shell: MOCK_SHELL,
      ui: MOCK_UI,
      session: MOCK_SESSION,
      restoreSnap: MOCK_RESTORE_SNAP,
      profiles: MOCK_PROFILES,
      multiWindow: MOCK_MULTI_WINDOW,
      download: MOCK_DOWNLOAD,
      bookmark: MOCK_BOOKMARK,
    },
  );
});

test("CPF-4 Chrome 100 W14 real program signoff at felt rubric 100", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => typeof window.__lertivaSyncChromeShellChrome100W14Markers === "function",
    null,
    { timeout: 20_000 },
  );
  await page.evaluate(
    ({ ui, prof, multiWindow }) => {
      window.__lertivaSyncChromeShellChrome100W14Markers({
        ui,
        prof,
        multiWindow,
      });
    },
    { ui: MOCK_UI, prof: MOCK_PROFILES, multiWindow: MOCK_MULTI_WINDOW },
  );

  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w14-contract",
    "cpf4-shell-chrome-100-w14-v1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-real-felt-percent",
    "100",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-real-program-ready",
    "1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-real-operator-green",
    "1",
  );

  const pill = page.locator("#chrome-shell-chrome-100-real-signoff");
  await expect(pill).toBeVisible();
  await expect(pill).toHaveAttribute("data-cpf4-shell-chrome-100-w14", "1");
});