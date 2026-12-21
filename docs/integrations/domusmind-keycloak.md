# DomusMind and Keycloak — development integration

The development API on Bastion now verifies Keycloak access tokens using a live JWKS URL. The separate development realm is `http://127.0.0.1:18083/realms/domusmind-yaker-dev`. This is a loopback-only issuer, separate from the household identity service on Node-Home.

The identity and API configuration are maintained in [`infra.homelab`](https://github.com/juangcarmona/infra.homelab), under `bastion/srv/services/yaker-dev`. The backend client and live integration test are in [`DomusMind`](https://github.com/juangcarmona/domusmind).

## Boundaries

The publisher and reader are confidential Keycloak clients using client credentials. The issued tokens have been checked for the exact development issuer, audience `yaker-dev`, and `azp` client identifier. Yaker validates the signature, issuer, audience and expiry, then maps `azp` to the local grants. This follows [BR-ISOLATION](../product/model/business-rules/br-isolation.md) and the [security boundary](../architecture/08-crosscutting-concepts/README.md).

```text
YAKER_AUTH_ISSUER=http://127.0.0.1:18083/realms/domusmind-yaker-dev
YAKER_AUTH_AUDIENCE=yaker-dev
YAKER_AUTH_CLIENT_CLAIM=azp
YAKER_AUTH_JWKS_URL=http://127.0.0.1:18083/realms/domusmind-yaker-dev/protocol/openid-connect/certs
```

Both grants map to consumer `domusmind` and domain `household-documents-dev`. `domusmind-yaker-publisher` can publish, check operations and withdraw. `domusmind-yaker-reader` can search. This domain contains synthetic development documents only. The client secrets are held by DomusMind's backend and are not present in the Yaker configuration or repository.

The old evaluation source data remains in its previous consumer. The new identities have no grant for that consumer. Sharing real documents across applications and agreeing the household visibility boundary remain product decisions, because the current grant model covers an entire domain.

## Observed result

On 21 December 2026 the live DomusMind backend integration test obtained real Keycloak service tokens, published a synthetic Markdown document, waited for indexing, searched in text and semantic modes, verified its source reference, replaced the revision and withdrew it. The test confirmed that the withdrawn source ceased to appear in both modes. Anonymous requests returned `401`. A publisher's search, a reader's publication and an ungranted domain returned `403`.

The shared Keycloak on Node-Home and the production Yaker instance remained unchanged. For production integration use the canonical HTTPS issuer and trusted CA from the approved identity deployment and provision separate application clients for that environment.
