# Run with the pinned BusyBox sh mounted in the candidate containers.
set -eu

busybox=/usr/local/bin/busybox

get() {
    "$busybox" wget -q -T 2 -O - "$1"
}

case "${1:-}" in
    yaker)
        test "$(get http://127.0.0.1:8083/health/ready)" = '{"status":"ready"}'
        ;;
    identity)
        realm=http://127.0.0.1:18084/realms/yaker-documents-pilot
        oidc="$realm/protocol/openid-connect"
        discovery=$(get "$realm/.well-known/openid-configuration")
        printf '%s' "$discovery" | "$busybox" grep -Fq "\"issuer\":\"$realm\""
        printf '%s' "$discovery" | "$busybox" grep -Fq "\"token_endpoint\":\"$oidc/token\""
        jwks=$(get "$oidc/certs")
        printf '%s' "$jwks" | "$busybox" grep -Eq '"keys":[[:space:]]*\[[[:space:]]*\{'
        ;;
    *)
        exit 2
        ;;
esac
