#!/usr/bin/env node
import { execSync } from "node:child_process";

const tag = process.env.IMAGE_TAG ?? "lertivaint/integration-mock:local";
execSync(
  `docker build -f deploy/docker/Dockerfile.integration-mock -t ${tag} .`,
  { stdio: "inherit" }
);
console.log(`[docker] built ${tag}`);
