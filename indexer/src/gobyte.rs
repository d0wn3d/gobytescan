//! GoByte-specific consensus and network helpers.
//!
//! GoByte blocks are hashed with NeoScrypt rather than X11/double-SHA256, and
//! its network magic, protocol version, and address prefixes are not part of
//! the Dash constants shipped by the `dashcore` crate.

use dashcore::hashes::{Hash, hash160, sha256d};
use dashcore::blockdata::script::Script;
use dashcore::consensus::encode;
use dashcore::{BlockHash, Network};

/// GoByte Core protocol version (0.16.2.x).
pub const PROTOCOL_VERSION: u32 = 70211;

unsafe extern "C" {
    fn neoscrypt(password: *const u8, output: *mut u8, profile: u32) -> i32;
}

/// Compute GoByte's NeoScrypt block hash from a block header.
pub fn block_hash(header: &dashcore::block::Header) -> BlockHash {
    let serialized = encode::serialize(header);
    debug_assert_eq!(serialized.len(), 80);
    let mut out = [0u8; 32];
    // Profile 0x0 is GoByte's consensus profile and cannot fail.
    let ret = unsafe { neoscrypt(serialized.as_ptr(), out.as_mut_ptr(), 0) };
    assert_eq!(ret, 0, "neoscrypt profile 0 failed");
    BlockHash::from_byte_array(out)
}

/// GoByte P2P message start magic as the little-endian u32 expected by
/// `dashcore::network::message::RawNetworkMessage`.
pub fn message_magic(network: Network) -> u32 {
    match network {
        Network::Mainnet => u32::from_le_bytes([0x1a, 0xb2, 0xc3, 0xd4]),
        Network::Testnet | Network::Devnet => u32::from_le_bytes([0xd1, 0x2b, 0xb3, 0x7a]),
        Network::Regtest => u32::from_le_bytes([0xa1, 0xb3, 0xd5, 0x7b]),
    }
}

/// Default GoByte P2P port for a network.
pub fn default_p2p_port(network: Network) -> u16 {
    match network {
        Network::Mainnet => 12455,
        Network::Testnet => 13455,
        Network::Devnet => 13475,
        Network::Regtest => 13565,
    }
}

/// GoByte base58 version byte for P2PKH addresses.
pub fn pubkey_address_prefix(network: Network) -> u8 {
    match network {
        Network::Mainnet => 38,
        Network::Testnet | Network::Devnet | Network::Regtest => 112,
    }
}

/// GoByte base58 version byte for P2SH addresses.
pub fn script_address_prefix(network: Network) -> u8 {
    match network {
        Network::Mainnet => 10,
        Network::Testnet | Network::Devnet | Network::Regtest => 20,
    }
}

fn base58check_encode(payload: &[u8]) -> String {
    const ALPHABET: &[u8; 58] = b"123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz";

    let checksum = sha256d::Hash::hash(payload);
    let mut data = Vec::with_capacity(payload.len() + 4);
    data.extend_from_slice(payload);
    data.extend_from_slice(&checksum.to_byte_array()[..4]);

    let leading_zeros = data.iter().take_while(|&&b| b == 0).count();
    let mut digits: Vec<u8> = Vec::new();
    for &byte in &data {
        let mut carry = byte as u32;
        for digit in digits.iter_mut() {
            carry += (*digit as u32) << 8;
            *digit = (carry % 58) as u8;
            carry /= 58;
        }
        while carry > 0 {
            digits.push((carry % 58) as u8);
            carry /= 58;
        }
    }

    let mut out = String::with_capacity(leading_zeros + digits.len());
    for _ in 0..leading_zeros {
        out.push('1');
    }
    for &digit in digits.iter().rev() {
        out.push(ALPHABET[digit as usize] as char);
    }
    out
}

/// Encode a standard P2PKH/P2SH output script as a GoByte address.
pub fn address_from_script(script: &Script, network: Network) -> Option<String> {
    let bytes = script.as_bytes();
    let (prefix, hash) = if script.is_p2pkh() && bytes.len() == 25 {
        (pubkey_address_prefix(network), &bytes[3..23])
    } else if script.is_p2sh() && bytes.len() == 23 {
        (script_address_prefix(network), &bytes[2..22])
    } else {
        return None;
    };

    let _ = hash160::Hash::from_slice(hash).ok()?;
    let mut payload = Vec::with_capacity(21);
    payload.push(prefix);
    payload.extend_from_slice(hash);
    Some(base58check_encode(&payload))
}

#[cfg(test)]
mod tests {
    use super::*;
    use dashcore::hashes::Hash;
    use dashcore::blockdata::block::{Header, Version};
    use dashcore::blockdata::script::ScriptBuf;
    use dashcore::CompactTarget;

    #[test]
    fn mainnet_genesis_hash() {
        let header = Header {
            version: Version::from_consensus(1),
            prev_blockhash: BlockHash::from_byte_array([0u8; 32]),
            merkle_root: "dc9a719dc1bcda39107ea55424f00cab512170a1cb69efa08531f483f2399f21"
                .parse()
                .unwrap(),
            time: 1510848000,
            bits: CompactTarget::from_consensus(0x1e0ffff0),
            nonce: 1631855,
        };
        assert_eq!(
            block_hash(&header).to_string(),
            "0000033b01055cf8df90b01a14734cae92f7039b9b0e48887b4e33a469d7bc07"
        );
    }

    #[test]
    fn genesis_p2pk_address() {
        let script_hex = "41043e5a5fbfbb2caa5f4b7c8fd24d890d6c244de254d579b5ba629f64c1b48275f59e0e1c834a60f6ffb4aaa022aaa4866434ca729a12465f80618fb2070045cb16ac";
        let script = ScriptBuf::from_hex(script_hex).unwrap();
        assert!(address_from_script(script.as_script(), Network::Mainnet).is_none());
    }

    #[test]
    fn mainnet_p2pkh_prefix() {
        // 20 bytes of zero hash produces a 34-char address starting with G.
        let mut bytes = vec![0x76, 0xa9, 0x14];
        bytes.extend_from_slice(&[0u8; 20]);
        bytes.extend_from_slice(&[0x88, 0xac]);
        let script = ScriptBuf::from_bytes(bytes);
        let addr = address_from_script(script.as_script(), Network::Mainnet).unwrap();
        assert!(addr.starts_with('G'));
    }
}
