use near_sdk::near;
use near_sdk::store::Vector;
use near_sdk::{env, near_bindgen, AccountId, NearToken, PanicOnDefault};

#[near(serializers = [borsh, json])]
#[derive(Clone)]
pub struct Signature {
    pub signer: AccountId,
    pub message: String,
    pub premium: bool,
    pub timestamp: u64,
}

#[near(contract_state)]
#[derive(PanicOnDefault)]
pub struct GuestBook {
    pub signatures: Vector<Signature>,
    pub owner: AccountId,
    pub total_signatures: u32,
}

const PREMIUM_THRESHOLD: NearToken = NearToken::from_millinear(10);

#[near_bindgen]
impl GuestBook {
    #[init]
    pub fn new(owner: AccountId) -> Self {
        Self {
            signatures: Vector::new(b"s"),
            owner,
            total_signatures: 0,
        }
    }

    #[payable]
    pub fn sign(&mut self, message: String) {
        assert!(!message.is_empty(), "Message cannot be empty");
        assert!(message.len() <= 500, "Message too long (max 500 chars)");

        let premium = env::attached_deposit() >= PREMIUM_THRESHOLD;

        let sig = Signature {
            signer: env::predecessor_account_id(),
            message,
            premium,
            timestamp: env::block_timestamp(),
        };

        self.signatures.push(sig);
        self.total_signatures += 1;
    }

    pub fn get_signatures(&self, from_index: Option<u32>, limit: Option<u32>) -> Vec<Signature> {
        let start = from_index.unwrap_or(0);
        let limit = limit.unwrap_or(50).min(50);
        let end = (start + limit).min(self.total_signatures);

        (start..end)
            .filter_map(|i| self.signatures.get(i).cloned())
            .collect()
    }

    pub fn get_signature_count(&self) -> u32 {
        self.total_signatures
    }

    pub fn get_all_signatures(&self) -> Vec<Signature> {
        self.get_signatures(None, Some(self.total_signatures))
    }

    pub fn get_signature_by_index(&self, index: u32) -> Option<Signature> {
        self.signatures.get(index).cloned()
    }

    pub fn delete_signature(&mut self, index: u32) {
        assert_eq!(
            env::predecessor_account_id(),
            self.owner,
            "Only owner can call this"
        );
        assert!(index < self.total_signatures, "Invalid index");
        self.signatures.swap_remove(index);
        self.total_signatures -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use near_sdk::test_utils::{accounts, VMContextBuilder};
    use near_sdk::{testing_env, NearToken};

    #[test]
    fn test_sign_and_get() {
        let context = VMContextBuilder::new();
        testing_env!(context.build());

        let mut contract = GuestBook::new(accounts(0));
        contract.sign("Hello NEAR".to_string());

        assert_eq!(contract.get_signature_count(), 1);
        let sigs = contract.get_all_signatures();
        assert_eq!(sigs[0].message, "Hello NEAR");
        assert_eq!(sigs[0].signer, accounts(0));
    }

    #[test]
    fn test_premium_signing() {
        let mut context = VMContextBuilder::new();
        testing_env!(context
            .attached_deposit(NearToken::from_millinear(20))
            .build());

        let mut contract = GuestBook::new(accounts(0));
        contract.sign("Premium message".to_string());

        let sigs = contract.get_all_signatures();
        assert!(sigs[0].premium);
    }

    #[test]
    fn test_pagination() {
        let context = VMContextBuilder::new();
        testing_env!(context.build());

        let mut contract = GuestBook::new(accounts(0));
        for i in 0..15 {
            contract.sign(format!("Message {}", i));
        }

        let first_page = contract.get_signatures(Some(0), Some(10));
        assert_eq!(first_page.len(), 10);

        let second_page = contract.get_signatures(Some(10), Some(10));
        assert_eq!(second_page.len(), 5);
    }
}
