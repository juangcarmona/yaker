# Bastion deployment

The active Bastion deployment is maintained in the private [`infra.homelab`](https://github.com/juangcarmona/infra.homelab) repository. The development definition lives under `bastion/srv/services/yaker-dev`, and the service directory is generated from `observability/services/portal/registry.json`.

Development and production run as separate deployments with distinct database and withdrawal journal storage, embedding routes, access grants and identity configuration. The development deployment uses a disposable Keycloak realm and separate BGE-M3 endpoint. The production database and journal live on persistent storage, and the production embedding route uses a restricted LiteLLM credential. Both YAKER API listeners are behind private ingress.

The development deployment and its [DomusMind integration record](integrations/domusmind-keycloak.md) document the verified path from publishing a synthetic document to search, replacement and withdrawal. Swagger and OpenAPI are served by YAKER behind the same private ingress. The shared household identity deployment and production embedding capacity need qualification before promoting the new engine.

For an independent deployment, use [the generic Compose definition](../infra/compose.yaml) with the operator's issuer, audience, embedding endpoint, client grants and independently backed-up database and withdrawal journal. Keep local credentials outside Git. Verify a restore with withdrawal replay before putting real documents in service.
