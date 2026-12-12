//! Compiled only in a disposable benchmark workspace.
mod platform;
mod short;

use std::time::{Duration, Instant};

use gpui_kit::{App, AsyncWindowContext, Entity, Window};
use serde_json::{Value, json};

use super::{AppShell, Page};
pub(crate) use short::{controls, list_content};

pub(crate) fn menu_changed(open: bool) {
    record("menu_changed", json!(open));
}

fn record(kind: &str, value: Value) {
    eprintln!("OSSBENCH {}", json!({"kind": kind, "value": value}));
}

async fn pause(cx: &AsyncWindowContext, ms: u64) {
    cx.background_executor()
        .timer(Duration::from_millis(ms))
        .await;
}

fn select(shell: &Entity<AppShell>, cx: &mut AsyncWindowContext, page: Page) {
    cx.update(|window, cx| shell.update(cx, |shell, cx| shell.select_page(page, window, cx)))
        .expect("benchmark window");
    // Occluded windows can defer display-link delivery. Run the real layout
    // and paint pass before probing AppKit geometry or the active document.
    draw(cx);
}

fn draw(cx: &mut AsyncWindowContext) -> f64 {
    cx.update(|window, cx| {
        window.refresh();
        let start = Instant::now();
        window.draw(cx).clear(cx);
        start.elapsed().as_secs_f64() * 1000.
    })
    .expect("benchmark draw")
}

fn paint(cx: &mut AsyncWindowContext) {
    cx.update(|window, cx| window.draw(cx).clear(cx))
        .expect("benchmark paint");
}

async fn ready(cx: &mut AsyncWindowContext, hybrid: bool) -> Result<(), String> {
    let check = if hybrid {
        "return JSON.stringify(window.studio?.connected === true && document.querySelector('#version')?.textContent.includes('IPC 1'));"
    } else {
        "return JSON.stringify(document.readyState === 'complete' && document.querySelector('#runtime')?.textContent === 'JavaScript is running');"
    };
    let start = Instant::now();
    let mut last = String::new();
    while start.elapsed() < Duration::from_secs(10) {
        match platform::javascript(cx, check).await {
            Ok(Value::Bool(true)) => return Ok(()),
            other => last = format!("{other:?}"),
        }
        pause(cx, 10).await;
    }
    let detail = platform::javascript(cx, "return JSON.stringify({url:location.href,state:document.readyState,version:document.querySelector('#version')?.textContent,connected:window.studio?.connected});").await;
    let views = cx
        .update(|window, _| platform::child_views(window))
        .unwrap();
    Err(format!(
        "document readiness timeout ({last}, {detail:?}, {views:?})"
    ))
}

async fn soak(shell: &Entity<AppShell>, cx: &mut AsyncWindowContext) -> Result<(), String> {
    pause(cx, 150).await;
    select(shell, cx, Page::HybridDemo);
    ready(cx, true).await?;
    let start = Instant::now();
    let mut failures = 0;
    for minute in 0..=30 {
        let deadline = start + Duration::from_secs(minute * 60);
        if let Some(wait) = deadline.checked_duration_since(Instant::now()) {
            cx.background_executor().timer(wait).await;
        }
        let response = platform::javascript(cx, r#"
            try {
                const before = await studio.invoke('demo.getState');
                const echo = await studio.invoke('demo.echo', {message:'heartbeat'});
                const state = await studio.invoke('demo.increment');
                return JSON.stringify({echo: echo.message, value: state.value, before:before.value, connected: studio.connected});
            } catch (error) { return JSON.stringify({error:error.code || error.message}); }
        "#).await.unwrap_or_else(|error| json!({"error":error}));
        record(
            "heartbeat",
            json!({"elapsed_s":start.elapsed().as_secs_f64(),"response":response}),
        );
        if response["echo"] != "heartbeat"
            || response["connected"] != true
            || response["before"].as_u64().and_then(|n| n.checked_add(1))
                != response["value"].as_u64()
        {
            failures += 1;
        }
    }
    select(shell, cx, Page::NativeDemo);
    pause(cx, 500).await;
    if failures == 0 {
        Ok(())
    } else {
        Err(format!("{failures} failed heartbeats during the full soak"))
    }
}

pub(crate) fn start(shell: Entity<AppShell>, window: &mut Window, cx: &mut App) {
    let mode = std::env::args().nth(1).unwrap_or_default();
    if mode.is_empty() {
        return;
    }
    window
        .spawn(cx, async move |cx| {
            let result = match mode.as_str() {
                "soak" => soak(&shell, cx).await,
                "startup" => short::startup(cx).await,
                "short" => short::measure(&shell, cx).await,
                "lifecycle" => short::lifecycle(&shell, cx).await,
                "resources" => short::resources(&shell, cx).await,
                "policy" => short::policy(&shell, cx).await,
                "offline" => short::offline(&shell, cx).await,
                _ => Err(format!("unknown benchmark {mode}")),
            };
            record("finish", json!({"mode":mode,"error":result.err()}));
            cx.update(|window, _| window.remove_window()).ok();
        })
        .detach();
}
