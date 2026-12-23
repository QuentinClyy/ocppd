#!/bin/sh
set -eu

fail() {
	echo "bump: $*" >&2
	exit 1
}

bump() {
	subjects=$(git log --no-merges --format=%s "v$current..HEAD")
	major=${current%%.*}
	rest=${current#*.}
	minor=${rest%%.*}
	patch=${rest#*.}
	if printf '%s\n' "$subjects" | grep -qE '^[a-z]+(\([^)]*\))?!:'; then
		if [ "$major" = 0 ]; then
			echo "0.$((minor + 1)).0"
		else
			echo "$((major + 1)).0.0"
		fi
	elif printf '%s\n' "$subjects" | grep -qE '^feat(\(|:)'; then
		echo "$major.$((minor + 1)).0"
	elif printf '%s\n' "$subjects" | grep -qE '^(fix|perf)(\(|:)'; then
		echo "$major.$minor.$((patch + 1))"
	else
		fail "no feat, fix or perf commit since v$current"
	fi
}

set_version() {
	sed -i.bak "$1" "$2"
	rm "$2.bak"
}

[ "$(git branch --show-current)" = main ] || fail "not on main"
[ -z "$(git status --porcelain --untracked-files=no)" ] || fail "uncommitted changes"

current=$(sed -n 's/^version = "\(.*\)"$/\1/p' ocppd/Cargo.toml)
version=${1:-$(bump)}
printf '%s\n' "$version" | grep -qE '^[0-9]+\.[0-9]+\.[0-9]+$' || fail "bad version: $version"
git rev-parse -q --verify "refs/tags/v$version" >/dev/null && fail "v$version exists"

for manifest in ocppd/Cargo.toml ocppd-core/Cargo.toml; do
	set_version "s/^version = \"$current\"$/version = \"$version\"/" "$manifest"
done
set_version "/^name = \"ocppd\(-core\)\{0,1\}\"$/{n;s/^version = \"$current\"$/version = \"$version\"/;}" Cargo.lock
set_version "s/^    \"version\": \"$current\",$/    \"version\": \"$version\",/" docs/ocppd.opencli.json

[ "$(git diff --numstat | awk '{ n += $1 } END { print n }')" = 5 ] || fail "expected 5 changed lines"
cargo metadata -q --locked --format-version 1 >/dev/null

git commit -q -am "chore(release): v$version"
git tag "v$version"
echo "v$version: git push origin main v$version"
