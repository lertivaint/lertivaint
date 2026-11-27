/**
 * CPF-4 Chrome %100 — W6 çoklu pencere chrome + operatör yeşili.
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
  current_window_label: "explorer-secondary-1",
  primary_window_label: "main",
  max_window_cap: 8,
  new_window_chord: "Ctrl+Shift+N",
  secondary_persist_relpath: "profiles/default/windows/explorer-secondary-1/shell-state.json",
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript(({ shell, multiWindow }) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_multi_window_parity_status") return multiWindow;
          if (cmd === "shell_current_window_label") return multiWindow.current_window_label;
          return shell;
        },
      },
    };
  }, { shell: MOCK_SHELL, multiWindow: MOCK_MULTI_WINDOW });
});

test("CPF-4 Chrome 100 W6 secondary window chrome", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => typeof window.__lertivaSyncChromeShellChrome100W6Markers === "function",
    null,
    { timeout: 20_000 },
  );

  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w6-contract",
    "cpf4-shell-chrome-100-w6-v1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-windows-operator-green",
    "1",
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf4-shell-chrome-100-secondary-window", "1");
  await expect(page.locator(".chrome")).toHaveClass(/chrome-shell-secondary-window/);
  await expect(page.locator("#chrome-window-context-pill")).toHaveCount(0);
  await expect(page.locator('[data-shell-action="openNewWindow"]')).toHaveAttribute(
    "data-cpf4-shell-chrome-100-new-window",
    "1",
  );
});