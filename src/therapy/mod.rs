//! Insulin quantities, the basal schedule, and the state machine that says
//! what the pump is doing right now.
//!
//! Every quantity here is an integer in a device unit — milliunits,
//! milliunits per hour, whole percent — so a value is exact from the wire to
//! the app and is rounded at most once, at the user interface.

#[cfg(feature = "graph")]
mod graph;
mod insulin;
mod profile;
mod state;

#[cfg(feature = "graph")]
pub use graph::{Edge, Graph, Requirement};
pub use insulin::{BasalRate, InsulinAmount, Percent, Quantity, TempBasalRate};
pub use profile::{BasalProfile, BasalSegment, ProfileError, DAY};
pub use state::{
    Basal, Bolus, Extended, PumpMode, TherapyMachine, TherapyState, Transition, TransitionError,
};
