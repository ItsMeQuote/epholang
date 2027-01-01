import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { codeToTokens } from "shiki";

const grammar = {
  ...JSON.parse(readFileSync("../editors/vscode/syntaxes/epholang.tmLanguage.json", "utf8")),
  name: "epholang",
};

async function scopes(source) {
  const { tokens } = await codeToTokens(source, {
    lang: grammar,
    theme: "github-dark",
    includeExplanation: "scopeName",
  });
  assert.equal(tokens.map(line => line.map(token => token.content).join("")).join("\n"), source);
  return tokens.map(line => line.flatMap(token => token.explanation).map(piece => ({
    text: piece.content,
    scopes: piece.scopes.map(scope => scope.scopeName),
  })));
}

function has(line, text, scope) {
  return line.some(part => part.text.includes(text) && part.scopes.includes(scope + ".epholang"));
}

test("nested quotes, interpolation and comments keep the right TextMate scopes", async () => {
  const source = String.raw`/* outer /* inner */ still comment */
Output("Result: #{strings:Repeat("Hello #{name}", 2)} #{list<str>{"}" }[1]}")`;
  const lines = await scopes(source);
  assert(has(lines[0], "still comment", "comment.block"));
  assert(has(lines[1], "Hello", "string.quoted.double"));
  assert(has(lines[1], ":", "punctuation.accessor"));
  assert(has(lines[1], "{", "punctuation.definition.list.begin"));
  assert(has(lines[1], "}", "punctuation.definition.list.end"));
  const identifier = lines[1].find(part => part.text === "name");
  assert.equal(identifier.scopes.filter(scope => scope === "meta.interpolation.epholang").length, 2);
});

test("blocks, multiline lists, union types and interpolation end in their own contexts", async () => {
  const source = [
    "function Pick(int | str value) -> str:",
    "\tif true:",
    "\t\treturn str \"#{Length(list<int>{1})} #{value}\"",
    "\telse:",
    "\t\treturn str \"none\"",
    "Output(list<",
    "\tstr",
    ">{",
    "\t\"one\",",
    "})",
    "Output(Pick(1))",
  ].join("\n");
  const lines = await scopes(source);
  assert(has(lines[0], "->", "punctuation.separator.return-type"));
  assert(has(lines[0], "|", "keyword.operator"));
  assert(has(lines[0], ":", "punctuation.section.block"));
  assert(has(lines[3], "else", "keyword.control"));
  assert(has(lines[6], "str", "meta.list.type"));
  assert(has(lines[7], "{", "punctuation.definition.list.begin"));
  assert(has(lines[8], "one", "meta.list.elements"));
  assert(has(lines[9], "}", "punctuation.definition.list.end"));
  assert(!has(lines[10], "Output", "meta.list.literal"));
  assert(has(lines[10], "Output", "support.function.builtin"));
});

test("one-line interpolation stops highlighting at a physical line break", async () => {
  const source = 'Output("broken #{/* unterminated\nOutput(1)';
  const lines = await scopes(source);
  assert(has(lines[0], "unterminated", "comment.block"));
  assert(has(lines[1], "Output", "support.function.builtin"));
  assert(!has(lines[1], "Output", "meta.interpolation"));
});

test("function results and discard have distinct scopes", async () => {
  const lines = await scopes([
    "procedure F():", "\t_ = 1", "function _N() -> none:",
    "\treturn none null", "_item = _", "_ := 1", "procedure _():",
  ].join("\n"));
  assert(has(lines[0], "procedure", "storage.type.function"));
  assert(has(lines[0], "F", "entity.name.function.definition"));
  assert(has(lines[1], "_", "keyword.operator.discard"));
  assert(has(lines[2], "_N", "entity.name.function.definition"));
  assert(has(lines[2], "->", "punctuation.separator.return-type"));
  assert(has(lines[3], "return", "keyword.control"));
  assert(has(lines[4], "_item", "variable.other.readwrite"));
  for (const index of [4, 5, 6]) assert(has(lines[index], "_", "invalid.illegal.discard"));
});

test("Datatable cells and module calls have distinct scopes in Gamma", async () => {
  const lines = await scopes([
    "datatable point:", "\tflt x", "procedure Show(point p):",
    '\tOutput("#{p:x} #{m:Round(p:x)}")',
  ].join("\n"));
  assert(has(lines[0], "datatable", "storage.type"));
  assert(has(lines[0], "point", "entity.name.type"));
  assert(has(lines[3], "x", "variable.other.property"));
  assert(has(lines[3], "Round", "entity.name.function"));
});
