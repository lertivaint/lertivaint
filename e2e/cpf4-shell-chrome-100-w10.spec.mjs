/**
 * CPF-4 Chrome %100 — W10 çoklu pencere golden roster.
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
  current_window_label: "main",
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

test("CPF-4 Chrome 100 W10 multi-window golden roster", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => typeof window.__lertivaSyncChromeShellChrome100W10Markers === "function",
    null,
    { timeout: 20_000 },
  );
  await page.evaluate(async () => {
    const mw = await window.__TAURI__.core.invoke("shell_multi_window_parity_status");
    window.__lertivaSyncChromeShellChrome100W10Markers(mw);
  });

  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w10-contract",
    "cpf4-shell-chrome-100-w10-v1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-multi-window-golden-operator-green",
    "1",
  );

  await page.locator("#chrome-overflow-toggle").click();
  const roster = page.locator("#chrome-multi-window-golden-roster");
  await expect(roster).toBeVisible();
  await expect(page.locator("#chrome-window-roster-summary")).toContainText("2");
  await expect(page.locator("#chrome-window-roster-summary")).toContainText("main");
  await expect(page.locator("#chrome-window-roster-persist")).toContainText(
    "explorer-secondary-1/shell-state.json",
  );
  await expect(page.locator("#chrome-window-golden-flow")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-golden-flow-ready",
    "1",
  );
});