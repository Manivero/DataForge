#!/usr/bin/env bash
# Provisions the Rust toolchain this workspace targets.
#
# Exists because the sandbox this project has been built in does not
# reliably persist apt-installed packages -- or, on at least two occasions,
# the working directory itself -- across or even within sessions (see
# DECISION_LOG.md DECISION-007). A normal development machine won't need
# this script (use rustup as usual); it's kept here so re-provisioning is
# one command instead of rediscovering the same apt package names again.
#
# Requires apt access to archive.ubuntu.com / security.ubuntu.com.
set -euo pipefail

RUST_VERSION="1.85"

apt-get update -qq
apt-get install -y -qq "rust-${RUST_VERSION}-all"

for tool in rustc cargo rustfmt cargo-fmt cargo-clippy clippy-driver rustdoc; do
    ln -sf "/usr/lib/rust-${RUST_VERSION}/bin/${tool}" "/usr/bin/${tool}"
done

echo "--- toolchain ready ---"
rustc --version
cargo --version
cargo clippy --version
cargo fmt --version
