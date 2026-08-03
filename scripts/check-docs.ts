import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";

const root = process.cwd();
const failures: string[] = [];
const requiredFiles = [
  "docs/index.html",
  "docs/documentation-agent.html",
  "docs/architecture/current-system.html",
  "docs/architecture/managed-platform.html",
  "docs/templates/feature.html",
  "docs/releasing.html",
  "docs/features/index.html",
  "docs/operations/index.html",
  "docs/security/index.html",
];

const readRequired = (relativePath: string): string | undefined => {
  const absolutePath = join(root, relativePath);
  if (!existsSync(absolutePath)) {
    failures.push(`missing required documentation file: ${relativePath}`);
    return undefined;
  }

  const content = readFileSync(absolutePath, "utf8");
  if (!content.trimStart().toLowerCase().startsWith("<!doctype html")) {
    failures.push(`documentation file is not HTML: ${relativePath}`);
  }
  if (!content.toLowerCase().includes("</html>")) {
    failures.push(`documentation file has no closing html tag: ${relativePath}`);
  }
  return content;
};

const docsFiles = new Map(requiredFiles.map((path) => [path, readRequired(path)]));

const index = docsFiles.get("docs/index.html");
if (index) {
  for (const link of [
    "documentation-agent.html",
    "architecture/current-system.html",
    "architecture/managed-platform.html",
    "releasing.html",
    "features/index.html",
    "templates/feature.html",
    "operations/index.html",
    "security/index.html",
  ]) {
    if (!index.includes(`href=\"${link}\"`)) {
      failures.push(`docs/index.html does not link to ${link}`);
    }
  }
}

const agent = docsFiles.get("docs/documentation-agent.html");
if (agent) {
  for (const requiredSection of [
    "<h2>Activation triggers</h2>",
    "<h2>Required workflow</h2>",
    "<h2>Documentation quality bar</h2>",
    "<h2>Completion checklist</h2>",
  ]) {
    if (!agent.includes(requiredSection)) {
      failures.push(`documentation agent is missing section: ${requiredSection}`);
    }
  }
}

const template = docsFiles.get("docs/templates/feature.html");
if (template) {
  for (const requiredSection of [
    "<h2>Status and ownership</h2>",
    "<h2>Problem, goals, and non-goals</h2>",
    "<h2>Architecture and data flow</h2>",
    "<h2>Security and privacy</h2>",
    "<h2>Verification evidence</h2>",
  ]) {
    if (!template.includes(requiredSection)) {
      failures.push(`feature template is missing section: ${requiredSection}`);
    }
  }
}

const docsDirectories = [
  "docs/architecture",
  "docs/features",
  "docs/operations",
  "docs/security",
  "docs/templates",
];
for (const relativeDirectory of docsDirectories) {
  const absolutePath = join(root, relativeDirectory);
  if (!existsSync(absolutePath) || readdirSync(absolutePath).length === 0) {
    failures.push(`documentation directory is empty or missing: ${relativeDirectory}`);
  }
}

const findMarkdown = (directory: string): string[] =>
  readdirSync(directory, { withFileTypes: true }).flatMap((entry) => {
    const path = join(directory, entry.name);
    if (entry.isDirectory()) return findMarkdown(path);
    return entry.name.toLowerCase().endsWith(".md") ? [path] : [];
  });

const markdownFiles = findMarkdown(join(root, "docs"));
for (const path of markdownFiles) {
  failures.push(`docs must be HTML; migrate or remove Markdown file: ${path.replaceAll("\\", "/")}`);
}

if (failures.length > 0) {
  console.error("Documentation check failed:");
  for (const failure of failures) console.error(`- ${failure}`);
  process.exit(1);
}

console.log("Documentation check passed: required HTML docs, links, sections, and directories are present.");
