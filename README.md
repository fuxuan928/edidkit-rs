# edidkit

[![CI](https://github.com/fuxuan928/edidkit-rs/actions/workflows/ci.yml/badge.svg)](https://github.com/fuxuan928/edidkit-rs/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/edidkit.svg)](https://crates.io/crates/edidkit)
[![docs.rs](https://img.shields.io/docsrs/edidkit)](https://docs.rs/edidkit)

Read and edit binary EDID in Rust. Change a display's identity, inspect its
video and audio capabilities, and serialize the result with updated checksums.
The crate has no runtime dependencies. Your application handles device I/O.

## Quick start

The following examples use the 0.2 API and Rust 1.88 or later. To use the
GitHub version, add this dependency to `Cargo.toml`:

```toml
[dependencies]
edidkit = { git = "https://github.com/fuxuan928/edidkit-rs.git" }
```

Read a raw EDID file, change its identity, and save a separate binary:

```no_run
use edidkit::Edid;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = std::fs::read("input.edid")?;
    let mut display = Edid::parse(&input)?;
    let mut identity = display.identity();
    identity.product.manufacturer_id = "DEL".into();
    identity.product.product_code = 0x4277;
    identity.product.monitor_name = Some("DELL U2723QE".into());
    identity.size_mm = Some((597, 336));
    display.set_identity(&identity)?;

    let output = display.to_bytes()?;
    assert_eq!(Edid::parse(&output)?.identity(), identity);
    std::fs::write("output.edid", output)?;
    Ok(())
}
```

To try the library without an input file, run `cargo run --example print_extensions`
in a checkout. See the [file examples](https://github.com/fuxuan928/edidkit-rs/blob/master/examples/README.md)
for inspection and editing commands.

## Change a display identity

`Edid::identity()` returns an owned `DisplayIdentity`. The `product` field
contains a three-letter uppercase manufacturer ID, a 16-bit product code, a
32-bit numeric serial number, and optional name and serial text descriptors.
Numeric and text serials are independent.

- **Text:** use 1–13 printable ASCII characters without trailing spaces.
  Set a descriptor to `None` to remove it. Insertions need a free slot among
  the four base descriptors. All-zero slots and standard dummy descriptors
  are reusable.
- **Date:** years 1990–2245, weeks 1–53 or 0 for an unspecified week.
  EDID 1.4 also supports 255 for a model year.
- **Size:** `size_mm` is `(width, height)` in millimeters, or `None` for
  unknown size. Reading prefers a base detailed timing with both dimensions.
  Changing the size updates base detailed timings and rounds the base size to
  centimeters. Each dimension must round to 1–255 cm. Without a detailed
  timing, use multiples of 10 mm.

`set_identity()` and `set_product()` apply all requested changes together.
An error leaves the document unchanged. For a single text change, use
`set_monitor_name()` or `set_monitor_serial()`.

## Inspect extensions

`Edid::extensions` holds blocks in wire order. Decode the current HDMI
vendor payload when you need it:

```rust
use edidkit::{Edid, ExtensionBlock, cta861::DataBlock};

fn hdmi_clocks(display: &Edid) -> Vec<u16> {
    let mut clocks = Vec::new();
    for extension in &display.extensions {
        let ExtensionBlock::Cta861(cta) = extension else { continue };
        for block in &cta.data_blocks {
            if let DataBlock::Vendor(vendor) = block
                && let Some(clock) = vendor.hdmi().and_then(|h| h.max_tmds_clock_mhz)
            {
                clocks.push(clock);
            }
        }
    }
    clocks
}
```

CTA-861 supports video, audio, speaker allocation, vendor, extended tag and
HDR static metadata blocks. Growing a data block can consume padding. The
writer rejects growth that would cut into a detailed timing. DisplayID
provides a read-only view of block headers and payloads. Unknown extensions
retain their raw bytes and must have a valid checksum.

## Validate and serialize

`Edid::parse()` checks the header, 128-byte block boundaries, extension
count, checksums and supported block layouts. `original_bytes()` always
returns the input snapshot.

`to_bytes()` encodes the current model, derives the extension count and CTA
offsets, updates checksums of edited blocks and reparses the result.
`validate()` runs the same checks and discards the bytes. Call `to_bytes()`
directly when you need the output. These checks cover encoding; full VESA
conformance and hardware compatibility require separate tests.

## Upgrade from 0.1

- Use `edid.extensions.len()` in place of `base.extension_count`.
- Read byte 2 of a serialized CTA extension for its current detailed timing
  offset. `ExtensionBlock::raw_bytes()` on typed blocks exposes the input snapshot.
- Replace `vendor.hdmi.as_ref()` with `vendor.hdmi()`. The result is owned.
- Edit parsed timing and range fields directly. Their backing bytes are private.
  Editing a parsed DisplayID view now returns a serialization error.

## Development

Run `cargo test --all-targets` and `cargo test --doc` to check the library,
examples and README. Build the local API reference with `cargo doc --no-deps`.

[架构与维护说明](https://github.com/fuxuan928/edidkit-rs/blob/master/docs/architecture.md)
· [Release guide](https://github.com/fuxuan928/edidkit-rs/blob/master/RELEASING.md)
· [MIT license](https://github.com/fuxuan928/edidkit-rs/blob/master/LICENSE-MIT)
