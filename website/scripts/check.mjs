import { readFileSync, existsSync } from "node:fs";
import assert from "node:assert/strict";
const r = JSON.parse(readFileSync("src/data/release.json", "utf8"));
assert(
  r.tag &&
    r.name &&
    (r.draft ? r.url.startsWith("https://github.com/ItsMeQuote/epholang/releases/") : r.url === `https://github.com/ItsMeQuote/epholang/releases/tag/${r.tag}`),
);
assert(r.prerelease === true || r.prerelease === false);
for (const a of r.assets) {
  assert(["interpreter", "editor", "checksums"].includes(a.kind));
  assert(
    a.url.startsWith(
      `https://github.com/ItsMeQuote/epholang/releases/download/${r.draft ? "" : r.tag + "/"}`,
    ),
  );
  assert(
    decodeURIComponent(new URL(a.url).pathname.split("/").at(-1)) === a.name,
  );
}
const read = path => readFileSync(path, "utf8");
const version = read("../Cargo.toml").match(/^version = "([^"]+)"/m)[1];
const editor = JSON.parse(read("../editors/vscode/package.json"));
const lock = JSON.parse(read("../editors/vscode/package-lock.json"));
for (const value of [editor.version, lock.version, lock.packages[""].version,
  read("src/data/site.ts").match(/currentVersion = "([^"]+)"/)[1],
  read("../Cargo.lock").match(/name = "epholang"\s+version = "([^"]+)"/)[1]]) {
  assert.equal(value, version);
}
for (const file of ["README.md", "README.ru.md", "editors/vscode/README.md"]) {
  assert(read("../" + file).includes("/releases/tag/" + version), file);
}
for (const file of ["README.md", "README.ru.md", "MIGRATION.md", "MIGRATION.ru.md",
  "ROADMAP.md", "ROADMAP.ru.md", "CHANGELOG.md", "CHANGELOG.ru.md", "RELEASE.md"]) {
  const source = read("../" + file);
  assert(source.includes(version), file);
  for (const [, link] of source.matchAll(/\]\(([^)]+)\)/g)) {
    if (!/^(https?:|#)/.test(link)) assert(existsSync("../" + link.split("#")[0]), link);
  }
}
for (const [, file] of read("src/data/site.ts").matchAll(/file: "([^"]+\.epho)"/g))
  assert(existsSync("../examples/" + file), file);
if (process.argv.includes("--published") || r.tag === version) {
  assert.equal(r.tag, version);
  assert.equal(r.draft, false);
  assert.equal(r.prerelease, false);
  assert(Number.isFinite(Date.parse(r.publishedAt)));
  assert.equal(r.name, read("../RELEASE.md").split("\n")[0].slice(2));
  assert.equal(r.assets.length, 10);
  assert.equal(new Set(r.assets.map(a => a.id)).size, 10);
  for (const asset of r.assets) {
    assert(asset.size > 0 && /^sha256:[a-f0-9]{64}$/.test(asset.digest));
    assert(asset.name.includes("-" + version) || asset.name === "SHA256SUMS");
  }
}
assert(existsSync("../editors/vscode/syntaxes/epholang.tmLanguage.json"));
console.log("Release metadata, example sources and grammar validated.");
