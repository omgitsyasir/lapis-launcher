use std::error::Error;
use std::path::Path;
use std::sync::Arc;

use lapis_engine::{MemorySecretStore, SecretStore};

use super::{ScopedSecretStore, fnv1a, scope_of};

type Test = Result<(), Box<dyn Error>>;

fn scoped(memory: &Arc<MemorySecretStore>, dir: &str) -> ScopedSecretStore {
    ScopedSecretStore::new(memory.clone(), Path::new(dir))
}

#[test]
fn scoped_store_suffixes_every_service() -> Test {
    let memory = Arc::new(MemorySecretStore::default());
    let store = scoped(&memory, "sandbox");
    let suffix = scope_of(Path::new("sandbox"));
    assert_eq!(suffix.len(), 16);
    assert!(suffix.bytes().all(|byte| byte.is_ascii_hexdigit()));
    for service in ["lapis-identity", "lapis-extension/lapis-meta-steam"] {
        store.set(service, "account", "value")?;
        let plain = memory.get(service, "account")?;
        assert_eq!(plain, None);
        let kept = memory.get(&format!("{service}@{suffix}"), "account")?;
        assert_eq!(kept.as_deref(), Some("value"));
    }
    Ok(())
}

#[test]
fn the_same_folder_always_gives_the_same_scope() {
    // The published FNV-1a 64 values, so a later build finds what this one stored.
    assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
    assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
    let scope = scope_of(Path::new("data/sandbox"));
    assert_eq!(scope_of(Path::new("data/sandbox")), scope);
    assert_eq!(scope_of(Path::new("data/sandbox/")), scope);
    assert_eq!(scope_of(Path::new("data/./sandbox")), scope);
    if cfg!(windows) {
        assert_eq!(scope_of(Path::new("Data\\Sandbox")), scope);
    }
}

#[test]
fn two_folders_never_share_an_entry() -> Test {
    let memory = Arc::new(MemorySecretStore::default());
    let first = scoped(&memory, "sandbox-one");
    let second = scoped(&memory, "sandbox-two");
    first.set("lapis-identity", "user-key", "first")?;
    assert_eq!(second.get("lapis-identity", "user-key")?, None);
    second.set("lapis-identity", "user-key", "second")?;
    second.delete("lapis-identity", "user-key")?;
    let kept = first.get("lapis-identity", "user-key")?;
    assert_eq!(kept.as_deref(), Some("first"));
    Ok(())
}

#[test]
fn list_and_delete_go_through_the_scope() -> Test {
    let memory = Arc::new(MemorySecretStore::default());
    memory.set("lapis-identity", "user-key", "real")?;
    let store = scoped(&memory, "sandbox");
    assert_eq!(store.list("lapis-identity")?, Some(Vec::new()));
    store.set("lapis-identity", "join/one", "value")?;
    let listed = store.list("lapis-identity")?;
    assert_eq!(listed, Some(vec!["join/one".to_owned()]));
    store.delete("lapis-identity", "join/one")?;
    store.delete("lapis-identity", "user-key")?;
    assert_eq!(store.list("lapis-identity")?, Some(Vec::new()));
    let real = memory.get("lapis-identity", "user-key")?;
    assert_eq!(real.as_deref(), Some("real"));
    Ok(())
}
