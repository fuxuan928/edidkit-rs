# File examples

Run these commands from a checkout of [edidkit](../README.md). Both examples
accept raw EDID binaries and use a built-in sample when invoked without arguments.

## Inspect a display

[`print_extensions`](print_extensions.rs) prints the base identity, descriptors,
CTA-861 data blocks and DisplayID block summaries.

```bash
cargo run --example print_extensions
cargo run --example print_extensions -- input.edid
```

## Rename a monitor

[`edit_monitor_name`](edit_monitor_name.rs) changes the name, reparses the
encoded result, and prints the old and new names. The destination is overwritten.

```bash
cargo run --example edit_monitor_name -- input.edid output.edid "Desk HDMI"
cargo run --example print_extensions -- output.edid
```

With no arguments it writes `target/examples/edited-monitor-name.edid`
using the name `RK-UHD-ALT`:

```bash
cargo run --example edit_monitor_name
```

For a multi-field edit, see the [identity example](../README.md#quick-start).
