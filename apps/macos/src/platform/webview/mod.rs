mod delegate;
mod resources;

use gpui_kit::{Bounds, Pixels, Window};
use objc2::rc::{Retained, Weak};
use objc2::runtime::ProtocolObject;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSAppearance, NSAppearanceCustomization, NSAppearanceNameAqua, NSAppearanceNameDarkAqua, NSView,
};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString, NSURL, NSURLRequest, ns_string};
use objc2_web_kit::{WKWebView, WKWebViewConfiguration, WKWebsiteDataStore};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

use delegate::{PageDelegate, PagePolicy};
pub(crate) use resources::Resource;

pub(crate) enum LoadState {
    Loading,
    Ready,
    Failed(String),
}

pub(crate) struct WebViewHost {
    view: Retained<WKWebView>,
    parent: Weak<NSView>,
    entry: Retained<NSURL>,
    // WKNavigationDelegate is weak. The delegate never owns the view or its GPUI entity.
    _delegate: Retained<PageDelegate>,
    dark: Option<bool>,
}

impl WebViewHost {
    pub fn new(
        window: &Window,
        entry_path: &str,
        resources: &[Resource],
        on_load: impl Fn(LoadState) + 'static,
    ) -> Result<Self, String> {
        let mtm = MainThreadMarker::new().ok_or("WebKit requires the main thread")?;
        let handle = HasWindowHandle::window_handle(window).map_err(|e| e.to_string())?;
        let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
            return Err("WebKit requires an AppKit window".into());
        };
        // GPUI lends its live GPUIView (an NSView) for the lifetime of this handle.
        let parent = unsafe { handle.ns_view.cast::<NSView>().as_ref() };
        let content = parent
            .window()
            .and_then(|window| window.contentView())
            .ok_or("Missing native window content view")?;
        let assets = resources::load(resources)?;
        let entry_url = format!("{}{entry_path}", resources::ORIGIN);
        if !assets.iter().any(|asset| asset.url == entry_url) {
            return Err(format!("Missing web entry point: {entry_path}"));
        }
        let entry =
            NSURL::URLWithString(&NSString::from_str(&entry_url)).ok_or("Invalid web entry URL")?;
        let delegate = PageDelegate::new(
            mtm,
            PagePolicy {
                entry: entry.clone(),
                assets,
                on_load: Box::new(on_load),
            },
        );
        // Configure storage and register the scheme exactly once, before creating the view.
        let view = unsafe {
            let config = WKWebViewConfiguration::new(mtm);
            config.setWebsiteDataStore(&WKWebsiteDataStore::nonPersistentDataStore(mtm));
            config.setURLSchemeHandler_forURLScheme(
                Some(ProtocolObject::from_ref(&*delegate)),
                ns_string!("opensolo"),
            );
            let view = WKWebView::initWithFrame_configuration(
                WKWebView::alloc(mtm),
                parent.bounds(),
                &config,
            );
            view.setNavigationDelegate(Some(ProtocolObject::from_ref(&*delegate)));
            view
        };
        view.setHidden(true);
        // Attach to the window's content view alongside the GPUI drawing surface.
        content.addSubview(&view);
        eprintln!("webview: created");
        Ok(Self {
            view,
            parent: Weak::new(parent),
            entry,
            _delegate: delegate,
            dark: None,
        })
    }

    pub fn reload(&self) -> Result<(), String> {
        // Always start at the trusted entry, including after a provisional load failure.
        let request = NSURLRequest::requestWithURL(&self.entry);
        unsafe { self.view.loadRequest(&request) }
            .map(|_| ())
            .ok_or_else(|| "WebKit could not start the local page request".into())
    }

    pub fn layout(&mut self, bounds: Bounds<Pixels>, dark: bool) {
        let Some(parent) = self.parent.load() else {
            return;
        };
        let Some(content) = parent.window().and_then(|window| window.contentView()) else {
            return;
        };
        let parent_bounds = parent.bounds();
        let width = f64::from(bounds.size.width);
        let height = f64::from(bounds.size.height);
        if width <= 0. || height <= 0. {
            self.hide();
            return;
        }
        let top = f64::from(bounds.origin.y);
        let y = if parent.isFlipped() {
            top
        } else {
            parent_bounds.size.height - top - height
        };
        let frame = NSRect::new(
            NSPoint::new(
                parent_bounds.origin.x + f64::from(bounds.origin.x),
                parent_bounds.origin.y + y,
            ),
            NSSize::new(width, height),
        );
        let frame = parent.convertRect_toView(frame, Some(&content));
        if self.view.frame() != frame {
            self.view.setFrame(frame);
        }
        if self.dark != Some(dark) {
            let name = unsafe {
                if dark {
                    NSAppearanceNameDarkAqua
                } else {
                    NSAppearanceNameAqua
                }
            };
            self.view
                .setAppearance(NSAppearance::appearanceNamed(name).as_deref());
            self.dark = Some(dark);
        }
        if self.view.isHidden() {
            self.view.setHidden(false);
        }
    }

    pub fn hide(&self) {
        if !self.view.isHidden() {
            if let Some(parent) = self.parent.load()
                && let Some(window) = parent.window()
            {
                window.makeFirstResponder(Some(&parent));
            }
            self.view.setHidden(true);
        }
    }
}

impl Drop for WebViewHost {
    fn drop(&mut self) {
        unsafe {
            self.view.setNavigationDelegate(None);
            self.view.stopLoading();
        }
        self.view.removeFromSuperview();
        eprintln!("webview: released");
    }
}
