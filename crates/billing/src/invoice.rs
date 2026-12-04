use crate::ledger::{Ack, IdempotencyLedger};
use uuid::Uuid;

pub struct BillingService {
    pub ledger: IdempotencyLedger,
}

impl BillingService {
    pub fn send_invoice(&self, id: &str, cmd_id: Uuid) -> Result<Ack, String> {
        if let Some(hit) = self.ledger.get(cmd_id)? {
            return Ok(hit); // idempotent replay — subway-proof
        }
        Ok(Ack {
            invoice_id: id.to_string(),
            deduplicated: false,
        })
    }
}
