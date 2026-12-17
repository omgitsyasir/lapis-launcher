//! Keeps a sandbox run's keychain entries apart from the real install's.
//!
//! The keychain belongs to the OS account, not to a data folder, and core keeps the user key
//! under fixed names (service `lapis-identity`). A debug run on `LAPIS_DATA_DIR` would so
//! overwrite the real identity key. In such a run every service name, extension secrets
//! included, gets `@` and a hash of the data folder appended.

use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use lapis_engine::{SecretStore, SecretStoreError};

/// FNV-1a 64: unlike the standard library's hashers, the same in every build.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

fn absolute(dir: &Path) -> PathBuf {
    std::path::absolute(dir).unwrap_or_else(|_| dir.to_path_buf())
}

/// A folder as one text however it is written: relative or not, either separator, a trailing
/// one, and on Windows either case.
fn normal_form(dir: &Path) -> String {
    let plain: PathBuf = absolute(dir).components().collect();
    let text = plain.to_string_lossy().into_owned();
    if cfg!(windows) {
        text.to_lowercase()
    } else {
        text
    }
}

/// The 16 hex digits of a data folder, the same for every spelling `normal_form` evens out.
fn scope_of(dir: &Path) -> String {
    format!("{:016x}", fnv1a(normal_form(dir).as_bytes()))
}

/// `dir` with each `..` taken out by name, for a path the file system cannot resolve.
fn without_parents(dir: &Path) -> PathBuf {
    let mut plain = PathBuf::new();
    for part in absolute(dir).components() {
        match part {
            Component::ParentDir => {
                plain.pop();
            }
            other => plain.push(other),
        }
    }
    plain
}

/// Whether two paths name one folder, `..` and links followed.
pub(crate) fn same_folder(left: &Path, right: &Path) -> bool {
    let resolved = |dir: &Path| {
        let real = std::fs::canonicalize(dir).unwrap_or_else(|_| {
            let by_name = without_parents(dir);
            std::fs::canonicalize(&by_name).unwrap_or(by_name)
        });
        normal_form(&real)
    };
    resolved(left) == resolved(right)
}

/// A keychain whose service names belong to one data folder.
#[derive(Debug)]
pub(crate) struct ScopedSecretStore {
    inner: Arc<dyn SecretStore>,
    scope: String,
}

impl ScopedSecretStore {
    pub(crate) fn new(inner: Arc<dyn SecretStore>, dir: &Path) -> Self {
        Self {
            inner,
            scope: scope_of(dir),
        }
    }

    fn service(&self, service: &str) -> String {
        format!("{service}@{}", self.scope)
    }
}

impl SecretStore for ScopedSecretStore {
    fn get(&self, service: &str, account: &str) -> Result<Option<String>, SecretStoreError> {
        self.inner.get(&self.service(service), account)
    }

    fn set(&self, service: &str, account: &str, secret: &str) -> Result<(), SecretStoreError> {
        self.inner.set(&self.service(service), account, secret)
    }

    fn delete(&self, service: &str, account: &str) -> Result<(), SecretStoreError> {
        self.inner.delete(&self.service(service), account)
    }

    fn list(&self, service: &str) -> Result<Option<Vec<String>>, SecretStoreError> {
        self.inner.list(&self.service(service))
    }
}

#[cfg(test)]
#[path = "secret_scope_tests.rs"]
mod tests;
