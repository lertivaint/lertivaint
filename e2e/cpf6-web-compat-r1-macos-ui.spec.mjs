/**
 * CPF-6 program R1 — dürüst web uyumluluk Ayarlar metni (mock).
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
  await page.addInitScript(() => {
    localStorage.setItem("lertivaint-shell-developer-surface", "1");
  });
  await page.addInitScript((shell) => {
    window.__TAURI__ = {
      core: {
        invoke: async (cmd) => {
          if (cmd === "shell_web_compat_parity_status") {
            return {
              web_compat_cpf6_contract: "cpf6-web-compat-v1",
              baseline_contract: "cpf6-web-compat-baseline-v1",
              field_tier: "beta_daily",
              field_completeness_percent: 62,
              cpf6r0_catalog_contract: "cpf6r0-catalog-v1",
              fixture_catalog_ready: true,
              c9_fixture_floor_ready: true,
              golden_live_subset_ready: true,
              golden_fifty_catalog_ready: false,
              golden_live_url_count: 10,
              golden_smoke_url_count: 5,
              golden_live_target: 50,
              fixture_count: 120,
              fixture_category_count: 14,
              c9_fixture_min: 100,
              fixture_min_count: 50,
              settings_breakage_report_surface_ready: true,
              settings_wpt_subset_surface_ready: true,
              wpt_subset_count: 8,
              production_gate_ready: false,
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.94",
              content_mode: "iframe",
              cef_runtime_ready: false,
              cef_bundle_staged: false,
              sandbox_roadmap_phase: "CPF-5",
              smoke_urls: [],
            };
          }
          if (cmd === "shell_sandbox_parity_status") {
            return { platform_phase: "linux-capability-matrix", linux_seccomp_profile: "capability-only" };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-6 program R1 honest settings copy", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-cpf6-web-compat-field-r1", "1", {
    timeout: 15_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf6-field-tier", "beta_daily");
  await expect(page.locator("html")).toHaveAttribute("data-cpf6-field-completeness", "62");

  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).toContainText("%62", { timeout: 10_000 });
  await expect(engine).toContainText("günlük beta");
  await expect(engine).toContainText("Saha kapsamı");
  await expect(engine).toContainText("120");
  await expect(engine).toContainText("web-compat-technical");
});

test("CPF-6 consumer settings hide web-compat technical", async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.removeItem("lertivaint-shell-developer-surface");
  });
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf6-web-compat-consumer-surface",
    "cpf6-web-compat-consumer-surface-v1",
    { timeout: 15_000 },
  );
  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).not.toContainText("web-compat-technical", { timeout: 10_000 });
  await expect(engine).not.toContainText("Saha kapsamı");
});