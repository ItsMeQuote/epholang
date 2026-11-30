# Epholang website

Use Node.js 24. From this directory run `npm ci` and `npm run dev`.
Run `npm run check`, `npm run build`, `npm run check:dist` and `npm test` to validate both locales.
Build the interpreter with `cargo build --locked` in the repository root before `npm run examples:check`.
The site reads examples and the editor grammar directly from the repository. For a verified draft, set `GH_TOKEN` or `GITHUB_TOKEN` and run `npm run release:update -- --tag 0.3.2 --allow-draft`. Add `--check` to validate without writing. After publication, run `npm run release:update -- --tag 0.3.2` before deploying.

[Russian guide](README.ru.md) · [Historical validation report (Russian)](VALIDATION.ru.md)
