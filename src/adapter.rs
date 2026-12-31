//! What this adapter says it is, and the kit that serves its contract.

use std::sync::Arc;

use lemonfiber_adapter_kit::{Kit, Readiness};
use lemonfiber_contract::adapter::{About, Release, Statement};
use lemonfiber_contract::capabilities::quality;
use lemonfiber_contract::Spoken;

use crate::recyclarr::Recyclarr;

/// Where Recyclarr's configuration directory is, in the adapter's container, which the
/// adapter shares.
pub const ADDRESS: &str = "/recyclarr";

/// The upstream this adapter fronts, as its project names itself.
pub const UPSTREAM: &str = "Recyclarr";

include!(concat!(env!("OUT_DIR"), "/fronted.rs"));

/// The minor of `quality.sync` it answers up to: the one `intended` is declared from.
pub const SYNC_MINOR: u32 = 1;

/// Each contract this adapter speaks, offering every operation of it.
const SPEAKS: &[Spoken] = &[quality::sync::speaking(SYNC_MINOR)];

/// What this adapter states of itself: what it speaks and offers, and the release it supports.
fn statement() -> Statement {
    Statement {
        speaks: SPEAKS,
        upstream: UPSTREAM,
        releases: vec![Release {
            version: RELEASE.to_owned(),
            digest: DIGEST.to_owned(),
        }],
    }
}

/// What this adapter says it is.
#[must_use]
pub fn about() -> About {
    statement().about()
}

/// The contract, served from `recyclarr` under `key`, ready while Recyclarr's configuration
/// directory is there to write.
#[must_use]
pub fn kit(key: String, recyclarr: Arc<Recyclarr>) -> Kit {
    let asked = Arc::clone(&recyclarr);
    let ready: Readiness = Arc::new(move || {
        let asked = Arc::clone(&asked);
        Box::pin(async move { asked.answers().await })
    });
    Kit::new(key, statement())
        .ready_when(ready)
        .serving(quality::sync::served(recyclarr))
}

#[cfg(test)]
mod tests;
