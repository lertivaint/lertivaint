/**
 * CPF-4 Chrome %100 — W3 omnibox path highlight + öneri entity chip.
 */
import { test, expect } from "@playwright/test";

const MOCK_SHELL = {
  tabs: [
    {
      id: 1,
      title: "Example",
      location: "https://example.com/docs/api",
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
  active_location: "https://example.com/docs/api",
  bookmarks: [],
  find: { bar_open: false, match_count: 0, active_match: 0, query: "", renderer_sourced: false },
  zoom_factor: 1,
  tab_groups: { groups: [] },
  downloads: { item_count: 0, items: [] },
  settings: {},
};

const MOCK_SUGGESTIONS = {
  items: [
    {
      title: "Example API",
      url: "https://example.com/docs/api",
      source: "history",
    },
  ],
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript(({ shell, suggestions }) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_omnibox_suggestions") return suggestions;
          return shell;
        },
      },
    };
  }, { shell: MOCK_SHELL, suggestions: MOCK_SUGGESTIONS });
});

test("CPF-4 Chrome 100 W3 omnibox path + suggestions", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-cpf4-shell-chrome-100-w3-contract", "cpf4-shell-chrome-100-w3-v1");

  const omnibox = page.locator("#omnibox");
  await omnibox.fill("https://example.com/docs/api");
  await omnibox.dispatchEvent("input");
  const bar = page.locator("#address-bar");
  await expect(bar).toHaveClass(/omnibox-path-highlight-active/);
  await expect(bar).toHaveAttribute("data-cpf4-shell-chrome-100-omnibox-path", "/docs/api");

  await omnibox.fill("pizza recipes");
  await omnibox.dispatchEvent("input");
  await expect(page.locator(".omnibox-row")).toHaveAttribute("data-cpf4-shell-chrome-100-omnibox-mode", "search");

  await omnibox.fill("exam");
  await page.waitForFunction(
    () => typeof window.__lertivaRenderOmniboxSuggestionItems === "function",
    null,
    { timeout: 15_000 },
  );
  await page.evaluate(async () => {
    const payload = await window.__TAURI__.core.invoke("shell_omnibox_suggestions", {
      query: "exam",
      limit: 8,
    });
    window.__lertivaRenderOmniboxSuggestionItems(payload);
  });
  const entity = page.locator(".omnibox-suggestion-entity-history").first();
  await expect(entity).toBeVisible();
  await expect(page.locator(".omnibox-url-path").first()).toBeVisible();
});