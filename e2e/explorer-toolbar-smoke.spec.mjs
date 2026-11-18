/**
 * Explorer araç çubuğu — yıldız, +, overflow, gizli dialog (sunucu/CI smoke).
 */
import { test, expect } from "@playwright/test";

const MOCK_SHELL = {
  tabs: [
    {
      id: 1,
      title: "New Tab",
      location: "https://newtab.lertivaint/",
      is_active: true,
      pinned: false,
      group_id: null,
    },
  ],
  active_tab_id: 1,
  can_go_back: false,
  can_go_forward: false,
  active_location: "https://newtab.lertivaint/",
  bookmark_bar: [],
  settings: { bookmark_bar_visible: true, show_home_button: true },
};

test.beforeEach(async ({ page }) => {
  await page.addInitScript((shell) => {
    window.__toolbarSmokeLog = [];
    window.__TAURI__ = {
      core: {
        invoke: async (cmd, args = {}) => {
          window.__toolbarSmokeLog.push(cmd);
          switch (cmd) {
            case "shell_snapshot":
            case "shell_add_bookmark":
            case "shell_create_bookmark_folder":
            case "shell_create_tab_group":
              return { ...shell, bookmark_bar: [{ kind: "url", title: "New Tab", url: shell.active_location }] };
            case "navigate": {
              const url = args?.url ?? shell.active_location;
              const nextShell = { ...shell, active_location: url };
              window.__mockShell = nextShell;
              return {
                location: url,
                document_title: "New Tab",
                tab_kind: "web",
                use_iframe: true,
                shell: nextShell,
              };
            }
            case "new_tab": {
              const nextId = shell.tabs.length
                ? Math.max(...shell.tabs.map((t) => t.id)) + 1
                : 2;
              const inactive = shell.tabs.map((t) => ({ ...t, is_active: false }));
              const fresh = {
                id: nextId,
                title: "New Tab",
                location: "https://newtab.lertivaint/",
                is_active: true,
                pinned: false,
                group_id: null,
              };
              const tabs = [...inactive, fresh];
              const nextShell = {
                ...shell,
                tabs,
                active_tab_id: nextId,
                active_location: fresh.location,
              };
              window.__mockShell = nextShell;
              return {
                location: fresh.location,
                document_title: "New Tab",
                tab_kind: "web",
                use_iframe: true,
                shell: nextShell,
              };
            }
            default:
              if (cmd.startsWith("shell_") || cmd.startsWith("init_") || cmd.startsWith("sync_") || cmd.startsWith("publish_")) {
                return shell;
              }
              return shell;
          }
        },
      },
    };
  }, MOCK_SHELL);
});

test("ntp iframe fills the main viewport", async ({ page }) => {
  await page.goto("/");
  const main = page.locator("main.viewport");
  const frame = page.locator("#content");
  await expect(frame).toBeVisible();
  const mainBox = await main.boundingBox();
  const frameBox = await frame.boundingBox();
  expect(mainBox?.height ?? 0).toBeGreaterThan(280);
  expect(frameBox?.height ?? 0).toBeGreaterThan(260);
  const gap = Math.abs((mainBox?.height ?? 0) - (frameBox?.height ?? 0));
  expect(gap).toBeLessThan(28);
  await expect(page.locator("html")).toHaveAttribute("data-shell-ntp", "1");
});

test("dialogs stay hidden until opened", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("#bookmark-folder-dialog")).toBeHidden();
  await expect(page.locator("#tab-group-dialog")).toBeHidden();
  await expect(page.locator("text=Klasör adı")).not.toBeVisible();
  await expect(page.locator("#integrations-drawer-summary")).toBeHidden();
});

test("star and new tab wire shell actions", async ({ page }) => {
  await page.goto("/");
  await page.locator("#bookmark-add").click();
  await expect
    .poll(async () => page.evaluate(() => window.__toolbarSmokeLog))
    .toContain("shell_add_bookmark");

  await page.locator("#new-tab").click();
  await expect
    .poll(async () => page.evaluate(() => window.__toolbarSmokeLog))
    .toContain("new_tab");
  await expect(page.locator("#tabs .tab[data-tab-id]")).toHaveCount(2);
  await expect(page.locator("#tabs .tab.active[data-tab-id]")).toHaveCount(1);
});

test("overflow new folder opens dialog only", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await expect(page.locator("#chrome-overflow-menu")).toBeVisible();
  await page.locator('[data-shell-action="createBookmarkFolder"]').click();
  await expect(page.locator("#bookmark-folder-dialog")).toBeVisible();
  await expect(page.locator("#tab-group-dialog")).toBeHidden();
});