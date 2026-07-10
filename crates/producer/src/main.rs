use std::{fmt::Debug, fs, path::Path};

use parity_scale_codec::{Decode, Encode};

use scale_codec_producer::{
    DeviceConfig, SensorReading, TelemetryFrame, portable_registry, sample_device_config,
    sample_sensor_reading, sample_telemetry_frame,
};
use serde::{Serialize, de::DeserializeOwned};

const REGISTRY_JSON_PATH: &str = "target/scale-type-info.json";
const COMPILE_TIME_REGISTRY_JSON_PATH: &str = "metadata/scale-type-info.json";
const API_DIR: &str = "target/api";

fn main() {
    let reading = sample_sensor_reading();
    let config = sample_device_config();
    let telemetry = sample_telemetry_frame();

    compare_codec("SensorReading", &reading);
    compare_codec("DeviceConfig", &config);
    compare_codec("TelemetryFrame", &telemetry);

    let registry_json = write_registry_json(REGISTRY_JSON_PATH);
    write_shared_registry_json(COMPILE_TIME_REGISTRY_JSON_PATH, &registry_json);
    write_api_responses(API_DIR, &reading, &config, &telemetry);
}

fn compare_codec<T>(name: &str, value: &T)
where
    T: Encode + Decode + Serialize + DeserializeOwned + PartialEq + Debug,
{
    let scale = value.encode();
    let postcard = postcard::to_allocvec(value).expect("postcard encode should work");

    let scale_round_trip = T::decode(&mut scale.as_slice()).expect("SCALE decode should work");
    let postcard_round_trip: T =
        postcard::from_bytes(&postcard).expect("postcard decode should work");

    assert_eq!(*value, scale_round_trip);
    assert_eq!(*value, postcard_round_trip);

    println!("\n=== {name} ===");
    println!("value: {value:#?}");
    println!("SCALE:    {:>3} bytes  {}", scale.len(), hex(&scale));
    println!("postcard: {:>3} bytes  {}", postcard.len(), hex(&postcard));
}

fn write_registry_json(path: impl AsRef<Path>) -> String {
    let path = path.as_ref();
    let registry = portable_registry();
    let registry_json = serde_json::to_string_pretty(&registry).expect("registry should serialize");

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("registry output directory should be writable");
    }
    fs::write(path, registry_json.as_bytes()).expect("registry JSON should be writable");

    println!(
        "\nWrote combined PortableRegistry JSON: {} type definitions, {} bytes, {}",
        registry.types.len(),
        registry_json.len(),
        path.display()
    );

    registry_json
}

fn write_shared_registry_json(path: impl AsRef<Path>, registry_json: &str) {
    let path = path.as_ref();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("shared registry output directory should be writable");
    }
    fs::write(path, registry_json.as_bytes()).expect("shared registry JSON should be writable");

    println!(
        "Wrote compile-time registry input for build.rs: {}",
        path.display()
    );
}

fn write_api_responses(
    dir: impl AsRef<Path>,
    reading: &SensorReading,
    config: &DeviceConfig,
    telemetry: &TelemetryFrame,
) {
    let dir = dir.as_ref();
    fs::create_dir_all(dir).expect("API output directory should be writable");

    let reading_path = dir.join("sensor-reading.scale");
    let config_path = dir.join("device-config.scale");
    let telemetry_path = dir.join("telemetry-frame.scale");
    fs::write(&reading_path, reading.encode()).expect("sensor reading should be writable");
    fs::write(&config_path, config.encode()).expect("device config should be writable");
    fs::write(&telemetry_path, telemetry.encode()).expect("telemetry frame should be writable");

    println!(
        "Wrote SCALE API responses: {}, {}, {}",
        reading_path.display(),
        config_path.display(),
        telemetry_path.display()
    );
}

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<_>>()
        .join(" ")
}
