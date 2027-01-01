//! Block headers, signed blocks, the HF16/HF18 consensus header extensions (QC/TC/equivocation)
//! and the digests validators sign. The block id carries the block number in its first four bytes.

use crate::derived::Extended;
use crate::keys::{KeyError, PrivateKey, PublicKey, Signature};
use crate::transaction::SignedTransaction;
use crate::types::{
    AccountName, BlockId, ChainId, Checksum, Digest, FlatMap, HardforkVersionVote, Ripemd160, Sha256,
    TimePointSec, Version, Void, WireString,
};
use crate::variant::{VariantSet, static_variant};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha224};

/// Quorum certificate of the parent block: a quorum of validators signed its block-vote digest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockQc {
    pub block_num: u32,
    pub block_id: BlockId,
    pub round: u32,
    pub signatures: FlatMap<AccountName, Signature>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeoutVote {
    pub high_qc_round: u32,
    pub signature: Signature,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeoutCert {
    pub round: u32,
    pub votes: FlatMap<AccountName, TimeoutVote>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeoutVoteV2 {
    pub high_qc_round: u32,
    pub high_qc_block_id: BlockId,
    pub signature: Signature,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeoutCertV2 {
    pub round: u32,
    pub votes: FlatMap<AccountName, TimeoutVoteV2>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoteEvidence {
    pub block_num: u32,
    pub block_id: BlockId,
    pub signature: Signature,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EquivocationProof {
    pub validator: AccountName,
    pub round: u32,
    pub first: VoteEvidence,
    pub second: VoteEvidence,
}

static_variant! {
    /// Nameless variants: the JSON tag is the numeric index, as C++ prints a plain static_variant.
    /// Indexes are wire format (append only); HF18 added TcV2 at 6.
    HeaderExtension {
        Void(Void),
        Version(Version),
        HardforkVersionVote(HardforkVersionVote),
        Qc(BlockQc),
        Tc(TimeoutCert),
        Equivocation(EquivocationProof),
        TcV2(TimeoutCertV2),
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockHeader {
    pub previous: BlockId,
    pub timestamp: TimePointSec,
    /// A plain string in C++ (no 32-byte truncation), unlike account-name fields.
    pub validator: WireString,
    pub transaction_merkle_root: Checksum,
    pub extensions: VariantSet<HeaderExtension>,
}

/// The block number is stored big-endian in the first four bytes of a block id.
pub fn block_num_from_id(id: &BlockId) -> u32 {
    u32::from_be_bytes(id.0[..4].try_into().unwrap())
}

impl BlockHeader {
    /// Signed and recovered against; excludes the signature.
    pub fn digest(&self) -> Digest {
        Sha256::hash(&crate::raw::to_bytes(self))
    }

    pub fn block_num(&self) -> u32 {
        block_num_from_id(&self.previous).wrapping_add(1)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockHeaderSignature {
    pub validator_signature: Signature,
}

pub type SignedBlockHeader = Extended<BlockHeader, BlockHeaderSignature>;

impl SignedBlockHeader {
    /// sha224 of the whole signed header, with the block number overwriting the first four bytes.
    pub fn id(&self) -> BlockId {
        let hash = Sha224::digest(crate::raw::to_bytes(self));
        let mut id = [0u8; 20];
        id.copy_from_slice(&hash[..20]);
        id[..4].copy_from_slice(&self.base.block_num().to_be_bytes());
        Ripemd160(id)
    }

    pub fn signee(&self) -> Result<PublicKey, KeyError> {
        self.own.validator_signature.recover(&self.base.digest())
    }

    pub fn sign(&mut self, key: &PrivateKey) {
        self.own.validator_signature = key.sign(&self.base.digest());
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockTransactions {
    pub transactions: Vec<SignedTransaction>,
}

pub type SignedBlock = Extended<SignedBlockHeader, BlockTransactions>;

impl SignedBlock {
    pub fn header(&self) -> &SignedBlockHeader {
        &self.base
    }

    pub fn transactions(&self) -> &[SignedTransaction] {
        &self.own.transactions
    }

    /// Ripemd160 of the binary merkle tree of transaction digests; zero for an empty block.
    pub fn merkle_root(&self) -> Checksum {
        let txs = &self.own.transactions;
        if txs.is_empty() {
            return Ripemd160([0; 20]);
        }
        let mut ids: Vec<Digest> = txs.iter().map(SignedTransaction::merkle_digest).collect();
        let mut count = ids.len();
        while count > 1 {
            let pairs = count - (count & 1);
            let mut k = 0;
            let mut i = 0;
            while i < pairs {
                let mut pair = ids[i].0.to_vec();
                pair.extend_from_slice(&ids[i + 1].0);
                ids[k] = Sha256::hash(&pair);
                k += 1;
                i += 2;
            }
            if count & 1 == 1 {
                ids[k] = ids[pairs];
                k += 1;
            }
            count = k;
        }
        Checksum::hash(&ids[0].0)
    }
}

const BLOCK_VOTE_DOMAIN: &str = "viz-block-vote-v1";
const BLOCK_TIMEOUT_DOMAIN: &str = "viz-block-timeout-v1";
const BLOCK_TIMEOUT_V2_DOMAIN: &str = "viz-block-timeout-v2";

/// What a validator signs to vote for a block (its quorum of votes is a QC).
pub fn block_vote_digest(chain_id: &ChainId, block_num: u32, block_id: &BlockId, round: u32) -> Digest {
    Sha256::hash(&crate::raw::to_bytes(&(BLOCK_VOTE_DOMAIN, chain_id, block_num, round, block_id)))
}

/// What a validator signs when it gives up on a round without a QC (HF16 form).
pub fn block_timeout_digest(chain_id: &ChainId, round: u32, high_qc_round: u32) -> Digest {
    Sha256::hash(&crate::raw::to_bytes(&(BLOCK_TIMEOUT_DOMAIN, chain_id, round, high_qc_round)))
}

/// HF18 timeout digest: also names the block whose QC the voter holds.
pub fn block_timeout_digest_v2(
    chain_id: &ChainId,
    round: u32,
    high_qc_round: u32,
    high_qc_block_id: &BlockId,
) -> Digest {
    Sha256::hash(&crate::raw::to_bytes(&(
        BLOCK_TIMEOUT_V2_DOMAIN,
        chain_id,
        round,
        high_qc_round,
        high_qc_block_id,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raw::{from_bytes, to_bytes};
    use crate::transaction::{Transaction, TxError};
    use crate::types::CHAIN_ID;

    const WIF: &str = "5KQwrPbwdL6PhXujxW37FSSQZ1JiwsST4cqQzDeyXtP79zkvFD3";

    fn key() -> PrivateKey {
        PrivateKey::from_wif(WIF).unwrap()
    }

    fn empty_header() -> SignedBlockHeader {
        Extended {
            base: BlockHeader {
                previous: Ripemd160([0; 20]),
                timestamp: TimePointSec(0),
                validator: "alice".into(),
                transaction_merkle_root: Ripemd160([0; 20]),
                extensions: Default::default(),
            },
            own: BlockHeaderSignature { validator_signature: Signature([0; 65]) },
        }
    }

    /// block_num(u32 LE) + block_id(20) + round(u32 LE) + flat_map(count, entries of name+sig).
    fn qc_bytes(entries: &[(&str, &Signature)]) -> Vec<u8> {
        let mut b = 5u32.to_le_bytes().to_vec();
        b.extend_from_slice(&[0u8; 20]);
        b.extend_from_slice(&9u32.to_le_bytes());
        b.push(entries.len() as u8);
        for (name, sig) in entries {
            b.push(name.len() as u8);
            b.extend_from_slice(name.as_bytes());
            b.extend_from_slice(&sig.0);
        }
        b
    }

    #[test]
    fn empty_block_merkle_root_is_zero() {
        let block: SignedBlock =
            Extended { base: empty_header(), own: BlockTransactions { transactions: Vec::new() } };
        assert_eq!(block.merkle_root(), Ripemd160([0; 20]));
    }

    #[test]
    fn block_num_from_id() {
        let id: BlockId = "055db67da85716f1283b45f678b309bb6dd4e40d".parse().unwrap();
        assert_eq!(super::block_num_from_id(&id), 90027645);
    }

    #[test]
    fn block_num_wraps_like_cpp_uint32() {
        // A crafted header whose `previous` starts 0xffffffff: C++ computes num+1 in uint32
        // and wraps to 0. Rust must wrap too, not panic on debug overflow.
        let mut h = empty_header();
        h.base.previous = "ffffffff00000000000000000000000000000000".parse().unwrap();
        assert_eq!(h.base.block_num(), 0);
    }

    #[test]
    fn unknown_extension_index_is_error() {
        // previous(20) + timestamp(4) + validator("") + merkle(20) + extensions{count 1, index 7}
        let mut bytes = vec![0u8; 20];
        bytes.extend_from_slice(&[0, 0, 0, 0]);
        bytes.push(0);
        bytes.extend_from_slice(&[0u8; 20]);
        bytes.extend_from_slice(&[0x01, 0x07]);
        assert!(from_bytes::<BlockHeader>(&bytes).is_err());
    }

    #[test]
    fn unsorted_set_decodes_sorted_and_id_uses_reencoding() {
        let sig_a = key().sign(&Sha256::hash(b"a"));
        let sig_b = key().sign(&Sha256::hash(b"b"));
        // "a" < "b" in account-name order, but given on the wire reversed.
        let unsorted: BlockQc = from_bytes(&qc_bytes(&[("b", &sig_b), ("a", &sig_a)])).unwrap();
        let sorted = qc_bytes(&[("a", &sig_a), ("b", &sig_b)]);
        assert_eq!(to_bytes(&unsorted), sorted);

        // id() hashes the re-encoded header, so the wire order of the set does not change it.
        let mut h1 = empty_header();
        h1.base.extensions = [HeaderExtension::Qc(unsorted)].into_iter().collect();
        let sorted_qc: BlockQc = from_bytes(&sorted).unwrap();
        let mut h2 = empty_header();
        h2.base.extensions = [HeaderExtension::Qc(sorted_qc)].into_iter().collect();
        assert_eq!(h1.id(), h2.id());
    }

    #[test]
    fn duplicate_map_key_keeps_first() {
        let sig_a = key().sign(&Sha256::hash(b"a"));
        let sig_b = key().sign(&Sha256::hash(b"b"));
        let qc: BlockQc = from_bytes(&qc_bytes(&[("a", &sig_a), ("a", &sig_b)])).unwrap();
        assert_eq!(qc.signatures.len(), 1);
        assert_eq!(qc.signatures.iter().next().unwrap().1, &sig_a);
    }

    #[test]
    fn sign_then_signee() {
        let mut header = empty_header();
        header.sign(&key());
        assert_eq!(header.signee().unwrap(), key().public_key());
    }

    #[test]
    fn duplicate_signature_is_error() {
        let tx = Transaction {
            ref_block_num: 0,
            ref_block_prefix: 0,
            expiration: TimePointSec(0),
            operations: Vec::new(),
            extensions: Default::default(),
        };
        let mut signed: SignedTransaction = tx.into();
        signed.sign(&key(), &CHAIN_ID);
        signed.sign(&key(), &CHAIN_ID);
        assert_eq!(signed.signature_keys(&CHAIN_ID), Err(TxError::DuplicateSignature));
    }

    #[test]
    fn vote_digest_layout() {
        let id: BlockId = "000000056b86b273ff34fce19d6b804eff5a3f57".parse().unwrap();
        // Expected values computed independently (see the digest layout in block_vote.hpp).
        assert_eq!(
            super::block_vote_digest(&CHAIN_ID, 5, &id, 7).to_string(),
            "09bacd23e6f82ed3bf45a037b953814b498f69fa541640b1c349b780c332c436"
        );
        assert_eq!(
            super::block_timeout_digest(&CHAIN_ID, 9, 3).to_string(),
            "2b16a31ad9460334e32451e8457c052eb0b7d60b7cdf0f8f78ad14f8a9076633"
        );
        assert_eq!(
            super::block_timeout_digest_v2(&CHAIN_ID, 9, 3, &id).to_string(),
            "8a3bc82df4bacd72631d53ffe9a92bb87b7d9c1e47c128b0fe8833ee1bb45cdc"
        );
        // A std::string packs as a varint length then its bytes.
        assert_eq!(to_bytes(&"viz-block-vote-v1")[0], 17);
    }
}
