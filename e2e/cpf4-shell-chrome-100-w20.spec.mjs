/**
 * CPF-4 Chrome %100 — W20 multi-window advanced parity.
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

const MOCK_MW_ADVANCED = {
  contract: "chrome-multi-window-advanced-v1",
  tab_between_windows_ready: true,
  window_preview_ready: true,
  w6_w10_bundle_ready: true,
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript(({ shell, multiWindow, mwAdv }) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_multi_window_parity_status") return multiWindow;
          if (cmd === "shell_multi_window_advanced_status") return mwAdv;
          if (cmd === "shell_current_window_label") return multiWindow.current_window_label;
          return shell;
        },
      },
    };
  }, { shell: MOCK_SHELL, multiWindow: MOCK_MULTI_WINDOW, mwAdv: MOCK_MW_ADVANCED });
});

test("CPF-4 Chrome 100 W20 multi-window advanced parity", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => typeof window.__lertivaSyncChromeShellChrome100W20Markers === "function",
    null,
    { timeout: 20_000 },
  );
  await page.evaluate(async (mwAdv, mw) => {
    window.__lertivaSyncChromeShellChrome100W20Markers?.(mwAdv, mw);
  }, MOCK_MW_ADVANCED, MOCK_MULTI_WINDOW);

  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w20-contract",
    "cpf4-shell-chrome-100-w20-v1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-tab-between-windows-ready",
    "1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-window-preview-ready",
    "1",
  );

  const pct = await page.evaluate(() =>
    document.documentElement.getAttribute("data-cpf4-shell-chrome-multi-window-advanced-parity-percent"),
  );
  expect(Number(pct)).toBeGreaterThanOrEqual(100);

  await page.locator("#chrome-overflow-toggle").click();
  const targets = page.locator("#chrome-window-roster-targets [data-window-label]");
  await expect(targets).toHaveCount(1);
  await expect(targets.first()).toHaveAttribute("data-window-label", "explorer-secondary-1");

  await targets.first().hover();
  await page.waitForTimeout(450);
  const preview = page.locator("#chrome-window-hover-preview");
  await expect(preview).not.toHaveClass(/hidden/);
});