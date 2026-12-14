#!/bin/sh

set -eu

if [ "$#" -lt 1 ]; then
    echo "usage: test_linux_repositories.sh BASE_URL [apt] [rpm] [apk]" >&2
    exit 2
fi

base=$1
shift
families=${*:-apt rpm apk}
published=https://quinjet.pulkit.page
check='quinjet --version && q --version && test -s /usr/share/man/man1/quinjet.1'

run() {
    image=$1
    setup=$2
    echo "== ${image}"
    docker run --rm --network host "${image}" sh -euc "${setup}
${check}"
}

repo_file="curl -fsSL ${base}/rpm/quinjet.repo | sed 's#${published}#${base}#g'"

for family in ${families}; do
    case "${family}" in
        apt)
            setup="rm -f /etc/dpkg/dpkg.cfg.d/*
apt-get update -qq && apt-get install -y -qq curl ca-certificates >/dev/null
install -d -m 0755 /etc/apt/keyrings
curl -fsSL ${base}/apt/quinjet.asc -o /etc/apt/keyrings/quinjet.asc
echo \"deb [signed-by=/etc/apt/keyrings/quinjet.asc] ${base}/apt stable main\" >/etc/apt/sources.list.d/quinjet.list
apt-get update -qq && apt-get install -y -qq quinjet >/dev/null"
            run debian:stable-slim "${setup}"
            run ubuntu:24.04 "${setup}"
            ;;
        rpm)
            setup="${repo_file} >/etc/yum.repos.d/quinjet.repo && dnf install -y -q quinjet"
            run fedora:latest "${setup}"
            run rockylinux:9 "${setup}"
            if [ "${base}" = "${published}" ]; then
                zypper_repository="${base}/rpm/quinjet.repo"
            else
                zypper_repository="--name Quinjet ${base}/rpm quinjet"
            fi
            run opensuse/leap:15.6 "zypper --quiet --non-interactive addrepo ${zypper_repository}
zypper --quiet --non-interactive --gpg-auto-import-keys install quinjet"
            ;;
        apk)
            run alpine:latest "wget -qO /etc/apk/keys/quinjet.rsa.pub ${base}/apk/quinjet.rsa.pub
echo ${base}/apk >>/etc/apk/repositories
apk add --quiet quinjet"
            ;;
        *)
            echo "test_linux_repositories: unknown family ${family}" >&2
            exit 2
            ;;
    esac
done
