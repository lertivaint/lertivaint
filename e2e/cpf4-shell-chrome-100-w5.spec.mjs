/**
 * CPF-4 Chrome %100 — W5 profil rozeti + ayar arama hub.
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
  shell_profiles: { active_profile_id: "work", profiles: [{ id: "work", label: "Work" }] },
};

const MOCK_PROFILES_PARITY = {
  cpf4r4_profiles_contract: "cpf4r4-profiles-v1",
  settings_search_ready: true,
  profile_directory_isolation_ready: true,
  settings_security_hub_ready: true,
  startup_mode_persistence_ready: true,
  active_profile_id: "work",
  startup_mode: "restore_last_session",
};

test.beforeEach(async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.addInitScript(({ shell, profilesParity }) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_snapshot") return shell;
          if (cmd === "shell_profiles_parity_status") return profilesParity;
          if (cmd === "shell_current_window_label") return "main";
          return shell;
        },
      },
    };
  }, { shell: MOCK_SHELL, profilesParity: MOCK_PROFILES_PARITY });
});

test("CPF-4 Chrome 100 W5 profiles and settings search", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => typeof window.__lertivaSyncShellChromeView === "function",
    null,
    { timeout: 20_000 },
  );
  await page.evaluate(async () => {
    const shell = await window.__TAURI__.core.invoke("shell_snapshot");
    window.__lertivaSyncShellChromeView(shell);
  });

  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-w5-contract",
    "cpf4-shell-chrome-100-w5-v1",
  );
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-profiles-operator-green",
    "1",
  );

  const badge = page.locator("#shell-profile-badge");
  await expect(badge).toHaveAttribute("data-cpf4-shell-chrome-100-profile", "work");
  await expect(badge).toHaveClass(/shell-profile-badge-named/);

  await page.locator("#shell-settings-toggle").click();
  await expect(page.locator("#shell-settings-panel")).not.toHaveClass(/hidden/);

  const search = page.locator("#settings-search-input");
  await expect(search).toHaveAttribute("data-cpf4-shell-chrome-100-settings-search", "1");

  await search.fill("zoom");
  await search.dispatchEvent("input");
  await expect(page.locator("#shell-settings-appearance-group")).toHaveAttribute(
    "data-settings-search-visible",
    "1",
  );

  await search.fill("zzzznomatch");
  await search.dispatchEvent("input");
  await expect(page.locator("#settings-search-empty")).toBeVisible();
});