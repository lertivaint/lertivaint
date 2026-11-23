/**
 * CPF-11 program R1 — dürüst Lertiva Ayarlar metni (mock).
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
          if (cmd === "shell_lertiva_parity_status") {
            return {
              lertiva_cpf11_contract: "cpf11-lertiva-v1",
              deep_link_scheme: "lertiva",
              product_ids: ["zip", "arc", "page"],
              required_handler_count: 3,
              registered_handler_count: 3,
              zip_arc_page_registered: true,
              zip_arc_page_contract_ready: true,
              integration_server_auth: false,
              object_store_presign_prod: false,
              production_gate_ready: false,
            };
          }
          if (cmd === "shell_engine_status") {
            return {
              app_version: "0.0.94",
              content_mode: "iframe",
              cef_runtime_ready: false,
              cef_bundle_staged: false,
              sandbox_roadmap_phase: "CPF-11",
              smoke_urls: [],
            };
          }
          if (cmd === "shell_snapshot") return shell;
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("CPF-11 program R1 honest settings copy", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-cpf11-lertiva-field-r1", "1", {
    timeout: 15_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf11-field-tier", "beta_daily");

  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).toContainText("günlük beta", { timeout: 10_000 });
  await expect(engine).toContainText("Lertiva saha kapsamı");
  await expect(engine).toContainText("zip, arc, page");
  await expect(engine).toContainText("lertiva-technical");
  await expect(engine).toContainText("handlers=3/3");
});

test("CPF-11 consumer settings hide lertiva technical", async ({ page }) => {
  await page.addInitScript(() => {
    localStorage.removeItem("lertivaint-shell-developer-surface");
  });
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf11-lertiva-consumer-surface",
    "cpf11-lertiva-consumer-surface-v1",
    { timeout: 15_000 },
  );
  await page.locator("#shell-profile-badge").click();
  const engine = page.locator("#settings-engine-status");
  await expect(engine).not.toContainText("lertiva-technical", { timeout: 10_000 });
  await expect(engine).not.toContainText("Lertiva saha kapsamı");
});