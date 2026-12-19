import { definePlugin } from "@oxlint/plugins";

import blankLineAfterScope from "./blank-line-after-scope.ts";
import booleanStartsWithAuxiliaryVerb from "./boolean-starts-with-auxiliary-verb.ts";
import functionStartsWithVerb from "./function-starts-with-verb.ts";
import noElse from "./no-else.ts";
import noIntermediateArray from "./no-intermediate-array.ts";
import noKind from "./no-kind.ts";
import noRepeatedName from "./no-repeated-name.ts";
import noSharedNoun from "./no-shared-noun.ts";
import noSharedPrefix from "./no-shared-prefix.ts";
import oneOperationPerTry from "./one-operation-per-try.ts";
import preferUsing from "./prefer-using.ts";
import shorterBranchFirst from "./shorter-branch-first.ts";
import requireReason from "./require-reason.ts";

/** The lint rules shared between projects, named `claas.dev/<rule>` in .oxlintrc.json. */
export default definePlugin({
  meta: { name: "claas.dev" },
  rules: {
    "blank-line-after-scope": blankLineAfterScope,
    "boolean-starts-with-auxiliary-verb": booleanStartsWithAuxiliaryVerb,
    "function-starts-with-verb": functionStartsWithVerb,
    "no-else": noElse,
    "no-intermediate-array": noIntermediateArray,
    "no-kind": noKind,
    "no-repeated-name": noRepeatedName,
    "no-shared-noun": noSharedNoun,
    "no-shared-prefix": noSharedPrefix,
    "one-operation-per-try": oneOperationPerTry,
    "prefer-using": preferUsing,
    "shorter-branch-first": shorterBranchFirst,
    "require-reason": requireReason,
  },
});
