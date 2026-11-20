#!/usr/bin/env node
import { readFileSync } from "node:fs";
import {
  chainMatchOkFromSmokeText,
  shrinkOsrBase64InText,
} from "./bundled-smoke-chain-nav-from-out.mjs";

const path = process.argv[2];
if (!path) {
  process.exit(2);
}
const text = shrinkOsrBase64InText(readFileSync(path, "utf8"));
const ok = chainMatchOkFromSmokeText(text);
process.stdout.write(ok ? "1" : "0");
process.exit(ok ? 0 : 1);