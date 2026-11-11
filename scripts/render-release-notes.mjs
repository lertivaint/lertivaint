#!/usr/bin/env node
/**
 * Emit GitHub Release markdown for TAG from CHANGELOG.md + recent commits.
 */
import { execSync } from "node:child_process";
import { readFileSync } from "node:fs";

const tag = process.argv[2];
if (!tag) {
  console.error("usage: node scripts/render-release-notes.mjs vX.Y.Z");
  process.exit(1);
}

const changelog = readFileSync("CHANGELOG.md", "utf8");
const version = tag.replace(/^v/, "");
const sectionRe = new RegExp(
  `## \\[${version.replace(/\./g, "\\.")}\\][^#]*`,
  "s"
);
const section = changelog.match(sectionRe)?.[0]?.trim();

let out = `# ${tag}\n\n`;
if (section) {
  out += section.replace(/^## \[[^\]]+\][^\n]*\n?/, "") + "\n\n";
} else {
  out += `_CHANGELOG bölümü [${version}] bulunamadı — Unreleased maddelerini kontrol edin._\n\n`;
}

let prev = "";
try {
  prev = execSync(`git describe --tags --abbrev=0 "${tag}^"`, {
    encoding: "utf8",
  }).trim();
} catch {
  prev = "";
}
const range = prev ? `${prev}..${tag}` : "";
if (range) {
  try {
    const log = execSync(
      `git log ${range} --pretty=format:"- %s (%h)" --no-merges`,
      { encoding: "utf8" }
    );
    if (log.trim()) {
      out += "## Commits\n\n" + log.trim() + "\n";
    }
  } catch {
    /* no commits in range */
  }
}

out += "\n---\nGüvenlik: [docs/BUG_BOUNTY.md](docs/BUG_BOUNTY.md)\n";
process.stdout.write(out);
