use block2::DynBlock;
use objc2::rc::Retained;
use objc2::runtime::ProtocolObject;
use objc2::{
    AnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send,
};
use objc2_foundation::{
    NSDictionary, NSError, NSHTTPURLResponse, NSObject, NSObjectProtocol, NSString, NSURL,
    NSURLErrorCancelled, NSURLErrorDomain, ns_string,
};
use objc2_web_kit::{
    WKNavigation, WKNavigationAction, WKNavigationActionPolicy, WKNavigationDelegate,
    WKURLSchemeHandler, WKURLSchemeTask, WKWebView,
};
use std::{cell::RefCell, ptr, rc::Rc};

use super::{LoadState, bridge::Bridge, resources::Asset};

const CSP: &str = "default-src 'none'; script-src opensolo:; style-src opensolo:; img-src opensolo:; connect-src 'none'; frame-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'";

pub(super) struct PagePolicy {
    entry: Retained<NSURL>,
    assets: Vec<Asset>,
    on_load: Rc<dyn Fn(LoadState)>,
    bridge: Option<Retained<Bridge>>,
    navigation: RefCell<Option<Retained<WKNavigation>>>,
}

define_class!(
    // All WebKit callbacks and the objects they own are confined to the main thread.
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[name = "OpenSoloStudioPageDelegate"]
    #[ivars = PagePolicy]
    pub(super) struct PageDelegate;

    unsafe impl NSObjectProtocol for PageDelegate {}

    unsafe impl WKURLSchemeHandler for PageDelegate {
        #[unsafe(method(webView:startURLSchemeTask:))]
        fn start(&self, _: &WKWebView, task: &ProtocolObject<dyn WKURLSchemeTask>) {
            // Respond synchronously on WebKit's callback thread. No task or
            // borrowed request survives this method or can complete after stop.
            unsafe {
                let request = task.request();
                let url = request.URL();
                let location = url
                    .as_ref()
                    .and_then(|url| url.absoluteString())
                    .map(|s| s.to_string());
                let asset = self
                    .ivars()
                    .assets
                    .iter()
                    .find(|asset| Some(asset.url.as_str()) == location.as_deref());
                if let (Some(url), Some(asset)) = (url, asset)
                    && request.HTTPMethod().as_deref() == Some(ns_string!("GET"))
                {
                    let mime = NSString::from_str(asset.mime);
                    let csp = NSString::from_str(CSP);
                    let headers = NSDictionary::from_slices(
                        &[
                            ns_string!("Content-Type"),
                            ns_string!("Content-Security-Policy"),
                            ns_string!("X-Content-Type-Options"),
                        ],
                        &[&*mime, &*csp, ns_string!("nosniff")],
                    );
                    if let Some(response) =
                        NSHTTPURLResponse::initWithURL_statusCode_HTTPVersion_headerFields(
                            NSHTTPURLResponse::alloc(),
                            &url,
                            200,
                            None,
                            Some(&headers),
                        )
                    {
                        task.didReceiveResponse(&response);
                        task.didReceiveData(&asset.data);
                        task.didFinish();
                        return;
                    }
                }
                task.didFailWithError(&NSError::errorWithDomain_code_userInfo(
                    ns_string!("OpenSoloStudio.LocalResource"),
                    1,
                    None,
                ));
            }
        }

        #[unsafe(method(webView:stopURLSchemeTask:))]
        fn stop(&self, _: &WKWebView, _: &ProtocolObject<dyn WKURLSchemeTask>) {}
    }

    unsafe impl WKNavigationDelegate for PageDelegate {
        #[unsafe(method(webView:decidePolicyForNavigationAction:decisionHandler:))]
        fn decide(
            &self,
            view: &WKWebView,
            action: &WKNavigationAction,
            handler: &DynBlock<dyn Fn(WKNavigationActionPolicy)>,
        ) {
            // nil targetFrame is a new window. Only the exact main document can navigate.
            let allow = unsafe {
                let download = objc2::available!(macos = 11.3) && action.shouldPerformDownload();
                action.targetFrame().is_some_and(|f| f.isMainFrame())
                    && action.request().URL().as_deref() == Some(&*self.ivars().entry)
                    && !download
            };
            if allow {
                self.invalidate(Some(view));
            }
            handler.call((if allow {
                WKNavigationActionPolicy::Allow
            } else {
                WKNavigationActionPolicy::Cancel
            },));
            if !allow {
                eprintln!("webview: navigation denied");
            }
        }

        #[unsafe(method(webView:didStartProvisionalNavigation:))]
        fn started(&self, view: &WKWebView, navigation: Option<&WKNavigation>) {
            self.invalidate(Some(view));
            let Some(navigation) = navigation else {
                (self.ivars().on_load)(LoadState::Failed(
                    "Missing navigation identity. Reload to retry.".into(),
                ));
                return;
            };
            self.ivars().navigation.replace(Some(navigation.retain()));
            (self.ivars().on_load)(LoadState::Loading);
        }

        #[unsafe(method(webView:didFinishNavigation:))]
        fn finished(&self, view: &WKWebView, navigation: Option<&WKNavigation>) {
            if !self.take_current(navigation) {
                return;
            }
            if unsafe { view.URL() }.as_deref() != Some(&*self.ivars().entry) {
                (self.ivars().on_load)(LoadState::Failed(
                    "Unexpected web document. Reload to retry.".into(),
                ));
                return;
            }
            (self.ivars().on_load)(LoadState::Ready);
            if let Some(bridge) = &self.ivars().bridge {
                bridge.connect(view);
            }
        }

        #[unsafe(method(webView:didFailProvisionalNavigation:withError:))]
        fn provisional_failure(
            &self,
            view: &WKWebView,
            navigation: Option<&WKNavigation>,
            error: &NSError,
        ) {
            self.failed(view, navigation, error);
        }

        #[unsafe(method(webView:didFailNavigation:withError:))]
        fn navigation_failure(
            &self,
            view: &WKWebView,
            navigation: Option<&WKNavigation>,
            error: &NSError,
        ) {
            self.failed(view, navigation, error);
        }

        #[unsafe(method(webViewWebContentProcessDidTerminate:))]
        fn terminated(&self, _: &WKWebView) {
            self.invalidate(None);
            (self.ivars().on_load)(LoadState::Failed("Web content process exited".into()));
        }
    }
);

impl PageDelegate {
    pub(super) fn new(
        mtm: MainThreadMarker,
        entry: Retained<NSURL>,
        assets: Vec<Asset>,
        on_load: Rc<dyn Fn(LoadState)>,
        bridge: Option<Retained<Bridge>>,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(PagePolicy {
            entry,
            assets,
            on_load,
            bridge,
            navigation: RefCell::default(),
        });
        unsafe { msg_send![super(this), init] }
    }

    pub(super) fn invalidate(&self, surviving_view: Option<&WKWebView>) {
        self.ivars().navigation.take();
        if let Some(bridge) = &self.ivars().bridge {
            bridge.revoke(surviving_view);
        }
    }

    fn take_current(&self, navigation: Option<&WKNavigation>) -> bool {
        self.ivars()
            .navigation
            .borrow_mut()
            .take_if(|current| navigation.is_some_and(|nav| ptr::eq(&**current, nav)))
            .is_some()
    }

    fn failed(&self, view: &WKWebView, navigation: Option<&WKNavigation>, error: &NSError) {
        if !self.take_current(navigation) {
            return;
        }
        let reason = if error.code() == NSURLErrorCancelled
            && *error.domain() == *unsafe { NSURLErrorDomain }
        {
            // WebKit can cancel the predecessor before delivering didStart for
            // its replacement. It is still loading in that callback.
            if unsafe { view.isLoading() } {
                return;
            }
            "Navigation cancelled. Reload to retry.".into()
        } else {
            error.localizedDescription().to_string()
        };
        (self.ivars().on_load)(LoadState::Failed(reason));
    }
}
