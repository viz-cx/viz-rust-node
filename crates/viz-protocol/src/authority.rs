use crate::keys::PublicKey;
use crate::types::{FlatMap, NameByText};
use serde::{Deserialize, Serialize};

/// Who may act for an account: keys and other accounts whose weights reach the threshold.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Authority {
    pub weight_threshold: u32,
    pub account_auths: FlatMap<NameByText, u16>,
    pub key_auths: FlatMap<PublicKey, u16>,
}
