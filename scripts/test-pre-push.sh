#!/bin/sh
set -eu

root=$(CDPATH='' cd -- "$(dirname -- "$0")/.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

git init --bare -q "$tmp/remote.git"
git init -q -b main "$tmp/local"
cd "$tmp/local"
git config user.name 'Hook Test'
git config user.email 'hook-test@example.invalid'
git config core.hooksPath "$root/.githooks"
git remote add origin "$tmp/remote.git"
printf 'clean\n' > clean.txt
git add clean.txt
git commit -qm 'Clean commit'
git push -q origin main

# Split the synthetic credential so the test source is not itself a finding.
plant_secret() {
    printf '%s%s\n' 'ghp_' 'aBcD3fGhIjKlMnOpQrStUvWxYz0123456789' > fake.txt
    git add fake.txt
}

assert_rejected() {
    if git push -q origin "$1" > "$tmp/push.log" 2>&1; then
        printf 'FAIL: push containing a fake secret succeeded (%s)\n' "$1" >&2
        exit 1
    fi
    if ! grep -q 'Secret scan failed' "$tmp/push.log"; then
        printf 'FAIL: push failed for a reason other than the secret scan\n' >&2
        exit 1
    fi
}

plant_secret
git commit -qm 'Synthetic secret'
assert_rejected main

git switch -q -c new-branch
assert_rejected new-branch

git switch -q -c merge-test origin/main
git switch -q -c side
printf 'side\n' > side.txt
git add side.txt
git commit -qm 'Clean side commit'
git switch -q merge-test
git merge -q --no-ff --no-commit side
plant_secret
git commit -qm 'Synthetic merge-only secret'
assert_rejected merge-test

printf 'PASS: clean push allowed; existing branch, new branch and merge-only secrets rejected\n'
