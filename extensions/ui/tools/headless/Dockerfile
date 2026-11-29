# The pinned headless image: Ubuntu 24.04 by digest, every package from one
# dated Ubuntu archive snapshot at a fixed version, Mesa's lavapipe as the
# only Vulkan driver, and the Rust toolchain extensions/ui pins. The hello
# host renders --snap and --tree in it with no GPU and no display. Built by
# scripts/ui/snap-container.sh and by the UI workflow's snapshot job.
FROM ubuntu@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b

# One snapshot date fixes the whole dependency closure, not only the packages
# named below; the plain archive drops superseded versions from -updates.
ARG SNAPSHOT=20261128T000000Z
ARG RUSTUP_VERSION=1.29.3
ARG RUSTUP_SHA256=b1c8cb14e30889e7e2999e6b69e62d9e9b9ffc0f4df8180564d306d9680e6c55
ARG RUST_TOOLCHAIN=1.99.1

SHELL ["/bin/bash", "-euo", "pipefail", "-c"]
ENV DEBIAN_FRONTEND=noninteractive

# The snapshot service redirects to https, so the trust store comes first,
# from the live archive; it is then reinstalled at the snapshot's version.
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates \
 && sed -i -E "s#http://(archive|security)\.ubuntu\.com/ubuntu/?#https://snapshot.ubuntu.com/ubuntu/${SNAPSHOT}#" \
      /etc/apt/sources.list.d/ubuntu.sources \
 && apt-get update \
 && apt-get install -y --no-install-recommends --allow-downgrades \
      ca-certificates=20260816ubuntu0.24.04.2 \
      curl=8.5.0-2ubuntu10.16 \
      git=1:2.43.0-1ubuntu7.4 \
      build-essential=12.10ubuntu1 \
      clang=1:18.0-59~exp2 \
      mold=2.30.0+dfsg-1build1 \
      pkg-config=1.8.1-2build1 \
      libxkbcommon-dev=1.6.0-1build1 \
      libwayland-dev=1.22.0-2.1build1 \
      libx11-dev=2:1.8.7-1ubuntu0.1 \
      libfontconfig1-dev=2.15.0-1.1ubuntu2 \
      libdbus-1-dev=1.14.10-4ubuntu4.1 \
      libxkbcommon-x11-0=1.6.0-1build1 \
      libvulkan1=1.3.275.0-1build1 \
      mesa-vulkan-drivers=25.2.8-0ubuntu0.24.04.5 \
      imagemagick=8:6.9.12.98+dfsg1-5.2build2 \
      vulkan-tools=1.3.275.0+dfsg1-1 \
 && rm -rf /var/lib/apt/lists/*

# Rustup by version and checksum; the toolchain, with the components
# extensions/ui/rust-toolchain.toml lists, is installed into the image so a
# run needs no network for it and never writes to RUSTUP_HOME. Each run gives cargo its own CARGO_HOME on the
# mounted tree.
ENV RUSTUP_HOME=/opt/rustup PATH=/opt/cargo/bin:$PATH
RUN curl --proto '=https' --tlsv1.2 -sSfo /tmp/rustup-init \
      "https://static.rust-lang.org/rustup/archive/${RUSTUP_VERSION}/x86_64-unknown-linux-gnu/rustup-init" \
 && echo "${RUSTUP_SHA256}  /tmp/rustup-init" | sha256sum -c - \
 && chmod +x /tmp/rustup-init \
 && CARGO_HOME=/opt/cargo /tmp/rustup-init -y --no-modify-path --profile minimal \
      --default-toolchain "${RUST_TOOLCHAIN}" --component rustfmt,clippy \
 && rm /tmp/rustup-init \
 && chmod -R a+rX /opt/rustup /opt/cargo

# mesa-vulkan-drivers ships several ICDs; the loader is told to load lavapipe
# alone, so a run never depends on which device nodes the host passes in.
ENV VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json
