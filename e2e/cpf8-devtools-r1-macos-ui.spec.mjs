/**
 * CPF-8 program R1 — dürüst DevTools Ayarlar metni (mock).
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
    try {
      localStorage.setItem("lertivaint-shell-developer-surface", "1");
    } catch {
      /* private mode */
    }
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_devtools_parity_status") {
            return {
              devtools_cpf8_contract: "cpf8-devtools-v1",
              baseline_contract: "cpf8-devtools-baseline-v1",
              field_tier: "beta_daily",
              field_completeness_percent: 75,
              cpf8r0_catalog_contract: "cpf8r0-catalog-v1",
              inspect_fixture_catalog_ready: true,
              secure_defaults_floor_ready: true,
              c11_fixture_floor_ready: true,
              settings_engine_surface_ready: true,
              default_port: 9222,
              inspect_fixture_url: "https://example.com/",
              inspect_fixture_selector: "h1",
              defaults_secure_when_off: true,
              enabled: false,
              localhost_only: true,
              ui_acknowledged: false,
              strict_enabled: false,
              production_gate_ready: false,
            };
          }
          if (cmd === "shell_engine_status") {
            return { app_version: "0.0.94", content_mode: "iframe", smoke_urls: [] };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-8 program R1 honest settings copy", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-cpf8-dev-tools-field-r1", "1", {
    timeout: 15_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf8-field-tier", "beta_daily");
  await expect(page.locator("html")).toHaveAttribute("data-cpf8-field-completeness", "75");

  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).toContainText("%75", { timeout: 10_000 });
  await expect(engine).toContainText("günlük beta");
  await expect(engine).toContainText("DevTools saha kapsamı");
  await expect(engine).toContainText("h1");
  await expect(engine).toContainText("devtools-technical");
  await expect(engine).toContainText("port=9222");
});

test("CPF-8 consumer settings hide devtools technical", async ({ page }) => {
  await page.addInitScript(() => {
    try {
      localStorage.removeItem("lertivaint-shell-developer-surface");
    } catch {
      /* private mode */
    }
  });
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf8-devtools-consumer-surface",
    "cpf8-devtools-consumer-surface-v1",
    { timeout: 15_000 },
  );
  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).not.toContainText("devtools-technical", { timeout: 10_000 });
  await expect(engine).not.toContainText("port=9222");
});