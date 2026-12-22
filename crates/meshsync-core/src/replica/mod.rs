#[path = "replica.rs"]
mod replica_impl;

mod state;

pub use replica_impl::{Replica, ReplicaError};
pub use state::ReplicaState;
