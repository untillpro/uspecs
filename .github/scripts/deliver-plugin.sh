#!/usr/bin/env bash
# Delivers the plugin of HEAD of this repository to a clone of its marketplace, and pushes it: the files of projects/uspecs/plugin/, laid
# out as the marketplace has them, the skill, and the LICENSE. The marketplace is generated whole, so what the source no longer has goes,
# and what is in the clone alone is lost. It commits only when something changed, the commit delivered in the trailer Source.
# Only the newest commit of main is delivered, so that a run that ends late, or is started again, never puts an older plugin over a newer
# one: the newer commit is delivered by its own run, once it passes.
#
# Usage: deliver-plugin.sh <clone-of-the-marketplace>
set -Eeuo pipefail

skill=.claude/skills/uspecs-specshub
manifests=projects/uspecs/plugin
plugin=specshub-alpha
name=uspecs3-plugins-alpha

[ $# -eq 1 ] || { echo "usage: $0 <clone-of-the-marketplace>" >&2; exit 2; }
market=$(cd "$1" && pwd)
cd "$(dirname "${BASH_SOURCE[0]}")/../.."

url=$(git -C "$market" remote get-url origin)
[ "$(basename "$url" .git)" = "$name" ] || { echo "error: $1 is a clone of $url, not of $name" >&2; exit 2; }

commit=$(git rev-parse HEAD)
newest=$(git ls-remote --exit-code origin refs/heads/main | cut -f1)
if [ "$commit" != "$newest" ]; then
  echo "Nothing delivered: $commit is not the newest commit of main, $newest, which is delivered once it passes"
  exit 0
fi

branch=$(git -C "$market" symbolic-ref --short HEAD)
git -C "$market" fetch --quiet origin "$branch"
git -C "$market" reset --quiet --hard FETCH_HEAD
git -C "$market" clean -ffdxq
git -C "$market" rm -r --quiet --ignore-unmatch .

mkdir -p "$market/$plugin/skills/${skill##*/}"
git archive "HEAD:$manifests" | tar -x -C "$market"
git archive "HEAD:$skill" | tar -x -C "$market/$plugin/skills/${skill##*/}"
git archive HEAD LICENSE | tar -x -C "$market"

# Forced, as no .gitignore, one of the example included, may leave out a file of the plugin
git -C "$market" add --all --force
if git -C "$market" diff --cached --quiet; then
  echo "Nothing delivered: $commit changes nothing of the plugin"
  exit 0
fi

# Titled by the last commit that changed the plugin, as HEAD may be one of something else, pushed with it
title=$(git log -1 --format=%s -- "$skill" "$manifests" LICENSE)
git -C "$market" commit --quiet -m "$title" -m "Source: $commit"
git -C "$market" push --quiet origin "HEAD:$branch"
echo "Delivered $commit"
