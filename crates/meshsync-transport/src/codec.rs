use crate::error::{Result, TransportError};
use crate::protocol::WireMessage;

pub(crate) fn encode(message: &WireMessage) -> Result<Vec<u8>> {
    bincode::serialize(message).map_err(|error| TransportError::Codec(error.to_string()))
}

pub(crate) fn decode(bytes: &[u8]) -> Result<WireMessage> {
    bincode::deserialize(bytes).map_err(|error| TransportError::Codec(error.to_string()))
}
