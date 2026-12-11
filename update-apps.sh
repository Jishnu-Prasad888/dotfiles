#!/usr/bin/env bash
# Update self-hosted apps on this Pi.
#
#   ./update-apps.sh                  update everything
#   ./update-apps.sh popcorn gitea    update only the named apps
#   ./update-apps.sh --list           show app names
#
# Binary apps (cairn, orchard, popcorn) come from GitHub releases.
# Docker apps (gitea, homepage) are updated with `docker compose pull`.
set -Eeuo pipefail

HOME_DIR="/home/jishnu"

BINARY_APPS=(cairn orchard popcorn)
DOCKER_APPS=(gitea homepage)
ALL_APPS=("${BINARY_APPS[@]}" "${DOCKER_APPS[@]}")

update_app() {
    local name="$1"
    local repo="$2"
    local binary="$3"
    local service="$4"
    local url
    local tmp
    local target="${HOME_DIR}/${binary}"

    echo
    echo "===== Updating $name ====="

    # Resolve the latest release's Linux ARM64 asset.
    url="https://github.com/${repo}/releases/latest/download/${binary}"
    tmp="$(mktemp "${HOME_DIR}/.${binary}.XXXXXX")"

    # Download first, preserving the current binary if download fails.
    if ! curl -fL --retry 3 --retry-delay 2 \
        "$url" -o "$tmp"; then
        echo "ERROR: Download failed for $name."
        rm -f "$tmp"
        return 1
    fi

    # Ensure the downloaded file is a Linux ARM64 executable.
    if ! file "$tmp" | grep -qE 'ELF 64-bit.*(ARM aarch64|ARM64)'; then
        echo "ERROR: Download is not a Linux ARM64 executable:"
        file "$tmp"
        rm -f "$tmp"
        return 1
    fi

    # Skip the restart if the release is the one already installed.
    if [ -f "$target" ] && cmp -s "$tmp" "$target"; then
        echo "$name is already up to date."
        rm -f "$tmp"
        return 0
    fi

    chmod +x "$tmp"

    # Stop the service before replacing its binary.
    sudo systemctl stop "$service"

    # Keep the old binary for rollback, then replace it.
    [ -f "$target" ] && cp -f "$target" "${target}.previous"
    mv -f "$tmp" "$target"

    # Restart and verify the service; roll back if it fails.
    if sudo systemctl restart "$service" &&
       sleep 3 &&
       sudo systemctl is-active --quiet "$service"; then
        echo "SUCCESS: $name updated and running."
    else
        echo "ERROR: $name failed to start on the new version."
        sudo systemctl status "$service" --no-pager || true
        if [ -f "${target}.previous" ]; then
            echo "Rolling back to the previous binary..."
            cp -f "${target}.previous" "$target"
            sudo systemctl restart "$service" || true
        fi
        return 1
    fi
}

update_docker_app() {
    local name="$1"
    local dir="$2"
    local container="$3"
    local check_url="$4"
    local before
    local after

    echo
    echo "===== Updating $name ====="

    if [ ! -f "${dir}/docker-compose.yml" ]; then
        echo "ERROR: ${dir}/docker-compose.yml not found."
        return 1
    fi

    before="$(docker inspect --format '{{.Image}}' "$container" 2>/dev/null || true)"

    if ! (cd "$dir" && docker compose pull --quiet); then
        echo "ERROR: Pulling the $name image failed."
        return 1
    fi

    # Recreates the container only if the image changed.
    if ! (cd "$dir" && docker compose up -d --remove-orphans); then
        echo "ERROR: Starting $name failed."
        return 1
    fi

    after="$(docker inspect --format '{{.Image}}' "$container" 2>/dev/null || true)"

    # Give the app a moment, then confirm it answers.
    local code=000
    for _ in $(seq 1 15); do
        code="$(curl -s -m 5 -o /dev/null -w '%{http_code}' "$check_url" || true)"
        [[ "$code" =~ ^[23] ]] && break
        sleep 2
    done

    if [[ ! "$code" =~ ^[23] ]]; then
        echo "ERROR: $name is not responding at $check_url (HTTP $code)."
        docker logs --tail 20 "$container" 2>&1 || true
        return 1
    fi

    if [ "$before" = "$after" ]; then
        echo "$name is already up to date."
    else
        echo "SUCCESS: $name updated and running."
        docker image prune -f >/dev/null
    fi
}

run_app() {
    case "$1" in
        cairn)
            update_app "Cairn" \
                "Jishnu-Prasad888/Cairn" \
                "cairn-linux-arm64" \
                "cairn.service" ;;
        orchard)
            update_app "Orchard" \
                "Jishnu-Prasad888/Orchard" \
                "orchard-linux-arm64" \
                "orchard.service" ;;
        popcorn)
            update_app "Popcorn" \
                "Jishnu-Prasad888/popcorn" \
                "popcorn-linux-arm64" \
                "popcorn.service" ;;
        gitea)
            update_docker_app "Gitea" \
                "${HOME_DIR}/gitea" \
                "gitea" \
                "http://127.0.0.1:3000/api/healthz" ;;
        homepage)
            update_docker_app "Homepage" \
                "${HOME_DIR}/homepage" \
                "homepage" \
                "http://127.0.0.1:3010/" ;;
        *)
            echo "Unknown app: $1 (choose from: ${ALL_APPS[*]})"
            return 2 ;;
    esac
}

usage() {
    cat <<EOF
Usage: $(basename "$0") [app ...] [options]

Apps:  ${ALL_APPS[*]}
       all       every app (default when no app is given)
       binaries  ${BINARY_APPS[*]}
       docker    ${DOCKER_APPS[*]}

Options:
  -l, --list   list app names
  -h, --help   show this help
EOF
}

apps=()
for arg in "$@"; do
    case "$arg" in
        -h|--help) usage; exit 0 ;;
        -l|--list) printf '%s\n' "${ALL_APPS[@]}"; exit 0 ;;
        all)       apps+=("${ALL_APPS[@]}") ;;
        binaries)  apps+=("${BINARY_APPS[@]}") ;;
        docker)    apps+=("${DOCKER_APPS[@]}") ;;
        *)         apps+=("${arg,,}") ;;
    esac
done
[ "${#apps[@]}" -eq 0 ] && apps=("${ALL_APPS[@]}")

# Keep going if one app fails, and report at the end.
failed=()
for app in "${apps[@]}"; do
    run_app "$app" || failed+=("$app")
done

echo
if [ "${#failed[@]}" -eq 0 ]; then
    echo "===== Update process finished ====="
else
    echo "===== Finished with errors: ${failed[*]} ====="
    exit 1
fi
