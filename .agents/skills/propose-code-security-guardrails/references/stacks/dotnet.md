# Propose .NET controls

Read this profile when proposing controls for a .NET component. Inspect the installed SDK, target frameworks, package management, analyzer configuration, and actual CI commands. Version-sensitive examples below require compatibility checks before application.

## Build-time source analysis

Prefer targeted security diagnostics supported by the installed analyzer. Configure relevant rule severities explicitly and confirm they run during the actual CI build. Inspect suppressions and generated-code exclusions. A broad warnings-as-errors setting does not enable disabled rules.

For example, CA3001 can inform SQL injection review when the analyzer supports the path. Microsoft documents cross-assembly limitations and default-disabled behavior for .NET 10. Recommend a supported alternative or a focused test if the source-to-sink path crosses that boundary. Do not promise complete injection coverage from one diagnostic.

## Dependency audit

NuGet audit behavior depends on SDK, project format, configuration, and advisory sources. Inspect direct/transitive coverage explicitly. Where supported, propose `NuGetAudit=true`, the appropriate `NuGetAuditMode`, and a severity policy selected for the project.

Promote applicable audit diagnostics to errors in the audit job. For a proposed high/critical policy, account for NU1903 and NU1904 as vulnerability decisions. Treat NU1900 lookup errors and applicable NU1905 missing-database warnings as incomplete analysis, rather than successful audits. Verify code support against the selected SDK. Preserve existing warning policy when appending codes; inspect exclusions that could undo the intended behavior.

If the proposal uses a separate restore audit, make that step explicit. A subsequent `build --no-restore` cannot establish that the audit ran. Record advisory-source availability and audit scope, not only the build exit code. Choose an offline snapshot policy deliberately when network access is restricted; disclose freshness limits.

## Application security contracts

For authorization gaps, propose focused integration tests using the application's real routing, policy registration, and persistence filtering where practical. Include separate identities and tenants, authorized access, absent records, and relevant privileged exceptions. A unit test can isolate a query defect; it leaves endpoint wiring unverified.

For native interop or unsafe code, inspect the native toolchain before proposing memory instrumentation. Managed-code analyzers alone do not establish coverage for those components.

## Validation and integration

Use an isolated violating sample to confirm the selected diagnostic or test fails. Show the corrected sample passes and the expected components were analyzed. Exercise audit-source failure when audit completeness is mandatory. Read [CI enforcement](../mechanisms/ci-enforcement.md) when the proposal must block delivery; distinguish local checks from observed protected-branch behavior.

## Primary references

Reviewed on 2026-12-05. Consult the sections needed for the installed version.

- [Microsoft security diagnostics](https://learn.microsoft.com/en-us/dotnet/fundamentals/code-analysis/quality-rules/security-warnings).
- [CA3001 limitations](https://learn.microsoft.com/en-us/dotnet/fundamentals/code-analysis/quality-rules/ca3001).
- [NuGet audit configuration and diagnostics](https://learn.microsoft.com/en-us/nuget/concepts/auditing-packages).
