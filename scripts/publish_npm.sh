#!/usr/bin/env bash
set -euo pipefail

if [[ "$#" -lt 2 ]] || [[ "$#" -gt 3 ]] || { [[ "$#" -eq 3 ]] && [[ "$3" != --dry-run ]]; }; then
    printf 'usage: publish_npm.sh VERSION RELEASE_DIR [--dry-run]\n' >&2
    exit 2
fi

version=$1
release_dir=$(cd "$2" && pwd)
mode=${3:-}
root=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d "${RUNNER_TEMP:-${TMPDIR:-/tmp}}/quinjet-npm.XXXXXX")
trap 'rm -rf "${work}"' EXIT

publish() {
    local name
    name=$(jq -r .name "$1/package.json")
    if [[ "${mode}" != --dry-run ]] && npm view "${name}@${version}" version >/dev/null 2>&1; then
        printf '%s@%s is already published\n' "${name}" "${version}"
        return
    fi
    local arguments=(publish --access public)
    if [[ "${mode}" == --dry-run ]]; then
        arguments+=(--dry-run)
    elif [[ -n "${GITHUB_ACTIONS:-}" ]]; then
        arguments+=(--provenance)
    fi
    npm "${arguments[@]}" "$1"
}

while read -r name asset os cpu suffix; do
    directory="${work}/${name#@pulkitxm/}"
    install -d "${directory}/bin"
    install -m 0755 "${release_dir}/${asset}" "${directory}/bin/quinjet${suffix}"
    jq -n --arg name "${name}" --arg version "${version}" --arg os "${os}" --arg cpu "${cpu}" '{
        name: $name,
        version: $version,
        description: "The quinjet executable for \($os) \($cpu)",
        repository: { type: "git", url: "git+https://github.com/pulkitxm/quinjet.git" },
        homepage: "https://quinjet.pulkit.page",
        license: "MIT",
        os: [$os],
        cpu: [$cpu],
        files: ["bin"],
        preferUnplugged: true
    }' >"${directory}/package.json"
    publish "${directory}"
done <<'TABLE'
@pulkitxm/quinjet-darwin-arm64 quinjet-macos-aarch64 darwin arm64
@pulkitxm/quinjet-darwin-x64 quinjet-macos-x86_64 darwin x64
@pulkitxm/quinjet-linux-arm64 quinjet-linux-aarch64 linux arm64
@pulkitxm/quinjet-linux-x64 quinjet-linux-x86_64 linux x64
@pulkitxm/quinjet-win32-x64 quinjet-windows-x86_64.exe win32 x64 .exe
TABLE

main="${work}/quinjet"
cp -R "${root}/npm/quinjet" "${main}"
cp "${root}/README.md" "${main}/README.md"
jq --arg version "${version}" '.version = $version | .optionalDependencies |= map_values($version)' \
    "${root}/npm/quinjet/package.json" >"${main}/package.json"
publish "${main}"
