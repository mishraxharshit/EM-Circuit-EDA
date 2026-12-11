# Project website (Astro + Starlight)

The site presents the project: landing page, vision, roadmap, strategy, theory notes with
equations, decisions and the journal. **The content lives in `../docs/`**; the build copies it
(`scripts/sync-docs.mjs`) and adds what Starlight needs. Edit the Markdown in `docs/`, not
the generated copy in `src/content/docs/project/`. Only the landing page
(`src/content/docs/index.mdx`) is written here.

## Run locally
```
cd site
npm install
npm run dev        # http://localhost:4321
npm run build      # static site in dist/
```

## Write math
Use `$...$` inline and `$$...$$` for display equations in any file under `docs/`
(KaTeX; see `docs/04-theory/fdtd-2d.md`). Do not use a bare dollar sign for money.

## Publish on GitHub Pages
1. Push the repository to GitHub (branch `main`).
2. Repository Settings, Pages, Source: **GitHub Actions** (once).
3. Every push that changes `site/` or `docs/` runs `.github/workflows/pages.yml` and deploys
   to `https://<your-user>.github.io/<repository-name>/`.

If the repository is named `<your-user>.github.io`, the site lives at the root: set
`ASTRO_BASE` to `/` in the workflow.
