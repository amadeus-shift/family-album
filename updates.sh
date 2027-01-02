#!/usr/bin/env bash
# Puts the version built by release.sh where installed Linux apps look for updates: the branch gh-pages, without its past.
set -euo pipefail
cd "$(dirname "$0")/dist/pages"
version=$(sed -n 's/.*versionName = "\(.*\)"/\1/p' ../../app/app/build.gradle.kts)
remote=$(git -C ../.. remote get-url origin)
git=$(mktemp -d); trap 'rm -rf "$git"' EXIT
export GIT_DIR=$git GIT_WORK_TREE=$PWD
touch .nojekyll
git init -q -b gh-pages
git add -A -f
git -c user.name=amadeus-shift -c user.email=307756924+amadeus-shift@users.noreply.github.com commit -qm "Leporello $version for Linux"
git -c credential.helper= -c credential.helper='!gh auth git-credential' push -f "$remote" gh-pages
