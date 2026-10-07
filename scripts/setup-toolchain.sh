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

# This sandbox's base image ships a NodeSource apt source that is not in
# this project's network allow-list (deb.nodesource.com) and returns a hard
# 403 on `apt-get update`, aborting the whole update before it reaches the
# Ubuntu mirrors this script actually needs. Disabling it here is
# idempotent and harmless on a machine that doesn't have it.
if [ -f /etc/apt/sources.list.d/nodesource.sources ]; then
    mv /etc/apt/sources.list.d/nodesource.sources /etc/apt/sources.list.d/nodesource.sources.disabled
fi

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
