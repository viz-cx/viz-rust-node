//! The snapshot file C++ nodes write and load: zlib over `{"header":{…},"state":{…}}`.
//! A file is untrusted until [`decode`] returns it.

use flate2::Compression;
use flate2::bufread::ZlibDecoder;
use flate2::write::ZlibEncoder;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read, Write};
use std::path::Path;
use viz_chain::State;
use viz_protocol::{BlockId, CHAIN_ID, ChainId, Sha256, SignedBlock, TimePointSec};

/// How much JSON a file may hold. Mainnet has 37 MB.
pub const MAX_JSON_BYTES: u64 = 512 << 20;

const VERSION: u32 = 1;
const HARDFORK: u32 = 18;
/// Far more than a header needs.
const MAX_HEADER_BYTES: usize = 64 << 10;
/// A section outside the state that some nodes add and count.
const MARKET_META: &str = "pm_market_meta";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Header {
    pub version: u32,
    pub chain_id: ChainId,
    pub snapshot_block_num: u32,
    pub snapshot_block_id: BlockId,
    pub snapshot_block_time: TimePointSec,
    pub last_irreversible_block_num: u32,
    /// C++ never sets it.
    pub last_irreversible_block_id: BlockId,
    pub snapshot_creation_time: TimePointSec,
    /// Of the JSON text of the state.
    pub payload_checksum: Sha256,
    pub object_counts: BTreeMap<String, u32>,
}

#[derive(Debug, thiserror::Error)]
pub enum SnapshotError {
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("damaged zlib data: {0}")]
    Zlib(io::Error),
    #[error("more than {MAX_JSON_BYTES} bytes")]
    TooLarge,
    #[error("bad JSON: {0}")]
    Json(String),
    #[error("unknown snapshot version {0}")]
    Version(u32),
    #[error("snapshot of another chain")]
    ChainId,
    #[error("the checksum does not match the state")]
    Checksum,
    #[error("state of hardfork {0}, only {HARDFORK} is supported")]
    Hardfork(u32),
    #[error("the head block is missing or is not the one in the header")]
    HeadBlock,
    #[error("the header has another number of `{0}` objects than the state")]
    Count(String),
    #[error("inconsistent state: {0}")]
    Inconsistent(&'static str),
}

impl From<serde_json::Error> for SnapshotError {
    fn from(error: serde_json::Error) -> Self {
        SnapshotError::Json(error.to_string())
    }
}

/// Reads a snapshot and checks what C++ checks before it trusts one.
pub fn decode(file: &[u8], chain_id: &ChainId) -> Result<(Header, State), SnapshotError> {
    // shortcut: the whole JSON text is held in memory (37 MB on mainnet, capped at MAX_JSON_BYTES).
    // Stream it if a chain's snapshot nears the cap.
    let text = inflate(file)?;
    let (header, state) = split(&text).ok_or_else(|| SnapshotError::Json("not a snapshot".into()))?;
    let header: Header = serde_json::from_slice(header)?;
    if header.version != VERSION {
        return Err(SnapshotError::Version(header.version));
    }
    if header.chain_id != *chain_id {
        return Err(SnapshotError::ChainId);
    }
    if Sha256::hash(state) != header.payload_checksum {
        return Err(SnapshotError::Checksum);
    }
    let state = serde_json::from_slice(state)?;
    check(&header, &state)?;
    Ok((header, state))
}

fn inflate(file: &[u8]) -> Result<Vec<u8>, SnapshotError> {
    let mut decoder = ZlibDecoder::new(file);
    let mut text = Vec::new();
    decoder.by_ref().take(MAX_JSON_BYTES).read_to_end(&mut text).map_err(SnapshotError::Zlib)?;
    if decoder.read(&mut [0]).map_err(SnapshotError::Zlib)? > 0 {
        return Err(SnapshotError::TooLarge);
    }
    Ok(text)
}

/// The texts of the header and of the state, which is exactly what the checksum covers.
fn split(text: &[u8]) -> Option<(&[u8], &[u8])> {
    const STATE: &[u8] = br#","state":"#;
    let text = text.strip_prefix(br#"{"header":"#)?.strip_suffix(b"}")?;
    let end = text.windows(STATE.len()).take(MAX_HEADER_BYTES).position(|window| window == STATE)?;
    Some((&text[..end], &text[end + STATE.len()..]))
}

fn check(header: &Header, state: &State) -> Result<(), SnapshotError> {
    let hardfork = state.hardfork_property.0.last_hardfork;
    if hardfork != HARDFORK {
        return Err(SnapshotError::Hardfork(hardfork));
    }

    let head = state.fork_db_head_block.as_ref().ok_or(SnapshotError::HeadBlock)?;
    if head.id() != header.snapshot_block_id
        || head.block_num() != header.snapshot_block_num
        || head.timestamp != header.snapshot_block_time
    {
        return Err(SnapshotError::HeadBlock);
    }
    let dgp = &state.dynamic_global_property.0;
    if (dgp.head_block_number, dgp.head_block_id) != (header.snapshot_block_num, header.snapshot_block_id) {
        return Err(SnapshotError::Inconsistent("its head block is not the one in the header"));
    }

    let counts = state.object_counts();
    for (section, count) in &counts {
        if header.object_counts.get(*section) != Some(count) {
            return Err(SnapshotError::Count(section.to_string()));
        }
    }
    let known = |section: &str| counts.contains_key(section) || section == MARKET_META;
    if let Some(section) = header.object_counts.keys().find(|section| !known(section)) {
        return Err(SnapshotError::Count(section.clone()));
    }

    let names: BTreeSet<_> = state.account.iter().map(|account| account.name).collect();
    if state.account_authority.iter().any(|authority| !names.contains(&authority.account)) {
        return Err(SnapshotError::Inconsistent("an authority belongs to no account"));
    }
    let vesting: i128 = state.account.iter().map(|account| i128::from(account.vesting_shares.amount.0)).sum();
    if vesting != i128::from(dgp.total_vesting_shares.amount.0) {
        return Err(SnapshotError::Inconsistent("the accounts do not add up to the total vesting"));
    }
    Ok(())
}

/// The compressed file. Its header is taken from `state`.
pub fn encode(state: &State, creation_time: TimePointSec) -> Result<Vec<u8>, SnapshotError> {
    // Protocol types write text that is not UTF-8 as U+FFFD, which would be another block.
    let head = state.fork_db_head_block.as_ref().ok_or(SnapshotError::HeadBlock)?;
    if serde_json::from_slice::<SignedBlock>(&serde_json::to_vec(head)?)? != *head {
        return Err(SnapshotError::HeadBlock);
    }
    let dgp = &state.dynamic_global_property.0;
    // shortcut: as in `decode`, the whole text is in memory.
    let text = serde_json::to_vec(state)?;
    let header = Header {
        version: VERSION,
        chain_id: CHAIN_ID,
        snapshot_block_num: dgp.head_block_number,
        snapshot_block_id: dgp.head_block_id,
        snapshot_block_time: dgp.time,
        last_irreversible_block_num: dgp.last_irreversible_block_num,
        last_irreversible_block_id: BlockId::default(),
        snapshot_creation_time: creation_time,
        payload_checksum: Sha256::hash(&text),
        object_counts: state.object_counts().into_iter().map(|(name, count)| (name.into(), count)).collect(),
    };
    let mut file = ZlibEncoder::new(Vec::new(), Compression::default());
    write!(file, r#"{{"header":{},"state":"#, serde_json::to_string(&header)?)?;
    file.write_all(&text)?;
    file.write_all(b"}")?;
    Ok(file.finish()?)
}

pub fn read_file(path: &Path, chain_id: &ChainId) -> Result<(Header, State), SnapshotError> {
    let mut file = Vec::new();
    // Compressed data this long would be over the limit anyway.
    File::open(path)?.take(MAX_JSON_BYTES + 1).read_to_end(&mut file)?;
    if file.len() as u64 > MAX_JSON_BYTES {
        return Err(SnapshotError::TooLarge);
    }
    decode(&file, chain_id)
}

/// Writes next to `path` first, so that `path` is never half a snapshot.
pub fn write_file(path: &Path, state: &State, creation_time: TimePointSec) -> Result<(), SnapshotError> {
    let content = encode(state, creation_time)?;
    let mut part = path.as_os_str().to_owned();
    part.push(".part");
    let mut file = File::create(&part)?;
    file.write_all(&content)?;
    file.sync_all()?;
    std::fs::rename(&part, path)?;
    Ok(())
}
