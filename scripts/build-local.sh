#!/bin/bash
# Build dist/ with the toolchain kept in the portfolio workspace.
set -eu
repo="$(cd "$(dirname "$0")/.." && pwd)"
stage="$repo/../../portofolio/temp/site-261215"
export RUSTUP_HOME="$stage/rustup" CARGO_HOME="$stage/cargo" PATH="$stage/tools/bin:$stage/cargo/bin:$PATH"
exec "$repo/scripts/build.sh"
