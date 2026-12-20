/**
 * A project's `guidelines.json`: the shared topics it takes, and where it adapts them.
 *
 * ```json
 * { "topics": { "principles": {}, "rust": { "paths": ["**\/*.rs", "crates/**"] } } }
 * ```
 */

/** What a project changes about one shared topic. Without `paths`, the topic's own apply. */
type TopicSettings = { readonly paths?: readonly string[] };

export type Settings = { readonly topics: ReadonlyMap<string, TopicSettings> };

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

/** Reads the parsed `guidelines.json`, refusing what sync doesn't know, so a typo doesn't pass quietly. */
export function read(value: unknown, known: ReadonlySet<string>): Result<Settings> {
  if (!isRecord(value) || !isRecord(value["topics"])) {
    return { isOk: false, errors: ['guidelines.json needs a "topics" object.'] };
  }

  const unknownKeys = Object.keys(value).filter((key) => key !== "topics" && key !== "$schema");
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

  if (errors.length > 0) return { isOk: false, errors };

  return { isOk: true, value: { topics } };
}
