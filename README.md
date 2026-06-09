# uasset2wav

A Rust CLI tool for extracting SoundWave audio data from Unreal Engine `.uasset` files.

## Overview
This tool leverages the `unreal_asset` crate to parse `.uasset` metadata and extracts the underlying audio payloads (usually `.ogg`, `.wav`, or `.opus`). It automatically attempts to locate accompanying `.uexp` and `.ubulk` files, prioritizing split `.ubulk` payloads. 

Because audio is typically stored compressed inside the Unreal Engine bulk data system, this tool uses a signature-based scanning approach to precisely extract the payload without relying on perfectly parsing engine-specific header versions. 

## Build

```sh
cargo build --release
```

## Usage

```sh
./target/release/uasset2wav path/to/asset.uasset -o output.ogg
```
If `-o` is not provided, the extracted file is saved next to the input with a `.wav` or `.ogg` extension.


## Cross-Platform Releases
This repository includes a GitHub Actions workflow (`.github/workflows/release.yml`) that automatically builds binaries for Linux, macOS (Intel & Apple Silicon), and Windows.

To trigger a build and create a release, tag a commit with a version number and push the tag to GitHub:

```sh
git tag v1.0.0
git push origin v1.0.0
```
Navigate to your repository's **Releases** page on GitHub, and the compiled binaries will be available for download.
