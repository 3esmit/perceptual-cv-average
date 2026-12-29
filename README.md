# cv-average

Version 0.1.0

OpenCV-style AverageHash in Rust for 64-bit image fingerprints.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| OpenCV 5.1.0 IPP AVX2 | **87.67%** | 7.70×–8.26× | 5/5 | 5/5 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-cv-average.git --branch main cv-average
```

```rust
use cv_average::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = cv_average::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 64-bit hash encoded as 16 hexadecimal digits. Compare the decoded bits by Hamming distance.

The algorithm resizes RGB to 8×8 before converting to grayscale. It rounds the mean to the nearest integer, with ties to even. Brighter pixels set bits in row order, least significant bit first.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. OpenCV 5.1.0 IPP AVX2

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **87.02% less** | 7.70× | 0.638 | 4.915 |
| 512×512 noise | **87.55% less** | 8.03× | 0.633 | 5.083 |
| 512×512 pattern | **87.77% less** | 8.17× | 0.623 | 5.093 |
| 640×480 noise | **87.89% less** | 8.26× | 0.617 | 5.097 |
| 1024×1024 noise | **87.67% less** | 8.11× | 0.637 | 5.167 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 1.03 | 5.46 | 1,567,398 |
| 512×512 noise | 0.676 | 5.48 | 1,579,779 |
| 512×512 pattern | 0.676 | 5.47 | 1,605,136 |
| 640×480 noise | 0.694 | 6.71 | 1,620,746 |
| 1024×1024 noise | 0.707 | 10.75 | 1,569,859 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0.784 | 6.15 | 2.07 | 40.71 | 1.36 | 7.20 |
| 512×512 noise | 1.03 | 6.49 | 2.81 | 42.23 | 2.09 | 8.21 |
| 512×512 pattern | 1.41 | 6.26 | 2.80 | 42.21 | 2.09 | 8.21 |
| 640×480 noise | 1.62 | 7.33 | 2.79 | 42.68 | 2.08 | 8.21 |
| 1024×1024 noise | 0.677 | 18.96 | 4.84 | 46.95 | 4.13 | 11.21 |

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 96 | 96 | 4 / 0 | 112 | 40 |
| 512×512 noise | 786,432 | 96 | 96 | 4 / 0 | 112 | 40 |
| 512×512 pattern | 786,432 | 96 | 96 | 4 / 0 | 112 | 40 |
| 640×480 noise | 921,600 | 96 | 96 | 4 / 0 | 112 | 40 |
| 1024×1024 noise | 3,145,728 | 96 | 96 | 4 / 0 | 112 | 40 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 11.75 | 18,368 | 0.784 | 0 | 100.04% | 8192 | 0 | 0 |
| 512×512 noise | 9.13 | 1,184,834 | 0.808 | 0.223 | 100.04% | 8192 | 0 | 0 |
| 512×512 pattern | 9.03 | 1,203,852 | 1.41 | 0 | 99.89% | 8192 | 0 | 1 |
| 640×480 noise | 11.32 | 1,424,483 | 1.62 | 0 | 100.02% | 8192 | 0 | 0 |
| 1024×1024 noise | 10.14 | 4,709,576 | 0.411 | 0.267 | 100.04% | 8192 | 0 | 0 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.88 | 2.07 | 1.31 | 132 | 0 |
| 512×512 noise | 2.68 | 2.81 | 2.04 | 132 | 0 |
| 512×512 pattern | 2.68 | 2.80 | 2.04 | 132 | 0 |
| 640×480 noise | 2.66 | 2.79 | 2.02 | 132 | 0 |
| 1024×1024 noise | 4.71 | 4.84 | 4.08 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Additional comparison with OpenCV 4.14.0 IPP AVX2 on the same inputs</summary>

Each row uses 21 warm calls. Match compares the complete output against the selected reference.

| Input | Median µs | p95 µs | CPU µs | Peak RSS MiB | Match |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 4.17 | 4.55 | 4.90 | 43.10 | yes |
| 512×512 noise | 4.35 | 7.07 | 10.49 | 44.58 | yes |
| 512×512 pattern | 4.37 | 4.69 | 5.11 | 44.59 | yes |
| 640×480 noise | 4.27 | 4.82 | 5.22 | 44.84 | yes |
| 1024×1024 noise | 4.33 | 4.73 | 5.21 | 49.02 | yes |

</details>

<details>
<summary>Measurement method</summary>

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. The pattern combines gradients, XOR and products of pixel coordinates. RGB to BGR conversion occurs before the OpenCV timer. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

When both dimensions shrink by even integer factors, each output pixel needs just four equally weighted source pixels. Rust averages those samples per channel before computing luminance. The 8×8 mean rounds ties to even and the strict comparison packs the first pixel into the least significant bit.

### Lossless index storage

An index can store each 16-digit hexadecimal value as 8 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- <https://github.com/opencv/opencv_contrib/tree/4.x/modules/img_hash/src>

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-cv-average/blob/main/LICENSE).
