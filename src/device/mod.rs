//! A device family as its driver declares it, the BLE vocabulary it is spoken
//! to in, and what a particular connected device then reports.
//!
//! Declared and measured are kept apart by construction: the [`Nominal`]
//! figures are a `const` and exist only to offer a choice before a device is
//! there, while [`Limits`] come from the device and are the only thing a dose
//! may be checked against.

mod ble;
mod driver;
mod info;
mod limits;
mod nominal;
#[cfg(feature = "sim")]
mod sim;
mod status;

pub use ble::{BleOp, BleResult, Notification, NotifyKind, Uuid};
pub use driver::{
    Advertisement, BleMatch, Config, Driver, DriverInfo, DriverMatch, Feature, GattChar, Kind,
    TempBasalStrategy, Variant,
};
pub use info::{Address, DeviceInfo, EngineState, Sequence};
pub use limits::{Bounds, Capabilities, Limits, Tier};
pub use nominal::{grid, Nominal, NominalBounds, NominalCapabilities, NominalLimits};
#[cfg(feature = "sim")]
pub use sim::SimDevice;
pub use status::{PumpStatus, PumpTime};
