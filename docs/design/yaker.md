# YAKER visual direction

Keep the brain inside its hexagon and pair it with the name **YAKER**. The mark connects the project to Sentra Brain. The name, navigation and copy should make it clear that YAKER retrieves evidence for other applications.

## Artwork and permissions

The owner authorized the original Sentra artwork for YAKER on 18 December 2026 without requiring attribution. The links below record provenance rather than a dependency. This permission covers the artwork used here. It does not set a license for YAKER or import Sentra's software. Sentra's [repository license](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/LICENSE) is AGPL-3.0 and its [README](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/README.md) discusses separate commercial terms.

| YAKER asset | Source at the reviewed revision | Use |
| --- | --- | --- |
| [Small mark](../../src/brand/yaker-64.png) | [Sentra Web 64 px](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/frontends/sentra-web/public/sentra_brain_logo_64.png) | Navigation, displayed at 32 CSS pixels |
| [Large mark](../../src/brand/yaker-512.png) | [Sentra website 512 px](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/frontends/website/public/sentra_brain_logo_512.png) | Public introduction, displayed at 128 to 192 CSS pixels |
| [Tab icon](../../src/brand/favicon.svg) | [Sentra website favicon](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/frontends/website/public/favicon.svg) | Browser tab. Only trailing whitespace changed. |

Use an empty image alternative beside a visible YAKER label. A standalone home link needs the accessible name "YAKER home". Apply `yaker-mark` for a dark backing behind the pale outline in either appearance. The [admin sidebar](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/frontends/sentra-admin/src/components/Sidebar.tsx) uses Lucide chevrons. Reuse `chevron-left` and `chevron-right` inline from `lucide-static` so their stroke follows the button text. Retain the [Lucide ISC notice and Feather attribution](https://github.com/lucide-icons/lucide/blob/0.525.0/LICENSE) with redistributed icons.

## Theme

Import [the YAKER stylesheet](../../src/brand/theme.css) through a CSS bundler. It loads Lighthouse UI before the overrides. Use `class="lh-root"` on the body and `data-lh-theme="system"`, `light` or `dark` on the document root. The [Lighthouse guide](DESIGN.md) governs component semantics. The [admin palette](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/frontends/sentra-admin/src/styles/theme.css) and [website styles](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/frontends/website/src/styles/global.css) inform these choices:

| Reference | Lighthouse roles | Direction |
| --- | --- | --- |
| Night backdrop and panels | `--lh-canvas`, `--lh-surface`, `--lh-text` | Keep the two navy tones and off-white text. Reverse the contrast on light surfaces. Omit the grid behind reading areas. |
| Signal blue and pale hover | `--lh-action`, `--lh-on-action`, `--lh-action-hover`, `--lh-focus` | Use dark labels on bright blue. Deepen blue for light backgrounds. Keep the focus outline distinct from selection. |
| Sidebar and form boundaries | `--lh-border-strong`, `--lh-action-soft` | Keep a visible control edge. Pair selection with `aria-current` and heavier text instead of relying on the purple hover fill. |
| Headings, labels and IDs | `--lh-font-sans`, `--lh-text-base`, `--lh-text-large`, `--lh-font-mono` | Keep a system face, bold headings and a restrained type scale. Reserve monospace for IDs and commands. |
| Panel and navigation spacing | `--lh-space-2`, `--lh-space-4`, `--lh-space-8`, `--lh-radius-panel` | Use 8 px gaps, 16 px insets and 32 px section spacing at the default root size. Keep native feedback pairs. |

## Future surfaces

**Admin.** Adapt the [220/56 px rail](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/frontends/sentra-admin/src/components/Sidebar.css) to Sources, Operations and Search. Use a named button with `aria-expanded` and `aria-controls`. Keep the current domain visible. On narrow screens use a labelled disclosure above the content, not a permanent rail. Escape should close it and return focus. Do not animate width.

Show pending, ready and failed revisions in words. During replacement, name the revision readers can still find. Keep the query on error and offer an explicit text search when semantic search is unavailable. Distinguish an empty collection from no matches. Show the source, revision and line range beside every excerpt.

**Public site.** Keep the [compact header](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/frontends/website/src/components/Header.astro) and [centered introduction](https://github.com/juangcarmona/sentra-platform/blob/14bf8c9a0602d9c0d7a897207b069ce9182b148d/frontends/website/src/components/Hero.astro). Use one heading, a short source-to-result example and a link to the API documentation when it exists. Collapse links before they wrap. Do not hide content until an animation runs or suppress keyboard focus.

Use Lighthouse's visible focus and `--lh-motion-fast` for any color transitions. Ensure focused content clears a sticky header and controls remain reachable at 320 CSS pixels. Check the real navigation, zoom, keyboard order, assistive technology announcements and reduced motion when those surfaces exist. No interface is part of this proposal.
