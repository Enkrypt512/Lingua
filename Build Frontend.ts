// Bundles the TypeScript interface and copies the static files into the dist folder.

import { build } from "esbuild";
import { cpSync, mkdirSync, rmSync } from "node:fs";

rmSync("dist", { recursive: true, force: true });
mkdirSync("dist", { recursive: true });

await build({
  entryPoints: ["src/Application.ts"],
  bundle: true,
  format: "esm",
  platform: "browser",
  target: "es2022",
  outfile: "dist/Application.js",
  logLevel: "info",
});

for (let File_Name of ["index.html", "Styles.css"]) {
  cpSync(`src/${File_Name}`, `dist/${File_Name}`);
}
cpSync("src/Locales", "dist/Locales", { recursive: true });
