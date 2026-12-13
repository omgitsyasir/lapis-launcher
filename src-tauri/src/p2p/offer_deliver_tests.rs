use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use serde_json::{json, Value};

use crate::p2p::offer_deliver::{deliver, Undo};
use crate::p2p::offer_game::OfferFile;
use crate::p2p::pairing::Friend;
use crate::p2p::rpc::RpcError;
use crate::p2p::supervisor_types::{Fut, Link};
use crate::p2p::Scratch;

type Test = Result<(), Box<dyn std::error::Error>>;

/// A daemon that keeps `shares` in memory and refuses to send to some peers.
#[derive(Default)]
struct Daemon {
    shares: Mutex<Vec<Value>>,
    refuse: Vec<String>,
}

impl Link for Daemon {
    fn call<'a>(
        &'a self,
        method: &'a str,
        params: Value,
        _: Duration,
    ) -> Fut<'a, Result<Value, RpcError>> {
        let result = match (method, self.shares.lock()) {
            (_, Err(_)) => Err(RpcError::unavailable("poisoned")),
            ("v1.config.get", Ok(list)) => Ok(Value::Array(list.clone())),
            ("v1.config.set", Ok(mut list)) => {
                *list = params["value"].as_array().cloned().unwrap_or_default();
                Ok(json!({"ok": true}))
            }
            ("v1.transfer.send", Ok(_)) => match params["peer"].as_str() {
                Some(peer) if self.refuse.iter().any(|r| r == peer) => {
                    Err(RpcError::unavailable("friend is offline"))
                }
                _ => Ok(json!({"id": "t"})),
            },
            _ => Ok(json!({})),
        };
        Box::pin(async move { result })
    }
}

fn friend(id: &str) -> Friend {
    Friend {
        device_id: id.to_owned(),
        name: format!("Friend {id}"),
        role: "friend".to_owned(),
        state: "connected-lan".to_owned(),
        transport: None,
        rtt_millis: None,
    }
}

fn card() -> OfferFile {
    OfferFile {
        share: "game-1".to_owned(),
        file_name: "offer.lapis-offer".to_owned(),
        bytes: b"card".to_vec(),
    }
}

fn names(daemon: &Daemon) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let list = daemon.shares.lock().map_err(|_| "poisoned")?;
    Ok(list
        .iter()
        .flat_map(|s| s["allow"].as_array().cloned().unwrap_or_default())
        .filter_map(|v| v.as_str().map(str::to_owned))
        .collect())
}

fn mirror_in(root: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    let mirror = root.join("game-1");
    std::fs::create_dir_all(&mirror)?;
    std::fs::write(mirror.join("game.exe"), "MZ")?;
    Ok(mirror)
}

#[tokio::test]
async fn a_failed_send_undoes_the_fresh_mirror_cards_and_shares() -> Test {
    let dir = Scratch::new()?;
    let (root, outbox) = (dir.0.join("mirrors"), dir.0.join("outbox"));
    let mirror = mirror_in(&root)?;
    let daemon = Daemon {
        refuse: vec!["a".to_owned()],
        ..Daemon::default()
    };
    let before = vec![json!({"name": "other", "path": "x", "allow": ["z"]})];
    *daemon.shares.lock().map_err(|_| "poisoned")? = before.clone();
    let undo = Undo {
        mirror: Some((root, mirror.clone())),
        package: None,
    };
    let path = mirror.to_string_lossy().into_owned();
    let result = deliver(&daemon, &outbox, &card(), &path, &[friend("a")], &undo).await;
    assert!(matches!(&result, Err(e) if e.code == "p2p.daemon-unavailable"));
    assert!(!mirror.exists());
    assert!(!outbox.join("a").join("offer.lapis-offer").exists());
    assert_eq!(*daemon.shares.lock().map_err(|_| "poisoned")?, before);
    Ok(())
}

#[tokio::test]
async fn a_reused_mirror_and_another_friends_entry_survive_a_failed_offer() -> Test {
    let dir = Scratch::new()?;
    let (root, outbox) = (dir.0.join("mirrors"), dir.0.join("outbox"));
    let mirror = mirror_in(&root)?;
    let path = mirror.to_string_lossy().into_owned();
    let daemon = Daemon {
        refuse: vec!["b".to_owned()],
        ..Daemon::default()
    };
    let undo = Undo {
        mirror: None,
        package: None,
    };
    deliver(&daemon, &outbox, &card(), &path, &[friend("a")], &undo).await?;
    assert!(
        deliver(&daemon, &outbox, &card(), &path, &[friend("b")], &undo)
            .await
            .is_err()
    );
    assert!(mirror.join("game.exe").is_file());
    assert_eq!(names(&daemon)?, vec!["a".to_owned()]);
    assert!(outbox.join("a").join("offer.lapis-offer").is_file());
    assert!(!outbox.join("b").join("offer.lapis-offer").exists());
    Ok(())
}

#[tokio::test]
async fn some_friends_failing_keeps_the_share_for_the_rest_and_names_the_others() -> Test {
    let dir = Scratch::new()?;
    let (root, outbox) = (dir.0.join("mirrors"), dir.0.join("outbox"));
    let mirror = mirror_in(&root)?;
    let path = mirror.to_string_lossy().into_owned();
    let daemon = Daemon {
        refuse: vec!["b".to_owned()],
        ..Daemon::default()
    };
    let undo = Undo {
        mirror: Some((root, mirror.clone())),
        package: None,
    };
    let to = [friend("a"), friend("b")];
    let delivery = deliver(&daemon, &outbox, &card(), &path, &to, &undo).await?;
    assert_eq!(delivery.sent, vec![friend("a")]);
    assert!(mirror.join("game.exe").is_file());
    assert_eq!(names(&daemon)?, vec!["a".to_owned()]);
    assert!(outbox.join("a").join("offer.lapis-offer").is_file());
    assert!(!outbox.join("b").join("offer.lapis-offer").exists());
    let e = delivery.finish().err().ok_or("no error")?;
    assert_eq!(e.code, "p2p.partial-send");
    assert!(e.message.contains("Friend b") && !e.message.contains("Friend a"));
    Ok(())
}

#[tokio::test]
async fn a_fresh_package_is_removed_on_failure_and_a_shared_one_is_kept() -> Test {
    let dir = Scratch::new()?;
    let outbox = dir.0.join("outbox");
    let zip = dir.0.join("ext").join("package.zip");
    std::fs::create_dir_all(zip.parent().ok_or("no parent")?)?;
    let daemon = Daemon {
        refuse: vec!["a".to_owned()],
        ..Daemon::default()
    };
    let path = zip.to_string_lossy().into_owned();
    std::fs::write(&zip, "zip")?;
    let kept = Undo {
        mirror: None,
        package: None,
    };
    assert!(
        deliver(&daemon, &outbox, &card(), &path, &[friend("a")], &kept)
            .await
            .is_err()
    );
    assert!(zip.is_file());
    let fresh = Undo {
        mirror: None,
        package: Some(zip.clone()),
    };
    assert!(
        deliver(&daemon, &outbox, &card(), &path, &[friend("a")], &fresh)
            .await
            .is_err()
    );
    assert!(!zip.exists());
    Ok(())
}

#[tokio::test]
async fn a_delivery_leaves_cards_and_shares_and_the_mirror() -> Test {
    let dir = Scratch::new()?;
    let (root, outbox) = (dir.0.join("mirrors"), dir.0.join("outbox"));
    let mirror = mirror_in(&root)?;
    let path = mirror.to_string_lossy().into_owned();
    let daemon = Daemon::default();
    let undo = Undo {
        mirror: Some((root, mirror.clone())),
        package: None,
    };
    let delivery = deliver(&daemon, &outbox, &card(), &path, &[friend("a")], &undo).await?;
    assert!(delivery.failed.is_empty());
    delivery.finish()?;
    assert!(outbox.join("a").join("offer.lapis-offer").is_file());
    assert_eq!(names(&daemon)?, vec!["a".to_owned()]);
    assert!(mirror.join("game.exe").is_file());
    Ok(())
}
