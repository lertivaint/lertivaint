/**
 * CPF-8R-0 — DevTools catalog bootstrap + settings row.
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
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_devtools_parity_status") {
            return {
              devtools_cpf8_contract: "cpf8-devtools-v1",
              cpf8r0_catalog_contract: "cpf8r0-catalog-v1",
              inspect_fixture_catalog_ready: true,
              secure_defaults_floor_ready: true,
              c11_fixture_floor_ready: true,
              settings_engine_surface_ready: true,
              default_devtools_port: 9222,
              inspect_fixture_url: "https://example.com/",
              inspect_fixture_selector: "h1",
              defaults_secure_when_off: true,
              enabled: false,
              localhost_only: true,
              production_gate_ready: false,
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-8R-0 catalog markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf8r0-catalog-contract",
    "cpf8r0-catalog-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf8-inspect-fixture-catalog-ready", "1");
  await expect(page.locator("html")).toHaveAttribute("data-cpf8-dev-tools-secure-default", "1");

  await page.locator("#shell-profile-badge").click();
  await expect(page.locator("#settings-engine-status")).toContainText("CPF-8 port=9222", {
    timeout: 10_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf8r0-settings-surface", "1");
});