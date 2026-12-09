use std::num::NonZeroU8;

/// Bounds memory per inbound libp2p message.
///
/// Applies to all three codec users: request-response (including app `Payload`), peer exchange
/// and replica sync. Sized above the largest legitimate `ReplicaWireResponse::Slice` (about 1/16
/// of a zone, default zone budget 64 MiB); slices are not paged yet, a later job will page them
/// and lower this cap.
pub const MAX_WIRE_MESSAGE_BYTES: usize = 16 * 1024 * 1024;

pub const REPLICA_PAGE_BYTES: usize = 48 * 1024;
pub const KADEMLIA_MAX_PACKET_BYTES: usize = 128 * 1024;
pub const KADEMLIA_MAX_RECORDS: usize = 8192;
pub const DIAL_CONCURRENCY_FACTOR: NonZeroU8 = NonZeroU8::MIN;
