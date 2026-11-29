# Headless snapshot variance (F0)

The hello host rendered headlessly 20 times per cell in the pinned image, on
Mesa lavapipe with no GPU and no display, and each run compared with run 1.

## Method

- Image: `extensions/ui/tools/headless/Dockerfile`, built locally on
  2026-11-29 as image ID
  `sha256:d9dfe2dab7120f9ac02b7bdd5920d0cdf7d7e1d1dfa9f2e4b4500d5ce1ec1bb2`.
  The ID is per build (the image is built, not pulled); the content pins are
  the base `ubuntu@sha256:562111b88caa79c71391c0c4d3c2114a7d5c35915c20561fd893cb1e07929e6b`,
  archive snapshot `20261128T000000Z`, and the package versions in the file.
- Driver, from `vulkaninfo --summary` in the image: `llvmpipe (LLVM 20.1.2,
  256 bits)`, driverInfo `Mesa 25.2.8-0ubuntu0.24.04.5 (LLVM 20.1.2)`, Vulkan
  API 1.4.318, loader `libvulkan1 1.3.275.0-1build1`. `VK_DRIVER_FILES` names
  lavapipe alone.
- Host: WSL2 x86_64 (Linux 6.18), Docker 26.0.0, no GPU passed into the
  container. Rust 1.99.1, debug build of `systemprompt-ui-desktop` at Rune
  `7b4354bbbab514357c23e9eee29f9aa67cadac09`.
- Command: `bash scripts/ui/snap-container.sh bash scripts/ui/snap-variance.sh 20 <cell>`.
  Each run is a fresh process: `--settle --snap run-N.png --tree run-N.json`.
- Per run, against run 1: differing pixels (ImageMagick `compare -metric AE`),
  largest channel difference in 8-bit steps (`-metric PAE` x 255), and
  `cmp` of the tree JSON.

## Results

| Cell | Runs | Runs differing | Max differing pixels | Max channel delta | Tree byte-identical | Run 1 PNG sha256 | Run 1 tree sha256 |
|---|---|---|---|---|---|---|---|
| `--theme dark` (480x240 pt, scale 2) | 20 | 0 | 0 | 0 | 20 of 20 | `ffa0d4e0dce5...` | `89c09cf990d0...` |
| `--theme light` (480x240 pt) | 20 | 0 | 0 | 0 | 20 of 20 | `ffa0d4e0dce5...` | `881c154341f4...` |
| `--theme dark --size 1024x640` | 20 | 0 | 0 | 0 | 20 of 20 | `11dfdcedf286...` | `e6c29c39924a...` |
| `--theme light --size 1024x640` | 20 | 0 | 0 | 0 | 20 of 20 | `11dfdcedf286...` | `8fe8e0a2d014...` |

Every run of every cell is byte-identical to its run 1, pixels and tree. The
UI workflow's earlier run 46259522800 (ubuntu:24.04 by the same digest, Mesa
25.2.8 from the live archive, default cell) also reported 0 of 20 differing.

The light and dark PNGs are identical: `crates/ui-views/src/hello.rs` builds
its tokens with `tok::theme(true)`, so the hello view is dark whatever the
system appearance. Only the tree's `dark_system` field changes with
`--theme`. This is the hello view's choice, not a headless fault; the scheme
axis is measured for real once a view follows the appearance.

Full hashes:

```
480x240 png   ffa0d4e0dce54877d0f919c536a8565540f4dee76d83262d859d51a2fdb55f2b
1024x640 png  11dfdcedf2866fa45fd2f9146c0cb0a59d0b8aadcb403e5b183934e9e6759689
dark tree     89c09cf990d05f26a3fcfbb2b3587c7f10bf83a63d5fc4a7844736c359cf5c11
light tree    881c154341f4d91952d58b95f3e1916f93c8bd58268dfd1c8dac98ecca239dfa
dark 1024 tree  e6c29c39924a2e879ded21efd0dc93c8140b4bd22a53ec3ab5e09aac0762c359
light 1024 tree 8fe8e0a2d014efdbe8d00a41b222e5e7528e183e3e8547729e04b383b5c4a563
```

## Proposed tolerance for G7

Exact match inside the pinned image: 0 differing pixels and byte-identical
tree JSON, with goldens recorded in the same image. lavapipe runs the
rasteriser on the CPU with a fixed LLVM, and nothing in the measured path
reads a clock, a GPU or a system font, so there is no noise to budget for;
any tolerance would only hide real changes.

What can break exact match, and what to do about it:

- A different Mesa or LLVM (snapshot date moved, or the image rebuilt off the
  pins): rasterisation, blending and subpixel coverage can shift by a step or
  two on edges. Moving the snapshot is a deliberate change that rerenders and
  re-records every golden in one commit, with this report rerun.
- A CPU with a different SIMD width: llvmpipe reports "256 bits" here (AVX2).
  A hosted runner without AVX2, or an arm64 runner, may take other code paths
  and round differently. Goldens are recorded and checked on x86_64 with
  AVX2; if a hosted run shows drift, pin `LP_NATIVE_VECTOR_WIDTH=256` in the
  image before considering any tolerance.
- Animation or time: the hello view is static. States with motion must
  capture at a script mark with `--settle`, as 02-headless.md requires; a
  state that still varies is a bug in the state, not a tolerance.
- Rune moved: a new pin may change text shaping or layout; a Rune bump
  re-records goldens like a Mesa move.

If a hosted run ever disagrees with a local one under the same pins, the
fallback is a per-state budget of at most 0.1% of pixels with max channel
delta 2, recorded beside the state, and only after the cause is written down.

## Answers to 02-headless.md section 7

1. **Headless capture in the pinned container, and variance.** Yes. `--snap`
   and `--tree` run in the image on lavapipe with no GPU and no display
   (gpu init about 0.5 to 0.9 s, first frame about 25 ms, debug build). Over
   20 runs in each of four cells (both schemes, 480x240 and 1024x640 points)
   the variance is zero: no differing pixel, max channel delta 0, tree JSON
   byte-identical. Proposed G7: exact match inside the image (above).
2. **Reduced motion.** Upstream flag. Rune's runtime resamples the platform's
   reduced-motion preference itself (`refresh_accessibility_preferences` on
   window construction and reveal, and on focus on Linux, in
   `window/host/events.rs` and `input/host_events.rs`), so a value a host
   sets before `rune::run` would be overwritten in a windowed run, and the
   host has no hook into the runtime before capture through `AppSpec`. The
   tooling parser already overrides other preferences the same way
   (`--theme`, `--scroll-bars` via `with_override`); a `--reduced-motion
   on|off` flag that the preference refresh respects belongs beside them, in
   the upstream patch set. Not measured: no flag exists at the pin.
3. **Tree identical across Linux, Windows and macOS.** Not proven
   byte-for-byte. Run 46259522800 passed the in-process tree test
   (`crates/ui-views/tests/hello_tree.rs`) on all three systems, which shows
   the same roles, labels and structure, but no job writes `--tree` JSON on
   Windows or macOS or compares hashes, and the snapshot path needs a GPU
   adapter those runners may not have. To answer it, the hello job should
   write `--tree` with the embedded-font switch and print its sha256 on each
   system, for comparison with the Linux hashes above. Fields expected to
   differ by system even then: `dark_system` follows `--theme`, so pass it.
