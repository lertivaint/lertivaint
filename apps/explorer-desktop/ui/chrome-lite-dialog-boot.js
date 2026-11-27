/**
 * Yer imi klasörü + sekme grubu — WebKit/Tauri'de <dialog showModal> yerine scrim + sabit panel.
 */
(function () {
  if (document.documentElement.dataset.chromeLiteDialogBoot === "1") return;
  document.documentElement.dataset.chromeLiteDialogBoot = "1";

  const SCRIM_ID = "chrome-lite-dialog-scrim";
  let activeDialog = null;

  function scrimEl() {
    return document.getElementById(SCRIM_ID);
  }

  function ensureBodyChild(el) {
    if (el && el.parentElement !== document.body) {
      document.body.appendChild(el);
    }
  }

  function bindDialog(dialog) {
    if (!dialog || dialog.dataset.bound === "1") return;
    dialog.dataset.bound = "1";
    const sealHidden = () => {
      dialog.classList.remove("chrome-lite-dialog-surface-open");
      dialog.setAttribute("hidden", "");
    };
    dialog.addEventListener("close", sealHidden);
    dialog.addEventListener("cancel", sealHidden);
  }

  function showScrim() {
    const scrim = scrimEl();
    if (!scrim) return;
    ensureBodyChild(scrim);
    scrim.classList.remove("hidden");
    scrim.setAttribute("aria-hidden", "false");
  }

  function hideScrim() {
    const scrim = scrimEl();
    if (!scrim) return;
    scrim.classList.add("hidden");
    scrim.setAttribute("aria-hidden", "true");
  }

  function openDialog(dialog, input) {
    window.__lertivaCloseChromeOverflowMenu?.();
    window.__lertivaCloseChromeProfileMenu?.();
    if (!dialog) return false;
    ensureBodyChild(dialog);
    activeDialog = dialog;
    dialog.removeAttribute("hidden");
    dialog.classList.add("chrome-lite-dialog-surface-open");
    dialog.setAttribute("aria-modal", "true");
    dialog.setAttribute("role", "dialog");
    document.documentElement.dataset.chromeLiteDialogOpen = "1";

    let usedNative = false;
    try {
      if (typeof dialog.showModal === "function") {
        dialog.showModal();
        usedNative = dialog.open === true;
      }
    } catch (err) {
      console.warn("chrome-lite-dialog showModal", err);
    }
    if (!usedNative) {
      try {
        dialog.show?.();
      } catch {
        /* overlay CSS carries visibility */
      }
    }

    showScrim();
    requestAnimationFrame(() => {
      input?.focus();
      input?.select();
    });
    return true;
  }

  function closeDialog(dialog) {
    if (!dialog) return;
    try {
      if (dialog.open) dialog.close();
    } catch {
      /* ignore */
    }
    dialog.classList.remove("chrome-lite-dialog-surface-open");
    dialog.setAttribute("hidden", "");
    if (activeDialog === dialog) {
      activeDialog = null;
    }
    if (!activeDialog) {
      hideScrim();
      delete document.documentElement.dataset.chromeLiteDialogOpen;
    }
  }

  function bindScrimOnce() {
    const scrim = scrimEl();
    if (!scrim || scrim.dataset.bound === "1") return;
    scrim.dataset.bound = "1";
    scrim.addEventListener("click", () => {
      if (activeDialog) closeDialog(activeDialog);
    });
    document.addEventListener("keydown", (ev) => {
      if (ev.key !== "Escape" || ev.defaultPrevented) return;
      if (!activeDialog) return;
      ev.preventDefault();
      closeDialog(activeDialog);
    });
  }

  async function applyShell(shell) {
    if (shell && typeof window.__lertivaSyncShellChromeView === "function") {
      window.__lertivaSyncShellChromeView(shell);
      return;
    }
    if (shell && typeof window.__lertivaRenderShellChrome === "function") {
      window.__lertivaRenderShellChrome(shell);
      return;
    }
    document.documentElement.dataset.shellChromeRefreshPending = String(Date.now());
  }

  async function invokeShell(cmd, args) {
    const fn = window.__TAURI__?.core?.invoke;
    if (typeof fn !== "function") {
      throw new Error("Tauri invoke yok");
    }
    return fn(cmd, args);
  }

  const folderDialog = document.getElementById("bookmark-folder-dialog");
  const folderForm = document.getElementById("bookmark-folder-form");
  const folderInput = document.getElementById("bookmark-folder-input");
  const groupDialog = document.getElementById("tab-group-dialog");
  const groupForm = document.getElementById("tab-group-form");
  const groupInput = document.getElementById("tab-group-input");

  bindScrimOnce();
  bindDialog(folderDialog);
  bindDialog(groupDialog);

  function defaultFolderLabel() {
    return (
      folderInput?.getAttribute("placeholder")?.trim() ||
      folderInput?.dataset?.i18nDefault ||
      "Yeni klasör"
    );
  }

  function defaultGroupLabel() {
    return groupInput?.getAttribute("placeholder")?.trim() || "Grup";
  }

  window.__lertivaOpenBookmarkFolderDialog = function lertivaOpenBookmarkFolderDialog() {
    if (folderInput) folderInput.value = defaultFolderLabel();
    return openDialog(folderDialog, folderInput);
  };

  window.__lertivaOpenTabGroupDialog = function lertivaOpenTabGroupDialog() {
    if (groupInput) groupInput.value = defaultGroupLabel();
    return openDialog(groupDialog, groupInput);
  };

  window.__lertivaOpenChromeLiteDialog = openDialog;
  window.__lertivaCloseChromeLiteDialog = closeDialog;

  if (folderForm) {
    folderForm.addEventListener("submit", async (event) => {
      const value = event.submitter?.value ?? "";
      if (value === "cancel") {
        event.preventDefault();
        closeDialog(folderDialog);
        return;
      }
      event.preventDefault();
      const title = folderInput?.value?.trim() ?? "";
      closeDialog(folderDialog);
      if (!title) return;
      try {
        if (typeof window.__lertivaShellCreateBookmarkFolder === "function") {
          await window.__lertivaShellCreateBookmarkFolder(title);
          return;
        }
        const shell = await invokeShell("shell_create_bookmark_folder", {
          title,
          parentId: null,
        });
        if (typeof window.__lertivaShellChromeAfterBookmarkFolderCreate === "function") {
          await window.__lertivaShellChromeAfterBookmarkFolderCreate(title, shell);
        } else {
          await applyShell(shell);
          window.__lertivaClearNavError?.();
          window.__lertivaShowChromeToast?.(
            document.documentElement.lang?.startsWith("tr")
              ? `«${title}» yer imi çubuğunda`
              : `"${title}" is on the bookmark bar`,
          );
        }
      } catch (err) {
        console.warn("shell_create_bookmark_folder", err);
        window.__lertivaShowNavError?.(String(err));
      }
    });
  }

  if (groupForm) {
    groupForm.addEventListener("submit", async (event) => {
      const value = event.submitter?.value ?? "";
      if (value === "cancel") {
        event.preventDefault();
        closeDialog(groupDialog);
        return;
      }
      event.preventDefault();
      const label = groupInput?.value?.trim() ?? "";
      closeDialog(groupDialog);
      if (!label) return;
      try {
        if (typeof window.__lertivaShellCreateTabGroup === "function") {
          await window.__lertivaShellCreateTabGroup(label);
          return;
        }
        const shell = await invokeShell("shell_create_tab_group", { label });
        await applyShell(shell);
        window.__lertivaClearNavError?.();
        window.__lertivaShowChromeToast?.(
          document.documentElement.lang?.startsWith("tr")
            ? "Sekme grubu oluşturuldu"
            : "Tab group created",
        );
      } catch (err) {
        console.warn("shell_create_tab_group", err);
        window.__lertivaShowNavError?.(String(err));
      }
    });
  }

  function wireToolbarFolderButtons() {
    document.getElementById("bookmark-folder-add")?.addEventListener(
      "click",
      (event) => {
        event.preventDefault();
        event.stopPropagation();
        window.__lertivaOpenBookmarkFolderDialog?.();
      },
      true,
    );
    document.getElementById("tab-group-add")?.addEventListener(
      "click",
      (event) => {
        event.preventDefault();
        event.stopPropagation();
        window.__lertivaOpenTabGroupDialog?.();
      },
      true,
    );
  }

  wireToolbarFolderButtons();

  window.__lertivaRegisterShellAction?.(
    "createBookmarkFolder",
    window.__lertivaOpenBookmarkFolderDialog,
  );
  window.__lertivaRegisterShellAction?.("tabGroupAdd", window.__lertivaOpenTabGroupDialog);
})();