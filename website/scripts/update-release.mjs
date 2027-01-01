import assert from "node:assert/strict";
import { readFileSync, renameSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";

const { values: { tag, check, "allow-draft": allowDraft } } = parseArgs({
  options: { tag: { type: "string" }, check: { type: "boolean" }, "allow-draft": { type: "boolean" } },
});
if (!tag || !/^\d+\.\d+\.\d+$/.test(tag))
  throw Error("Usage: npm run release:update -- --tag VERSION [--check] [--allow-draft]");

const token = process.env.GH_TOKEN || process.env.GITHUB_TOKEN;
if (allowDraft && !token) throw Error("--allow-draft requires GH_TOKEN or GITHUB_TOKEN");
const api = "https://api.github.com/repos/ItsMeQuote/epholang";
const repo = "https://github.com/ItsMeQuote/epholang";
const headers = { Accept: "application/vnd.github+json" };
if (token) headers.Authorization = `Bearer ${token}`;

async function findRelease() {
  const response = await fetch(`${api}/releases/tags/${tag}`, { headers });
  if (response.ok) return response.json();
  if (response.status !== 404 || !allowDraft) throw Error(`GitHub returned ${response.status}`);
  // Authenticated release listings include unpublished drafts.
  for (let page = 1; ; page++) {
    const list = await fetch(`${api}/releases?per_page=100&page=${page}`, { headers });
    if (!list.ok) throw Error(`GitHub returned ${list.status}`);
    const entries = await list.json();
    const match = entries.find((entry) => entry.tag_name === tag);
    if (match) return match;
    if (entries.length < 100) throw Error(`Release ${tag} was not found`);
  }
}

const release = await findRelease();
if (!allowDraft && release.prerelease) throw Error("Expected a stable release");
if (release.draft && !allowDraft) throw Error("Use --allow-draft to inspect a draft");
if (release.tag_name !== tag || !release.name || !release.html_url?.startsWith(repo + "/releases/")
    || typeof release.draft !== "boolean" || typeof release.prerelease !== "boolean"
    || !Number.isFinite(Date.parse(release.created_at))
    || (!release.draft && !Number.isFinite(Date.parse(release.published_at))))
  throw Error("Incomplete release metadata");

const expected = new Map();
for (const [target, system, extension] of [
  ["pc-windows-msvc", "Windows", "zip"],
  ["apple-darwin", "macOS", "tar.gz"],
  ["unknown-linux-gnu", "Linux (glibc)", "tar.gz"],
  ["unknown-linux-musl", "Linux (musl)", "tar.gz"],
]) {
  for (const [arch, label] of [["x86_64", "x86-64"], ["aarch64", "ARM64"]]) {
    expected.set(`epholang-${tag}-${arch}-${target}.${extension}`, { kind: "interpreter", platform: `${system} ${label}` });
  }
}
expected.set(`epholang-language-${tag}.vsix`, { kind: "editor", platform: "VS Code" });
expected.set("SHA256SUMS", { kind: "checksums", platform: "SHA-256" });
const ids = new Set();
const assets = release.assets.map((asset) => {
  const { id, name, size, digest, browser_download_url: url } = asset;
  const mapping = expected.get(name);
  if (!mapping) throw Error(`Unexpected asset: ${name}`);
  if (asset.state !== "uploaded" || !Number.isSafeInteger(id) || id <= 0 || ids.has(id)
      || !Number.isSafeInteger(size) || size <= 0 || !/^sha256:[0-9a-f]{64}$/.test(digest)
      || !url?.startsWith(repo + "/releases/download/") || !url.endsWith("/" + name))
    throw Error(`Invalid asset metadata: ${name}`);
  expected.delete(name);
  ids.add(id);
  return { id, name, url, ...mapping, size, digest };
});
if (expected.size) throw Error(`Missing assets: ${[...expected.keys()].join(", ")}`);

const snapshot = {
  tag, name: release.name, draft: release.draft, prerelease: release.prerelease,
  createdAt: release.created_at, publishedAt: release.draft ? null : release.published_at,
  checkedAt: new Date().toISOString().slice(0, 10), url: release.html_url, assets,
};
if (check) {
  const saved = JSON.parse(readFileSync("src/data/release.json", "utf8"));
  assert.deepEqual({ ...snapshot, checkedAt: saved.checkedAt }, saved, "Release metadata changed");
} else {
  const file = "src/data/release.json";
  const temporary = `${file}.${process.pid}.tmp`;
  writeFileSync(temporary, JSON.stringify(snapshot, null, 2) + "\n", { flag: "wx" });
  renameSync(temporary, file);
}
console.log(`Verified ${release.draft ? "draft" : "published release"} ${tag}: ${assets.length} assets. ${check ? "Snapshot unchanged." : "Snapshot updated."}`);
