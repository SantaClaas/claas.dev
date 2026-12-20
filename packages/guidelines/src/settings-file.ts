/**
 * A shared settings file, such as `clippy.toml`, as sync keeps it in a project. The tools read one
 * file and can't include another, so sync writes the whole file: a note on where to change it, the
 * shared settings, and the project's own from `<name>.in-this-project.toml` beside it. A project
 * setting that replaces a shared one leaves the shared one out, and needs its reason in
 * `guidelines.json`, so a deviation is data sync can check rather than a comment it has to find.
 *
 * The shared files hold one top-level setting per line, which a test keeps true, so sync can find
 * and drop one without a TOML parser.
 */
import type { Entry } from "./copy.ts";
import type { FileSettings, Result } from "./settings.ts";

/** A shared settings file from the package's `settings/`. */
export type SettingsFile = { readonly name: string; readonly text: string };

/** The name of the file beside a settings file that holds the project's own settings. */
export function nameAdditions(file: string): string {
  const extension = file.lastIndexOf(".");
  return extension === -1
    ? `${file}.in-this-project`
    : `${file.slice(0, extension)}.in-this-project${file.slice(extension)}`;
}

const keyPattern = /^([A-Za-z0-9_-]+)\s*=/u;

/** The top-level keys a TOML text sets, from the lines that start with one. */
export function readKeys(text: string): string[] {
  return text
    .split("\n")
    .values()
    .map((line) => keyPattern.exec(line)?.[1])
    .filter((key) => key !== undefined)
    .toArray();
}

/**
 * The shared text without the settings the project replaces. A block of lines between blank lines
 * whose settings all go goes with its comments.
 */
function dropSettings(text: string, keys: ReadonlySet<string>): string {
  return text
    .trim()
    .split("\n\n")
    .values()
    .flatMap((block) => {
      const lines = block.split("\n");
      const kept = lines.filter((line) => !keys.has(keyPattern.exec(line)?.[1] ?? ""));
      const hasSettings = lines.some((line) => keyPattern.test(line));
      const hasSettingsLeft = kept.some((line) => keyPattern.test(line));
      return hasSettings && !hasSettingsLeft ? [] : [kept.join("\n")];
    })
    .toArray()
    .join("\n\n");
}

function writeNote(file: string, replaced: readonly string[]): string {
  const lines = [
    `# Copied from @claas.dev/guidelines by \`claas-dev-guidelines sync\`; don't edit it here. Change`,
    `# the shared settings in claas.dev (packages/guidelines/settings/${file}), and this project's in`,
    `# ${nameAdditions(file)} beside this file.`,
  ];
  if (replaced.length > 0) {
    lines.push(`# This project replaces ${replaced.join(", ")}; guidelines.json says why.`);
  }

  return `${lines.join("\n")}\n\n`;
}

/**
 * Works out the file sync keeps for one shared settings file, or what's wrong with the project's
 * settings for it.
 */
export function build(
  file: SettingsFile,
  settings: FileSettings,
  additions?: string,
): Result<Entry> {
  const shared = new Set(readKeys(file.text));
  const replaced = readKeys(additions ?? "").filter((key) => shared.has(key));
  const errors = [
    ...replaced
      .values()
      .filter((key) => !settings.replaced.has(key))
      .map(
        (key) =>
          `${nameAdditions(file.name)} replaces the shared "${key}". Say why in guidelines.json: "files": { "${file.name}": { "replaced": { "${key}": { "reason": "…" } } } }.`,
      )
      .toArray(),
    ...settings.replaced
      .keys()
      .filter((key) => !replaced.includes(key))
      .map(
        (key) =>
          `guidelines.json gives a reason for replacing "${key}" in ${file.name}, which ${nameAdditions(file.name)} doesn't replace. Take the reason out.`,
      ),
  ];
  if (errors.length > 0) return { isOk: false, errors };

  const own = additions === undefined ? "" : `\n# In this project\n\n${additions.trim()}\n`;
  const content =
    writeNote(file.name, replaced) + dropSettings(file.text, new Set(replaced)) + "\n" + own;
  return { isOk: true, value: { type: "file", path: file.name, content } };
}
