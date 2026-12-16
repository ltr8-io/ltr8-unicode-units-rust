#!/usr/bin/env bash
#
# Builds a `no_std` staticlib with no global allocator that calls `code_point_length`, for a
# target with no standard library. It builds when the library is taken with
# `default-features = false`, and the same program fails with the default features, which shows
# that the build is what holds the claim. A build of the library alone cannot, since an `rlib`
# is not checked for an allocator until a program is linked.
#
# The TARGET is thumbv7m-none-eabi unless the first argument names another.

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/../tests/no-alloc"

TARGET="${1:-thumbv7m-none-eabi}"

# Not --locked: the scratch crate has no external dependency, so its lock holds only the library's
# version, which a release changes, and it is not committed.

cargo build --target "$TARGET"

# The same program, asking for the default features, needs an allocator and says so.
MANIFEST="$(mktemp -d)"
trap 'rm -rf "$MANIFEST"' EXIT
mkdir "$MANIFEST/no-alloc"
cp -R Cargo.toml src "$MANIFEST/no-alloc"
sed -i.bak 's/, default-features = false//; s#path = "../.."#path = "'"$PWD"'/../.."#' "$MANIFEST/no-alloc/Cargo.toml"
if output="$(cd "$MANIFEST/no-alloc" && cargo build --target "$TARGET" 2>&1)"; then
  echo "the control built with the default features: it holds nothing" >&2
  exit 1
fi
grep -q "no global memory allocator found" <<<"$output" || {
  echo "$output" >&2
  echo "the control failed, but not for want of an allocator" >&2
  exit 1
}
echo "ok: builds without an allocator, and fails for one with the default features"
