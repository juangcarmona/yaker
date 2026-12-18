# Web interfaces

Use for browser applications and websites at any viewport size. Start with the project's components and supported browser/device matrix. Native app conventions do not automatically apply to mobile web.

## Structure and interaction

Use semantic elements for their purpose: links navigate, buttons act, headings express content hierarchy, and form controls have persistent accessible labels. Prefer native browser behavior or an established accessible component over custom interaction machinery. Expose relevant name, role, value, and state. A clickable surface needs keyboard operation and a visible focus treatment, not only a pointer handler.

Keep reading and focus order meaningful when layout changes. Modal dialogs need appropriate initial focus, focus containment, dismissal, and return to the opener. Avoid obscuring focused controls with sticky headers, banners, or the on-screen keyboard. Hover can add information but cannot be the only way to discover or operate an action.

Preserve expected Back/Forward, open-in-new-tab, and reload behavior. Represent shareable navigation and filter state in the URL when the product requires it. Do not encode sensitive values into it. Respect paste, autofill, and appropriate input types. Keep entered values after validation or a failed save; associate errors with affected fields and provide a clear recovery action. Announce asynchronous changes without moving focus unnecessarily.

## Layout and visual system

Choose breakpoints where the content or controls stop working, using existing project tokens when available. Change structure when needed: a list/detail layout can become a navigable sequence, and a dense table can retain purposeful horizontal scrolling. Avoid blanket rules that hide essential columns or forbid all horizontal scroll. Check the surrounding page still reflows and keeps actions reachable.

Use a type scale with distinguishable roles and readable measures. Reuse semantic surface, text, border, action, and feedback colors across supported themes. Evaluate actual foreground/background combinations, including overlays and interactive states. For WCAG 2.2 AA, ordinary text generally needs 4.5:1 contrast, large text 3:1, and applicable non-text UI information 3:1; inspect each criterion's applicability and exceptions. Color alone must not carry a state or chart meaning.

Pointer targets under WCAG 2.2 criterion 2.5.8 are at least 24 by 24 CSS pixels unless a documented exception applies, including sufficient spacing. This is a minimum criterion, not a recommended universal control size. Provide comfortable touch areas for the actual context. CSS pixels, Apple points, and Android dp are not interchangeable units.

Keep meaningful motion brief and interruptible. Honor reduced motion; provide alternatives where motion is essential to understanding. Reserve image/media space to limit disruptive shifts, and use appropriate asset sizes and loading priority. Measure performance on the actual task before claiming a budget or improvement. Avoid decorative effects that prevent interaction or hide content while scripts load.

## Checks and sources

Verify keyboard and pointer/touch paths, focus, forms, zoom/reflow, long content, and supported themes at relevant viewport sizes. Automated accessibility findings need interpretation and manual checks. A successful DOM test does not establish visual quality, and a mobile browser preview does not qualify a native app.

- [WCAG 2.2](https://www.w3.org/TR/WCAG22/): normative success criteria and exceptions.
- [WAI-ARIA Authoring Practices](https://www.w3.org/WAI/ARIA/apg/): interaction patterns when native controls do not cover the task.
- [W3C evaluation tools](https://www.w3.org/WAI/test-evaluate/tools/selecting/): what automation can and cannot establish.
- [Vercel Web Interface Guidelines](https://vercel.com/design/guidelines): additional practical review prompts; assess against the project's requirements.
