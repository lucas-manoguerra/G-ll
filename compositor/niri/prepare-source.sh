#!/usr/bin/env bash
set -euo pipefail

usage() {
    echo "Usage: $0 DESTINATION" >&2
    exit 2
}

[[ $# -eq 1 ]] || usage

script_dir="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
pin_file="$script_dir/upstream.toml"
patch_dir="$script_dir/patches"
destination="$1"

read_pin() {
    local key="$1"
    sed -nE "s/^[[:space:]]*${key}[[:space:]]*=[[:space:]]*\"([^\"]+)\"[[:space:]]*$/\\1/p" "$pin_file" | head -n 1
}

upstream_repo="$(read_pin repository)"
upstream_commit="$(read_pin commit)"

if [[ -z "$upstream_repo" || -z "$upstream_commit" ]]; then
    echo "Could not read repository and commit from $pin_file" >&2
    exit 1
fi

if [[ -e "$destination" ]]; then
    echo "Destination already exists: $destination" >&2
    exit 1
fi

mkdir -p "$(dirname -- "$destination")"
git clone --filter=blob:none --no-checkout "$upstream_repo" "$destination"
git -C "$destination" checkout --detach "$upstream_commit"

actual_commit="$(git -C "$destination" rev-parse HEAD)"
if [[ "$actual_commit" != "$upstream_commit" ]]; then
    echo "Pinned commit mismatch: expected $upstream_commit, got $actual_commit" >&2
    exit 1
fi

# Keep the geometry model as a single source of truth in the Göll repository.
# Local niri patches can depend on this copied crate without relying on an
# absolute path or modifying the upstream repository.
goll_chrome_source="$script_dir/../goll-window-chrome"
if [[ ! -f "$goll_chrome_source/Cargo.toml" || ! -f "$goll_chrome_source/src/lib.rs" ]]; then
    echo "Göll Window Chrome crate is missing or incomplete: $goll_chrome_source" >&2
    exit 1
fi
cp -a "$goll_chrome_source" "$destination/goll-window-chrome"

while IFS= read -r patch || [[ -n "$patch" ]]; do
    [[ -z "$patch" || "$patch" == \#* ]] && continue
    patch_path="$patch_dir/$patch"
    if [[ ! -f "$patch_path" ]]; then
        echo "Patch listed in series does not exist: $patch_path" >&2
        exit 1
    fi
    git -C "$destination" apply --check "$patch_path"
    git -C "$destination" apply "$patch_path"
done < "$patch_dir/series"

echo "Prepared niri $upstream_commit at $destination"
