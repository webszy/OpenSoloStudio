use std::cell::{Cell, OnceCell, RefCell};
use std::collections::HashSet;
use std::ptr;
use std::rc::Rc;
use std::time::Instant;

use block2::{DynBlock, RcBlock};
use objc2::rc::{Retained, Weak};
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send};
use objc2_foundation::{
    NSArray, NSDictionary, NSError, NSObject, NSObjectProtocol, NSString, NSURL,
    NSUTF8StringEncoding, NSUUID, ns_string,
};
use objc2_web_kit::{
    WKContentWorld, WKNavigation, WKScriptMessage, WKScriptMessageHandlerWithReply,
    WKUserContentController, WKWebView,
};

use super::LoadState;
use crate::ipc::{Code, DiagnosticLog, Event, MAX_BYTES, MAX_PENDING, Outcome, Request, Response};

pub(crate) const HYBRID_ENTRY: &str = "web/hybrid-demo/index.html";
type ReplyBlock = dyn Fn(*mut AnyObject, *mut NSString);
type ScriptCompletion = dyn Fn(*mut AnyObject, *mut NSError);

struct Session {
    token: Retained<NSString>,
    active: Cell<bool>,
    ready: Cell<bool>,
    pending: RefCell<HashSet<String>>,
}

impl Session {
    fn admit(&self, id: &str) -> Result<(), Code> {
        let mut pending = self.pending.borrow_mut();
        if pending.len() >= MAX_PENDING {
            return Err(Code::Busy);
        }
        if !pending.insert(id.to_owned()) {
            return Err(Code::InvalidRequest);
        }
        Ok(())
    }
}

pub(crate) struct HybridChannel {
    pub request: Box<dyn Fn(Pending)>,
    pub log: DiagnosticLog,
}

pub(crate) struct Pending {
    session: Rc<Session>,
    reply: Option<RcBlock<ReplyBlock>>,
    pub request: Request,
    pub received: Instant,
}

impl Pending {
    pub fn active(&self) -> bool {
        self.session.active.get()
    }

    pub fn respond(mut self, response: &Response) {
        if let Some(block) = self.reply.take() {
            reply(&block, response);
        }
    }
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.session.pending.borrow_mut().remove(&self.request.id);
        if let Some(block) = self.reply.take() {
            reply(
                &block,
                &Response::error(Some(&self.request.id), Code::PermissionDenied),
            );
        }
    }
}

fn reply(block: &DynBlock<ReplyBlock>, response: &Response) {
    // These envelopes contain only strings, scalar values and serde_json::Value.
    let json = serde_json::to_string(response).expect("JSON response");
    let value = NSString::from_str(&json);
    block.call((Retained::as_ptr(&value).cast_mut().cast(), ptr::null_mut()));
}

pub(super) struct Binding {
    view: OnceCell<Weak<WKWebView>>,
    entry: Retained<NSURL>,
    navigation: RefCell<Option<Retained<WKNavigation>>>,
    session: RefCell<Option<Rc<Session>>>,
    channel: HybridChannel,
    on_load: Rc<dyn Fn(LoadState)>,
}

define_class!(
    #[unsafe(super = NSObject)]
    #[thread_kind = MainThreadOnly]
    #[name = "OpenSoloStudioHybridChannel"]
    #[ivars = Binding]
    pub(super) struct Bridge;

    unsafe impl NSObjectProtocol for Bridge {}
    unsafe impl WKScriptMessageHandlerWithReply for Bridge {
        #[unsafe(method(userContentController:didReceiveScriptMessage:replyHandler:))]
        fn receive(
            &self,
            _: &WKUserContentController,
            message: &WKScriptMessage,
            block: &DynBlock<ReplyBlock>,
        ) {
            let received = Instant::now();
            if let Err(error) = self.accept(message, block, received) {
                if let Outcome::Failure { error: fault } = &error.outcome {
                    self.ivars().channel.log.record(format!(
                        "Web → Rust → Web · admission · {} · {} · {} µs",
                        error.id.as_deref().unwrap_or("—"),
                        fault.code.as_str(),
                        received.elapsed().as_micros()
                    ));
                }
                reply(block, &error);
            }
        }
    }
);

impl Bridge {
    pub fn new(
        mtm: MainThreadMarker,
        entry: Retained<NSURL>,
        channel: HybridChannel,
        on_load: Rc<dyn Fn(LoadState)>,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Binding {
            view: OnceCell::new(),
            entry,
            navigation: RefCell::new(None),
            session: RefCell::new(None),
            channel,
            on_load,
        });
        unsafe { msg_send![super(this), init] }
    }

    pub fn bind(&self, view: &WKWebView) {
        self.ivars()
            .view
            .set(Weak::new(view))
            .expect("one view per bridge");
    }

    pub fn revoke(&self) {
        if let Some(session) = self.ivars().session.take() {
            session.active.set(false);
            session.pending.borrow_mut().clear();
        }
        self.ivars().navigation.take();
    }

    pub fn started(&self, navigation: Option<&WKNavigation>) {
        self.revoke();
        self.ivars()
            .navigation
            .replace(navigation.map(Message::retain));
    }

    pub fn is_current(&self, navigation: Option<&WKNavigation>) -> bool {
        self.ivars()
            .navigation
            .borrow()
            .as_deref()
            .zip(navigation)
            .is_some_and(|(a, b)| ptr::eq(a, b))
    }

    pub fn finished(&self, view: &WKWebView, navigation: Option<&WKNavigation>) {
        if !self.is_current(navigation)
            || unsafe { view.URL() }.as_deref() != Some(&*self.ivars().entry)
        {
            return;
        }
        let session = Rc::new(Session {
            token: NSUUID::UUID().UUIDString(),
            active: Cell::new(true),
            ready: Cell::new(false),
            pending: RefCell::new(HashSet::new()),
        });
        self.ivars().session.replace(Some(session.clone()));
        let document = Rc::downgrade(&session);
        let notify = self.ivars().on_load.clone();
        let completed = RcBlock::new(move |_: *mut AnyObject, error: *mut NSError| {
            if !error.is_null()
                && let Some(document) = document.upgrade()
                && document.active.replace(false)
            {
                document.ready.set(false);
                notify(LoadState::Failed(
                    "IPC handshake failed. Reload the WebView to retry.".into(),
                ));
            }
        });
        self.call(
            view,
            ns_string!("return window.studioTransport.connect(session)"),
            &session.token,
            "",
            Some(&completed),
        );
    }

    fn authorized(&self, message: &WKScriptMessage) -> bool {
        let Some(view) = self.ivars().view.get().and_then(Weak::load) else {
            return false;
        };
        let entry = Some(&*self.ivars().entry);
        // All these values come from WebKit, independently of the message body.
        unsafe {
            let frame = message.frameInfo();
            let origin = frame.securityOrigin();
            message
                .webView()
                .is_some_and(|sender| ptr::eq(&*sender, &*view))
                && frame
                    .webView()
                    .is_some_and(|owner| ptr::eq(&*owner, &*view))
                && frame.isMainFrame()
                && *message.world() == *WKContentWorld::pageWorld(self.mtm())
                && view.URL().as_deref() == entry
                && frame.request().URL().as_deref() == entry
                && *origin.protocol() == *ns_string!("opensolo")
                && *origin.host() == *ns_string!("local")
                && origin.port() == 0
        }
    }

    fn accept(
        &self,
        message: &WKScriptMessage,
        block: &DynBlock<ReplyBlock>,
        received: Instant,
    ) -> Result<(), Response> {
        let denied = || Response::error(None, Code::PermissionDenied);
        let invalid = || Response::error(None, Code::InvalidRequest);
        if !self.authorized(message) {
            return Err(denied());
        }
        let session = self
            .ivars()
            .session
            .borrow()
            .clone()
            .filter(|s| s.active.get())
            .ok_or_else(denied)?;
        let body = unsafe { message.body() };
        let pair = body
            .downcast_ref::<NSArray>()
            .filter(|a| a.count() == 2)
            .ok_or_else(invalid)?;
        let token = pair.objectAtIndex(0);
        if token.downcast_ref::<NSString>() != Some(&*session.token) {
            return Err(denied());
        }
        let data = pair.objectAtIndex(1);
        let text = data
            .downcast_ref::<NSString>()
            .filter(|s| s.length() <= MAX_BYTES)
            .ok_or_else(invalid)?;
        if text == ns_string!("ready") {
            if !session.ready.replace(true) {
                (self.ivars().on_load)(LoadState::Connected);
            }
            block.call((ptr::null_mut(), ptr::null_mut()));
            return Ok(());
        }
        if !session.ready.get() {
            return Err(denied());
        }
        let utf8 = text
            .dataUsingEncoding(NSUTF8StringEncoding)
            .filter(|data| data.length() <= MAX_BYTES)
            .ok_or_else(invalid)?
            .to_vec();
        let request = Request::parse(std::str::from_utf8(&utf8).map_err(|_| invalid())?)?;
        session
            .admit(&request.id)
            .map_err(|code| Response::error(Some(&request.id), code))?;
        (self.ivars().channel.request)(Pending {
            session,
            request,
            received,
            reply: Some(block.copy()),
        });
        Ok(())
    }

    pub fn send(&self, view: &WKWebView, event: &Event) -> bool {
        let session = self.ivars().session.borrow();
        let Some(session) = session.as_ref().filter(|s| s.ready.get()) else {
            return false;
        };
        let json = serde_json::to_string(event).expect("JSON event");
        self.call(
            view,
            ns_string!("window.studioTransport.receive(session, packet)"),
            &session.token,
            &json,
            None,
        );
        true
    }

    fn call(
        &self,
        view: &WKWebView,
        function: &NSString,
        session: &NSString,
        json: &str,
        completion: Option<&DynBlock<ScriptCompletion>>,
    ) {
        let packet = NSString::from_str(json);
        let args: Retained<NSDictionary<NSString, AnyObject>> = NSDictionary::from_slices(
            &[ns_string!("session"), ns_string!("packet")],
            &[session, &packet],
        );
        // Only fixed application functions are passed as code. WebKit binds all data as arguments.
        unsafe {
            view.callAsyncJavaScript_arguments_inFrame_inContentWorld_completionHandler(
                function,
                Some(&args),
                None,
                &WKContentWorld::pageWorld(self.mtm()),
                completion,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admission_bounds_pending_calls_and_rejects_duplicate_ids() {
        let session = Session {
            token: NSString::from_str("test"),
            ready: Cell::new(true),
            active: Cell::new(true),
            pending: RefCell::new(HashSet::new()),
        };
        session.admit("0").unwrap();
        assert_eq!(session.admit("0"), Err(Code::InvalidRequest));
        for index in 1..MAX_PENDING {
            session.admit(&index.to_string()).unwrap();
        }
        assert_eq!(session.admit("overflow"), Err(Code::Busy));
        session.pending.borrow_mut().remove("0");
        assert_eq!(session.admit("next"), Ok(()));
    }
}
