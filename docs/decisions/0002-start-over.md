# 0002 Start over, and keep only the content

**Status:** Accepted, 2026-12-20.

## Context

The repository held the author's website (its last state is [1bfdc73](https://github.com/SantaClaas/claas.dev/tree/1bfdc73a3d34675312e17c99a73a92c6b9ed4485)), built with Eleventy and WebC in `eleventy/`, styled with Tailwind CSS, and an older Vite page at the root, with dependencies last updated in March 2026. As the author's monorepo (see [0001](0001-one-repository.md)) it needs a structure the old site doesn't have.

## Decision

The repository starts over (the author, 2026-12-19). Only the content carries over, taken from that commit:

- the posts in `eleventy/posts/`,
- the résumé: `eleventy/resume.webc` and its data in `eleventy/_data/` (experience, education, skills),
- the color page (`eleventy/color.webc`),
- the images: the photos and the logos.

Everything else, the stack, the styles, the components, the build and the workflow, is decided anew, each in a record of its own. Nothing is kept because it was there.

## Alternatives

- **Rework the old site in place.** Not chosen (the author, 2026-12-19); reasons not recorded.

## Consequences

- **The old code stays in the history**, at [1bfdc73](https://github.com/SantaClaas/claas.dev/tree/1bfdc73a3d34675312e17c99a73a92c6b9ed4485), and can be looked up, but nothing depends on it. The pull request that starts over removes it in a commit of its own.
- **The content may need converting** to the new site's format, such as the WebC pages to Astro components and the posts' front matter.
- **Addresses of existing pages** should keep working, or redirect, so links from elsewhere don't break. Not yet decided.
