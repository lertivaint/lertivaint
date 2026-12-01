/**
 * S9 / B2.1 + P6 S52–S54 + P7 S56–S68 — klavye-only chrome turu (Playwright, Tauri mock).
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
      title: "Second",
      location: "https://example.org/",
      is_active: false,
      pinned: false,
      group_id: null,
      group_label: null,
      group_color: null,
      group_collapsed: null,
    },
  ],
  active_tab_id: 1,
  can_go_back: true,
  can_go_forward: true,
  active_location: "https://example.com/",
  bookmarks: [],
  find: {
    bar_open: false,
    match_count: 0,
    active_match: 0,
    query: "",
    renderer_sourced: false,
  },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: { item_count: 0, items: [] },
  settings: {
    home_keyboard_shortcut: true,
    show_home_button: true,
    bookmark_bar_visible: true,
    remember_site_zoom: true,
    downloads_shelf_keyboard_shortcut: true,
    history_keyboard_shortcut: true,
    site_permissions_keyboard_shortcut: true,
    active_download_keyboard_shortcut: true,
    find_in_page_keyboard_shortcut: true,
    omnibox_keyboard_shortcut: true,
    refresh_keyboard_shortcut: true,
    close_tab_keyboard_shortcut: true,
    history_navigation_keyboard_shortcut: true,
    zoom_keyboard_shortcut: true,
    tab_shift_chord_keyboard_shortcut: true,
    shell_settings_keyboard_shortcut: true,
  },
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript((shell) => {
    function navigateView() {
      return {
        location: "https://example.com/",
        document_title: "Example",
        tab_kind: "web",
        lertiva_product: null,
        use_iframe: true,
        preview_json: null,
        render: null,
        shell,
      };
    }
    window.__keyboardTourInvokeLog = [];
    window.__TAURI__ = {
      core: {
        invoke: async (cmd, args = {}) => {
          window.__keyboardTourInvokeLog.push(cmd);
          switch (cmd) {
            case "shell_snapshot":
              return shell;
            case "shell_browsing_history":
              return { entries: [] };
            case "shell_site_permissions_panel":
              return {
                active_origin: "https://example.com/",
                rows: [{ kind: "notifications", decision: "default" }],
              };
            case "shell_download_active_tab":
              return shell;
            case "shell_update_settings":
              return shell;
            case "shell_find_close":
            case "shell_remove_bookmark":
            case "shell_rename_bookmark":
            case "shell_create_tab_group":
            case "shell_ungroup_active_tab":
            case "shell_toggle_pin_tab":
            case "shell_reorder_tab":
            case "shell_remove_download":
              return shell;
            case "shell_find_in_page":
              return {
                find: {
                  bar_open: true,
                  match_count: 1,
                  active_match: 1,
                  query: args.query || "",
                  renderer_sourced: false,
                },
                shell,
              };
            case "shell_omnibox_suggestions":
              return { query: args.query || "", items: [] };
            case "refresh_tab":
            case "shell_go_back":
            case "shell_go_forward":
            case "shell_navigate_home":
            case "shell_zoom_adjust":
            case "shell_zoom_reset":
            case "navigate":
            case "new_tab":
            case "activate_tab":
            case "close_tab":
            case "shell_reopen_closed_tab":
              return navigateView();
            default:
              if (
                cmd.includes("gate") ||
                cmd.startsWith("macos_") ||
                cmd.startsWith("osr_") ||
                cmd.startsWith("stage_osr") ||
                cmd.startsWith("read_osr")
              ) {
                return {};
              }
              return shell;
          }
        },
      },
    };
  }, MOCK_SHELL);
});

test("S9 B2.1 keyboard-only chrome tour", { timeout: 120_000 }, async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("#omnibox")).toBeVisible();
  await expect(page.locator("#tabs .tab.active")).toBeVisible();
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("init_side_panel_a11y"); // P15 S100 startup a11y
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("sync_side_panel_wave_markers"); // P39 S172
  await expect
    .poll(async () => page.evaluate(() => window.__chromeShellWaves?.inertWaveId))
    .toBe("option-a-p19-p30"); // P40 S176
  await expect
    .poll(async () => page.evaluate(() => window.__chromeShellWaves?.a11yWaveId))
    .toBe("side-panel-a11y-p32-p35"); // P40 S176
  await expect
    .poll(async () => page.evaluate(() => window.__chromeShellWaves?.tourWaveId))
    .toBe("shell-waves-tour-v1"); // P41 S179
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("publish_chrome_shell_waves"); // P40 S175
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-shell-waves-tour-wave",
    "shell-waves-tour-v1",
  ); // P41 S179
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-side-panel-wave-markers-sync",
    "v1",
  ); // P42 S182
  await expect
    .poll(async () => page.evaluate(() => window.__chromeShellWaves?.markersSync))
    .toBe("v1"); // P42 S182
  await expect
    .poll(async () => page.evaluate(() => window.__chromeShellWaves?.manifestId))
    .toBe("shell-waves-manifest-v1"); // P43 S185
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-shell-waves-manifest",
    "shell-waves-manifest-v1",
  ); // P43 S185
  await expect
    .poll(async () => page.evaluate(() => window.__chromeShellWavesSnapshot?.snapshotWaveId))
    .toBe("shell-waves-snapshot-v1"); // P44 S188
  await expect
    .poll(async () =>
      page.evaluate(
        () =>
          window.__chromeShellWavesSnapshot?.html?.manifestId ===
          window.__chromeShellWavesSnapshot?.manifest?.manifestId,
      ),
    )
    .toBe(true); // P44 S188
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("publish_chrome_shell_waves_snapshot"); // P44 S187
  await expect
    .poll(async () => page.evaluate(() => window.__chromeShellWaves?.snapshotWaveId))
    .toBe("shell-waves-snapshot-v1"); // P45 S191
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-shell-waves-snapshot-wave",
    "shell-waves-snapshot-v1",
  ); // P45 S191
  await expect
    .poll(async () => page.evaluate(() => window.__chromeShellWavesSnapshot?.parityOk))
    .toBe(true); // P46 S194
  await expect
    .poll(async () => page.evaluate(() => window.__chromeShellWavesSnapshot?.parityWaveId))
    .toBe("shell-waves-parity-v1"); // P46 S194
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("chrome_shell_waves_parity_ok"); // P46 S193
  await expect
    .poll(async () => page.evaluate(() => window.__chromeShellWaves?.parityWaveId))
    .toBe("shell-waves-parity-v1"); // P47 S197
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-shell-waves-parity-wave",
    "shell-waves-parity-v1",
  ); // P47 S197
  await expect
    .poll(async () => page.evaluate(() => window.__chromeShellWaves?.programWaveId))
    .toBe("shell-waves-program-v1"); // P48 S200
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-shell-waves-program-wave",
    "shell-waves-program-v1",
  ); // P48 S200
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-side-panel-inert-wave",
    "option-a-p19-p30",
  ); // P38 S170
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-side-panel-a11y-wave",
    "side-panel-a11y-p32-p35",
  ); // P36 S164
  await expect(page.locator("#history-panel-toggle")).toHaveAttribute("aria-expanded", "false"); // P15 S100
  await expect(page.locator("#site-permissions-toggle")).toHaveAttribute("aria-expanded", "false"); // P15 S101
  await expect(page.locator("#shell-settings-toggle")).toHaveAttribute("aria-expanded", "false"); // P15 S101
  await expect(page.locator("#history-panel-toggle")).toHaveAttribute("aria-haspopup", "dialog"); // P34 S158
  await expect(page.locator("#site-permissions-toggle")).toHaveAttribute("aria-haspopup", "dialog"); // P34 S158
  await expect(page.locator("#shell-settings-toggle")).toHaveAttribute("aria-haspopup", "dialog"); // P34 S158
  await expect(page.locator("#history-panel-toggle")).toHaveAttribute("aria-keyshortcuts", "Control+H"); // P35 S161
  await expect(page.locator("#site-permissions-toggle")).toHaveAttribute(
    "aria-keyshortcuts",
    "Control+Shift+E",
  ); // P35 S161
  await expect(page.locator("#shell-settings-toggle")).toHaveAttribute("aria-keyshortcuts", "Control+,"); // P35 S161
  await expect(page.locator("#history-panel")).toHaveAttribute("aria-hidden", "true"); // P15 S101
  await expect(page.locator("#site-permissions-panel")).toHaveAttribute("aria-hidden", "true"); // P15 S101
  await expect(page.locator("#shell-settings-panel")).toHaveAttribute("aria-hidden", "true"); // P15 S100
  await expect(page.locator("#history-panel")).toHaveAttribute("role", "region"); // P16 S104
  await expect(page.locator("#site-permissions-panel")).toHaveAttribute("role", "region"); // P16 S104
  await expect(page.locator("#shell-settings-panel")).toHaveAttribute("role", "region"); // P16 S104
  await expect(page.locator("#history-panel")).not.toHaveAttribute("aria-labelledby"); // P17 S107
  await expect(page.locator("#site-permissions-panel")).not.toHaveAttribute("aria-labelledby"); // P17 S107
  await expect(page.locator("#shell-settings-panel")).not.toHaveAttribute("aria-labelledby"); // P17 S107
  await expect(page.locator("#history-panel")).not.toHaveAttribute("aria-describedby"); // P18 S110
  await expect(page.locator("#site-permissions-panel")).not.toHaveAttribute("aria-describedby"); // P18 S110
  await expect(page.locator("#shell-settings-panel")).not.toHaveAttribute("aria-describedby"); // P18 S110
  await expect(page.locator("main.viewport")).not.toHaveAttribute("inert"); // P19 S113
  await expect(page.locator("#integration-panel")).not.toHaveAttribute("inert"); // P19 S113
  await expect(page.locator("#nav-error")).not.toHaveAttribute("inert"); // P22 S122
  await expect(page.locator("#render-status")).not.toHaveAttribute("inert"); // P22 S122
  await expect(page.locator("#find-bar")).not.toHaveAttribute("inert"); // P24 S128
  await expect(page.locator("#bookmark-bar")).not.toHaveAttribute("inert"); // P25 S131
  await expect(page.locator("#download-shelf-toolbar")).not.toHaveAttribute("inert"); // P26 S134
  await expect(page.locator("#download-shelf")).not.toHaveAttribute("inert"); // P26 S134
  await expect(page.locator(".tab-strip")).not.toHaveAttribute("inert"); // P27 S137
  await expect(page.locator("#omnibox")).not.toHaveAttribute("inert"); // P27 S137
  await expect(page.locator("#omnibox-suggestions")).not.toHaveAttribute("inert"); // P27 S137
  await expect(page.locator("#nav-form-chrome")).not.toHaveAttribute("inert"); // P28 S140
  await expect(page.locator("#nav-form-actions")).not.toHaveAttribute("inert"); // P28 S140
  await expect(page.locator("#chrome-panels")).not.toHaveAttribute("inert"); // P29 S143
  await expect(page.locator("#history-panel")).not.toHaveAttribute("inert"); // P30 S146
  await expect(page.locator("#site-permissions-panel")).not.toHaveAttribute("inert"); // P30 S146
  await expect(page.locator("#shell-settings-panel")).not.toHaveAttribute("inert"); // P30 S146
  await expect(page.locator("html")).not.toHaveAttribute("data-chrome-side-panel-open"); // P23 S125
  await expect(page.locator("#history-panel-toggle")).toBeVisible(); // P31 S149 option A wave baseline
  await expect(page.locator("html")).not.toHaveAttribute("data-chrome-a11y-theme"); // P32 S152

  await page.keyboard.press("Control+l");
  await expect(page.locator("#omnibox")).toBeFocused(); // P7 S64 omnibox tour

  await page.keyboard.press("Control+f");
  await expect(page.locator("#find-bar")).toBeVisible(); // P7 S65 find-in-page tour
  await page.keyboard.press("Escape");
  await expect(page.locator("#find-bar")).toHaveClass(/hidden/);

  await page.keyboard.press("Control+r");
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("refresh_tab"); // P7 S66 refresh tour

  await page.keyboard.press("Control+ArrowLeft");
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("shell_go_back"); // P7 S67 history back tour

  await page.keyboard.press("Control+ArrowRight");
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("shell_go_forward");

  await page.keyboard.press("Control+=");
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("shell_zoom_adjust");

  await page.keyboard.press("Control+-");
  await expect
    .poll(async () =>
      page.evaluate(() =>
        window.__keyboardTourInvokeLog.filter((c) => c === "shell_zoom_adjust").length,
      ),
    )
    .toBeGreaterThanOrEqual(2);

  await page.keyboard.press("Control+0");
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("shell_zoom_reset");

  await page.keyboard.press("Alt+Home");
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("shell_navigate_home"); // P7 S59 home shortcut tour

  await page.keyboard.press("Control+j");
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("focus_download_shelf"); // P7 S61 downloads shelf tour

  await page.keyboard.press("Control+h");
  await expect(page.locator("#history-panel")).not.toHaveClass(/hidden/); // P7 S60 history tour
  await expect(page.locator("#history-panel")).toHaveAttribute("role", "dialog"); // P16 S103
  await expect(page.locator("#history-panel")).toHaveAttribute("aria-modal", "true"); // P16 S103
  await expect(page.locator("#history-panel")).toHaveAttribute(
    "aria-labelledby",
    "history-panel-title",
  ); // P17 S106
  await expect(page.locator("#history-panel")).toHaveAttribute(
    "aria-describedby",
    "history-panel-desc",
  ); // P18 S109
  await expect(page.locator("main.viewport")).toHaveAttribute("inert", ""); // P19 S112
  await expect(page.locator("#integration-panel")).toHaveAttribute("inert", ""); // P19 S112
  await expect(page.locator("#nav-error")).toHaveAttribute("inert", ""); // P22 S121
  await expect(page.locator("#render-status")).toHaveAttribute("inert", ""); // P22 S121
  await expect(page.locator("#find-bar")).toHaveAttribute("inert", ""); // P24 S127
  await expect(page.locator("#bookmark-bar")).toHaveAttribute("inert", ""); // P25 S130
  await expect(page.locator("#download-shelf-toolbar")).toHaveAttribute("inert", ""); // P26 S133
  await expect(page.locator("#download-shelf")).toHaveAttribute("inert", ""); // P26 S133
  await expect(page.locator(".tab-strip")).toHaveAttribute("inert", ""); // P27 S136
  await expect(page.locator("#omnibox")).toHaveAttribute("inert", ""); // P27 S136
  await expect(page.locator("#omnibox-suggestions")).toHaveAttribute("inert", ""); // P27 S136
  await expect(page.locator("#nav-form-chrome")).toHaveAttribute("inert", ""); // P28 S139
  await expect(page.locator("#nav-form-actions")).toHaveAttribute("inert", ""); // P28 S139
  await expect(page.locator("#history-panel-toggle")).not.toHaveAttribute("inert"); // P28 S139
  await expect(page.locator("#site-permissions-toggle")).not.toHaveAttribute("inert"); // P28 S139
  await expect(page.locator("#shell-settings-toggle")).not.toHaveAttribute("inert"); // P28 S139
  await expect(page.locator("#chrome-panels")).toHaveAttribute("inert", ""); // P29 S142
  await expect(page.locator("#site-permissions-panel")).toHaveAttribute("inert", ""); // P30 S145
  await expect(page.locator("#shell-settings-panel")).toHaveAttribute("inert", ""); // P30 S145
  await expect(page.locator("#history-panel")).not.toHaveAttribute("inert"); // P30 S145
  await expect
    .poll(async () => page.evaluate(() => window.__chromeShellWavesSnapshot?.programOk))
    .toBe(true); // P49 S203
  await expect
    .poll(async () => page.evaluate(() => window.__chromeShellWavesSnapshot?.programWaveId))
    .toBe("shell-waves-program-v1"); // P49 S203
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("chrome_shell_waves_program_ok"); // P50 S206
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-shell-waves-program-wave",
    "shell-waves-program-v1",
  ); // P49 S203
  await expect(page.locator(".skip-link")).not.toHaveAttribute("inert"); // P32 S151
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-a11y-theme",
    "side-panel-focus-v1",
  ); // P32 S151
  await expect(page.locator("#chrome-side-panel-announcer")).toContainText("Geçmiş"); // P33 S155
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-side-panel-inert-wave",
    "option-a-p19-p30",
  ); // P39 S173
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-side-panel-a11y-wave",
    "side-panel-a11y-p32-p35",
  ); // P39 S173
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-side-panel-wave-markers-sync",
    "v1",
  ); // P42 S182
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-side-panel-open",
    "history-panel",
  ); // P23 S124
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("sync_side_panel_a11y"); // P14 S97 unified a11y sync
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("sync_side_panel_announcer"); // P33 S154
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("sync_side_panel_haspopup"); // P34 S157
  await expect(page.locator("#chrome-side-panel-announcer")).not.toHaveAttribute("inert"); // P34 S157
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("sync_side_panel_keyshortcuts"); // P35 S160
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("sync_side_panel_close_keyshortcuts"); // P37 S166
  await expect(page.locator("#history-panel")).toHaveAttribute("aria-hidden", "false"); // P13 S94
  await expect(page.locator("#site-permissions-panel")).toHaveAttribute("aria-hidden", "true"); // P13 S94
  await expect(page.locator("#history-panel-toggle")).toHaveAttribute("aria-expanded", "true"); // P12 S91
  await expect(page.locator("#history-panel-close")).toBeFocused(); // P11 S87 panel close focus
  await expect(page.locator("#history-panel-close")).toHaveAttribute("aria-keyshortcuts", "Escape"); // P37 S167
  await page.locator("#history-search").focus();
  await page.keyboard.press("Tab");
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog ?? []))
    .toContain("side_panel_tab_trap"); // P20 S115
  await page.keyboard.press("Escape");
  await expect(page.locator("#history-panel")).toHaveClass(/hidden/); // P10 S83 side panel escape
  await expect(page.locator("#history-panel")).toHaveAttribute("role", "region"); // P16 S103
  await expect(page.locator("#history-panel")).not.toHaveAttribute("aria-modal"); // P16 S103
  await expect(page.locator("#history-panel")).not.toHaveAttribute("aria-labelledby"); // P17 S106
  await expect(page.locator("#history-panel")).not.toHaveAttribute("aria-describedby"); // P18 S109
  await expect(page.locator("main.viewport")).not.toHaveAttribute("inert"); // P19 S112
  await expect(page.locator("#integration-panel")).not.toHaveAttribute("inert"); // P19 S112
  await expect(page.locator("#nav-error")).not.toHaveAttribute("inert"); // P22 S121
  await expect(page.locator("#render-status")).not.toHaveAttribute("inert"); // P22 S121
  await expect(page.locator("#find-bar")).not.toHaveAttribute("inert"); // P24 S127
  await expect(page.locator("#bookmark-bar")).not.toHaveAttribute("inert"); // P25 S130
  await expect(page.locator("#download-shelf-toolbar")).not.toHaveAttribute("inert"); // P26 S133
  await expect(page.locator("#download-shelf")).not.toHaveAttribute("inert"); // P26 S133
  await expect(page.locator(".tab-strip")).not.toHaveAttribute("inert"); // P27 S136
  await expect(page.locator("#omnibox")).not.toHaveAttribute("inert"); // P27 S136
  await expect(page.locator("#omnibox-suggestions")).not.toHaveAttribute("inert"); // P27 S136
  await expect(page.locator("#nav-form-chrome")).not.toHaveAttribute("inert"); // P28 S139
  await expect(page.locator("#nav-form-actions")).not.toHaveAttribute("inert"); // P28 S139
  await expect(page.locator("#chrome-panels")).not.toHaveAttribute("inert"); // P29 S142
  await expect(page.locator("#site-permissions-panel")).not.toHaveAttribute("inert"); // P30 S145
  await expect(page.locator("#shell-settings-panel")).not.toHaveAttribute("inert"); // P30 S145
  await expect(page.locator("html")).not.toHaveAttribute("data-chrome-a11y-theme"); // P32 S151
  await expect(page.locator("#chrome-side-panel-announcer")).toContainText("kapandı"); // P33 S155
  await expect(page.locator("html")).not.toHaveAttribute("data-chrome-side-panel-open"); // P23 S124
  await expect(page.locator("#history-panel")).toHaveAttribute("aria-hidden", "true"); // P13 S94
  await expect(page.locator("#history-panel-toggle")).toHaveAttribute("aria-expanded", "false"); // P12 S91
  await expect(page.locator("#history-panel-toggle")).toBeFocused(); // P11 S88 panel toggle focus restore

  await page.keyboard.press("Control+Shift+e");
  await expect(page.locator("#site-permissions-panel")).not.toHaveClass(/hidden/);
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("sync_side_panel_a11y"); // P14 S98 site perms a11y sync
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("shell_site_permissions_panel"); // site perms refresh after sync
  await expect(page.locator("#site-permissions-panel")).toHaveAttribute("aria-hidden", "false"); // P13 S94
  await expect(page.locator("#history-panel")).toHaveAttribute("aria-hidden", "true"); // P13 S94
  await expect(page.locator("#site-permissions-panel")).toHaveAttribute("role", "dialog"); // P16 S104
  await expect(page.locator("#site-permissions-panel")).toHaveAttribute("aria-modal", "true"); // P16 S104
  await expect(page.locator("#site-permissions-panel")).toHaveAttribute(
    "aria-labelledby",
    "site-permissions-panel-title",
  ); // P17 S107
  await expect(page.locator("#site-permissions-panel")).toHaveAttribute(
    "aria-describedby",
    "site-permissions-panel-desc",
  ); // P18 S110
  await expect(page.locator("main.viewport")).toHaveAttribute("inert", ""); // P19 S113
  await expect(page.locator("#integration-panel")).toHaveAttribute("inert", ""); // P19 S113
  await expect(page.locator("#nav-error")).toHaveAttribute("inert", ""); // P22 S122
  await expect(page.locator("#render-status")).toHaveAttribute("inert", ""); // P22 S122
  await expect(page.locator("#find-bar")).toHaveAttribute("inert", ""); // P24 S128
  await expect(page.locator("#bookmark-bar")).toHaveAttribute("inert", ""); // P25 S131
  await expect(page.locator("#download-shelf-toolbar")).toHaveAttribute("inert", ""); // P26 S134
  await expect(page.locator("#download-shelf")).toHaveAttribute("inert", ""); // P26 S134
  await expect(page.locator(".tab-strip")).toHaveAttribute("inert", ""); // P27 S137
  await expect(page.locator("#omnibox")).toHaveAttribute("inert", ""); // P27 S137
  await expect(page.locator("#omnibox-suggestions")).toHaveAttribute("inert", ""); // P27 S137
  await expect(page.locator("#nav-form-chrome")).toHaveAttribute("inert", ""); // P28 S140
  await expect(page.locator("#nav-form-actions")).toHaveAttribute("inert", ""); // P28 S140
  await expect(page.locator("#site-permissions-toggle")).not.toHaveAttribute("inert"); // P28 S140
  await expect(page.locator("#chrome-panels")).toHaveAttribute("inert", ""); // P29 S143
  await expect(page.locator("#history-panel")).toHaveAttribute("inert", ""); // P30 S146
  await expect(page.locator("#shell-settings-panel")).toHaveAttribute("inert", ""); // P30 S146
  await expect(page.locator("#site-permissions-panel")).not.toHaveAttribute("inert"); // P30 S146
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-a11y-theme",
    "side-panel-focus-v1",
  ); // P32 S152
  await expect(page.locator("#chrome-side-panel-announcer")).toContainText("izin"); // P33 S155
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-side-panel-open",
    "site-permissions-panel",
  ); // P23 S125
  await expect(page.locator("#history-panel")).toHaveAttribute("role", "region"); // P16 S104
  await expect(page.locator("#site-permissions-toggle")).toHaveAttribute("aria-expanded", "true"); // P12 S92
  await expect(page.locator("#site-permissions-panel-close")).toBeFocused(); // P11 S89 site perms focus
  await expect(page.locator("#site-permissions-panel-close")).toHaveAttribute(
    "aria-keyshortcuts",
    "Escape",
  ); // P38 S170
  await expect(page.locator("#site-permissions-rows select").first()).toBeVisible();
  await page.evaluate(() => {
    const panel = document.getElementById("site-permissions-panel");
    const selector = 'button:not([disabled]), select:not([disabled])';
    const nodes = panel?.querySelectorAll(selector);
    nodes?.[nodes.length - 1]?.focus();
  });
  await page.keyboard.press("Tab");
  await expect
    .poll(async () => {
      const log = await page.evaluate(() => window.__keyboardTourInvokeLog ?? []);
      return log[log.length - 1];
    })
    .toBe("side_panel_tab_trap"); // P21 S118
  await page.keyboard.press("Escape");
  await expect(page.locator("#site-permissions-panel")).toHaveClass(/hidden/); // P10 S83
  await expect(page.locator("#site-permissions-panel")).toHaveAttribute("role", "region"); // P16 S104
  await expect(page.locator("#site-permissions-panel")).not.toHaveAttribute("aria-modal"); // P16 S104
  await expect(page.locator("#site-permissions-panel")).not.toHaveAttribute("aria-labelledby"); // P17 S107
  await expect(page.locator("#site-permissions-panel")).not.toHaveAttribute("aria-describedby"); // P18 S110
  await expect(page.locator("main.viewport")).not.toHaveAttribute("inert"); // P19 S113
  await expect(page.locator("#integration-panel")).not.toHaveAttribute("inert"); // P19 S113
  await expect(page.locator("#nav-error")).not.toHaveAttribute("inert"); // P22 S122
  await expect(page.locator("#render-status")).not.toHaveAttribute("inert"); // P22 S122
  await expect(page.locator("#find-bar")).not.toHaveAttribute("inert"); // P24 S128
  await expect(page.locator("#bookmark-bar")).not.toHaveAttribute("inert"); // P25 S131
  await expect(page.locator("#download-shelf-toolbar")).not.toHaveAttribute("inert"); // P26 S134
  await expect(page.locator("#download-shelf")).not.toHaveAttribute("inert"); // P26 S134
  await expect(page.locator(".tab-strip")).not.toHaveAttribute("inert"); // P27 S137
  await expect(page.locator("#omnibox")).not.toHaveAttribute("inert"); // P27 S137
  await expect(page.locator("#omnibox-suggestions")).not.toHaveAttribute("inert"); // P27 S137
  await expect(page.locator("#nav-form-chrome")).not.toHaveAttribute("inert"); // P28 S140
  await expect(page.locator("#nav-form-actions")).not.toHaveAttribute("inert"); // P28 S140
  await expect(page.locator("#chrome-panels")).not.toHaveAttribute("inert"); // P29 S143
  await expect(page.locator("#history-panel")).not.toHaveAttribute("inert"); // P30 S146
  await expect(page.locator("#shell-settings-panel")).not.toHaveAttribute("inert"); // P30 S146
  await expect(page.locator("html")).not.toHaveAttribute("data-chrome-a11y-theme"); // P32 S152
  await expect(page.locator("html")).not.toHaveAttribute("data-chrome-side-panel-open"); // P23 S125
  await expect(page.locator("#site-permissions-toggle")).toHaveAttribute("aria-expanded", "false"); // P12 S92
  await expect(page.locator("#site-permissions-toggle")).toBeFocused(); // P11 S89
  await page.keyboard.press("Control+Shift+e");
  await expect(page.locator("#site-permissions-panel")).not.toHaveClass(/hidden/);
  await page.locator("#site-permissions-panel-close").click();
  await expect(page.locator("#site-permissions-panel")).toHaveClass(/hidden/); // P10 S84 close button
  await expect(page.locator("#site-permissions-toggle")).toHaveAttribute("aria-expanded", "false"); // P12 S92
  await expect(page.locator("#site-permissions-toggle")).toBeFocused(); // P11 S89
  await page.keyboard.press("Control+Shift+e");
  await expect(page.locator("#site-permissions-panel")).not.toHaveClass(/hidden/);
  await expect(page.locator("#site-permissions-rows select").first()).toBeVisible();
  await page.evaluate(() => {
    const panel = document.getElementById("site-permissions-panel");
    const selector = 'button:not([disabled]), select:not([disabled])';
    panel?.querySelector(selector)?.focus();
  });
  await page.keyboard.press("Shift+Tab");
  await expect
    .poll(async () => {
      const log = await page.evaluate(() => window.__keyboardTourInvokeLog ?? []);
      return log[log.length - 1];
    })
    .toBe("side_panel_tab_trap"); // P21 S119
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("shell_site_permissions_panel");

  await page.keyboard.press("Control+Shift+j");
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("shell_download_active_tab"); // P7 S62 active download tour

  await page.keyboard.press("Control+w");
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("close_tab");

  await page.keyboard.press("Control+,");
  await expect(page.locator("#shell-settings-panel")).not.toHaveClass(/hidden/); // P7 S63 settings tour
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("sync_side_panel_a11y"); // P14 S98 settings a11y sync
  await expect(page.locator("#shell-settings-panel")).toHaveAttribute("aria-hidden", "false"); // P13 S95
  await expect(page.locator("#site-permissions-panel")).toHaveAttribute("aria-hidden", "true"); // P13 S95
  const chromeVisualParity = await page.locator("html").getAttribute("data-chrome-visual-parity");
  if (chromeVisualParity === "1") {
    await expect(page.locator("#shell-settings-panel")).toHaveAttribute("role", "region"); // P16 S104 chrome parity
    await expect(page.locator("#shell-settings-panel")).not.toHaveAttribute("aria-modal"); // P16 S104
  } else {
    await expect(page.locator("#shell-settings-panel")).toHaveAttribute("role", "dialog"); // P16 S104
    await expect(page.locator("#shell-settings-panel")).toHaveAttribute("aria-modal", "true"); // P16 S104
  }
  await expect(page.locator("#shell-settings-panel")).toHaveAttribute(
    "aria-labelledby",
    "shell-settings-panel-title",
  ); // P17 S107
  await expect(page.locator("#shell-settings-panel")).toHaveAttribute(
    "aria-describedby",
    "shell-settings-panel-desc",
  ); // P18 S110
  if (chromeVisualParity === "1") {
    await expect(page.locator("main.viewport")).not.toHaveAttribute("inert"); // P19 chrome parity embed
    await expect(page.locator("#omnibox")).not.toHaveAttribute("inert"); // P27 chrome parity embed
    await expect(page.locator("#shell-settings-toggle")).not.toHaveAttribute("inert"); // P28 S140
  } else {
    await expect(page.locator("main.viewport")).toHaveAttribute("inert", ""); // P19 S113
    await expect(page.locator("#integration-panel")).toHaveAttribute("inert", ""); // P19 S113
    await expect(page.locator("#nav-error")).toHaveAttribute("inert", ""); // P22 S122
    await expect(page.locator("#render-status")).toHaveAttribute("inert", ""); // P22 S122
    await expect(page.locator("#find-bar")).toHaveAttribute("inert", ""); // P24 S128
    await expect(page.locator("#bookmark-bar")).toHaveAttribute("inert", ""); // P25 S131
    await expect(page.locator("#download-shelf-toolbar")).toHaveAttribute("inert", ""); // P26 S134
    await expect(page.locator("#download-shelf")).toHaveAttribute("inert", ""); // P26 S134
    await expect(page.locator(".tab-strip")).toHaveAttribute("inert", ""); // P27 S137
    await expect(page.locator("#omnibox")).toHaveAttribute("inert", ""); // P27 S137
    await expect(page.locator("#omnibox-suggestions")).toHaveAttribute("inert", ""); // P27 S137
    await expect(page.locator("#nav-form-chrome")).toHaveAttribute("inert", ""); // P28 S140
    await expect(page.locator("#nav-form-actions")).toHaveAttribute("inert", ""); // P28 S140
    await expect(page.locator("#shell-settings-toggle")).not.toHaveAttribute("inert"); // P28 S140
    await expect(page.locator("#chrome-panels")).toHaveAttribute("inert", ""); // P29 S143
    await expect(page.locator("#history-panel")).toHaveAttribute("inert", ""); // P30 S146
    await expect(page.locator("#site-permissions-panel")).toHaveAttribute("inert", ""); // P30 S146
  }
  await expect(page.locator("#shell-settings-panel")).not.toHaveAttribute("inert"); // P30 S146
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-a11y-theme",
    "side-panel-focus-v1",
  ); // P32 S152
  await expect(page.locator("#chrome-side-panel-announcer")).toContainText("Ayarlar"); // P33 S155
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-side-panel-open",
    "shell-settings-panel",
  ); // P23 S125
  await expect(page.locator("#site-permissions-panel")).toHaveAttribute("role", "region"); // P16 S104
  await expect(page.locator("#shell-settings-toggle")).toHaveAttribute("aria-expanded", "true"); // P12 S92
  await expect(page.locator("#shell-settings-panel-close")).toBeFocused(); // P11 S89 settings focus
  await expect(page.locator("#shell-settings-panel-close")).toHaveAttribute(
    "aria-keyshortcuts",
    "Escape",
  ); // P38 S170
  if (chromeVisualParity !== "1") {
    await page.evaluate(() => {
      const panel = document.getElementById("shell-settings-panel");
      const selector =
        'button:not([disabled]), input:not([disabled]), select:not([disabled]), textarea:not([disabled])';
      panel?.querySelector(selector)?.focus();
    });
    await page.keyboard.press("Shift+Tab");
    await expect
      .poll(async () => {
        const log = await page.evaluate(() => window.__keyboardTourInvokeLog ?? []);
        return log[log.length - 1];
      })
      .toBe("side_panel_tab_trap"); // P20 S116
  }
  if (chromeVisualParity === "1") {
    await expect(page.locator("#shell-settings-body")).toBeVisible(); // P9 chrome parity single-pane hub
    await expect(page.locator("#settings-search-input")).toBeVisible();
    await expect(page.locator(".shell-settings-category-btn").first()).toBeVisible();
  } else {
    await expect(page.locator("#shell-settings-shortcuts-group")).toBeVisible(); // P8 S70 shortcuts group
    await expect(
      page.locator("#shell-settings-shortcuts-group #settings-home-keyboard-shortcut"),
    ).toBeVisible(); // P8 S71 home shortcut in group
    await expect(page.locator("#shell-settings-profile-group")).toBeVisible(); // P8 S73 profile group
    await expect(page.locator("#shell-settings-appearance-group")).toBeVisible(); // P8 S74 appearance group
    await expect(
      page.locator("#shell-settings-appearance-group #settings-homepage"),
    ).toBeVisible();
    await expect(
      page.locator("#shell-settings-profile-group #settings-startup-mode"),
    ).toBeVisible();
    await expect(page.locator("#shell-settings-downloads-group")).toBeVisible(); // P8 S72 downloads group
    await expect(
      page.locator("#shell-settings-downloads-group #settings-download-failed-enter-retries"),
    ).toBeVisible();
    await expect(page.locator("#shell-settings-actions-group")).toBeVisible(); // P9 S76 actions group
    await expect(
      page.locator("#shell-settings-actions-group #shell-settings-save"),
    ).toBeVisible();
    await expect(page.locator("#shell-settings-body")).toBeVisible(); // P9 S77 scroll body
    await expect(
      page.locator("#shell-settings-body #shell-settings-profile-group"),
    ).toBeVisible();
    await expect(
      page.locator("#shell-settings-appearance-group ~ #shell-settings-shortcuts-group"),
    ).toBeVisible(); // P9 S78 section order
    await expect(
      page.locator("#shell-settings-shortcuts-group ~ #shell-settings-downloads-group"),
    ).toBeVisible();
    await expect(
      page.locator("#shell-settings-downloads-group ~ #shell-settings-profile-group"),
    ).toBeVisible();
    await expect(page.locator("#shell-settings-body #shell-settings-actions-group")).toHaveCount(0); // P9 S79 sticky save
  }
  if (chromeVisualParity === "1") {
    await expect(page.locator("#shell-settings-autosave-status, #shell-settings-save-status").first()).toBeAttached();
  } else {
    await expect(page.locator("#shell-settings-save")).toBeVisible();
    await expect(page.locator("#shell-settings-save-status")).toBeVisible(); // P9 S80 save status
    await page.keyboard.press("Control+Enter");
    await expect
      .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
      .toContain("shell_update_settings"); // P10 S85 ctrl+enter save
    await expect(page.locator("#shell-settings-save-status")).not.toBeEmpty();
  }
  await page.locator("#shell-settings-panel-close").click();
  await expect(page.locator("#shell-settings-panel")).toHaveClass(/hidden/); // P10 S84 close button
  await expect(page.locator("#shell-settings-panel")).toHaveAttribute("aria-hidden", "true"); // P13 S95
  await expect(page.locator("#shell-settings-toggle")).toHaveAttribute("aria-expanded", "false"); // P12 S92
  await expect(page.locator("#shell-settings-toggle")).toBeFocused(); // P11 S89
  await page.keyboard.press("Control+,");
  await expect(page.locator("#shell-settings-panel")).not.toHaveClass(/hidden/);
  await expect(page.locator("#shell-settings-panel")).toHaveAttribute("aria-hidden", "false"); // P13 S95
  await expect(page.locator("#shell-settings-toggle")).toHaveAttribute("aria-expanded", "true"); // P12 S92
  await page.keyboard.press("Escape");
  await expect(page.locator("#shell-settings-panel")).toHaveClass(/hidden/); // P10 S82 escape dismiss
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("sync_side_panel_a11y"); // P14 S98 settings dismiss a11y sync
  await expect(page.locator("#shell-settings-panel")).toHaveAttribute("aria-hidden", "true"); // P13 S95
  await expect(page.locator("#shell-settings-panel")).toHaveAttribute("role", "region"); // P16 S104
  await expect(page.locator("#shell-settings-panel")).not.toHaveAttribute("aria-modal"); // P16 S104
  await expect(page.locator("#shell-settings-panel")).not.toHaveAttribute("aria-labelledby"); // P17 S107
  await expect(page.locator("#shell-settings-panel")).not.toHaveAttribute("aria-describedby"); // P18 S110
  await expect(page.locator("main.viewport")).not.toHaveAttribute("inert"); // P19 S113
  await expect(page.locator("#integration-panel")).not.toHaveAttribute("inert"); // P19 S113
  await expect(page.locator("#nav-error")).not.toHaveAttribute("inert"); // P22 S122
  await expect(page.locator("#render-status")).not.toHaveAttribute("inert"); // P22 S122
  await expect(page.locator("#find-bar")).not.toHaveAttribute("inert"); // P24 S128
  await expect(page.locator("#bookmark-bar")).not.toHaveAttribute("inert"); // P25 S131
  await expect(page.locator("#download-shelf-toolbar")).not.toHaveAttribute("inert"); // P26 S134
  await expect(page.locator("#download-shelf")).not.toHaveAttribute("inert"); // P26 S134
  await expect(page.locator(".tab-strip")).not.toHaveAttribute("inert"); // P27 S137
  await expect(page.locator("#omnibox")).not.toHaveAttribute("inert"); // P27 S137
  await expect(page.locator("#omnibox-suggestions")).not.toHaveAttribute("inert"); // P27 S137
  await expect(page.locator("#nav-form-chrome")).not.toHaveAttribute("inert"); // P28 S140
  await expect(page.locator("#nav-form-actions")).not.toHaveAttribute("inert"); // P28 S140
  await expect(page.locator("#chrome-panels")).not.toHaveAttribute("inert"); // P29 S143
  await expect(page.locator("#history-panel")).not.toHaveAttribute("inert"); // P30 S146
  await expect(page.locator("#site-permissions-panel")).not.toHaveAttribute("inert"); // P30 S146
  await expect(page.locator("html")).not.toHaveAttribute("data-chrome-a11y-theme"); // P32 S152
  await expect(page.locator("html")).not.toHaveAttribute("data-chrome-side-panel-open"); // P23 S125
  await expect(page.locator("#shell-settings-toggle")).toHaveAttribute("aria-expanded", "false"); // P12 S92
  await expect(page.locator("#shell-settings-toggle")).toBeFocused(); // P11 S89

  await page.keyboard.press("Control+Shift+t");
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("shell_reopen_closed_tab"); // P7 S68 tab chord tour

  await page.keyboard.press("Control+Shift+p");
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("shell_toggle_pin_tab");

  await page.keyboard.press("Control+Shift+g");
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog))
    .toContain("shell_ungroup_active_tab");

  await page.locator(".skip-link").focus();
  await expect(page.locator(".skip-link")).toBeFocused();

  await page.locator("#nav-back").focus();
  await page.keyboard.press("Enter");
  await expect
    .poll(async () => page.evaluate(() => window.__keyboardTourInvokeLog.filter((c) => c === "shell_go_back").length))
    .toBeGreaterThanOrEqual(2);
});

test.describe("P6 S54 shortcut setting gates", () => {
  test.beforeEach(async ({ page }) => {
    const shellDisabledClose = structuredClone(MOCK_SHELL);
    shellDisabledClose.settings.close_tab_keyboard_shortcut = false;
    await page.addInitScript((shell) => {
      window.__keyboardTourInvokeLog = [];
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            window.__keyboardTourInvokeLog.push(cmd);
            return shell;
          },
        },
      };
    }, shellDisabledClose);
  });

  test("P6 S54 ignores Ctrl+W when close_tab_keyboard_shortcut is off", async ({ page }) => {
    await page.goto("/");
    await page.keyboard.press("Control+w");
    await expect
      .poll(async () =>
        page.evaluate(() =>
          window.__keyboardTourInvokeLog.filter((c) => c === "close_tab").length,
        ),
      )
      .toBe(0);
  });
});

test.describe("P7 S56 shortcut setting gates", () => {
  test.beforeEach(async ({ page }) => {
    const shellDisabledSitePerms = structuredClone(MOCK_SHELL);
    shellDisabledSitePerms.settings.site_permissions_keyboard_shortcut = false;
    await page.addInitScript((shell) => {
      window.__keyboardTourInvokeLog = [];
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            window.__keyboardTourInvokeLog.push(cmd);
            return shell;
          },
        },
      };
    }, shellDisabledSitePerms);
  });

  test("P7 S56 site_permissions_keyboard_shortcut is off", async ({
    page,
  }) => {
    await page.goto("/");
    await page.keyboard.press("Control+Shift+e");
    await expect(page.locator("#site-permissions-panel")).toHaveClass(/hidden/);
    await expect
      .poll(async () =>
        page.evaluate(() =>
          window.__keyboardTourInvokeLog.filter(
            (c) => c === "shell_site_permissions_panel",
          ).length,
        ),
      )
      .toBe(0);
  });
});

test.describe("P7 S57 shortcut setting gates", () => {
  test.beforeEach(async ({ page }) => {
    const shellDisabledZoom = structuredClone(MOCK_SHELL);
    shellDisabledZoom.settings.zoom_keyboard_shortcut = false;
    await page.addInitScript((shell) => {
      window.__keyboardTourInvokeLog = [];
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            window.__keyboardTourInvokeLog.push(cmd);
            return shell;
          },
        },
      };
    }, shellDisabledZoom);
  });

  test("P7 S57 zoom_keyboard_shortcut is off", async ({ page }) => {
    await page.goto("/");
    await page.keyboard.press("Control+=");
    await expect
      .poll(async () =>
        page.evaluate(() =>
          window.__keyboardTourInvokeLog.filter((c) => c === "shell_zoom_adjust").length,
        ),
      )
      .toBe(0);
  });
});

test.describe("P7 S58 shortcut setting gates", () => {
  test.beforeEach(async ({ page }) => {
    const shellDisabledHistoryNav = structuredClone(MOCK_SHELL);
    shellDisabledHistoryNav.settings.history_navigation_keyboard_shortcut = false;
    await page.addInitScript((shell) => {
      window.__keyboardTourInvokeLog = [];
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            window.__keyboardTourInvokeLog.push(cmd);
            return shell;
          },
        },
      };
    }, shellDisabledHistoryNav);
  });

  test("P7 S58 history_navigation_keyboard_shortcut is off", async ({ page }) => {
    await page.goto("/");
    await page.keyboard.press("Control+ArrowRight");
    await expect
      .poll(async () =>
        page.evaluate(() =>
          window.__keyboardTourInvokeLog.filter((c) => c === "shell_go_forward").length,
        ),
      )
      .toBe(0);
  });
});

test.describe("P7 S59 shortcut setting gates", () => {
  test.beforeEach(async ({ page }) => {
    const shellDisabledHome = structuredClone(MOCK_SHELL);
    shellDisabledHome.settings.home_keyboard_shortcut = false;
    await page.addInitScript((shell) => {
      window.__keyboardTourInvokeLog = [];
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            window.__keyboardTourInvokeLog.push(cmd);
            return shell;
          },
        },
      };
    }, shellDisabledHome);
  });

  test("P7 S59 home_keyboard_shortcut is off", async ({ page }) => {
    await page.goto("/");
    await page.keyboard.press("Alt+Home");
    await expect
      .poll(async () =>
        page.evaluate(() =>
          window.__keyboardTourInvokeLog.filter((c) => c === "shell_navigate_home").length,
        ),
      )
      .toBe(0);
  });
});

test.describe("P7 S60 shortcut setting gates", () => {
  test.beforeEach(async ({ page }) => {
    const shellDisabledHistory = structuredClone(MOCK_SHELL);
    shellDisabledHistory.settings.history_keyboard_shortcut = false;
    await page.addInitScript((shell) => {
      window.__keyboardTourInvokeLog = [];
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            window.__keyboardTourInvokeLog.push(cmd);
            return shell;
          },
        },
      };
    }, shellDisabledHistory);
  });

  test("P7 S60 history_keyboard_shortcut is off", async ({ page }) => {
    await page.goto("/");
    await expect(page.locator("#history-panel-toggle")).not.toHaveAttribute("aria-keyshortcuts"); // P35 S161
    await page.keyboard.press("Control+h");
    await expect(page.locator("#history-panel")).toHaveClass(/hidden/);
    await expect
      .poll(async () =>
        page.evaluate(() =>
          window.__keyboardTourInvokeLog.filter((c) => c === "shell_browsing_history").length,
        ),
      )
      .toBe(0);
  });
});

test.describe("P7 S61 shortcut setting gates", () => {
  test.beforeEach(async ({ page }) => {
    const shellDisabledShelf = structuredClone(MOCK_SHELL);
    shellDisabledShelf.settings.downloads_shelf_keyboard_shortcut = false;
    await page.addInitScript((shell) => {
      window.__keyboardTourInvokeLog = [];
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            window.__keyboardTourInvokeLog.push(cmd);
            return shell;
          },
        },
      };
    }, shellDisabledShelf);
  });

  test("P7 S61 downloads_shelf_keyboard_shortcut is off", async ({ page }) => {
    await page.goto("/");
    await page.keyboard.press("Control+j");
    await expect
      .poll(async () =>
        page.evaluate(() =>
          window.__keyboardTourInvokeLog.filter((c) => c === "focus_download_shelf").length,
        ),
      )
      .toBe(0);
  });
});

test.describe("P7 S62 shortcut setting gates", () => {
  test.beforeEach(async ({ page }) => {
    const shellDisabledActiveDownload = structuredClone(MOCK_SHELL);
    shellDisabledActiveDownload.settings.active_download_keyboard_shortcut = false;
    await page.addInitScript((shell) => {
      window.__keyboardTourInvokeLog = [];
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            window.__keyboardTourInvokeLog.push(cmd);
            return shell;
          },
        },
      };
    }, shellDisabledActiveDownload);
  });

  test("P7 S62 active_download_keyboard_shortcut is off", async ({ page }) => {
    await page.goto("/");
    await page.keyboard.press("Control+Shift+j");
    await expect
      .poll(async () =>
        page.evaluate(() =>
          window.__keyboardTourInvokeLog.filter((c) => c === "shell_download_active_tab").length,
        ),
      )
      .toBe(0);
  });
});

test.describe("P7 S63 shortcut setting gates", () => {
  test.beforeEach(async ({ page }) => {
    const shellDisabledSettings = structuredClone(MOCK_SHELL);
    shellDisabledSettings.settings.shell_settings_keyboard_shortcut = false;
    await page.addInitScript((shell) => {
      window.__keyboardTourInvokeLog = [];
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            window.__keyboardTourInvokeLog.push(cmd);
            return shell;
          },
        },
      };
    }, shellDisabledSettings);
  });

  test("P7 S63 shell_settings_keyboard_shortcut is off", async ({ page }) => {
    await page.goto("/");
    await page.keyboard.press("Control+,");
    await expect(page.locator("#shell-settings-panel")).toHaveClass(/hidden/);
  });
});

test.describe("P7 S64 shortcut setting gates", () => {
  test.beforeEach(async ({ page }) => {
    const shellDisabledOmnibox = structuredClone(MOCK_SHELL);
    shellDisabledOmnibox.settings.omnibox_keyboard_shortcut = false;
    await page.addInitScript((shell) => {
      window.__keyboardTourInvokeLog = [];
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            window.__keyboardTourInvokeLog.push(cmd);
            return shell;
          },
        },
      };
    }, shellDisabledOmnibox);
  });

  test("P7 S64 omnibox_keyboard_shortcut is off", async ({ page }) => {
    await page.goto("/");
    await page.locator("body").click();
    await page.keyboard.press("Control+l");
    await expect(page.locator("#omnibox")).not.toBeFocused();
  });
});

test.describe("P7 S65 shortcut setting gates", () => {
  test.beforeEach(async ({ page }) => {
    const shellDisabledFind = structuredClone(MOCK_SHELL);
    shellDisabledFind.settings.find_in_page_keyboard_shortcut = false;
    await page.addInitScript((shell) => {
      window.__keyboardTourInvokeLog = [];
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            window.__keyboardTourInvokeLog.push(cmd);
            return shell;
          },
        },
      };
    }, shellDisabledFind);
  });

  test("P7 S65 find_in_page_keyboard_shortcut is off", async ({ page }) => {
    await page.goto("/");
    await page.keyboard.press("Control+f");
    await expect(page.locator("#find-bar")).toHaveClass(/hidden/);
    await expect
      .poll(async () =>
        page.evaluate(() =>
          window.__keyboardTourInvokeLog.filter((c) => c === "shell_find_in_page").length,
        ),
      )
      .toBe(0);
  });
});

test.describe("P7 S66 shortcut setting gates", () => {
  test.beforeEach(async ({ page }) => {
    const shellDisabledRefresh = structuredClone(MOCK_SHELL);
    shellDisabledRefresh.settings.refresh_keyboard_shortcut = false;
    await page.addInitScript((shell) => {
      window.__keyboardTourInvokeLog = [];
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            window.__keyboardTourInvokeLog.push(cmd);
            return shell;
          },
        },
      };
    }, shellDisabledRefresh);
  });

  test("P7 S66 refresh_keyboard_shortcut is off", async ({ page }) => {
    await page.goto("/");
    await page.keyboard.press("Control+r");
    await expect
      .poll(async () =>
        page.evaluate(() =>
          window.__keyboardTourInvokeLog.filter((c) => c === "refresh_tab").length,
        ),
      )
      .toBe(0);
  });
});

test.describe("P7 S67 shortcut setting gates", () => {
  test.beforeEach(async ({ page }) => {
    const shellDisabledHistoryBack = structuredClone(MOCK_SHELL);
    shellDisabledHistoryBack.settings.history_navigation_keyboard_shortcut = false;
    await page.addInitScript((shell) => {
      window.__keyboardTourInvokeLog = [];
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            window.__keyboardTourInvokeLog.push(cmd);
            return shell;
          },
        },
      };
    }, shellDisabledHistoryBack);
  });

  test("P7 S67 history_navigation_keyboard_shortcut is off for back", async ({ page }) => {
    await page.goto("/");
    await page.keyboard.press("Control+ArrowLeft");
    await expect
      .poll(async () =>
        page.evaluate(() =>
          window.__keyboardTourInvokeLog.filter((c) => c === "shell_go_back").length,
        ),
      )
      .toBe(0);
  });
});

test.describe("P7 S68 shortcut setting gates", () => {
  test.beforeEach(async ({ page }) => {
    const shellDisabledTabChords = structuredClone(MOCK_SHELL);
    shellDisabledTabChords.settings.tab_shift_chord_keyboard_shortcut = false;
    await page.addInitScript((shell) => {
      window.__keyboardTourInvokeLog = [];
      window.__TAURI__ = {
        core: {
          invoke: async (cmd) => {
            window.__keyboardTourInvokeLog.push(cmd);
            return shell;
          },
        },
      };
    }, shellDisabledTabChords);
  });

  test("P7 S68 tab_shift_chord_keyboard_shortcut is off", async ({ page }) => {
    await page.goto("/");
    for (const combo of ["Control+Shift+t", "Control+Shift+p", "Control+Shift+g"]) {
      await page.keyboard.press(combo);
    }
    await expect
      .poll(async () =>
        page.evaluate(() => {
          const log = window.__keyboardTourInvokeLog;
          return (
            log.filter((c) => c === "shell_reopen_closed_tab").length +
            log.filter((c) => c === "shell_toggle_pin_tab").length +
            log.filter((c) => c === "shell_ungroup_active_tab").length
          );
        }),
      )
      .toBe(0);
  });
});
