#!/bin/sh
# Parses every workflow and checks each job names a runner and at least one step. A workflow that
# does not parse fails on the first push of a tag, which is the worst moment to find out.
set -eu
cd "$(dirname "$0")/.."

command -v bun > /dev/null 2>&1 || {
    echo "workflow-check: no bun; install one to run this check" >&2
    exit 0
}

exec bun -e '
const { readdirSync, readFileSync } = require("node:fs");
const directory = ".github/workflows";
const files = readdirSync(directory).filter((name) => name.endsWith(".yml") || name.endsWith(".yaml"));
if (files.length === 0) {
  console.error("workflow-check: no workflows found");
  process.exit(1);
}
let failed = false;
for (const file of files.sort()) {
  let parsed;
  try {
    parsed = Bun.YAML.parse(readFileSync(`${directory}/${file}`, "utf8"));
  } catch (error) {
    failed = true;
    console.error(`${file}: ${error instanceof Error ? error.message : error}`);
    continue;
  }
  const jobs = parsed?.jobs ?? {};
  if (Object.keys(jobs).length === 0) {
    failed = true;
    console.error(`${file}: no jobs`);
    continue;
  }
  for (const [name, job] of Object.entries(jobs)) {
    if (!job["runs-on"]) {
      failed = true;
      console.error(`${file}: job ${name} names no runner`);
    }
    if (!Array.isArray(job.steps) || job.steps.length === 0) {
      failed = true;
      console.error(`${file}: job ${name} has no steps`);
    }
  }
}
if (failed) process.exit(1);
console.log(`workflow-check: ${files.length} workflows parse`);
'
