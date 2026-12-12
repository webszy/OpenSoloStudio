use std::sync::mpsc;
use std::time::{Duration, Instant};

use gpui_kit::{AsyncWindowContext, Window};
use objc2::MainThreadOnly;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::{NSView, NSWindow};
use objc2_foundation::{NSError, NSString};
use objc2_web_kit::{WKContentWorld, WKWebView};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use serde_json::Value;

pub(super) fn native_window(window: &Window) -> Retained<NSWindow> {
    let handle = HasWindowHandle::window_handle(window).expect("live AppKit window");
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        panic!("benchmark requires macOS");
    };
    // The GPUI window owns the borrowed platform view throughout this update.
    unsafe { handle.ns_view.cast::<NSView>().as_ref() }
        .window()
        .unwrap()
}

pub(super) fn visible_web(window: &Window) -> Option<Retained<WKWebView>> {
    let views = native_window(window).contentView()?.subviews();
    (0..views.count()).find_map(|index| {
        let web = views.objectAtIndex(index).downcast::<WKWebView>().ok()?;
        (!web.isHidden()).then_some(web)
    })
}

pub(super) fn child_views(window: &Window) -> Vec<String> {
    let views = native_window(window).contentView().unwrap().subviews();
    (0..views.count())
        .map(|i| {
            let view = views.objectAtIndex(i);
            format!(
                "{} hidden={} frame={:?}",
                view.class().name().to_string_lossy(),
                view.isHidden(),
                view.frame()
            )
        })
        .collect()
}

pub(super) async fn javascript(cx: &mut AsyncWindowContext, body: &str) -> Result<Value, String> {
    let (tx, rx) = mpsc::channel();
    cx.update(|window, _| {
        let web = visible_web(window).ok_or("no visible web view")?;
        let callback = block2::RcBlock::new(move |result: *mut AnyObject, error: *mut NSError| {
            // WebKit owns both optional objects for the duration of the callback.
            let value = if let Some(error) = unsafe { error.as_ref() } {
                Err(error.localizedDescription().to_string())
            } else {
                unsafe { result.as_ref() }
                    .and_then(|object| object.downcast_ref::<NSString>())
                    .ok_or_else(|| "missing JSON string".to_string())
                    .and_then(|text| {
                        serde_json::from_str(&text.to_string()).map_err(|e| e.to_string())
                    })
            };
            let _ = tx.send(value);
        });
        unsafe {
            web.callAsyncJavaScript_arguments_inFrame_inContentWorld_completionHandler(
                &NSString::from_str(body),
                None,
                None,
                &WKContentWorld::pageWorld(web.mtm()),
                Some(&callback),
            );
        }
        Ok::<_, String>(())
    })
    .map_err(|e| e.to_string())??;
    let start = Instant::now();
    loop {
        match rx.try_recv() {
            Ok(result) => return result,
            Err(mpsc::TryRecvError::Disconnected) => return Err("WebKit dropped callback".into()),
            _ if start.elapsed() > Duration::from_secs(12) => return Err("script timeout".into()),
            _ => super::pause(cx, 2).await,
        }
    }
}
