# Review .NET code

Read this profile for C#, ASP.NET Core, and NuGet components in scope. Inspect the actual SDK, target frameworks, endpoint style, analyzer settings, and package sources before selecting checks. Load the JavaScript/TypeScript profile only if a relevant client or Node component is also in scope.

## Follow request and identity boundaries

Trace routes through authentication, authorization policies, resource loading, and persistence. Check minimal API groups as well as controller attributes. Determine whether fallback policies and global query filters apply to this path. Follow background jobs and alternate endpoints that may bypass request middleware.

For object access, check tenant and ownership constraints using server-validated identity. A tenant identifier supplied in a body or header is not sufficient authority by itself. Test the project's intended administrator exceptions separately rather than treating all cross-owner access as a defect.

## Inspect sensitive operations

| Area | Evidence to inspect |
| --- | --- |
| SQL | Raw and interpolated SQL calls, command construction, and actual parameter binding. An ORM does not protect unrelated raw queries. |
| Deserialization and binding | Untrusted type selection, unsafe serializers, and binding of fields the caller must not control. |
| Files, processes, and outbound HTTP | Path containment, archive extraction, shell invocation, URL restrictions, and redirect handling. |
| Browser-facing behavior | Cookie settings, antiforgery where applicable, output encoding, and CORS in the actual authentication model. |
| Cryptography and secrets | Key handling, token validation configuration, insecure algorithm use, and sensitive logging. |

Check request-size limits, cancellation, and expensive operations when attacker-controlled work could exhaust resources. Distinguish managed application code from native dependencies, interop, or unsafe blocks that need additional memory-safety analysis.

## Interpret available checks

Inspect which Roslyn security rules are installed and enabled. A successful build does not mean every security rule ran. For example, Microsoft's CA3001 documentation lists it as disabled by default in .NET 10 and describes cross-assembly data-flow limitations. Verify the project's version rather than assuming equivalent behavior.

For NuGet findings, identify direct and transitive dependencies, target frameworks, audit configuration, advisory source availability, and suppressions. Separate affected-version evidence from a demonstrated application exploit. A failed advisory lookup leaves audit coverage unresolved.

Useful focused verification includes two authenticated users, two tenants, missing identity, intended privileged access, and absent objects. Use synthetic data and a disposable test environment. Report whether the test exercised the real endpoint and authentication pipeline or only a handler with injected identity.

## Primary references

These links support targeted lookup; read the relevant section rather than loading every document. Reviewed on 2026-12-05; recheck capabilities against the installed version.

- [Microsoft security rules](https://learn.microsoft.com/en-us/dotnet/fundamentals/code-analysis/quality-rules/security-warnings).
- [CA3001 defaults and limitations](https://learn.microsoft.com/en-us/dotnet/fundamentals/code-analysis/quality-rules/ca3001).
- [NuGet dependency auditing](https://learn.microsoft.com/en-us/nuget/concepts/auditing-packages).
