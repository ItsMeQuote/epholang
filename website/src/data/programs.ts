import { readFileSync } from "node:fs";
import snapshot from "./outputs.json";
import { currentVersion } from "./site";
export const outputs: Record<string, string> = snapshot;
export const code = (file: string) =>
  readFileSync(
    new URL("../../../examples/" + file, import.meta.url),
    "utf8",
  ).trimEnd();
export const buildCode =
  "git clone https://github.com/ItsMeQuote/epholang.git\ncd epholang\ngit checkout " +
  currentVersion +
  "\ncargo build --release --locked";
