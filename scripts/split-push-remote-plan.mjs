#!/usr/bin/env node
/**
 * Human-run checklist for publishing filtered repos to a second remote.
 */
import { writeFileSync, mkdirSync } from "node:fs";
import path from "node:path";

const outDir = process.env.SPLIT_PLAN_DIR ?? "dist";
mkdirSync(outDir, { recursive: true });

const coreRemote = process.env.SPLIT_CORE_REMOTE ?? "git@github.com:lertivaint/lertivaint-core.git";
const integrationsRemote =
  process.env.SPLIT_INTEGRATIONS_REMOTE ?? "git@github.com:lertivaint/lertivaint-integrations.git";

const doc = `# Second remote push (manual)

1. Fresh clone of this monorepo.
2. \`node scripts/split-filter-repo-plan.mjs\`
3. **Core (public):**
   - \`git clone --no-local . ../lertivaint-core-work\`
   - \`cd ../lertivaint-core-work && SPLIT_FILTER_EXECUTE=1 bash ../lertivaint/dist/split-core-filter-repo.sh\`
   - \`git remote add origin ${coreRemote}\`
   - \`git push -u origin main\`
4. **Integrations (private):** aynı akış, \`split-integrations-filter-repo.sh\`, remote \`${integrationsRemote}\`.
5. Monorepo’da entegrasyon path’lerini yeni remote’a pin’le (semver / git sha).

Override remote URL’leri: \`SPLIT_CORE_REMOTE\`, \`SPLIT_INTEGRATIONS_REMOTE\`.

See ADR-040.
`;

const outPath = path.join(outDir, "split-push-remote.md");
writeFileSync(outPath, doc);
console.log(`[split-push] wrote ${outPath}`);
