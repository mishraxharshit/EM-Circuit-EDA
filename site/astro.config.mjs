import { defineConfig } from 'astro/config';
import starlight from '@astrojs/starlight';
import remarkMath from 'remark-math';
import rehypeKatex from 'rehype-katex';

// In CI these come from the repository name (see .github/workflows/pages.yml).
const site = process.env.ASTRO_SITE || 'http://localhost:4321';
const base = process.env.ASTRO_BASE || '/';
const repo = process.env.GITHUB_REPOSITORY || 'YOUR-USER/em-circuit-eda';

export default defineConfig({
  site,
  base,
  markdown: {
    remarkPlugins: [remarkMath],
    rehypePlugins: [rehypeKatex],
  },
  integrations: [
    starlight({
      title: 'EM-Circuit-EDA',
      description:
        'Open research on differentiable analog/RF design: gradients from layout through EM and circuit simulation to performance.',
      social: [{ icon: 'github', label: 'GitHub', href: `https://github.com/${repo}` }],
      customCss: ['katex/dist/katex.min.css', './src/styles/custom.css'],
      sidebar: [
        { label: 'Start here', items: [
          { label: 'Getting started', link: '/project/getting-started/' },
          { label: 'Troubleshooting', link: '/project/troubleshooting/' },
          { label: 'Vision', link: '/project/01-overview/vision/' },
          { label: 'Architecture', link: '/project/01-overview/architecture/' },
          { label: 'Glossary', link: '/project/01-overview/glossary/' },
          { label: 'Prior art', link: '/project/01-overview/prior-art/' },
        ]},
        { label: 'Research', items: [{ autogenerate: { directory: 'project/02-research' } }] },
        { label: 'Planning', items: [{ autogenerate: { directory: 'project/03-planning' } }] },
        { label: 'Theory', items: [{ autogenerate: { directory: 'project/04-theory' } }] },
        { label: 'Decisions (ADR)', items: [{ autogenerate: { directory: 'project/05-decisions' } }] },
        { label: 'Journal', items: [{ autogenerate: { directory: 'project/06-journal' } }] },
        { label: 'Venture', items: [{ autogenerate: { directory: 'project/07-venture' } }] },
      ],
    }),
  ],
});
