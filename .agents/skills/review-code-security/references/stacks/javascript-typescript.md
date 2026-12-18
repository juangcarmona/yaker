# Review JavaScript and TypeScript code

Read this profile for browser, Node.js, and JavaScript/TypeScript server components in scope. Identify the runtime, framework, rendering mode, workspace boundaries, and lockfile. Type declarations do not validate incoming JSON or establish authorization.

## Trace browser and server boundaries

Establish where code executes. Follow requests through server routes, middleware, server actions, handlers, and persistence. Client route guards and hidden buttons do not enforce server permissions. Inspect server checks and any trusted upstream enforcement before reporting a bypass.

For each sensitive operation, identify the authenticated actor, permitted resource, and tenant or ownership constraint. Inspect mass assignment when spreading request objects into updates. An object identifier being difficult to guess is not an authorization check.

## Inspect relevant sources and sinks

| Area | Evidence to inspect |
| --- | --- |
| HTML and script | Raw HTML rendering, DOM insertion, template escaping, URL contexts, and sanitization configuration. Ordinary escaped text rendering is not automatically XSS. |
| Database and process calls | Parameter binding, interpolated query fragments, shell execution, and argument boundaries. |
| Files and outbound requests | Path traversal, archive extraction, caller-selected URLs, redirects, and internal network access. |
| Object handling | Untrusted property merges, prototype-sensitive operations, and validation before privileged updates. |
| Sessions and resources | Cookie or bearer-token behavior, CSRF where applicable, expensive regular expressions, and unbounded input or work. |

Follow validation through wrappers and across files. Inspect whether a defense covers the relevant context, not only whether a validation function exists. Inspect client bundles and build-time environment exposure when secrets may cross into public assets; redact actual values in reports.

## Interpret available checks

Use the configured SAST engine and rules where available. Semgrep CE's documented data-flow scope is within a function; do not treat it as equivalent to commercial cross-file analysis. Verify framework coverage for CodeQL or another analyzer, especially custom wrappers.

For dependency review, inspect the resolved lockfile and relevant workspaces. Distinguish production, build, and development dependencies without dismissing build-time compromise. An audit needs current advisory information; successful type checking and linting do not establish this coverage. Do not run automatic dependency fixes as part of a review-only task.

For authorization suspicions, exercise owner, other owner, and other tenant identities while preserving legitimate access. Note whether identity was mocked. A unit test of a handler does not prove that the deployed route validates tokens or applies middleware.

## Primary references

Use these for the specific analyzer or audit in scope. Reviewed on 2026-12-05; check the actual runtime and tool version.

- [CodeQL coverage and framework models](https://docs.github.com/en/code-security/concepts/code-scanning/codeql/codeql-code-scanning).
- [Semgrep analysis boundaries](https://docs.semgrep.dev/semgrep-code/semgrep-pro-engine-intro).
- [npm audit behavior](https://docs.npmjs.com/cli/v11/commands/npm-audit/).
