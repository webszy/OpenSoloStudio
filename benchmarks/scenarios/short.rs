use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

use gpui_kit::component::WindowExt as _;
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, App, Bounds, Keystroke, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, PlatformInput, ScrollStrategy, UniformListScrollHandle, Window, div, px, uniform_list,
};
use objc2_foundation::{NSPoint, NSSize};

use super::*;
use crate::theme::ThemePreference;

pub(super) async fn offline(
    shell: &Entity<AppShell>,
    cx: &mut AsyncWindowContext,
) -> Result<(), String> {
    if std::env::var_os("OSS_BENCH_OFFLINE_PORT").is_none() {
        return Err("missing offline proxy".into());
    }
    let canary = std::env::var_os("OSS_BENCH_CANARY").ok_or("missing canary")?;
    let denied = std::fs::read(canary).err().map(|e| {
        (
            e.kind() == std::io::ErrorKind::PermissionDenied,
            e.raw_os_error(),
        )
    });
    record("external_read", json!(denied));
    select(shell, cx, Page::WebDemo);
    ready(cx, false).await?;
    record("offline_web",platform::javascript(cx,"const i=document.querySelector('img'); await i.decode(); return JSON.stringify(i.naturalWidth>0 && !window.webkit?.messageHandlers?.studio);").await?);
    select(shell, cx, Page::HybridDemo);
    ready(cx, true).await?;
    reload(shell, cx).await?;
    record(
        "offline_echo",
        platform::javascript(
            cx,
            "return JSON.stringify((await studio.invoke('demo.echo',{message:'离线'})).message);",
        )
        .await?,
    );
    pause(cx, 1500).await;
    Ok(())
}

pub(super) async fn policy(
    shell: &Entity<AppShell>,
    cx: &mut AsyncWindowContext,
) -> Result<(), String> {
    select(shell, cx, Page::HybridDemo);
    for expected in [11, 3] {
        let start = Instant::now();
        loop {
            let response=platform::javascript(cx,"return JSON.stringify([...document.querySelectorAll('li')].map(e=>e.textContent));").await;
            if let Ok(ref value) = response
                && value.as_array().is_some_and(|rows| rows.len() == expected)
            {
                record("policy_rows", value.clone());
                if value
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|row| !row.as_str().unwrap_or("").starts_with("PASS"))
                {
                    return Err("WebKit protocol fixture assertion failed".into());
                }
                break;
            }
            if start.elapsed() > Duration::from_secs(12) {
                return Err(format!(
                    "protocol fixture expected {expected} rows: {response:?}"
                ));
            }
            pause(cx, 80).await;
        }
        if expected == 11 {
            platform::javascript(
                cx,
                "document.querySelector('button').click();return JSON.stringify(true);",
            )
            .await
            .ok();
        }
    }
    platform::javascript(cx, "window.closingEcho=studio.invoke('demo.echo',{message:'fixture-timeout'}).catch(e=>e.code); return JSON.stringify(true);").await?;
    select(shell, cx, Page::WebDemo);
    pause(cx, 400).await;
    record("ordinary_isolation",platform::javascript(cx,"return JSON.stringify(document.body.innerText.includes('PASS · Ordinary WebView has no IPC handler'));").await?);
    pause(cx, 4500).await;
    Ok(())
}

thread_local! {
    static LAST_ROW_END: Cell<usize> = const { Cell::new(0) };
    static LIST: RefCell<Option<(usize, UniformListScrollHandle)>> = const { RefCell::new(None) };
    static CONTROLS: RefCell<Vec<Bounds<Pixels>>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn list_content() -> Option<AnyElement> {
    LIST.with_borrow(|list| {
        let (count, handle) = list.as_ref()?;
        Some(
            uniform_list("benchmark-list", *count, |visible, _, _| {
                LAST_ROW_END.set(LAST_ROW_END.get().max(visible.end));
                visible
                    .map(|index| div().h(px(24.)).child(format!("Record {index} · 本地内容")))
                    .collect()
            })
            .size_full()
            .track_scroll(handle)
            .into_any_element(),
        )
    })
}

pub(crate) fn controls(bounds: Vec<Bounds<Pixels>>, _: &mut Window, _: &mut App) {
    CONTROLS.replace(bounds);
}

fn control(cx: &mut AsyncWindowContext, index: usize, click: bool) -> Result<(), String> {
    let p = CONTROLS
        .with_borrow(|rows| rows.get(index).map(Bounds::center))
        .ok_or("missing control bounds")?;
    cx.update(|w, cx| {
        w.dispatch_event(
            PlatformInput::MouseMove(MouseMoveEvent {
                position: p,
                ..Default::default()
            }),
            cx,
        );
        if click {
            w.dispatch_event(
                PlatformInput::MouseDown(MouseDownEvent {
                    position: p,
                    button: MouseButton::Left,
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );
            w.dispatch_event(
                PlatformInput::MouseUp(MouseUpEvent {
                    position: p,
                    button: MouseButton::Left,
                    click_count: 1,
                    ..Default::default()
                }),
                cx,
            );
        }
    })
    .map_err(|e| e.to_string())?;
    paint(cx);
    Ok(())
}

async fn settle(cx: &mut AsyncWindowContext, ms: u64) {
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(ms) {
        paint(cx);
        pause(cx, 16).await;
    }
    paint(cx);
}

fn resize(cx: &mut AsyncWindowContext, width: f64, height: f64) {
    // AppKit calls its resize delegate synchronously. Release the GPUI window
    // borrow first, just as a WindowServer-driven resize would.
    let window = cx.update(|w, _| platform::native_window(w)).unwrap();
    window.setContentSize(NSSize::new(width, height));
}

fn geometry(cx: &mut AsyncWindowContext) -> Value {
    cx.update(|w, _| {
        let window = platform::native_window(w);
        let content = window.contentView().unwrap();
        let size = content.bounds().size;
        let Some(web) = platform::visible_web(w) else {return Value::Null};
        let frame = web.frame();
        let (x, y) = (frame.origin.x, frame.origin.y);
        let (width, height) = (frame.size.width, frame.size.height);
        let hits_web = |x, y| content.hitTest(NSPoint::new(x,y)).is_some_and(|v| v.isDescendantOf(&web));
        json!({"window":[size.width,size.height],"web":[x,y,width,height],"scale":window.backingScaleFactor(),
            "center_hits_web":hits_web(x+width/2.,y+height/2.),"sidebar_hits_web":hits_web(2.,size.height/2.),
            "toolbar_hits_web":hits_web(size.width-4.,if content.isFlipped(){2.}else{size.height-2.})})
    }).unwrap()
}

fn theme(shell: &Entity<AppShell>, cx: &mut AsyncWindowContext, theme: ThemePreference) {
    cx.update(|w, cx| shell.update(cx, |s, cx| s.set_theme(theme, w, cx)))
        .unwrap();
    paint(cx);
}

pub(super) async fn startup(cx: &mut AsyncWindowContext) -> Result<(), String> {
    let start = Instant::now();
    loop {
        let focused = cx
            .update(|w, cx| {
                if !platform::native_window(w).isVisible() {
                    return false;
                }
                let previous = w.focused(cx);
                w.dispatch_keystroke(Keystroke::parse("tab").unwrap(), cx);
                w.focused(cx).is_some() && w.focused(cx) != previous
            })
            .unwrap();
        if focused {
            record("interactive", json!(true));
            return Ok(());
        }
        if start.elapsed() > Duration::from_secs(4) {
            return Err("no focus change after Tab".into());
        }
        paint(cx);
        pause(cx, 5).await;
    }
}

async fn hybrid(shell: &Entity<AppShell>, cx: &mut AsyncWindowContext) -> Result<(), String> {
    let start = Instant::now();
    select(shell, cx, Page::HybridDemo);
    ready(cx, true).await?;
    record(
        "hybrid_ready_ms",
        json!(start.elapsed().as_secs_f64() * 1000.),
    );
    record("geometry", geometry(cx));
    let values = platform::javascript(cx, include_str!("ipc.js")).await?;
    let after = values["after"].as_u64().ok_or("missing counter")?;
    record("ipc", values);
    control(cx, 1, true)?;
    theme(shell, cx, ThemePreference::Dark);
    pause(cx, 90).await;
    let host_event=platform::javascript(cx,"return JSON.stringify({value:+document.querySelector('#counter').textContent, theme:document.documentElement.dataset.theme});").await?;
    record(
        "native_event",
        json!({"expected":after+1,"observed":host_event}),
    );
    let became_web = cx
        .update(|w, _| {
            let Some(web) = platform::visible_web(w) else {
                return false;
            };
            platform::native_window(w).makeFirstResponder(Some(&web))
        })
        .unwrap();
    let text_focus=platform::javascript(cx,"const e=document.querySelector('#message'); e.focus(); return JSON.stringify(document.activeElement===e);").await?;
    control(cx, 5, true)?;
    pause(cx, 80).await;
    paint(cx);
    let dialog = cx
        .update(|w, cx| (w.has_active_dialog(cx), platform::visible_web(w).is_none()))
        .unwrap();
    let native_focus = cx
        .update(|w, _| {
            let window = platform::native_window(w);
            window
                .firstResponder()
                .is_some_and(|r| r.class().name().to_string_lossy().contains("GPUI"))
        })
        .unwrap();
    record(
        "focus",
        json!({"web_responder":became_web,"web_input":text_focus,"native_after_dialog":native_focus}),
    );
    cx.update(|w, cx| w.close_dialog(cx)).unwrap();
    settle(cx, 450).await;
    record(
        "dialog",
        json!({"active":dialog.0,"web_hidden":dialog.1,"restored":!geometry(cx).is_null()}),
    );
    let centers = CONTROLS.with_borrow(|rows| {
        rows.iter()
            .map(|b| {
                let p = b.center();
                [
                    f64::from(p.x),
                    f64::from(p.y),
                    f64::from(b.size.width),
                    f64::from(b.size.height),
                ]
            })
            .collect::<Vec<_>>()
    });
    record("controls", json!(centers));
    control(cx, 3, true)?;
    settle(cx, 180).await;
    let menu_hidden = geometry(cx).is_null();
    cx.update(|w, cx| w.dispatch_keystroke(Keystroke::parse("escape").unwrap(), cx))
        .unwrap();
    settle(cx, 250).await;
    record(
        "menu",
        json!({"web_hidden":menu_hidden,"restored":!geometry(cx).is_null()}),
    );
    control(cx, 5, false)?;
    settle(cx, 650).await;
    let tooltip = cx
        .update(|w, _| {
            w.debug_a11y_tree_json()
                .map(|tree| tree.contains("Show the last 32 entries"))
        })
        .unwrap();
    record("tooltip_ax", json!(tooltip));
    for collapsed in [true, false] {
        cx.update(|_, cx| shell.update(cx, |s, cx| s.toggle_sidebar(cx)))
            .unwrap();
        settle(cx, 300).await;
        record(
            "sidebar",
            json!({"collapsed":collapsed,"geometry":geometry(cx)}),
        );
    }
    let mut samples = Vec::new();
    for step in (0..12).chain((0..12).rev()) {
        let start = Instant::now();
        resize(cx, 960. - step as f64 * 5., 640. - step as f64 * 3.);
        paint(cx);
        samples.push(json!({"ms":start.elapsed().as_secs_f64()*1000.,"geometry":geometry(cx)}));
        pause(cx, 20).await;
    }
    record("resize", json!(samples));
    Ok(())
}

pub(super) async fn measure(
    shell: &Entity<AppShell>,
    cx: &mut AsyncWindowContext,
) -> Result<(), String> {
    resize(cx, 960., 640.);
    theme(shell, cx, ThemePreference::Light);
    pause(cx, 120).await;
    draw(cx);
    let mut native = Vec::new();
    for _ in 0..24 {
        native.push(draw(cx));
        pause(cx, 12).await;
    }
    record("native_draw_ms", json!(native));
    for count in [100, 1000, 10000] {
        LAST_ROW_END.set(0);
        let handle = UniformListScrollHandle::default();
        LIST.set(Some((count, handle.clone())));
        draw(cx);
        let mut samples = Vec::new();
        for i in 0..24 {
            handle.scroll_to_item((count - 1) * i / 23, ScrollStrategy::Top);
            samples.push(draw(cx));
        }
        record(
            "list",
            json!({"count":count,"rendered_end":LAST_ROW_END.get(),"draw_ms":samples}),
        );
    }
    LIST.set(None);
    let start = Instant::now();
    select(shell, cx, Page::WebDemo);
    ready(cx, false).await?;
    record("web_ready_ms", json!(start.elapsed().as_secs_f64() * 1000.));
    record(
        "web",
        platform::javascript(cx, include_str!("web.js")).await?,
    );
    hybrid(shell, cx).await?;
    select(shell, cx, Page::NativeDemo);
    record("left_page_web_hidden", json!(geometry(cx).is_null()));
    Ok(())
}

async fn reload(shell: &Entity<AppShell>, cx: &mut AsyncWindowContext) -> Result<(), String> {
    cx.update(|w, cx| {
        shell
            .read(cx)
            .hybrid
            .clone()
            .unwrap()
            .update(cx, |page, cx| page.open(w, cx))
    })
    .unwrap();
    paint(cx);
    ready(cx, true).await
}

pub(super) async fn lifecycle(
    shell: &Entity<AppShell>,
    cx: &mut AsyncWindowContext,
) -> Result<(), String> {
    resize(cx, 960., 640.);
    for i in 0..100 {
        if i % 2 == 0 {
            select(shell, cx, Page::HybridDemo);
            ready(cx, true).await?;
        } else {
            select(shell, cx, Page::NativeDemo);
            if !geometry(cx).is_null() {
                return Err("departed web still visible".into());
            }
        }
        record("switch", json!(i + 1));
    }
    select(shell, cx, Page::HybridDemo);
    ready(cx, true).await?;
    for i in 0..50 {
        let start = Instant::now();
        reload(shell, cx).await?;
        record(
            "reload",
            json!({"n":i+1,"ms":start.elapsed().as_secs_f64()*1000.}),
        );
    }
    let native = cx.update(|w, _| platform::native_window(w)).unwrap();
    native.miniaturize(None);
    pause(cx, 800).await;
    let minimized = cx
        .update(|w, _| platform::native_window(w).isMiniaturized())
        .unwrap();
    native.deminiaturize(None);
    pause(cx, 800).await;
    paint(cx);
    let restored = cx
        .update(|w, _| !platform::native_window(w).isMiniaturized())
        .unwrap();
    ready(cx, true).await?;
    record(
        "minimize",
        json!({"minimized":minimized,"restored":restored}),
    );
    Ok(())
}

pub(super) async fn resources(
    shell: &Entity<AppShell>,
    cx: &mut AsyncWindowContext,
) -> Result<(), String> {
    resize(cx, 960., 640.);
    select(shell, cx, Page::HybridDemo);
    ready(cx, true).await?;
    for cycle in 0..5 {
        record("phase", json!({"cycle":cycle,"name":"idle"}));
        pause(cx, 5000).await;
        record("phase", json!({"cycle":cycle,"name":"active"}));
        for step in 0..50 {
            resize(
                cx,
                960. - (step % 12) as f64 * 5.,
                640. - (step % 12) as f64 * 3.,
            );
            paint(cx);
            platform::javascript(
                cx,
                "return JSON.stringify((await studio.invoke('demo.increment')).value);",
            )
            .await?;
            pause(cx, 75).await;
        }
    }
    select(shell, cx, Page::NativeDemo);
    record("phase", json!({"name":"recovery"}));
    pause(cx, 5000).await;
    Ok(())
}
