declare const brand: unique symbol;

/**
 * Why a project replaces a shared setting: text that isn't blank. It's a plain string at runtime,
 * but only {@link parseReason} makes one, so holding a `Reason` proves one was given.
 */
export type Reason = string & { readonly [brand]: "Reason" };

/** A reason from `guidelines.json`, or `undefined` for a value that isn't text that says something. */
export function parseReason(value: unknown): Reason | undefined {
  if (typeof value !== "string" || value.trim() === "") return undefined;

  // oxlint-disable-next-line typescript/consistent-type-assertions -- The check above makes sure it isn't blank, which is all a Reason promises; reason.test.ts holds it.
  return value as Reason;
}
