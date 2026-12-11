// Copies ../docs into src/content/docs/project/ for the site build.
// docs/ stays the single source of truth; the copy is generated and not committed.
// It adds the front matter Starlight needs, and rewrites relative links.
import { promises as fs } from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const siteRoot = path.resolve(here, '..');
const repoRoot = path.resolve(siteRoot, '..');
const docsRoot = path.join(repoRoot, 'docs');
const outRoot = path.join(siteRoot, 'src/content/docs/project');

let base = process.env.ASTRO_BASE || '/';
if (!base.endsWith('/')) base += '/';
const repo = process.env.GITHUB_REPOSITORY || 'YOUR-USER/em-circuit-eda';
if (!process.env.GITHUB_REPOSITORY) {
  console.warn('sync-docs: GITHUB_REPOSITORY not set; links to code point at ' + repo);
}

async function walk(dir) {
  const entries = await fs.readdir(dir, { withFileTypes: true });
  const files = [];
  for (const e of entries) {
    const full = path.join(dir, e.name);
    if (e.isDirectory()) files.push(...(await walk(full)));
    else if (e.name.endsWith('.md')) files.push(full);
  }
  return files;
}

function outputRelative(srcFile) {
  // docs/a/b.md -> a/b ; docs/a/README.md -> a/index ; docs/README.md -> index
  let rel = path.relative(docsRoot, srcFile).replace(/\\/g, '/').replace(/\.md$/, '');
  if (rel === 'README') return 'index';
  return rel.replace(/\/README$/, '/index');
}

function pageUrl(rel) {
  return base + 'project/' + rel.replace(/index$/, '').replace(/\/$/, '') + (rel === 'index' ? '' : '/');
}

function rewriteLinks(text, srcFile) {
  return text.replace(/\]\(([^)\s]+)\)/g, (match, target) => {
    if (/^([a-z]+:|#|\/)/i.test(target)) return match;
    const [pathPart, anchor] = target.split('#');
    const resolved = path.resolve(path.dirname(srcFile), pathPart);
    const suffix = anchor ? '#' + anchor : '';
    if (resolved.startsWith(docsRoot)) {
      if (resolved.endsWith('.md')) return `](${pageUrl(outputRelative(resolved))}${suffix})`;
      return `](${pageUrl(path.relative(docsRoot, resolved).replace(/\\/g, '/') + '/index')}${suffix})`;
    }
    const rel = path.relative(repoRoot, resolved).replace(/\\/g, '/');
    return `](https://github.com/${repo}/blob/main/${rel}${suffix})`;
  });
}

function titleAndBody(text, fallback) {
  const m = text.match(/^# (.+)\n+/);
  if (!m) return { title: fallback, body: text };
  return { title: m[1].trim(), body: text.slice(m[0].length) };
}

await fs.rm(outRoot, { recursive: true, force: true });
const files = await walk(docsRoot);
for (const file of files) {
  const raw = await fs.readFile(file, 'utf8');
  const rel = outputRelative(file);
  const { title, body } = titleAndBody(raw, rel);
  const safeTitle = title.replace(/"/g, '\\"');
  const out = `---\ntitle: "${safeTitle}"\n---\n\n${rewriteLinks(body, file)}`;
  const dest = path.join(outRoot, rel + '.md');
  await fs.mkdir(path.dirname(dest), { recursive: true });
  await fs.writeFile(dest, out);
}
console.log(`sync-docs: ${files.length} files copied to src/content/docs/project/`);
