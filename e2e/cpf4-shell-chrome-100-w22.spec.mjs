/**
 * CPF-4 Chrome %100 — W22 core-four felt + product polish markers.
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
      title: "Docs",
      location: "https://docs.example/",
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
  can_go_forward: false,
  active_location: "https://example.com/",
  bookmarks: [],
  bookmark_bar: [],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: { item_count: 0, items: [] },
  settings: { bookmark_bar_visible: true },
  shell_profiles: { active_profile_id: "default", profiles: [{ id: "default", label: "Default" }] },
};

const MOCK_FELT = {
  contract: "chrome-core-four-felt-v1",
  core_four_felt_ready: true,
  golden_eight_percent: 88,
  golden_eight_stamp_ready: false,
  mac_core_four_signoff_ready: false,
  omnibox_live_search_ready: true,
  tab_overflow_thumbnail_ready: true,
  a11y_platform_matrix_ready: true,
  product_polish_ready: true,
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript(({ shell, felt }) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_core_felt_w22_status") return felt;
          if (cmd === "shell_omnibox_suggestions") {
            return { items: [{ label: "Example", url: "https://example.com/" }] };
          }
          return shell;
        },
      },
    };
  }, { shell: MOCK_SHELL, felt: MOCK_FELT });
});

test("CPF-4 Chrome 100 W22 core-four felt markers", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => typeof window.__lertivaSyncShellChromeView === "function",
    null,
    { timeout: 20_000 },
  );

  await page.evaluate(async () => {
    const shell = await window.__TAURI__.core.invoke("shell_snapshot");
    window.__lertivaSyncShellChromeView(shell);
    const root = document.documentElement;
    root.setAttribute("data-cpf4-shell-chrome-tab-advanced-parity-percent", "100");
    root.setAttribute("data-cpf4-shell-chrome-omnibox-advanced-parity-percent", "100");
    root.setAttribute("data-cpf4-shell-chrome-session-advanced-parity-percent", "100");
    root.setAttribute("data-cpf4-shell-chrome-a11y-advanced-parity-percent", "100");
    root.dataset.cpf4r0GoldenEightPercent = "88";
    window.__lertivaSyncChromeShellChrome100W22Markers();
  });

  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w22-contract",
    "cpf4-shell-chrome-100-w22-v1",
  );

  const coreFour = await page.evaluate(() =>
    document.documentElement.getAttribute("data-cpf4-shell-core-four-parity-percent"),
  );
  expect(Number(coreFour)).toBe(100);

  await expect(page.locator("#chrome-a11y-platform-matrix .chrome-a11y-platform-row")).toHaveCount(4);
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-omnibox-live-search-ready",
    "1",
  );
});