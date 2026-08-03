import { execFileSync } from "node:child_process";

const runGit = (args: string[]): string =>
  execFileSync("git", args, { encoding: "utf8" }).trim();

const baseSha = process.env.DOCS_BASE_SHA;
const headSha = process.env.DOCS_HEAD_SHA;

const changedFiles = baseSha && headSha
  ? runGit(["diff", "--name-only", baseSha, headSha]).split(/\r?\n/).filter(Boolean)
  : [
      ...runGit(["diff", "--name-only", "HEAD"]).split(/\r?\n/).filter(Boolean),
      ...runGit(["status", "--porcelain"])
        .split(/\r?\n/)
        .filter(Boolean)
        .map((line) => line.slice(3).trim())
        .filter(Boolean),
    ];

const normalized = changedFiles.map((file) => file.replaceAll("\\", "/"));
const docsChanged = normalized.some(
  (file) => file.startsWith("docs/") || file === "README.md",
);

const implementationChanged = normalized.some((file) => {
  if (
    file.startsWith("docs/") ||
    file.startsWith("local/") ||
    file.startsWith("dist/") ||
    file.startsWith("node_modules/") ||
    file.endsWith(".lock") ||
    file.endsWith(".log") ||
    file === "README.md"
  ) {
    return false;
  }

  return (
    file.startsWith("src/") ||
    file.startsWith("src-tauri/") ||
    file.startsWith("app/") ||
    file.startsWith("rust-core/") ||
    file.startsWith("scripts/") ||
    file.startsWith(".github/") ||
    ["package.json", "Cargo.toml", "build.gradle.kts", "settings.gradle.kts"].includes(file)
  );
});

if (implementationChanged && !docsChanged) {
  console.error("Documentation check failed: implementation changes require a docs change.");
  console.error("Changed implementation files:");
  for (const file of normalized.filter((file) => !file.startsWith("docs/"))) {
    console.error(`- ${file}`);
  }
  console.error("Add or update documentation under docs/ (or update README.md for a small documented change).");
  process.exit(1);
}

console.log(
  implementationChanged
    ? "Documentation change present for implementation changes."
    : "No implementation change requires a documentation delta.",
);
