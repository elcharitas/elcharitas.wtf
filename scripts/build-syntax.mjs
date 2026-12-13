import { readFileSync, writeFileSync } from "node:fs";

const languages = [
  "core", "markup", "clike", "javascript", "typescript", "rust",
  "python", "bash", "json", "yaml", "solidity",
];
const license = readFileSync("node_modules/prismjs/LICENSE", "utf8");
const scripts = languages.map((language) =>
  readFileSync(`node_modules/prismjs/components/prism-${language}.min.js`, "utf8"),
);

writeFileSync("public/syntax.js", `/*! Prism.js 1.30.0\n${license}*/\n${scripts.join("\n")}\n`);
