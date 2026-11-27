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
    window.__mockShell = structuredClone(shell);
    const currentShell = () => window.__mockShell ?? shell;
    window.__TAURI__ = {
      core: {
        invoke: async (cmd, args = {}) => {
          window.__toolbarSmokeLog.push(cmd);
          const base = currentShell();
          switch (cmd) {
            case "shell_snapshot":
              return structuredClone(base);
            case "shell_add_bookmark":
              return {
                ...base,
                bookmark_bar: [{ kind: "url", title: "New Tab", url: base.active_location }],
              };
            case "shell_create_bookmark_folder": {
              const folderTitle = args?.title ?? "Folder";
              const nextShell = {
                ...base,
                bookmark_bar: [
                  {
                    kind: "folder",
                    title: folderTitle,
                    id: 42,
                    bar_index: 0,
                  },
                ],
              };
              window.__mockShell = nextShell;
              return nextShell;
            }
            case "shell_create_tab_group":
              return {
                ...base,
                bookmark_bar: [{ kind: "url", title: "New Tab", url: base.active_location }],
              };
            case "navigate": {
              const url = args?.url ?? base.active_location;
              const nextShell = {
                ...base,
                active_location: url,
                can_go_back: url !== base.active_location,
              };
              window.__mockShell = nextShell;
              return {
                location: url,
                document_title: "New Tab",
                tab_kind: "web",
                use_iframe: true,
                shell: nextShell,
              };
            }
            case "shell_go_back": {
              const home = "https://newtab.lertivaint/";
              const nextShell = { ...base, active_location: home, can_go_back: false };
              window.__mockShell = nextShell;
              return {
                location: home,
                document_title: "New Tab",
                tab_kind: "web",
                use_iframe: true,
                shell: nextShell,
              };
            }
            case "new_tab": {
              const nextId = base.tabs.length ? Math.max(...base.tabs.map((t) => t.id)) + 1 : 2;
              const inactive = base.tabs.map((t) => ({ ...t, is_active: false }));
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
                ...base,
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
                return structuredClone(base);
              }
              return structuredClone(base);
          }
        },
      },
    };
  }, MOCK_SHELL);
});

test("ntp iframe forwards F12 to shell devtools shortcut bridge", async ({ page }) => {
  await page.goto("/");
  await page.waitForFunction(
    () => typeof window.__lertivaApplyNavigateView === "function",
  );
  const ntpFrame = page.frames().find((f) => f.url().includes("start.html"));
  if (!ntpFrame) throw new Error("start.html iframe missing");
  await ntpFrame.evaluate(() => {
    window.parent.postMessage(
      {
        type: "lertivaint-shell-shortcut",
        contract: "shell-iframe-shortcut-v1",
        key: "F12",
      },
      "*",
    );
  });
  await expect(page.locator("html")).toHaveAttribute(
    "data-shell-iframe-shortcut-bridge",
    "shell-iframe-shortcut-v1",
  );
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

test("new tab queues rapid + clicks into three tabs", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator("html")).toHaveAttribute("data-shell-ntp", "1");
  await page.locator("#new-tab").click();
  await page.locator("#new-tab").click();
  await expect(page.locator("#tabs .tab[data-tab-id]")).toHaveCount(3);
});

test("new tab updates strip when navigate response omits shell", async ({ page }) => {
  await page.addInitScript(() => {
    const inner = window.__TAURI__?.core?.invoke;
    if (typeof inner !== "function") return;
    window.__TAURI__.core.invoke = async (cmd, args) => {
      const res = await inner(cmd, args);
      if (cmd === "new_tab" && res && typeof res === "object" && res.shell) {
        const { shell: _drop, ...rest } = res;
        return rest;
      }
      return res;
    };
  });
  await page.goto("/");
  await page.locator("#new-tab").click();
  await expect
    .poll(async () => page.evaluate(() => window.__toolbarSmokeLog))
    .toContain("shell_snapshot");
  await expect(page.locator("#tabs .tab[data-tab-id]")).toHaveCount(2);
});

test("overflow history opens chrome history page", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openChromeHistoryMenu"]').first().click();
  await expect
    .poll(async () => page.evaluate(() => window.__toolbarSmokeLog))
    .toContain("navigate");
  await expect(page.locator("#content")).toHaveAttribute("src", /history\.html/);
});

test("embedded history back at boundary returns to new tab", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openChromeHistoryMenu"]').first().click();
  await expect(page.locator("#content")).toHaveAttribute("src", /history\.html/);
  await page.locator("#nav-back").click();
  await expect
    .poll(async () => page.evaluate(() => window.__toolbarSmokeLog))
    .toContain("shell_go_back");
  await expect(page.locator("#content")).toHaveAttribute("src", /start\.html/);
});

test("overflow site permissions opens chrome permissions page", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openSitePermissionsPanel"]').click();
  await expect
    .poll(async () => page.evaluate(() => window.__toolbarSmokeLog))
    .toContain("navigate");
  await expect(page.locator("#content")).toHaveAttribute("src", /permissions\.html/);
});

test("embedded permissions Escape exits to new tab", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="openSitePermissionsPanel"]').click();
  await expect(page.locator("#content")).toHaveAttribute("src", /permissions\.html/);
  const permFrame = page.frames().find((f) => f.url().includes("permissions.html"));
  if (!permFrame) throw new Error("permissions.html iframe missing");
  await permFrame.evaluate(() => {
    window.parent.postMessage({ type: "lertivaint-embedded-exit" }, "*");
  });
  await expect
    .poll(async () => page.evaluate(() => window.__toolbarSmokeLog))
    .toContain("shell_go_back");
  await expect(page.locator("#content")).toHaveAttribute("src", /start\.html/);
});

test("overflow new folder opens dialog only", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await expect(page.locator("#chrome-overflow-menu")).toBeVisible();
  await page.locator('[data-shell-action="createBookmarkFolder"]').click();
  await expect(page.locator("#bookmark-folder-dialog")).toBeVisible();
  await expect(page.locator("#tab-group-dialog")).toBeHidden();
});

test("bookmark folder create shows chip on bookmark bar", async ({ page }) => {
  await page.goto("/");
  await page.locator("#chrome-overflow-toggle").click();
  await page.locator('[data-shell-action="createBookmarkFolder"]').click();
  await page.locator("#bookmark-folder-input").fill("önemli");
  await page.locator("#bookmark-folder-form button[value='ok']").click();
  await expect(page.locator("#bookmark-bar .bookmark-folder")).toContainText("önemli");
  await expect(page.locator("#bookmark-bar .bookmark-folder-just-created")).toBeVisible();
});