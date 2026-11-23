/**
 * CPF-6R-2 — breakage report bootstrap + settings report bit.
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
          if (cmd === "shell_web_compat_parity_status") {
            return {
              web_compat_cpf6_contract: "cpf6-web-compat-v1",
              cpf6r0_catalog_contract: "cpf6r0-catalog-v1",
              cpf6r1_golden_smoke_contract: "cpf6r1-golden-smoke-v1",
              cpf6r2_breakage_report_contract: "cpf6r2-breakage-v1",
              fixture_count: 100,
              fixture_category_count: 12,
              golden_live_url_count: 10,
              golden_smoke_url_count: 10,
              breakage_report_template_ready: true,
              settings_breakage_report_surface_ready: true,
              breakage_report_url:
                "https://github.com/lertivaint/lertivaint/issues/new?template=web-compat-regression.yml",
              golden_live_urls: [],
              settings_golden_smoke_links_ready: false,
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.96",
              content_mode: "iframe",
              cef_runtime_ready: false,
              smoke_urls: [],
              sandbox_roadmap_phase: "CPF-5",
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

test("CPF-6R-2 breakage report markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf6r2-breakage-report-contract",
    "cpf6r2-breakage-v1",
    { timeout: 15_000 },
  );
  await expect(page.locator("html")).toHaveAttribute("data-cpf6-breakage-report-ready", "1");

  await page.locator("#shell-profile-badge").click();
  await expect(page.locator("#settings-engine-status")).toContainText("report=1", {
    timeout: 10_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf6r2-settings-surface", "1");
});