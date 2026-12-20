//! Tokio runtime bridge for running `lapis-launcher-core` futures off GPUI's executor.

use std::future::Future;

use gpui::{App, Global};
use lapis_launcher_core::Backend;

/// Global multi-thread Tokio runtime handle owned for the lifetime of the app.
pub struct TokioHandle(pub tokio::runtime::Handle);

impl Global for TokioHandle {}

/// Global shared [`Backend`] facade (`Live` or `Mock`).
#[allow(dead_code)]
pub struct BackendGlobal(pub Backend);

impl Global for BackendGlobal {}

/// Spawns a fire-and-forget Tokio future without risking executor panics inside GPUI.
#[allow(dead_code)]
pub fn spawn_async<F>(cx: &App, fut: F)
where
    F: Future<Output = ()> + Send + 'static,
{
    if let Some(handle) = cx.try_global::<TokioHandle>() {
        handle.0.spawn(fut);
    }
}

/// Runs a Tokio future and delivers its result back onto GPUI's foreground executor.
///
/// The result travels over a bounded `async_channel` so `tokio` timers, sockets, and
/// blocking I/O stay strictly inside Tokio while `on_done` mutates GPUI state safely.
pub fn spawn_with_result<T, F, C>(cx: &mut App, fut: F, on_done: C)
where
    T: Send + 'static,
    F: Future<Output = T> + Send + 'static,
    C: FnOnce(T, &mut App) + 'static,
{
    let Some(handle) = cx.try_global::<TokioHandle>().map(|h| h.0.clone()) else {
        return;
    };
    let (tx, rx) = async_channel::bounded::<T>(1);
    handle.spawn(async move {
        let value = fut.await;
        let _ = tx.send(value).await;
    });
    cx.spawn(async move |cx| {
        if let Ok(value) = rx.recv().await {
            cx.update(|cx| on_done(value, cx));
        }
    })
    .detach();
}
