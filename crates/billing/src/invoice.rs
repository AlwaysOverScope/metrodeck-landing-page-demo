pub struct BillingService;

impl BillingService {
    pub fn send_invoice(&self, id: &str) -> Result<(), String> {
        // Legacy direct send — vulnerable to double-billing on choppy subway retries
        println!("Sending invoice {id}");
        Ok(())
    }
}
