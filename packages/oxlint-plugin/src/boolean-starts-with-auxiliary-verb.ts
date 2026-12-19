import { defineRule, type ESTree, type Ranged } from "@oxlint/plugins";

import { AUXILIARY_VERBS, VERBS } from "./words.ts";

/**
 * A boolean whose name doesn't start with `is`, `has` or `can` is reported (see Booleans in
 * docs/guidelines/typescript.md). Without the prefix, a boolean's name is easily read as something
 * else:
 *
 * - A value that is merely truthy. JavaScript tests any value in a condition, so `if (selected)`
 *   could check a boolean, a block that may be `undefined`, or a count that may be `0`, and each
 *   fails differently. `if (isSelected)` is a yes-or-no question, and `if (selectedBlock)` checks
 *   for a value that may be missing.
 * - An action. `open`, `save` and `close` are verbs, so `if (open)` reads like a function being
 *   tested; `isOpen` can't be.
 * - A thing. `selected`, `error` and `list` are nouns, so `selected` could be the selected block
 *   itself; `isSelected` and `hasError` can't be.
 *
 * Names say what a value means, not its type; booleans are the one exception, because in a
 * condition the name is all a reader has. The rule splits the name at its first capital, digit or
 * underscore and looks the first word up in `AUXILIARY_VERBS`.
 *
 * Lint plugins see no types, so the rule goes by what the code writes down. A name is a boolean's
 * when:
 *
 * - its annotation says `boolean`: a variable, a parameter, a class field, or a property of our own
 *   interfaces and type literals;
 * - a getter says it returns `boolean`;
 * - a function or method that says it returns `boolean`, or is a type guard (`value is Theme`), and
 *   whose name doesn't start with a verb. A function named for what it does (`runCommand`,
 *   `saveNow`) and returning whether it worked isn't a question, so it keeps its verb (see
 *   `function-starts-with-verb`).
 * - a variable, class field or parameter default is given a value that can only be a boolean:
 *   `true` or `false`, a `!`, a comparison, `in` or `instanceof`, a call of `includes`, `has`,
 *   `some`, `every`, `startsWith`, `endsWith` or `test`, another boolean or a call of a predicate,
 *   known by its name (`isOpen`, `Array.isArray`), or `&&` and `||` between two of these; an arrow
 *   function whose body is one of these returns a boolean.
 *
 * Skipped:
 *
 * - Names that start with a capital or an underscore, such as constants in `UPPER_CASE`.
 * - Destructured names, which take their name from someone else's object.
 * - An object literal's properties: their names come from the type the object fills, often a
 *   library's (`{ recursive: true }`), and where that type is ours, its declaration is checked.
 *
 * A boolean the rule can't see, such as one returned by a function without an annotation, passes.
 * A name that belongs to a library disables the rule on its line and says why.
 */

/** Operators whose result is always a boolean. */
const COMPARISONS: ReadonlySet<string> = new Set([
  "==",
  "!=",
  "===",
  "!==",
  "<",
  "<=",
  ">",
  ">=",
  "in",
  "instanceof",
]);

/** Methods of the platform's own types that always return a boolean. */
const PREDICATE_METHODS: ReadonlySet<string> = new Set([
  "endsWith",
  "every",
  "has",
  "includes",
  "some",
  "startsWith",
  "test",
]);

/** The name up to its first capital, digit or underscore: `is` in `isOpen`. */
function readFirstWord(name: string): string | undefined {
  return /^[a-z]+/u.exec(name)?.[0];
}

/** Whether a name starts with an auxiliary verb, as a boolean's and a predicate's do. */
function isQuestion(name: string): boolean {
  const word = readFirstWord(name);
  return word !== undefined && AUXILIARY_VERBS.has(word);
}

/** Whether a function's name says what it does, so the boolean it returns isn't its name's. */
function isAction(name: string): boolean {
  const word = readFirstWord(name);
  return word !== undefined && VERBS.has(word);
}

/** Whether a name is one the rule checks: it starts with a lowercase word. */
function isChecked(name: string): boolean {
  return readFirstWord(name) !== undefined;
}

/** Whether an annotation says `boolean`, or a function's return type is a type guard. */
function isBooleanType(annotation: ESTree.TSTypeAnnotation | null | undefined): boolean {
  const annotated = annotation?.typeAnnotation;
  if (annotated?.type === "TSTypePredicate") return !annotated.asserts;

  return annotated?.type === "TSBooleanKeyword";
}

/** The name an expression reads or calls: `isOpen` in `dialog.isOpen`, `isArray` in `Array.isArray`. */
function readName(callee: ESTree.Expression | ESTree.Super): string | undefined {
  if (callee.type === "Identifier") return callee.name;

  if (callee.type !== "MemberExpression" || callee.computed) return undefined;

  return callee.property.type === "Identifier" ? callee.property.name : undefined;
}

/** Whether an expression can only be a boolean. */
function isBooleanExpression(node: ESTree.Expression): boolean {
  // oxlint-disable-next-line typescript/switch-exhaustiveness-check -- an expression can be any of the tree's expression types; only the ones that are always a boolean have a case, and the rest are false.
  switch (node.type) {
    case "Literal":
      return typeof node.value === "boolean";
    case "UnaryExpression":
      return node.operator === "!";
    case "BinaryExpression":
      return COMPARISONS.has(node.operator);
    case "LogicalExpression":
      return (
        node.operator !== "??" && isBooleanExpression(node.left) && isBooleanExpression(node.right)
      );
    case "ParenthesizedExpression":
      return isBooleanExpression(node.expression);

    case "Identifier":
    case "MemberExpression": {
      // Another boolean, known by its own name.
      const name = readName(node);
      return name !== undefined && isQuestion(name);
    }

    case "CallExpression": {
      const name = readName(node.callee);
      return name !== undefined && (PREDICATE_METHODS.has(name) || isQuestion(name));
    }

    default:
      return false;
  }
}

/** Whether a function returns a boolean, by its annotation or by an arrow's body. */
function isReturningBoolean(function_: ESTree.Function | ESTree.ArrowFunctionExpression): boolean {
  if (isBooleanType(function_.returnType)) return true;

  if (function_.type !== "ArrowFunctionExpression") return false;

  const body = function_.body;
  return body.type !== "BlockStatement" && isBooleanExpression(body);
}

export default defineRule({
  meta: {
    type: "suggestion",
    docs: { description: "Asks for a boolean's name to start with `is`, `has` or `can`." },
  },
  create(context) {
    function check(node: Ranged, name: string): void {
      if (!isChecked(name) || isQuestion(name)) return;

      context.report({
        node,
        message: `Start the boolean's name with "is", "has" or "can", so it reads as a question and not as a truthy value, an action or a thing: "${name}" (see Booleans in docs/guidelines/typescript.md).`,
      });
    }

    function checkFunctionName(node: Ranged, name: string): void {
      if (!isAction(name)) check(node, name);
    }

    function checkParameters(parameters: readonly ESTree.ParamPattern[]): void {
      for (const declared of parameters) {
        // A constructor's `private readonly` parameter wraps the parameter it declares.
        const pattern = declared.type === "TSParameterProperty" ? declared.parameter : declared;
        if (pattern.type === "Identifier") {
          if (isBooleanType(pattern.typeAnnotation)) check(pattern, pattern.name);

          continue;
        }

        if (pattern.type !== "AssignmentPattern" || pattern.left.type !== "Identifier") continue;

        const left = pattern.left;
        if (isBooleanType(left.typeAnnotation) || isBooleanExpression(pattern.right)) {
          check(left, left.name);
        }
      }
    }

    function checkFunction(node: ESTree.Function | ESTree.ArrowFunctionExpression): void {
      checkParameters(node.params);
      if (node.type !== "FunctionDeclaration" || node.id === null) return;

      if (isReturningBoolean(node)) checkFunctionName(node.id, node.id.name);
    }

    return {
      FunctionDeclaration: checkFunction,
      FunctionExpression: checkFunction,
      ArrowFunctionExpression: checkFunction,
      TSDeclareFunction: checkFunction,
      TSFunctionType(node) {
        checkParameters(node.params);
      },
      VariableDeclarator(node) {
        if (node.id.type !== "Identifier") return;

        const { id, init } = node;
        if (isBooleanType(id.typeAnnotation)) {
          check(id, id.name);
          return;
        }

        if (init === null) return;

        const isFunction =
          init.type === "ArrowFunctionExpression" || init.type === "FunctionExpression";
        if (!isFunction) {
          if (isBooleanExpression(init)) check(id, id.name);

          return;
        }

        if (isReturningBoolean(init)) checkFunctionName(id, id.name);
      },
      PropertyDefinition(node) {
        if (node.key.type !== "Identifier" || node.computed) return;

        const { key, value } = node;
        if (isBooleanType(node.typeAnnotation) || (value !== null && isBooleanExpression(value))) {
          check(key, key.name);
        }
      },
      MethodDefinition(node) {
        if (node.kind === "constructor" || node.kind === "set") return;

        if (node.key.type !== "Identifier" || node.computed) return;

        if (!isReturningBoolean(node.value)) return;

        if (node.kind === "get") {
          check(node.key, node.key.name);
          return;
        }

        checkFunctionName(node.key, node.key.name);
      },
      TSPropertySignature(node) {
        if (node.key.type !== "Identifier" || node.computed) return;

        const annotation = node.typeAnnotation;
        const signature = annotation?.typeAnnotation;
        if (signature?.type !== "TSFunctionType") {
          if (isBooleanType(annotation)) check(node.key, node.key.name);

          return;
        }

        if (isBooleanType(signature.returnType)) checkFunctionName(node.key, node.key.name);
      },
      TSMethodSignature(node) {
        checkParameters(node.params);
        if (node.kind !== "method" || node.key.type !== "Identifier" || node.computed) return;

        if (isBooleanType(node.returnType)) checkFunctionName(node.key, node.key.name);
      },
    };
  },
});
