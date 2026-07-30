//! Local encrypted credential store. OPEN CORE. Device-only in v0.1.
//! TODO(antigravity): PROMPT #5 — use the OS keychain via `keyring` where
//! available; otherwise an AES-GCM encrypted file keyed by a user passphrase.
//! Plaintext must NEVER be written to disk or leave the device.

pub struct KeyStore;

impl KeyStore {
    pub fn put(_ref_id: &str, _secret: &[u8]) -> Result<(), String> {
        Err("not implemented: PROMPT #5".into())
    }
    pub fn get(_ref_id: &str) -> Result<Vec<u8>, String> {
        Err("not implemented: PROMPT #5".into())
    }
}
