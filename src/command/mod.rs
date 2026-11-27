//! One command in, one outcome out: the vocabulary a host submits in and the
//! engine answers with.
//!
//! The load-bearing distinction is what reached the device. A [`Refusal`]
//! means nothing was sent and the host may change the command and resubmit;
//! [`Outcome::Unknown`] means something may have been delivered, and is a
//! reconciliation job rather than a retry.

mod outcome;
mod report;
mod request;

pub use outcome::{Approximation, Failure, Outcome, Refusal};
pub use report::Report;
pub use request::{Command, CommandKind};
