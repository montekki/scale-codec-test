use std::{
    fs,
    path::{Path, PathBuf},
};

use parity_scale_codec::Decode;

use generated_types::generated::scale_codec_producer::{
    DeviceConfig, SensorReading, TelemetryFrame,
};

mod generated_types {
    include!(concat!(env!("OUT_DIR"), "/generated_types.rs"));
}

const DEFAULT_API_DIR: &str = "target/api";

fn main() {
    let api_dir = PathBuf::from(DEFAULT_API_DIR);

    println!(
        "Using generated types compiled from {}",
        env!("GENERATED_TYPES_REGISTRY_PATH")
    );

    let reading = decode_scale_file::<SensorReading>(&api_dir.join("sensor-reading.scale"));
    let config = decode_scale_file::<DeviceConfig>(&api_dir.join("device-config.scale"));
    let telemetry = decode_scale_file::<TelemetryFrame>(&api_dir.join("telemetry-frame.scale"));

    println!("\nDecoded API responses with compile-time generated types:");
    println!("SensorReading: {reading:#?}");
    print_device_config(&config);
    print_telemetry_frame(&telemetry);
}

fn print_device_config(config: &DeviceConfig) {
    println!("DeviceConfig:");
    println!("  device_id: {}", config.device_id);
    println!("  sample_interval_ms: {}", config.sample_interval_ms);
    println!("  radio_tx_power_dbm: {}", config.radio_tx_power_dbm);
    println!("  enabled_channels: {:#?}", config.enabled_channels);
    println!("  reporting: {:#?}", config.reporting);
}

fn print_telemetry_frame(frame: &TelemetryFrame) {
    println!("TelemetryFrame:");
    println!("  device_id: {}", frame.device_id);
    println!("  frame_counter: {}", frame.frame_counter);
    println!("  samples: {:#?}", frame.reading.samples);
    println!("  status: {:#?}", frame.reading.status);
    println!("  events: {:#?}", frame.events);
}

fn decode_scale_file<T: Decode>(path: &Path) -> T {
    let bytes = fs::read(path).unwrap_or_else(|error| {
        panic!(
            "failed to read SCALE bytes at {}: {error}. Run `cargo run --bin scale-codec-test` first.",
            path.display()
        )
    });
    T::decode(&mut bytes.as_slice()).unwrap_or_else(|error| {
        panic!(
            "failed to decode SCALE bytes at {} with generated type: {error}",
            path.display()
        )
    })
}
