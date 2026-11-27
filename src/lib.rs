//! The contract a sans-IO device driver implements and a host runs: a
//! [`Command`] in, [`Action`]s out, exactly one [`Outcome`] back.
//!
//! A driver built on this crate owns protocol and policy and performs no I/O
//! at all. It opens no socket, reads no clock, spawns nothing and never
//! touches a keystore: it asks, through [`Action`], and is answered through
//! [`Completion`]. That is what lets the same driver run unchanged on iOS,
//! on Android and in a test that feeds it bytes.
//!
//! [`API_VERSION`] is the number a [`DriverInfo`] must carry for a host to
//! accept it. It moves whenever anything here changes shape, so a host
//! linking a driver built against an older contract refuses it instead of
//! guessing ([`DriverInfo::is_compatible`]).
//!
//! # Layout
//!
//! * [`command`] — what a host asks for, and what the engine answers.
//! * [`device`] — the driver's compile-time declaration, the BLE vocabulary,
//!   and what a connected device turns out to accept.
//! * [`engine`] — the per-device state machine and the action/completion
//!   exchange a host drives it with.
//! * [`history`] — the device's own log, normalised.
//! * [`therapy`] — insulin quantities, the basal schedule, and the therapy
//!   state machine every engine carries.
//!
//! `no_std` without the `std` feature; `alloc` is required either way.

#![cfg_attr(not(feature = "std"), no_std)]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod command;
pub mod device;
pub mod engine;
pub mod history;
pub mod therapy;

pub use command::{Approximation, Command, CommandKind, Failure, Outcome, Refusal, Report};
#[cfg(feature = "sim")]
pub use device::SimDevice;
pub use device::{
    grid, Address, Advertisement, BleMatch, BleOp, BleResult, Bounds, Capabilities, Config,
    DeviceInfo, Driver, DriverInfo, DriverMatch, EngineState, Feature, GattChar, Kind, Limits,
    Nominal, NominalBounds, NominalCapabilities, NominalLimits, Notification, NotifyKind,
    PumpStatus, PumpTime, Sequence, Tier, Uuid, Variant,
};
pub use engine::{
    Action, Class, CommandId, Completion, CompletionError, Engine, Event, KeyRef, OpId, Secret,
    Slot, SubmitError, Timestamp, UtcTime,
};
pub use history::{
    Alarm, AlarmKind, BolusKind, Component, HistoryEntry, HistoryEvent, LimitChange, TempBasalPhase,
};
pub use therapy::{
    Basal, BasalProfile, BasalRate, BasalSegment, Bolus, Extended, InsulinAmount, Percent,
    ProfileError, PumpMode, Quantity, TempBasalRate, TherapyMachine, TherapyState, Transition,
    TransitionError, DAY,
};
#[cfg(feature = "graph")]
pub use therapy::{Edge, Graph, Requirement};

pub const API_VERSION: u16 = 3;
