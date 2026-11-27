//! Where an engine asks a host to persist state, and how durably.
//!
//! [`Class`] is what the host needs in order to honour a slot:
//! [`Class::Secret`] belongs in the platform keystore, and [`Class::Monotonic`]
//! must be written before the value it holds is used on the wire, so that a
//! crash cannot replay a counter or a nonce.

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Slot {
    Session,
    PendingSession,
    Counters,
    NonceState,
    Driver(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Class {
    Secret,
    Monotonic,
    Plain,
}
