// Sets up a package so the release workflow can publish it (see docs/releasing.md). npm only lets a
// trusted publisher be added to a package that exists, so a new package's first version, 0.0.0, is
// published from here with your npm login, and deprecated. Then the release workflow becomes the
// package's trusted publisher, allowed to stage versions and nothing else. Each step checks what npm
// has already, so running it again goes on where an earlier run stopped.
//
// pnpm publishing:set-up                 every package in packages/
// pnpm publishing:set-up <name>…         only these
// pnpm publishing:set-up --dry-run …     prints the commands instead of running them

import { spawnSync } from "node:child_process";
import { readdir, readFile } from "node:fs/promises";
import path from "node:path";
import { setTimeout } from "node:timers/promises";

const repository = "SantaClaas/claas.dev";
const workflowFile = "release.yml";
const environment = "npm";
const firstVersion = "0.0.0";
const registry = "https://registry.npmjs.org";
// npm took three minutes to show this repository's first packages.
const waitInterval = Temporal.Duration.from({ seconds: 15 });
const waitLimit = Temporal.Duration.from({ minutes: 10 });
const deprecation = "Only there to set up publishing; use 0.1.0 or later";

type Workspace = {
  name: string;
  version: string;
  dependencies: readonly string[];
};

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

function readWorkspace(manifest: unknown): Workspace | undefined {
  if (!isRecord(manifest)) return undefined;

  const { name, version, dependencies } = manifest;
  if (typeof name !== "string" || typeof version !== "string") return undefined;

  if (manifest["private"] === true) return undefined;

  return {
    name,
    version,
    dependencies: isRecord(dependencies) ? Object.keys(dependencies) : [],
  };
}

async function findWorkspaces(root: string): Promise<Workspace[]> {
  const folders = await readdir(path.join(root, "packages"), { withFileTypes: true });
  const texts = await Promise.all(
    folders
      .values()
      .filter((folder) => folder.isDirectory())
      .map((folder) => readFile(path.join(root, "packages", folder.name, "package.json"), "utf8"))
      .toArray(),
  );
  const workspaces: Workspace[] = [];
  for (const text of texts) {
    const workspace = readWorkspace(JSON.parse(text));
    if (workspace !== undefined) workspaces.push(workspace);
  }

  return workspaces;
}

/** Puts each package after the ones it depends on, so a dependency is on npm before its users. */
function sortByDependency(workspaces: readonly Workspace[]): Workspace[] {
  const names = new Set(workspaces.values().map((workspace) => workspace.name));
  const sorted: Workspace[] = [];
  const placed = new Set<string>();
  let remaining = [...workspaces];
  while (remaining.length > 0) {
    const ready = remaining.filter((workspace) =>
      workspace.dependencies.every((name) => !names.has(name) || placed.has(name)),
    );
    if (ready.length === 0) throw new Error("The packages depend on each other in a cycle.");

    for (const workspace of ready) {
      sorted.push(workspace);
      placed.add(workspace.name);
    }

    remaining = remaining.filter((workspace) => !placed.has(workspace.name));
  }

  return sorted;
}

function selectWorkspaces(workspaces: readonly Workspace[], names: readonly string[]): Workspace[] {
  if (names.length === 0) return [...workspaces];

  const unknown = names.filter((name) => !workspaces.some((workspace) => workspace.name === name));
  if (unknown.length > 0) throw new Error(`Not a package in packages/: ${unknown.join(", ")}`);

  return workspaces.filter((workspace) => names.includes(workspace.name));
}

/** Each published version, with its deprecation message if it has one. */
type Published = ReadonlyMap<string, string | undefined>;

function readVersions(document: unknown): Published {
  const versions = isRecord(document) ? document["versions"] : undefined;
  if (!isRecord(versions)) return new Map();

  const published = new Map<string, string | undefined>();
  for (const [version, manifest] of Object.entries(versions)) {
    const deprecated = isRecord(manifest) ? manifest["deprecated"] : undefined;
    published.set(version, typeof deprecated === "string" ? deprecated : undefined);
  }

  return published;
}

/**
 * Asks the registry which versions it has, or undefined when it doesn't know the package. Any
 * other answer, such as no network, stops the script rather than look like a new package.
 */
async function readPublished(name: string): Promise<Published | undefined> {
  const response = await fetch(`${registry}/${name.replace("/", "%2F")}`, { cache: "no-store" });
  if (response.status === 404) return undefined;

  if (!response.ok) throw new Error(`The registry answered ${response.status} for ${name}.`);

  return readVersions(await response.json());
}

/**
 * npm takes minutes to show a new package after it accepted it, and until then a deprecation
 * fails with "not found", so this waits for the version to appear.
 */
async function waitUntilPublished(name: string, version: string): Promise<Published | undefined> {
  const deadline = Temporal.Now.instant().add(waitLimit);
  console.log(`Waiting for npm to show ${name}@${version}, which can take a few minutes…`);
  while (Temporal.Instant.compare(Temporal.Now.instant(), deadline) < 0) {
    // oxlint-disable-next-line no-await-in-loop -- Polling: each check waits for the one before.
    await setTimeout(waitInterval.total("milliseconds"));
    // oxlint-disable-next-line no-await-in-loop -- Polling: each check waits for the one before.
    const published = await readPublished(name);
    if (published?.has(version) === true) return published;
  }

  return undefined;
}

function runCommand(command: string, parameters: readonly string[], isDryRun: boolean): boolean {
  console.log(`$ ${command} ${parameters.map((parameter) => JSON.stringify(parameter)).join(" ")}`);
  if (isDryRun) return true;

  const result = spawnSync(command, parameters, { stdio: "inherit" });
  return result.status === 0;
}

/** The npm user this machine is logged in as, or nothing when it isn't logged in any more. */
function readLogin(): string | undefined {
  const result = spawnSync("npm", ["whoami", "--registry", registry], { encoding: "utf8" });
  if (result.status !== 0) return undefined;

  const user = result.stdout.trim();
  return user === "" ? undefined : user;
}

/** What to do when npm refuses, since npm answers a login it doesn't accept with "404 Not Found". */
const loginHelp = [
  "npm logins last two hours, and after that npm answers a publish, a deprecation or a new",
  'trusted publisher with "404 Not Found" or "E401" instead of saying the login ended.',
  "Log in again, then run this again: it goes on where it stopped.",
  "",
  "  npm login",
  `  pnpm publishing:set-up ${process.argv.slice(2).join(" ")}`.trimEnd(),
].join("\n");

function releaseFirstVersion(workspace: Workspace, isDryRun: boolean): boolean {
  if (workspace.version !== firstVersion) {
    console.error(
      `${workspace.name} isn't on npm yet, and its version is ${workspace.version}. Its first ` +
        `version is published by hand, so it has to be ${firstVersion}: set it back, and let a ` +
        "changeset bring the first real release through the workflow.",
    );
    return false;
  }

  return (
    runCommand("pnpm", ["--filter", workspace.name, "build"], isDryRun) &&
    // pnpm fills in the workspace versions, checks that the tree is clean and on main, and asks
    // for your two-factor code.
    runCommand("pnpm", ["--filter", workspace.name, "publish", "--access", "public"], isDryRun)
  );
}

/**
 * Deprecates 0.0.0, and the 0.0.0-stage placeholder npm adds when a package's first version goes
 * through staging, unless they are deprecated already.
 */
function markFirstVersionsDeprecated(
  name: string,
  published: Published,
  isDryRun: boolean,
): boolean {
  for (const version of [firstVersion, `${firstVersion}-stage`]) {
    if (!published.has(version) || published.get(version) !== undefined) continue;

    if (!runCommand("npm", ["deprecate", `${name}@${version}`, deprecation], isDryRun))
      return false;
  }

  return true;
}

function addTrustedPublisher(workspace: Workspace, isDryRun: boolean): boolean {
  const added = runCommand(
    "npm",
    [
      "trust",
      "github",
      workspace.name,
      "--repo",
      repository,
      "--file",
      workflowFile,
      "--env",
      environment,
      "--allow-stage-publish",
      "--yes",
    ],
    isDryRun,
  );
  if (added) return true;

  console.error(
    "If npm says the package has a trusted publisher already, this package is set up. Otherwise " +
      "see Adding a package in docs/releasing.md.",
  );
  return false;
}

/** Picks up where an earlier run stopped: each step checks what npm has already. */
async function setUpWorkspace(workspace: Workspace, isDryRun: boolean): Promise<boolean> {
  console.log(`\n${workspace.name}`);
  let published = await readPublished(workspace.name);
  if (published === undefined) {
    if (!releaseFirstVersion(workspace, isDryRun)) return false;

    published = isDryRun
      ? new Map([[firstVersion, undefined]])
      : await waitUntilPublished(workspace.name, firstVersion);
  }

  if (published === undefined) {
    console.error(
      "npm accepted the package but doesn't show it yet. Run this again in a few minutes, and " +
        "it goes on from here.",
    );
    return false;
  }

  return (
    markFirstVersionsDeprecated(workspace.name, published, isDryRun) &&
    addTrustedPublisher(workspace, isDryRun)
  );
}

function showNextSteps(workspaces: readonly Workspace[]): void {
  console.log(
    [
      "",
      "Left to do by hand:",
      "",
      '1. For each package, in its Settings on npmjs.com, set "Publishing access" to "Require',
      '   two-factor authentication and disallow tokens":',
      ...workspaces.map((workspace) => `   https://www.npmjs.com/package/${workspace.name}/access`),
      '2. Merge the "Version Packages" pull request within two days. A trusted publisher that',
      "   nothing has published through by then expires, and has to be revoked and added again.",
      "3. Approve the staged versions: see Every release in docs/releasing.md.",
    ].join("\n"),
  );
}

async function setUpPublishing(): Promise<number> {
  const parameters = process.argv.slice(2);
  const isDryRun = parameters.includes("--dry-run");
  const names = parameters.filter((parameter) => parameter !== "--dry-run");
  const root = path.join(import.meta.dirname, "..");
  const workspaces = sortByDependency(selectWorkspaces(await findWorkspaces(root), names));
  const user = readLogin();
  if (user === undefined && !isDryRun) {
    console.error(`You aren't logged in to npm. ${loginHelp}`);
    return 1;
  }

  console.log(
    user === undefined
      ? "Not logged in to npm (a dry run doesn't need it)."
      : `Logged in to npm as ${user}.`,
  );
  for (const workspace of workspaces) {
    // oxlint-disable-next-line no-await-in-loop -- One at a time, dependencies first, so a package is on npm before the packages that use it, and npm's questions come one after another.
    if (!(await setUpWorkspace(workspace, isDryRun))) {
      console.error(
        `\nThe setup of ${workspace.name} stopped. If npm answered "404 Not Found" or "E401": ${loginHelp}`,
      );
      return 1;
    }
  }

  showNextSteps(workspaces);
  return 0;
}

process.exitCode = await setUpPublishing();
