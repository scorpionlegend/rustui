//! Windows/native keyring integration for secret storage.

use crate::services::api_keys::{SecretReader, SecretStore};
use crate::services::opencode_auth::KeychainProvider;

/// Keyring-backed secret store (uses OS native backend via `keyring` crate).
#[derive(Debug, Default, Clone, Copy)]
pub struct KeyringStore;

impl KeyringStore {
    #[must_use]
    pub fn new() -> Self {
        Self
    }

    fn entry(service: &str, account: &str) -> Result<keyring::Entry, String> {
        keyring::Entry::new(service, account).map_err(|e| format!("keyring entry error: {e}"))
    }
}

impl SecretReader for KeyringStore {
    fn get_secret(&self, service: &str, account: &str) -> Option<String> {
        let entry = Self::entry(service, account).ok()?;
        match entry.get_password() {
            Ok(value) => Some(value),
            Err(keyring::Error::NoEntry) => None,
            Err(_) => None,
        }
    }
}

impl SecretStore for KeyringStore {
    fn set_secret(&mut self, service: &str, account: &str, secret: &str) -> Result<(), String> {
        let entry = Self::entry(service, account)?;
        entry
            .set_password(secret)
            .map_err(|e| format!("keyring set error: {e}"))
    }

    fn delete_secret(&mut self, service: &str, account: &str) -> Result<(), String> {
        let entry = Self::entry(service, account)?;
        match entry.delete_credential() {
            Ok(()) => Ok(()),
            Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(format!("keyring delete error: {e}")),
        }
    }
}

/// Adapter so `KeyringStore` can be used where `KeychainProvider` is expected.
impl KeychainProvider for KeyringStore {
    fn get_secret(&self, service: &str, account: &str) -> Option<String> {
        <Self as SecretReader>::get_secret(self, service, account)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyring_store_constructs() {
        let _store = KeyringStore::new();
    }

    #[test]
    #[ignore = "requires OS keychain access"]
    fn keyring_store_round_trip() {
        let mut store = KeyringStore::new();
        let service = "etui-rustcraft-test";
        let account = "test-account";
        store.set_secret(service, account, "pw123").unwrap();
        assert_eq!(SecretReader::get_secret(&store, service, account).as_deref(), Some("pw123"));
        store.delete_secret(service, account).unwrap();
        assert_eq!(SecretReader::get_secret(&store, service, account), None);
    }
}
