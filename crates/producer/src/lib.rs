use parity_scale_codec::{Decode, Encode};
use scale_info::{MetaType, PortableRegistry, Registry, TypeInfo};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode, TypeInfo, Serialize, Deserialize)]
pub struct SensorReading {
    #[codec(compact)]
    pub device_id: u32,
    #[codec(compact)]
    pub sequence: u64,
    #[codec(compact)]
    pub uptime_ms: u64,
    pub samples: Vec<SensorSample>,
    pub status: DeviceStatus,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode, TypeInfo, Serialize, Deserialize)]
pub struct SensorSample {
    pub channel: SensorChannel,
    pub value: Measurement,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode, TypeInfo, Serialize, Deserialize)]
pub enum SensorChannel {
    BatteryMillivolts,
    BoardTemperatureCentiC,
    HumidityPermille,
    PressurePascal,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode, TypeInfo, Serialize, Deserialize)]
pub enum Measurement {
    Unsigned(#[codec(compact)] u32),
    Signed(i32),
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode, TypeInfo, Serialize, Deserialize)]
pub enum DeviceStatus {
    Online,
    Calibrating {
        percent: u8,
    },
    Sleeping {
        #[codec(compact)]
        wake_in_ms: u32,
    },
    Fault {
        #[codec(compact)]
        code: u16,
        fatal: bool,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode, TypeInfo, Serialize, Deserialize)]
pub struct DeviceConfig {
    #[codec(compact)]
    pub device_id: u32,
    #[codec(compact)]
    pub sample_interval_ms: u32,
    pub radio_tx_power_dbm: i16,
    pub enabled_channels: Vec<SensorChannel>,
    pub reporting: ReportingMode,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode, TypeInfo, Serialize, Deserialize)]
pub enum ReportingMode {
    Periodic,
    Threshold { delta: Measurement },
    OnDemand,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode, TypeInfo, Serialize, Deserialize)]
pub struct TelemetryFrame {
    #[codec(compact)]
    pub device_id: u32,
    #[codec(compact)]
    pub frame_counter: u64,
    pub reading: SensorReading,
    pub events: Vec<DeviceEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode, TypeInfo, Serialize, Deserialize)]
pub enum DeviceEvent {
    Boot {
        reason: BootReason,
    },
    ConfigApplied {
        #[codec(compact)]
        version: u32,
    },
    LowBattery {
        #[codec(compact)]
        millivolts: u16,
    },
    FirmwareUpdate(FirmwareCommand),
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode, TypeInfo, Serialize, Deserialize)]
pub enum BootReason {
    PowerOn,
    Watchdog,
    BrownOut,
    SoftwareReset,
}

#[derive(Debug, Clone, PartialEq, Eq, Encode, Decode, TypeInfo, Serialize, Deserialize)]
pub enum FirmwareCommand {
    Begin {
        version_major: u8,
        version_minor: u8,
        #[codec(compact)]
        image_size: u32,
    },
    Chunk {
        #[codec(compact)]
        offset: u32,
        data: Vec<u8>,
    },
    Commit,
    Abort {
        reason: String,
    },
}

pub fn sample_sensor_reading() -> SensorReading {
    SensorReading {
        device_id: 42,
        sequence: 1_000_001,
        uptime_ms: 86_400_123,
        samples: vec![
            SensorSample {
                channel: SensorChannel::BatteryMillivolts,
                value: Measurement::Unsigned(3300),
            },
            SensorSample {
                channel: SensorChannel::BoardTemperatureCentiC,
                value: Measurement::Signed(2345),
            },
            SensorSample {
                channel: SensorChannel::HumidityPermille,
                value: Measurement::Unsigned(512),
            },
        ],
        status: DeviceStatus::Calibrating { percent: 87 },
    }
}

pub fn sample_device_config() -> DeviceConfig {
    DeviceConfig {
        device_id: 42,
        sample_interval_ms: 5_000,
        radio_tx_power_dbm: -4,
        enabled_channels: vec![
            SensorChannel::BatteryMillivolts,
            SensorChannel::BoardTemperatureCentiC,
            SensorChannel::HumidityPermille,
        ],
        reporting: ReportingMode::Threshold {
            delta: Measurement::Unsigned(25),
        },
    }
}

pub fn sample_telemetry_frame() -> TelemetryFrame {
    TelemetryFrame {
        device_id: 42,
        frame_counter: 77,
        reading: sample_sensor_reading(),
        events: vec![
            DeviceEvent::Boot {
                reason: BootReason::Watchdog,
            },
            DeviceEvent::LowBattery { millivolts: 3180 },
            DeviceEvent::FirmwareUpdate(FirmwareCommand::Chunk {
                offset: 1024,
                data: vec![0xde, 0xad, 0xbe, 0xef, 0x42, 0x00],
            }),
        ],
    }
}

pub fn portable_registry() -> PortableRegistry {
    let mut registry = Registry::new();
    registry.register_type(&MetaType::new::<SensorReading>());
    registry.register_type(&MetaType::new::<DeviceConfig>());
    registry.register_type(&MetaType::new::<TelemetryFrame>());
    registry.into()
}

pub fn is_project_type(portable_type: &serde_json::Value) -> bool {
    portable_type
        .pointer("/type/path/0")
        .and_then(|segment| segment.as_str())
        == Some("scale_codec_test")
}
