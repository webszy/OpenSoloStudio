macro_rules! web_asset {
    ($path:literal, $mime:literal) => {
        crate::platform::Resource {
            path: concat!("web/", $path),
            mime: $mime,
            embedded: include_bytes!(concat!("../../resources/web/", $path)),
        }
    };
}

mod hybrid_demo;
mod native_demo;
mod settings;
mod web_demo;

pub use hybrid_demo::HybridDemo;
pub use native_demo::NativeDemo;
pub use settings::settings;
pub use web_demo::WebDemo;
