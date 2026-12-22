/**
 * The files sync keeps in a project for each topic it takes, worked out without touching the disk:
 *
 * - `docs/guidelines/<topic>.md`, the shared text with the paths it loads for, a note on where to
 *   change it, and the project's own additions from `<topic>.in-this-project.md` beside it;
 * - `.claude/rules/<topic>.md`, a link to it, which Claude Code loads by its `paths`;
 * - `.agents/rules/<topic>.md`, which points other agents at it with the same paths.
 */
import type { Settings } from "./setting/index.ts";

/** One shared topic, as `guidelines/topics.json` and its Markdown file describe it. */
export type Topic = {
  readonly name: string;
  readonly title: string;
  readonly description: string;
  /** Where it applies. Empty: always. */
  readonly paths: readonly string[];
  readonly text: string;
};

/** A file sync keeps: Markdown it writes, or a link it makes. */
export type Entry =
  | { readonly type: "file"; readonly path: string; readonly content: string }
  | { readonly type: "link"; readonly path: string; readonly target: string };

export const directory = "docs/guidelines";

/** The name of the file beside a topic's copy that holds the project's own additions. */
export function nameAdditions(topic: string): string {
  return `${topic}.in-this-project.md`;
}

function writeFrontMatter(paths: readonly string[]): string {
  if (paths.length === 0) return "";

  // JSON strings are YAML strings too, so a path with a quote or a colon stays one path.
  const lines = paths.map((path) => `  - ${JSON.stringify(path)}`);
  return ["---", "paths:", ...lines, "---", "", ""].join("\n");
}

function writeNote(topic: string): string {
  return [
    `<!-- Copied from @claas.dev/guidelines by \`claas-dev-guidelines sync\`; don't edit it here.`,
    `Change the shared text in claas.dev (packages/guidelines/guidelines/${topic}.md), and this project's`,
    `additions in ${nameAdditions(topic)} beside this file. -->`,
    "",
    "",
  ].join("\n");
}

function writeAdditions(additions: string | undefined): string {
  if (additions === undefined) return "";

  return `\n## In this project\n\n${additions.trim()}\n`;
}

function writeAgentRule(topic: Topic, paths: readonly string[]): string {
  const source = `../../${directory}/${topic.name}.md`;
  const isAlways = paths.length === 0;
  const trigger = isAlways
    ? "trigger: always_on"
    : `trigger: glob\nglobs: ${JSON.stringify(paths.join(", "))}`;
  const when = isAlways ? "before writing or reviewing code" : "before working on these files";
  return `---\n${trigger}\ndescription: ${JSON.stringify(topic.description)}\n---\nRead @${source} ${when}. It applies to all of them, and is referenced rather than inlined so it isn't cut at an agent's size limit for a rule.\n`;
}

/**
 * Works out every file for the topics a project takes. `additions` holds the text of each
 * `<topic>.in-this-project.md` the project has.
 */
export function build(
  topics: readonly Topic[],
  settings: Settings,
  additions: ReadonlyMap<string, string>,
): Entry[] {
  return topics
    .values()
    .filter((topic) => settings.topics.has(topic.name))
    .flatMap((topic) => {
      const paths = settings.topics.get(topic.name)?.paths ?? topic.paths;
      const content =
        writeFrontMatter(paths) +
        writeNote(topic.name) +
        topic.text.trim() +
        "\n" +
        writeAdditions(additions.get(topic.name));
      return [
        { type: "file", path: `${directory}/${topic.name}.md`, content },
        {
          type: "link",
          path: `.claude/rules/${topic.name}.md`,
          target: `../../${directory}/${topic.name}.md`,
        },
        {
          type: "file",
          path: `.agents/rules/${topic.name}.md`,
          content: writeAgentRule(topic, paths),
        },
      ] satisfies Entry[];
    })
    .toArray();
}
