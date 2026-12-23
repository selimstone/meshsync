use crate::codec;
use crate::connection::QuicConnection;
use crate::error::{Result, TransportError};
use crate::protocol::WireMessage;
use meshsync_core::OperationId;
use meshsync_storage::{SqliteStorage, StorageError};

pub const MAX_OPERATIONS_PER_TRANSFER: u64 = 1_000_000;
pub const MAX_TRANSFER_BYTES: usize = 256 * 1024 * 1024;
const SOURCE_PAGE_SIZE: usize = 64;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TransferReport {
    pub operations_processed: usize,
    pub operations_stored: usize,
    pub duplicates_skipped: usize,
}

fn account_transfer_bytes(total: &mut usize, incoming: usize) -> Result<()> {
    let updated = total
        .checked_add(incoming)
        .ok_or_else(|| TransportError::Codec("transfer byte counter overflow".to_owned()))?;
    if updated > MAX_TRANSFER_BYTES {
        return Err(TransportError::Codec(format!(
            "transfer byte limit exceeded: {updated} > {MAX_TRANSFER_BYTES}"
        )));
    }
    *total = updated;
    Ok(())
}

async fn send_transfer_error(connection: &QuicConnection, transfer_id: &str, reason: &str) {
    let _ = connection
        .send_message(&WireMessage::TransferError {
            transfer_id: transfer_id.to_owned(),
            reason: reason.to_owned(),
        })
        .await;
}

/// Sends the source SQLite operation log using bounded pages.
///
/// Each operation is acknowledged after durable insertion. If the connection is interrupted,
/// already accepted operations remain stored; rerunning the same transfer is safe because
/// operation IDs are unique and duplicates are acknowledged without a second write.
pub async fn send_store(
    connection: &QuicConnection,
    source: &SqliteStorage,
) -> Result<TransferReport> {
    let operation_count = source.operation_count()?;
    if operation_count > MAX_OPERATIONS_PER_TRANSFER {
        return Err(TransportError::TransferLimitExceeded {
            actual: operation_count,
            maximum: MAX_OPERATIONS_PER_TRANSFER,
        });
    }

    let transfer_id = OperationId::new().to_string();
    let start = WireMessage::TransferStart {
        transfer_id: transfer_id.clone(),
        operation_count,
    };
    let mut transfer_bytes = 0usize;
    account_transfer_bytes(&mut transfer_bytes, codec::encode(&start)?.len())?;
    connection.send_message(&start).await?;

    let mut report = TransferReport::default();
    let mut offset = 0u64;
    while offset < operation_count {
        let remaining = operation_count - offset;
        let page_limit = usize::try_from(remaining.min(SOURCE_PAGE_SIZE as u64))
            .map_err(|_| TransportError::Codec("invalid operation page size".to_owned()))?;
        let page = source.list_operations_page(offset, page_limit)?;
        if page.is_empty() {
            return Err(TransportError::Codec(
                "operation log changed while transfer was being paged".to_owned(),
            ));
        }

        for operation in page {
            let operation_id = operation.id.to_string();
            let message = WireMessage::Operation(operation);
            let message_size = codec::encode(&message)?.len();
            if let Err(error) = account_transfer_bytes(&mut transfer_bytes, message_size) {
                send_transfer_error(connection, &transfer_id, &error.to_string()).await;
                return Err(error);
            }
            connection.send_message(&message).await?;

            let (ack, ack_size) = connection.receive_message_with_size().await?;
            if let Err(error) = account_transfer_bytes(&mut transfer_bytes, ack_size) {
                send_transfer_error(connection, &transfer_id, &error.to_string()).await;
                return Err(error);
            }
            match ack {
                WireMessage::OperationAck {
                    transfer_id: ack_transfer_id,
                    operation_id: ack_operation_id,
                    duplicate,
                } if ack_transfer_id == transfer_id && ack_operation_id == operation_id => {
                    report.operations_processed += 1;
                    if duplicate {
                        report.duplicates_skipped += 1;
                    } else {
                        report.operations_stored += 1;
                    }
                }
                WireMessage::TransferError {
                    transfer_id: error_transfer_id,
                    reason,
                } if error_transfer_id == transfer_id => {
                    return Err(TransportError::RemoteRejected(reason));
                }
                other => {
                    return Err(TransportError::UnexpectedMessage(format!(
                        "expected operation acknowledgement, received {other:?}"
                    )));
                }
            }
            offset += 1;
        }
    }

    let complete = WireMessage::TransferComplete {
        transfer_id: transfer_id.clone(),
    };
    let complete_size = codec::encode(&complete)?.len();
    if let Err(error) = account_transfer_bytes(&mut transfer_bytes, complete_size) {
        send_transfer_error(connection, &transfer_id, &error.to_string()).await;
        return Err(error);
    }
    connection.send_message(&complete).await?;
    Ok(report)
}

/// Receives a bounded operation-log transfer and persists each accepted operation.
///
/// Writes are intentionally per-operation rather than one transaction spanning network I/O.
/// A dropped connection can leave a prefix persisted; replaying the source log completes the
/// transfer safely because duplicate operation IDs are idempotently acknowledged.
pub async fn receive_store(
    connection: &QuicConnection,
    target: &mut SqliteStorage,
) -> Result<TransferReport> {
    let (start_message, start_size) = connection.receive_message_with_size().await?;
    let mut transfer_bytes = start_size;
    if transfer_bytes > MAX_TRANSFER_BYTES {
        return Err(TransportError::Codec(
            "transfer byte limit exceeded".to_owned(),
        ));
    }

    let (transfer_id, operation_count) = match start_message {
        WireMessage::TransferStart {
            transfer_id,
            operation_count,
        } => {
            if transfer_id.len() > 128 || !transfer_id.is_ascii() {
                return Err(TransportError::UnexpectedMessage(
                    "invalid transfer ID".to_owned(),
                ));
            }
            (transfer_id, operation_count)
        }
        other => {
            return Err(TransportError::UnexpectedMessage(format!(
                "expected transfer start, received {other:?}"
            )));
        }
    };

    if operation_count > MAX_OPERATIONS_PER_TRANSFER {
        let reason = format!(
            "transfer operation limit exceeded: {operation_count} > {MAX_OPERATIONS_PER_TRANSFER}"
        );
        send_transfer_error(connection, &transfer_id, &reason).await;
        return Err(TransportError::TransferLimitExceeded {
            actual: operation_count,
            maximum: MAX_OPERATIONS_PER_TRANSFER,
        });
    }

    let mut report = TransferReport::default();
    for _ in 0..operation_count {
        let (message, message_size) = connection.receive_message_with_size().await?;
        if let Err(error) = account_transfer_bytes(&mut transfer_bytes, message_size) {
            send_transfer_error(connection, &transfer_id, &error.to_string()).await;
            return Err(error);
        }

        let operation = match message {
            WireMessage::Operation(operation) => operation,
            WireMessage::TransferError {
                transfer_id: error_id,
                reason,
            } if error_id == transfer_id => return Err(TransportError::RemoteRejected(reason)),
            other => {
                let reason = format!("expected operation, received {other:?}");
                send_transfer_error(connection, &transfer_id, &reason).await;
                return Err(TransportError::UnexpectedMessage(reason));
            }
        };

        let operation_id = operation.id.to_string();
        let duplicate = if target.get_operation(&operation.id)?.is_some() {
            true
        } else {
            match target.save_operation(&operation) {
                Ok(()) => false,
                Err(StorageError::DuplicateOperation(_)) => true,
                Err(error) => return Err(error.into()),
            }
        };

        report.operations_processed += 1;
        if duplicate {
            report.duplicates_skipped += 1;
        } else {
            report.operations_stored += 1;
        }

        let ack = WireMessage::OperationAck {
            transfer_id: transfer_id.clone(),
            operation_id,
            duplicate,
        };
        let ack_size = codec::encode(&ack)?.len();
        if let Err(error) = account_transfer_bytes(&mut transfer_bytes, ack_size) {
            send_transfer_error(connection, &transfer_id, &error.to_string()).await;
            return Err(error);
        }
        connection.send_message(&ack).await?;
    }

    let (completion, completion_size) = connection.receive_message_with_size().await?;
    if let Err(error) = account_transfer_bytes(&mut transfer_bytes, completion_size) {
        send_transfer_error(connection, &transfer_id, &error.to_string()).await;
        return Err(error);
    }
    match completion {
        WireMessage::TransferComplete {
            transfer_id: completed_id,
        } if completed_id == transfer_id => Ok(report),
        WireMessage::TransferError {
            transfer_id: error_id,
            reason,
        } if error_id == transfer_id => Err(TransportError::RemoteRejected(reason)),
        other => Err(TransportError::UnexpectedMessage(format!(
            "expected transfer completion, received {other:?}"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_byte_counter_enforces_limit() {
        let mut total = MAX_TRANSFER_BYTES - 1;
        assert!(account_transfer_bytes(&mut total, 1).is_ok());
        assert_eq!(total, MAX_TRANSFER_BYTES);
        assert!(account_transfer_bytes(&mut total, 1).is_err());
    }
}
