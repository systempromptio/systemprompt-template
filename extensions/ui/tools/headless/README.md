# Headless image

The container the hello host, and later every UI state, renders in with no GPU
and no display: Ubuntu 24.04 pinned by digest, every package taken from one
dated Ubuntu archive snapshot at a fixed version, Mesa's lavapipe (software
Vulkan) as the only driver the loader loads, and the Rust toolchain
`extensions/ui/rust-toolchain.toml` pins, installed by a checksummed rustup.

| Pin | Value |
|---|---|
| Base | `ubuntu@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b` (24.04) |
| Archive snapshot | `20261128T000000Z` (`snapshot.ubuntu.com`) |
| Vulkan driver | `mesa-vulkan-drivers=25.2.8-0ubuntu0.24.04.5` (lavapipe, LLVM 20.1.2), `libvulkan1=1.3.275.0-1build1` |
| Rust | rustup 1.29.3 (sha256 in the Dockerfile), toolchain 1.99.1 with rustfmt and clippy |

Every pin is an `ARG` or a `pkg=version` line in the Dockerfile. To move Mesa,
change the snapshot date and the versions together, rebuild, and rerun the
variance report (`docs/ui/headless-variance.md`): a new Mesa may move pixels.

## Use

```bash
just ui-snap-container                          # build the image if needed, 20-run variance
bash scripts/ui/snap-container.sh bash scripts/ui/snap-variance.sh 20 --theme light --size 1024x640
bash scripts/ui/snap-container.sh bash -c 'vulkaninfo --summary'
```

`scripts/ui/snap-container.sh` tags the image with the Dockerfile's hash, mounts
the checkout at its own path, runs as the calling user, and builds into
`extensions/ui/target/container` with its own `CARGO_HOME` beside it. The UI
workflow's snapshot job runs the same script, so a hosted run and a local run
use the same definition.

The image is built from this file on each machine, not pulled from a
registry, so its image ID differs between builds; what is pinned is the
content (base digest, snapshot date, package versions, rustup checksum).
