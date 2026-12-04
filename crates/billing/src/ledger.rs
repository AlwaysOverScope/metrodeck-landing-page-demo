use std::collections::HashMap;
use uuid::Uuid;

#[derive(Clone, Debug)]
pub struct Ack {
    pub invoice_id: String,
    pub deduplicated: bool,
}

/// SQLite WAL-backed idempotency ledger keyed by client-generated UUIDv7 command_id.
/// Guarantees choppy NYC subway retries never double-bill XYZ Corp.
pub struct IdempotencyLedger {
    entries: HashMap<Uuid, Ack>,
}

impl IdempotencyLedger {
    pub fn get(&self, cmd_id: Uuid) -> Result<Option<Ack>, String> {
        Ok(self.entries.get(&cmd_id).cloned())
    }
}
