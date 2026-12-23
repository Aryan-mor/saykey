// Prints the id of a manual Release run that already built exactly this source, or nothing.
// Usage: GH_TOKEN=… node scripts/find-tested-build.mjs <owner/repo> <git-tree>
import { fileURLToPath } from "node:url";

const ARTIFACTS = ["release-windows", "release-linux", "release-macos"];

/** Manual runs that passed on this tree. A merge changes the commit but not the tree. */
export const runsOfTree = (runs, repository, tree) =>
  runs.filter(
    (run) =>
      run.event === "workflow_dispatch" &&
      run.conclusion === "success" &&
      run.head_repository?.full_name === repository &&
      run.head_commit?.tree_id === tree,
  );

/** Whether every system's installers can still be downloaded. */
export const hasInstallers = (artifacts) =>
  ARTIFACTS.every((name) => artifacts.some((a) => a.name === name && !a.expired));

const get = async (path) => {
  const response = await fetch(`https://api.github.com/${path}`, {
    headers: { authorization: `Bearer ${process.env.GH_TOKEN}` },
  });
  if (!response.ok) {
    throw new Error(`GitHub answered ${response.status} for ${path}`);
  }
  return response.json();
};

const findTestedBuild = async (repository, tree) => {
  const actions = `repos/${repository}/actions`;
  const query = "event=workflow_dispatch&status=success&per_page=50";
  const { workflow_runs: runs } = await get(`${actions}/workflows/release.yml/runs?${query}`);
  for (const run of runsOfTree(runs, repository, tree)) {
    const { artifacts } = await get(`${actions}/runs/${run.id}/artifacts?per_page=100`);
    if (hasInstallers(artifacts)) {
      return run.id;
    }
  }
  return "";
};

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const [repository, tree] = process.argv.slice(2);
  if (!repository || !tree) {
    throw new Error("Usage: find-tested-build.mjs <owner/repo> <git-tree>");
  }
  process.stdout.write(`${await findTestedBuild(repository, tree)}\n`);
}
