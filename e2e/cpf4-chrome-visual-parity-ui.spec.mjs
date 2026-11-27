/**
 * CPF-4 Chrome görsel parity — overflow + ayarlar bootstrap işaretçileri.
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
          if (cmd === "shell_snapshot" || cmd === "shell_update_settings") {
            return shell;
          }
          if (cmd === "shell_reset_shell_settings") {
            return {
              ...shell,
              settings: {
                memory_saver_enabled: false,
                preload_pages_enabled: true,
              },
            };
          }
          if (cmd === "shell_engine_status") {
            return { app_version: "0.0.40" };
          }
          if (cmd === "shell_build_identity") {
            return { ui_main_cache_query: "0.0.142-secondary-window-chrome-parity-7ba5" };
          }
          if (cmd === "shell_open_default_browser_settings" || cmd === "shell_open_external_url") {
            return null;
          }
          return shell;
        },
      },
    };
  }, BASE_SHELL);
});

test("Chrome visual parity markers", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-chrome-visual-parity", "1", {
    timeout: 15_000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-cpf4-chrome-visual-parity-ready", "1");
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-chrome-visual-parity-contract",
    "cpf4-chrome-visual-parity-v1",
  );
});

test("Chrome catalog overflow opens light menu", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("#toolbar-trailing")).toBeHidden();
  await page.locator("#chrome-overflow-toggle").click();
  const menu = page.locator("#chrome-overflow-menu");
  await expect(menu).toBeVisible();
  await expect(menu.locator("#chrome-overflow-default-browser-promo")).toBeVisible();
  await expect(menu.locator('[data-shell-action="openDefaultBrowserSettings"]')).toBeVisible();
  await expect(menu.locator('[data-shell-action="newTab"]')).toBeVisible();
  await expect(menu.locator('[data-chrome-menu-accel="newTab"]')).not.toBeEmpty();
  await expect(menu.locator('[data-shell-action="home"]')).toBeVisible();
  await expect(menu.locator('[data-shell-action="tabPinActive"]')).toBeVisible();
  await expect(menu.locator("#chrome-overflow-product-ribbon")).not.toBeEmpty();
});

test("Secondary toolbar icons stay in overflow menu only", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("#nav-home")).toBeHidden();
  await expect(page.locator("#history-panel-toggle")).toBeHidden();
  await expect(page.locator("#shell-settings-toggle")).toBeHidden();
});

test("Profile badge opens Chrome-style profile menu and toggles closed", async ({ page }) => {
  await page.goto("/");
  const badge = page.locator("#shell-profile-badge");
  const menu = page.locator("#chrome-profile-menu");
  await badge.click();
  await expect(menu).toBeVisible();
  await expect(menu.locator('[data-profile-settings="shell-settings-autofill-group"]')).toBeVisible();
  await badge.click();
  await expect(menu).toBeHidden();
});

test("Settings panel is viewport-embedded full-bleed surface", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  const parentTag = await page.locator("#shell-settings-panel").evaluate(
    (el) => el.parentElement?.tagName ?? "",
  );
  expect(parentTag).toBe("MAIN");
  const position = await page.locator("#shell-settings-panel").evaluate((el) => getComputedStyle(el).position);
  expect(["absolute", "fixed"]).toContain(position);
  await expect(page.locator("#shell-settings-panel")).toHaveCSS("border-radius", "0px");
  await expect(page.locator("#shell-settings-panel-title")).toBeHidden();
});

test("Settings embed keeps tab strip and omnibox visible", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  await expect(page.locator("#shell-settings-panel")).toBeVisible();
  await expect(page.locator(".tab-strip")).toBeVisible();
  await expect(page.locator("#omnibox")).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute("data-chrome-settings-embed", "1");
  const headerZ = await page.locator("header.chrome").evaluate(
    (el) => getComputedStyle(el).zIndex,
  );
  expect(Number.parseInt(headerZ, 10)).toBeGreaterThanOrEqual(27001);
  const chromeActive = await page.evaluate(() => {
    const strip = document.querySelector(".tab-strip");
    const omnibox = document.getElementById("omnibox");
    return Boolean(strip && !strip.hasAttribute("inert") && omnibox && !omnibox.hasAttribute("inert"));
  });
  expect(chromeActive).toBe(true);
  const layout = await page.evaluate(() => {
    const panel = document.getElementById("shell-settings-panel");
    const strip = document.querySelector(".tab-strip");
    const omnibox = document.getElementById("omnibox");
    if (!panel || !strip || !omnibox) return null;
    const panelBox = panel.getBoundingClientRect();
    const stripBox = strip.getBoundingClientRect();
    const omniboxBox = omnibox.getBoundingClientRect();
    return {
      panelTop: panelBox.top,
      stripBottom: stripBox.bottom,
      omniboxBottom: omniboxBox.bottom,
      viewportMount: panel.dataset.chromeSettingsViewportMount === "1",
      parentTag: panel.parentElement?.tagName ?? "",
    };
  });
  expect(layout).not.toBeNull();
  expect(layout.parentTag).toBe("MAIN");
  expect(layout.viewportMount).toBe(true);
  expect(layout.panelTop).toBeGreaterThanOrEqual(layout.stripBottom - 1);
  expect(layout.panelTop).toBeGreaterThanOrEqual(layout.omniboxBottom - 1);
  await expect(page.locator("#chrome-settings-depth-chip")).toBeHidden();
});

test("Settings sidebar shows one category at a time", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  await expect(page.locator("#shell-settings-appearance-group")).toBeVisible();
  await expect(page.locator("#shell-settings-appearance-group")).toHaveAttribute(
    "data-settings-search-visible",
    "1",
  );
  await expect(page.locator("#shell-settings-system-group")).toBeHidden();
  await page.locator('#shell-settings-category-nav [data-settings-category="system"]').click();
  await expect(page.locator("#shell-settings-system-group")).toBeVisible();
  await expect(page.locator("#shell-settings-appearance-group")).toBeHidden();
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-settings-active-pane",
    "shell-settings-system-group",
  );
});

test("Chrome settings S4 languages controls", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  await page.locator('#shell-settings-category-nav [data-settings-category="languages"]').click();
  await expect(page.locator("#settings-ui-language")).toBeVisible();
  await expect(page.locator("#settings-spellcheck")).toBeChecked();
  await expect(page.locator("html")).toHaveAttribute("data-cpf4-settings-tree-s4-ready", "1");
});

test("Chrome settings S6 accessibility controls", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  await page.locator('#shell-settings-category-nav [data-settings-category="accessibility"]').click();
  await expect(page.locator("#settings-enhanced-focus-rings")).toBeChecked();
  await expect(page.locator("#settings-force-reduced-motion")).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute("data-cpf4-settings-tree-s6-ready", "1");
});

test("Chrome settings S5 misc depth controls", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  await page.locator('#shell-settings-category-nav [data-settings-category="default-browser"]').click();
  await expect(page.locator("#shell-settings-open-default-browser")).toBeVisible();
  await page.locator('#shell-settings-category-nav [data-settings-category="performance"]').click();
  await expect(page.locator("#settings-memory-saver")).toBeVisible();
  await expect(page.locator("#settings-preload-pages")).toBeChecked();
  await page.locator('#shell-settings-category-nav [data-settings-category="reset"]').click();
  await expect(page.locator("#shell-settings-reset-to-defaults")).toBeVisible();
  await page.locator('#shell-settings-category-nav [data-settings-category="about"]').click();
  await expect(page.locator("#settings-about-version")).toBeVisible();
  await expect(page.locator("#shell-settings-about-check-updates")).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute("data-cpf4-settings-tree-s5-ready", "1");
});

test("Chrome settings account and autofill S3 controls", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  await page.locator('#shell-settings-category-nav [data-settings-category="account"]').click();
  await expect(page.locator("#settings-account-active-profile")).toBeVisible();
  await expect(page.locator("#shell-settings-open-vitrin")).toBeVisible();
  await page.locator('#shell-settings-category-nav [data-settings-category="autofill"]').click();
  await expect(page.locator("#settings-autofill-enabled")).toBeVisible();
  await expect(page.locator("#settings-offer-save-passwords")).toBeVisible();
});

test("Chrome settings privacy S2 depth controls", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  await page.locator('#shell-settings-category-nav [data-settings-category="privacy"]').click();
  await expect(page.locator("#settings-third-party-cookies-policy")).toBeVisible();
  await expect(page.locator("#settings-send-do-not-track")).toBeVisible();
  await expect(page.locator("#shell-settings-clear-browsing-data")).toBeVisible();
  await expect(page.locator('[data-chrome-settings-card="privacy-cookies"]')).toBeVisible();
});

test("Chrome settings tree v2 skeleton categories open", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  await page.locator('#shell-settings-category-nav [data-settings-category="search-engine"]').click();
  await expect(page.locator("#settings-search-engine")).toBeVisible();
  await page.locator('#shell-settings-category-nav [data-settings-category="startup"]').click();
  await expect(page.locator("#settings-startup-mode")).toBeVisible();
  await expect(
    page.locator('#settings-startup-mode option[value="open_startup_pages"]'),
  ).toHaveCount(1);
});

test("Profile settings use Chrome parity cards and controls", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  await page.locator('#shell-settings-category-nav [data-settings-category="profile"]').click();
  await expect(page.locator("#shell-settings-profile-group")).toBeVisible();
  await expect(page.locator('[data-chrome-settings-card="profile"]')).toBeVisible();
  await expect(page.locator("#settings-profile")).toHaveClass(/chrome-settings-select/);
  await expect(page.locator("#settings-profile-storage-copy")).toHaveClass(/chrome-settings-btn-secondary/);
  await expect(page.locator("#shell-profile-create")).toHaveClass(/chrome-settings-btn-primary/);
  await expect(page.locator("#settings-profile-summary")).toBeVisible();
  await expect(page.locator("#settings-profile-summary-extensions")).toBeVisible();
  await expect(page.locator("#shell-profile-export-bundle")).toBeVisible();
});

test("Chrome parity settings autosave without manual Save footer", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  await expect(page.locator("#shell-settings-actions-group")).toHaveCSS("display", "none");
  await page.locator('#shell-settings-category-nav [data-settings-category="system"]').click();
  const continueBg = page.locator("#settings-continue-background");
  await continueBg.setChecked(!((await continueBg.isChecked())));
  await expect(page.locator("#shell-settings-save-status")).toHaveText(/Kaydedildi|Saved/, {
    timeout: 5000,
  });
});

test("System toggles autosave without covering omnibox", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  await page.locator('#shell-settings-category-nav [data-settings-category="system"]').click();
  const layoutBefore = await page.evaluate(() => {
    const panel = document.getElementById("shell-settings-panel");
    const omnibox = document.getElementById("omnibox");
    if (!panel || !omnibox) return null;
    return {
      panelTop: panel.getBoundingClientRect().top,
      omniboxBottom: omnibox.getBoundingClientRect().bottom,
      position: getComputedStyle(panel).position,
    };
  });
  expect(layoutBefore?.position).toBe("absolute");
  await page.locator("#settings-continue-background").click();
  await page.waitForTimeout(600);
  await expect(page.locator(".tab-strip")).toBeVisible();
  await expect(page.locator("#omnibox")).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute(
    "data-chrome-side-panel-open",
    "shell-settings-panel",
  );
  await expect(page.locator("html")).toHaveAttribute("data-chrome-settings-embed", "1");
  const layoutAfter = await page.evaluate(() => {
    const panel = document.getElementById("shell-settings-panel");
    const omnibox = document.getElementById("omnibox");
    if (!panel || !omnibox) return null;
    return {
      panelTop: panel.getBoundingClientRect().top,
      omniboxBottom: omnibox.getBoundingClientRect().bottom,
      position: getComputedStyle(panel).position,
      viewportMount: panel.dataset.chromeSettingsViewportMount === "1",
    };
  });
  expect(layoutAfter?.position).toBe("absolute");
  expect(layoutAfter?.viewportMount).toBe(true);
  expect(layoutAfter.panelTop).toBeGreaterThanOrEqual(layoutAfter.omniboxBottom - 1);
  expect(layoutAfter.panelTop).toBeGreaterThanOrEqual(layoutBefore.panelTop - 2);
});

test("Hardware acceleration toggle offers relaunch when pending", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openShellSettingsPanel"]').click();
  await page.locator('#shell-settings-category-nav [data-settings-category="system"]').click();
  const hw = page.locator("#settings-hardware-accel");
  await hw.setChecked(!(await hw.isChecked()));
  await expect(page.locator("#shell-settings-hw-accel-relaunch")).toBeVisible({
    timeout: 5000,
  });
  await expect(page.locator("html")).toHaveAttribute("data-chrome-settings-hw-accel-pending", "1");
});

test("Overflow extensions opens extensions settings category", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openChromeExtensionsMenu"]').click();
  await expect(page.locator("#shell-settings-panel")).toBeVisible();
  await expect(page.locator("html")).toHaveAttribute(
    "data-cpf4-shell-chrome-100-settings-category",
    "extensions",
  );
});