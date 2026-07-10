# SCALE vs postcard codec POC

This workspace compares `parity-scale-codec` against `postcard` on embedded-device data models. It also demonstrates the SCALE ecosystem metadata flow across two separate crates: the producer writes SCALE type metadata as JSON, and the consumer uses its own `build.rs` to generate Rust types from that JSON at compile time.

## What it contains

- `crates/producer`: embedded-device structs/enums plus the producer binary. It compares SCALE/postcard byte output, writes type metadata JSON, and writes mock SCALE API response payloads.
- `crates/consumer`: consumer binary plus its own `build.rs`. The build script reads `metadata/scale-type-info.json`, runs `scale-typegen`, and writes generated Rust into Cargo `OUT_DIR`; the binary includes those generated types and decodes producer payloads.

## Run it

Generate metadata and mock API payloads:

```bash
rtk cargo run -p scale-codec-producer
```

This writes:

```text
target/scale-type-info.json
metadata/scale-type-info.json
target/api/sensor-reading.scale
target/api/device-config.scale
target/api/telemetry-frame.scale
```

Then compile and run the consumer. This triggers the consumer crate's `build.rs`, which generates Rust types from the metadata JSON before compiling the consumer binary:

```bash
rtk cargo run -p scale-codec-consumer
```

## Notes

The metadata file is generated, not committed. If the source types change, run the producer first, then run the consumer so its build script regenerates the compile-time types.
