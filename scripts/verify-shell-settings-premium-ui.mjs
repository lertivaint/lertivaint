#!/usr/bin/env node
/** Premium settings panel — sidebar layout + category i18n (sync/languages/system). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const html = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/index.html"),
  "utf8",
);
const css = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/product-premium.css"),
  "utf8",
);
const tr = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/locales/tr.ftl"),
  "utf8",
);
const en = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/locales/en.ftl"),
  "utf8",
);

for (const needle of [
  "shell-settings-layout",
  "shell-settings-sidebar",
  "shell-settings-main",
  "data-shell-settings-premium-layout",
]) {
  if (!html.includes(needle)) {
    errors.push(`index.html: missing ${needle}`);
  }
}

for (const needle of [".shell-settings-layout", ".shell-settings-sidebar"]) {
  if (!css.includes(needle)) {
    errors.push(`product-premium.css: missing ${needle}`);
  }
}

for (const key of [
  "shell-settings-category-sync",
  "shell-settings-category-languages",
  "shell-settings-category-system",
]) {
  for (const [label, body] of [
    ["tr.ftl", tr],
    ["en.ftl", en],
  ]) {
    if (!body.includes(`${key} =`)) {
      errors.push(`${label}: missing ${key}`);
    }
  }
}

if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}
console.log("verify-shell-settings-premium-ui: ok");