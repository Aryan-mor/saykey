import assert from "node:assert/strict";
import { test } from "node:test";
import { hasInstallers, runsOfTree } from "./find-tested-build.mjs";

const REPOSITORY = "owner/app";
const run = (changes) => ({
  id: 1,
  event: "workflow_dispatch",
  conclusion: "success",
  head_repository: { full_name: REPOSITORY },
  head_commit: { tree_id: "same" },
  ...changes,
});

test("finds a manual run that passed on the same source", () => {
  assert.deepEqual(runsOfTree([run()], REPOSITORY, "same"), [run()]);
});

test("ignores other source, failed runs, other triggers and forks", () => {
  const others = [
    run({ head_commit: { tree_id: "other" } }),
    run({ conclusion: "failure" }),
    run({ event: "pull_request" }),
    run({ head_repository: { full_name: "fork/app" } }),
  ];
  assert.deepEqual(runsOfTree(others, REPOSITORY, "same"), []);
});

test("needs the installers of every system, not expired", () => {
  const all = ["windows", "linux", "macos"].map((os) => ({
    name: `release-${os}`,
    expired: false,
  }));
  assert.equal(hasInstallers(all), true);
  assert.equal(hasInstallers(all.slice(1)), false);
  assert.equal(hasInstallers([{ ...all[0], expired: true }, ...all.slice(1)]), false);
});
