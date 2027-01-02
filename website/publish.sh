#!/usr/bin/env bash
# Puts the website online: https://amadeus-shift.github.io/leporello/
# It shares the branch gh-pages with the updates of the Linux app (repo/, see updates.sh). Those files are left as they are.
set -euo pipefail
cd "$(dirname "$0")"
python3 build.py >/dev/null
remote=$(git remote get-url origin)
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT
git clone -q --depth 1 --branch gh-pages "$remote" "$tmp/pages"
find "$tmp/pages" -mindepth 1 -maxdepth 1 ! -name .git ! -name repo ! -name .nojekyll -exec rm -rf {} +
[ ! -e dist/repo ] || { echo "dist/repo would overwrite the updates" >&2; exit 1; }
cp -r dist/. "$tmp/pages/"
cd "$tmp/pages"
git add -A
git diff --cached --quiet -- repo .nojekyll || { echo "the updates would change, nothing pushed" >&2; exit 1; }
if git diff --cached --quiet; then echo "website is already up to date"; exit 0; fi
git -c user.name=amadeus-shift -c user.email=307756924+amadeus-shift@users.noreply.github.com commit -qm "Website"
git -c credential.helper= -c credential.helper='!gh auth git-credential' push -q origin gh-pages
echo "website pushed"
