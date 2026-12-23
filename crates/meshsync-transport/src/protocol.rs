use crate::peer::PeerId;
use meshsync_core::Operation;
use serde::{Deserialize, Serialize};

pub const PROTOCOL_VERSION: u16 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PeerHandshake {
    pub protocol_version: u16,
    pub peer_id: PeerId,
}

impl PeerHandshake {
    pub fn new(peer_id: PeerId) -> Self {
        Self {
            protocol_version: PROTOCOL_VERSION,
            peer_id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum WireMessage {
    Handshake(PeerHandshake),
    Ping {
        nonce: u64,
    },
    Pong {
        nonce: u64,
    },
    Operation(Operation),
    TransferStart {
        transfer_id: String,
        operation_count: u64,
    },
    OperationAck {
        transfer_id: String,
        operation_id: String,
        duplicate: bool,
    },
    TransferComplete {
        transfer_id: String,
    },
    TransferError {
        transfer_id: String,
        reason: String,
    },
}
