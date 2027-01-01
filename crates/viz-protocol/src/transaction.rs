//! Transactions and their digests. A transaction's binary form is hashed directly (no domain
//! tag); the signature digest prepends the chain id so a signature is bound to this chain.

use crate::derived::Extended;
use crate::keys::{KeyError, PrivateKey, PublicKey, Signature};
use crate::operations::Operation;
use crate::raw::to_bytes;
use crate::types::{ChainId, Digest, Extensions, Ripemd160, Sha256, TimePointSec, TransactionId};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transaction {
    pub ref_block_num: u16,
    pub ref_block_prefix: u32,
    pub expiration: TimePointSec,
    pub operations: Vec<Operation>,
    pub extensions: Extensions,
}

impl Transaction {
    pub fn digest(&self) -> Digest {
        Sha256::hash(&to_bytes(self))
    }

    /// The first 20 bytes of the digest (C++ copies the sha256 into a ripemd160-sized id).
    pub fn id(&self) -> TransactionId {
        let mut id = [0u8; 20];
        id.copy_from_slice(&self.digest().0[..20]);
        Ripemd160(id)
    }

    pub fn sig_digest(&self, chain_id: &ChainId) -> Digest {
        let mut bytes = chain_id.0.to_vec();
        bytes.extend_from_slice(&to_bytes(self));
        Sha256::hash(&bytes)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedTransactionTail {
    pub signatures: Vec<Signature>,
}

/// A transaction followed by its signatures (base fields first in binary, flat in JSON).
pub type SignedTransaction = Extended<Transaction, SignedTransactionTail>;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TxError {
    #[error("two signatures recover the same key")]
    DuplicateSignature,
    #[error(transparent)]
    Key(#[from] KeyError),
}

impl SignedTransaction {
    pub fn transaction(&self) -> &Transaction {
        &self.base
    }

    pub fn signatures(&self) -> &[Signature] {
        &self.own.signatures
    }

    /// Hashed with its signatures included; this is what a block's merkle root is built from.
    pub fn merkle_digest(&self) -> Digest {
        Sha256::hash(&to_bytes(self))
    }

    /// The keys that signed, or an error if two signatures recover the same key (as C++ rejects).
    pub fn signature_keys(&self, chain_id: &ChainId) -> Result<BTreeSet<PublicKey>, TxError> {
        let digest = self.base.sig_digest(chain_id);
        let mut keys = BTreeSet::new();
        for signature in &self.own.signatures {
            if !keys.insert(signature.recover(&digest)?) {
                return Err(TxError::DuplicateSignature);
            }
        }
        Ok(keys)
    }

    pub fn sign(&mut self, key: &PrivateKey, chain_id: &ChainId) {
        let signature = key.sign(&self.base.sig_digest(chain_id));
        self.own.signatures.push(signature);
    }
}

impl From<Transaction> for SignedTransaction {
    fn from(base: Transaction) -> Self {
        Extended { base, own: SignedTransactionTail { signatures: Vec::new() } }
    }
}
