//! The engine: a per-device state machine that performs no I/O and asks the
//! host for every effect it needs.
//!
//! One [`Action`] is outstanding at a time and is answered by one
//! [`Completion`] of the matching shape; everything else — a timeout, a
//! notification, a lost link — arrives through the engine's own handlers.
//! Nothing here blocks, sleeps or spawns.

mod action;
mod api;
mod crypto;
mod storage;

pub use action::{Action, Completion};
pub use api::{CommandId, CompletionError, Engine, Event, OpId, SubmitError, Timestamp, UtcTime};
pub use crypto::{KeyRef, Secret};
pub use storage::{Class, Slot};
