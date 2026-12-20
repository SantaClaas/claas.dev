#!/usr/bin/env node
/**
 * `claas-dev-guidelines sync` copies the shared guidelines a project's `guidelines.json` names into
 * the project, with the links agents load them through. `--check` writes nothing and fails when a
 * copy is missing, out of date, or was edited by hand, for CI.
 */
import { mkdir, readFile, readlink, rm, symlink, writeFile } from "node:fs/promises";
import path from "node:path";
import { fileURLToPath } from "node:url";

import { build, directory, nameAdditions, type Entry, type Topic } from "./copy.ts";
import { read as readSettings } from "./settings.ts";

const usage = "Usage: claas-dev-guidelines sync [--check]";
const settingsFile = "guidelines.json";
// The package's root, from src/ when run from the source and from dist/ when installed.
const packageRoot = fileURLToPath(new URL("..", import.meta.url));

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function hasCode(error: unknown, code: string): boolean {
  return isRecord(error) && error["code"] === code;
}

async function readOptional(file: string): Promise<string | undefined> {
  let text: string;
  try {
    text = await readFile(file, "utf8");
  } catch (error) {
    if (hasCode(error, "ENOENT")) return undefined;

    throw error;
  }

  return text;
}

async function readLinkOptional(file: string): Promise<string | undefined> {
  let target: string;
  try {
    target = await readlink(file);
  } catch (error) {
    // Missing, or a file that isn't a link: either way not the link sync makes.
    if (hasCode(error, "ENOENT") || hasCode(error, "EINVAL")) return undefined;

    throw error;
  }

  return target;
}

function parseJson(text: string, file: string): unknown {
  let value: unknown;
  try {
    value = JSON.parse(text);
  } catch (error) {
    throw new Error(`${file} isn't valid JSON.`, { cause: error });
  }

  return value;
}

function isStringList(value: unknown): value is string[] {
  return Array.isArray(value) && value.every((item) => typeof item === "string");
}

/** The shared topics, from the package's own `guidelines/`. */
async function loadTopics(): Promise<Topic[]> {
  const manifestFile = path.join(packageRoot, "guidelines", "topics.json");
  const manifest = parseJson(await readFile(manifestFile, "utf8"), manifestFile);
  if (!isRecord(manifest)) throw new Error(`${manifestFile} isn't an object.`);

  const names = Object.keys(manifest);
  const texts = await Promise.all(
    names.map((name) => readFile(path.join(packageRoot, "guidelines", `${name}.md`), "utf8")),
  );
  return names.map((name, index) => {
    const entry = manifest[name];
    const text = texts[index];
    const error = new Error(`${manifestFile}: "${name}" needs a title, a description and paths.`);
    if (!isRecord(entry) || text === undefined) throw error;

    const { title, description, paths } = entry;
    if (typeof title !== "string" || typeof description !== "string" || !isStringList(paths)) {
      throw error;
    }

    return { name, title, description, paths, text };
  });
}

/** What's wrong with an entry on disk, or nothing when it's as sync would make it. */
async function findDifference(root: string, entry: Entry): Promise<string | undefined> {
  const file = path.join(root, entry.path);
  if (entry.type === "link") {
    const target = await readLinkOptional(file);
    return target === entry.target
      ? undefined
      : `${entry.path} should be a link to ${entry.target}.`;
  }

  const content = await readOptional(file);
  if (content === undefined) return `${entry.path} is missing.`;

  return content === entry.content
    ? undefined
    : `${entry.path} is out of date, or was edited by hand.`;
}

async function writeEntry(root: string, entry: Entry): Promise<void> {
  const file = path.join(root, entry.path);
  await mkdir(path.dirname(file), { recursive: true });
  if (entry.type === "file") {
    await writeFile(file, entry.content);
    return;
  }

  await rm(file, { force: true });
  await symlink(entry.target, file);
}

async function run(root: string, isCheck: boolean): Promise<number> {
  const settingsText = await readOptional(path.join(root, settingsFile));
  if (settingsText === undefined) {
    console.error(`No ${settingsFile} here. Create one that names the topics to copy, such as:`);
    console.error('{ "topics": { "principles": {}, "workflows": {} } }');
    return 1;
  }

  const topics = await loadTopics();
  const settings = readSettings(
    parseJson(settingsText, settingsFile),
    new Set(topics.values().map((topic) => topic.name)),
  );
  if (!settings.isOk) {
    for (const error of settings.errors) console.error(`${settingsFile}: ${error}`);

    return 1;
  }

  const names = settings.value.topics.keys().toArray();
  const additionTexts = await Promise.all(
    names.map((name) => readOptional(path.join(root, directory, nameAdditions(name)))),
  );
  const additions = new Map<string, string>();
  for (const [index, name] of names.entries()) {
    const text = additionTexts[index];
    if (text !== undefined) additions.set(name, text);
  }

  const entries = build(topics, settings.value, additions);
  const differences = await Promise.all(entries.map((entry) => findDifference(root, entry)));
  const stale = entries.filter((_, index) => differences[index] !== undefined);
  if (isCheck) {
    for (const difference of differences) if (difference !== undefined) console.error(difference);

    if (stale.length > 0) console.error("Run `claas-dev-guidelines sync` to update them.");

    return stale.length > 0 ? 1 : 0;
  }

  for (const entry of stale) {
    // oxlint-disable-next-line no-await-in-loop -- One at a time keeps the output in order and the writes simple to follow.
    await writeEntry(root, entry);
    console.log(`Updated ${entry.path}`);
  }

  return 0;
}

/** Reads the command line, so a mistyped command or option says how to call it. */
function runCommand(): Promise<number> {
  const [command, ...options] = process.argv.slice(2);
  const isUsageValid = command === "sync" && options.every((option) => option === "--check");
  if (!isUsageValid) {
    console.error(usage);
    return Promise.resolve(2);
  }

  return run(process.cwd(), options.includes("--check"));
}

process.exitCode = await runCommand();
