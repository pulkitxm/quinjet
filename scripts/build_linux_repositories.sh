#!/bin/sh

set -eu

if [ "$#" -ne 6 ]; then
    echo "usage: build_linux_repositories.sh RELEASE_DIR OUTPUT_DIR GPG_HOME FINGERPRINT GPG_KEY_FILE APK_KEY_FILE" >&2
    exit 2
fi

release_dir=$1
output_dir=$2
gpg_home=$3
fingerprint=$4
gpg_key_file=$5
apk_key_file=$6
root=$(cd "$(dirname "$0")/.." && pwd)

for command_name in nfpm createrepo_c gpg openssl docker; do
    command -v "${command_name}" >/dev/null 2>&1 || {
        echo "build_linux_repositories: ${command_name} is required" >&2
        exit 1
    }
done

public_key=$(openssl rsa -in "${apk_key_file}" -pubout 2>/dev/null)
published_key=$(cat "${root}/packaging/apk/quinjet.rsa.pub")
if [ "${public_key}" != "${published_key}" ]; then
    echo "build_linux_repositories: the Alpine key does not match packaging/apk/quinjet.rsa.pub" >&2
    exit 1
fi

runner="${release_dir}/quinjet-linux-x86_64"
chmod 0755 "${runner}" "${release_dir}/quinjet-linux-aarch64"
reported=$("${runner}" --version)
version=${reported#* }
stage=$(mktemp -d)
trap 'rm -rf "${stage}"' EXIT

install -d "${output_dir}/rpm" "${output_dir}/apk"
output_dir=$(cd "${output_dir}" && pwd)
for pair in x86_64:amd64 aarch64:arm64; do
    architecture=${pair%%:*}
    package_dir="${stage}/${architecture}"
    install -d "${package_dir}"
    install -m 0755 "${release_dir}/quinjet-linux-${architecture}" "${package_dir}/quinjet"
    "${runner}" completions bash >"${package_dir}/quinjet.bash"
    "${runner}" completions fish >"${package_dir}/quinjet.fish"
    "${runner}" completions zsh >"${package_dir}/quinjet.zsh"
    "${runner}" man >"${package_dir}/quinjet.1"
    install -m 0644 "${root}/LICENSE" "${package_dir}/LICENSE"
    install -d "${output_dir}/apk/${architecture}"
    (
        cd "${package_dir}"
        export QUINJET_ARCH="${pair#*:}" QUINJET_VERSION="${version}" NFPM_PASSPHRASE=
        export QUINJET_GPG_KEY_FILE="${gpg_key_file}" QUINJET_APK_KEY_FILE="${apk_key_file}"
        nfpm package --config "${root}/packaging/nfpm.yaml" --packager rpm \
            --target "${output_dir}/rpm/quinjet-${version}-1.${architecture}.rpm"
        nfpm package --config "${root}/packaging/nfpm.yaml" --packager apk \
            --target "${output_dir}/apk/${architecture}/quinjet-${version}-r1.apk"
    )
done

createrepo_c --quiet "${output_dir}/rpm"
gpg --batch --yes --homedir "${gpg_home}" --local-user "${fingerprint}" \
    --armor --detach-sign --output "${output_dir}/rpm/repodata/repomd.xml.asc" \
    "${output_dir}/rpm/repodata/repomd.xml"
gpg --batch --homedir "${gpg_home}" --armor --export "${fingerprint}" \
    >"${output_dir}/rpm/quinjet.asc"
install -m 0644 "${output_dir}/rpm/quinjet.asc" "${output_dir}/rpm/repodata/repomd.xml.key"
install -m 0644 "${root}/packaging/rpm/quinjet.repo" "${output_dir}/rpm/quinjet.repo"

install -m 0644 "${root}/packaging/apk/quinjet.rsa.pub" "${output_dir}/apk/quinjet.rsa.pub"
signing="${stage}/apk-signing"
install -d "${signing}"
install -m 0600 "${apk_key_file}" "${signing}/quinjet.rsa"
apk_dir="${output_dir}/apk"
owner_id=$(id -u)
group_id=$(id -g)
docker run --rm -v "${apk_dir}:/repository" -v "${signing}:/signing:ro" alpine:3.22 sh -euc '
    apk add --quiet abuild
    cp /repository/quinjet.rsa.pub /etc/apk/keys/quinjet.rsa.pub
    for architecture in x86_64 aarch64; do
        cd "/repository/${architecture}"
        apk index --quiet --output APKINDEX.tar.gz ./*.apk
        abuild-sign -q -k /signing/quinjet.rsa -p quinjet.rsa.pub APKINDEX.tar.gz
    done
    chown -R "$1" /repository
' sh "${owner_id}:${group_id}"

echo "build_linux_repositories: signed rpm and apk repositories for ${version}"
