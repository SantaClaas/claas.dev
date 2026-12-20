# 0003 Astro for the website

**Status:** Accepted, 2026-12-20.

## Context

The website is rebuilt from scratch (see [0002](0002-start-over.md)). It shows the author's posts, résumé and color page, and publishes the shared guidelines for agents and people (see [0001](0001-one-repository.md)): as plain Markdown at stable addresses, one version per release, with an index such as `llms.txt`.

## Decision

The website is built with [Astro](https://astro.build) (the author, 2026-12-19).

## Alternatives

- **Eleventy with WebC**, which built the old site. Not recorded why it lost.
- **Others.** Not recorded whether any were weighed.

## Consequences

Not yet worked out. To be filled in once the site is set up, including:

- how the guidelines' Markdown is served both as a page and as plain Markdown,
- whether any JavaScript reaches the browser, and which,
- where the site is hosted.
