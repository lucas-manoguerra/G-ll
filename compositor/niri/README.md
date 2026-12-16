# Pinned niri source

The upstream revision is recorded in [upstream.toml](upstream.toml). Göll
changes belong in `patches/` and must be listed in `patches/series`.

Prepare a clean source tree with the pinned revision and ordered local patches:

```sh
bash compositor/niri/prepare-source.sh /tmp/goll-niri-src
```

The script verifies the checked-out commit before applying patches. It refuses
to reuse an existing destination so a stale or previously patched checkout
cannot silently contaminate a build.

The current patch series is intentionally empty. This script does not claim
that niri is built, installed, or integrated with Göll Window Chrome. After
patches exist, the prepared tree can be built using the upstream packaging
instructions and the pinned release's lockfile/vendor guidance.
