#!/usr/bin/env node
/**
 * Emit git-filter-repo command plans for public/private split (dry-run by default).
 */
import { readFileSync, writeFileSync, mkdirSync } from "node:fs";
import path from "node:path";

const manifest = JSON.parse(readFileSync("docs/split-manifest.json", "utf8"));
const outDir = process.env.SPLIT_PLAN_DIR ?? "dist";
mkdirSync(outDir, { recursive: true });

function pathArgs(roots) {
  const args = [];
  for (const root of roots) {
    const trimmed = root.endsWith("/") ? root.slice(0, -1) : root;
    args.push("--path", trimmed);
  }
  return args;
}

function renderScript(name, title, roots, sharedRoots) {
  const lines = [
    "#!/usr/bin/env bash",
    "set -euo pipefail",
    `# ${title}`,
    "# Requires: pip install git-filter-repo (or brew install git-filter-repo)",
    "# Run from a fresh clone; destroys unrelated history when executed.",
    "",
    'if [[ "${SPLIT_FILTER_EXECUTE:-}" != "1" ]]; then',
    '  echo "[split-filter] dry-run — set SPLIT_FILTER_EXECUTE=1 to run filter-repo"',
    "  exit 0",
    "fi",
    "",
    "git filter-repo --force \\",
  ];
  const all = [...sharedRoots, ...roots];
  for (let i = 0; i < all.length; i++) {
    const root = all[i].endsWith("/") ? all[i].slice(0, -1) : all[i];
    const cont = i < all.length - 1 ? " \\" : "";
    lines.push(`  --path ${JSON.stringify(root)}${cont}`);
  }
  lines.push("");
  lines.push(`echo "[split-filter] ${name} complete"`);
  return `${lines.join("\n")}\n`;
}

const publicRoots = manifest.repositories["lertivaint-core"].roots;
const privateRoots = manifest.repositories["lertivaint-integrations"].roots;
const shared = manifest.shared_roots ?? [];

const corePath = path.join(outDir, "split-core-filter-repo.sh");
const intPath = path.join(outDir, "split-integrations-filter-repo.sh");

writeFileSync(
  corePath,
  renderScript("lertivaint-core", "Public core repository", publicRoots, shared)
);
writeFileSync(
  intPath,
  renderScript("lertivaint-integrations", "Private integrations repository", privateRoots, [])
);

console.log(`[split-filter] wrote ${corePath}`);
console.log(`[split-filter] wrote ${intPath}`);
console.log(
  `[split-filter] paths: core=${publicRoots.length + shared.length} integrations=${privateRoots.length}`
);
