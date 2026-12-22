/**
 * A project's `guidelines.json`: the shared topics and settings files it takes, and where it
 * adapts them.
 *
 * ```json
 * {
 *   "topics": { "principles": {}, "rust": { "paths": ["**\/*.rs", "crates/**"] } },
 *   "files": { "clippy.toml": { "replaced": { "disallowed-names": { "reason": "…" } } } }
 * }
 * ```
 */

import { parseReason, type Reason } from "../reason.ts";

/** What a project changes about one shared topic. Without `paths`, the topic's own apply. */
type TopicSettings = { readonly paths?: readonly string[] };

/** What a project changes about one shared settings file: why it replaces a shared setting. */
export type FileSettings = { readonly replaced: ReadonlyMap<string, Reason> };

export type Settings = {
  readonly topics: ReadonlyMap<string, TopicSettings>;
  readonly files: ReadonlyMap<string, FileSettings>;
};

export type Result<Value> =
  | { readonly isOk: true; readonly value: Value }
  | { readonly isOk: false; readonly errors: readonly string[] };

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function readPaths(topic: string, value: unknown): Result<readonly string[]> {
  const isList = Array.isArray(value) && value.every((path) => typeof path === "string");
  if (!isList) return { isOk: false, errors: [`"${topic}": "paths" is not a list of strings.`] };

  return { isOk: true, value };
}

function readTopic(
  topic: string,
  value: unknown,
  known: ReadonlySet<string>,
): Result<TopicSettings> {
  if (!known.has(topic)) {
    return {
      isOk: false,
      errors: [`"${topic}" is not a shared topic. The shared topics are ${[...known].join(", ")}.`],
    };
  }

  if (!isRecord(value)) return { isOk: false, errors: [`"${topic}" is not an object.`] };

  const unknownKeys = Object.keys(value).filter((key) => key !== "paths");
  if (unknownKeys.length > 0) {
    return {
      isOk: false,
      errors: [`"${topic}" has keys sync doesn't know: ${unknownKeys.join(", ")}.`],
    };
  }

  if (value["paths"] === undefined) return { isOk: true, value: {} };

  const paths = readPaths(topic, value["paths"]);
  if (!paths.isOk) return paths;

  return { isOk: true, value: { paths: paths.value } };
}

function readReplaced(file: string, value: unknown): Result<ReadonlyMap<string, Reason>> {
  if (value === undefined) return { isOk: true, value: new Map() };

  if (!isRecord(value)) return { isOk: false, errors: [`"${file}": "replaced" is not an object.`] };

  const replaced = new Map<string, Reason>();
  const errors: string[] = [];
  for (const [key, entry] of Object.entries(value)) {
    const reason = parseReason(isRecord(entry) ? entry["reason"] : undefined);
    if (reason === undefined) {
      errors.push(`"${file}": replacing "${key}" needs { "reason": "…" } that says why.`);
      continue;
    }

    replaced.set(key, reason);
  }

  return errors.length > 0 ? { isOk: false, errors } : { isOk: true, value: replaced };
}

function readFileSettings(
  file: string,
  value: unknown,
  knownFiles: ReadonlySet<string>,
): Result<FileSettings> {
  if (!knownFiles.has(file)) {
    return {
      isOk: false,
      errors: [
        `"${file}" is not a shared settings file. The shared files are ${[...knownFiles].join(", ")}.`,
      ],
    };
  }

  if (!isRecord(value)) return { isOk: false, errors: [`"${file}" is not an object.`] };

  const unknownKeys = Object.keys(value).filter((key) => key !== "replaced");
  if (unknownKeys.length > 0) {
    return {
      isOk: false,
      errors: [`"${file}" has keys sync doesn't know: ${unknownKeys.join(", ")}.`],
    };
  }

  const replaced = readReplaced(file, value["replaced"]);
  if (!replaced.isOk) return replaced;

  return { isOk: true, value: { replaced: replaced.value } };
}

function readFiles(
  value: unknown,
  knownFiles: ReadonlySet<string>,
): Result<ReadonlyMap<string, FileSettings>> {
  if (value === undefined) return { isOk: true, value: new Map() };

  if (!isRecord(value)) return { isOk: false, errors: ['"files" is not an object.'] };

  const files = new Map<string, FileSettings>();
  const errors: string[] = [];
  for (const [file, settings] of Object.entries(value)) {
    const result = readFileSettings(file, settings, knownFiles);
    if (!result.isOk) {
      errors.push(...result.errors);
      continue;
    }

    files.set(file, result.value);
  }

  return errors.length > 0 ? { isOk: false, errors } : { isOk: true, value: files };
}

/** Reads the parsed `guidelines.json`, refusing what sync doesn't know, so a typo doesn't pass quietly. */
export function read(
  value: unknown,
  known: ReadonlySet<string>,
  knownFiles: ReadonlySet<string>,
): Result<Settings> {
  if (!isRecord(value) || !isRecord(value["topics"])) {
    return { isOk: false, errors: ['guidelines.json needs a "topics" object.'] };
  }

  const unknownKeys = Object.keys(value).filter(
    (key) => key !== "topics" && key !== "files" && key !== "$schema",
  );
  const errors =
    unknownKeys.length > 0
      ? [`guidelines.json has keys sync doesn't know: ${unknownKeys.join(", ")}.`]
      : [];
  const topics = new Map<string, TopicSettings>();
  for (const [topic, settings] of Object.entries(value["topics"])) {
    const result = readTopic(topic, settings, known);
    if (!result.isOk) {
      errors.push(...result.errors);
      continue;
    }

    topics.set(topic, result.value);
  }

  const files = readFiles(value["files"], knownFiles);
  if (!files.isOk) errors.push(...files.errors);

  if (errors.length > 0 || !files.isOk) return { isOk: false, errors };

  return { isOk: true, value: { topics, files: files.value } };
}
