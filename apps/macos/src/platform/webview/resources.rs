use std::{fs, path::Path};

use objc2::rc::Retained;
use objc2_foundation::NSData;

pub(super) const ORIGIN: &str = "opensolo://local/";

pub(crate) struct Resource {
    pub path: &'static str,
    pub mime: &'static str,
    pub embedded: &'static [u8],
}

impl Resource {
    fn data(&self, root: Option<&Path>) -> Result<Retained<NSData>, String> {
        let Some(root) = root else {
            return Ok(NSData::with_bytes(self.embedded));
        };
        let path = root.join(self.path);
        let fail = |e| format!("Cannot load {}: {e}", self.path);
        if path.canonicalize().map_err(fail)? != path {
            return Err(format!("Unexpected resource symlink: {}", self.path));
        }
        Ok(NSData::with_bytes(&fs::read(path).map_err(fail)?))
    }
}

pub(super) struct Asset {
    pub url: String,
    pub mime: &'static str,
    pub data: Retained<NSData>,
}

/// A packaged executable reads the signed Resources directory. A standalone
/// Cargo executable carries the same files, even when copied away from target/.
pub(super) fn load(resources: &[Resource]) -> Result<Vec<Asset>, String> {
    let exe = std::env::current_exe()
        .and_then(fs::canonicalize)
        .map_err(|e| format!("Cannot locate the application: {e}"))?;
    let bundle_resources = exe
        .parent()
        .filter(|p| p.ends_with("Contents/MacOS"))
        .and_then(Path::parent)
        .map(|p| p.join("Resources"));

    resources
        .iter()
        .map(|resource| {
            Ok(Asset {
                url: format!("{ORIGIN}{}", resource.path),
                mime: resource.mime,
                data: resource.data(bundle_resources.as_deref())?,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCRIPT: Resource = Resource {
        path: "web/demo/main.js",
        mime: "text/javascript",
        embedded: b"standalone fixture",
    };

    #[test]
    fn standalone_and_bundle_load_their_own_bytes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("resources")
            .canonicalize()
            .unwrap();
        assert_eq!(SCRIPT.data(None).unwrap().to_vec(), SCRIPT.embedded);
        assert_eq!(
            SCRIPT.data(Some(&root)).unwrap().to_vec(),
            include_bytes!("../../../resources/web/demo/main.js")
        );
    }

    #[test]
    fn a_missing_bundle_asset_reports_its_name() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        assert!(SCRIPT.data(Some(&root)).unwrap_err().contains(SCRIPT.path));
    }
}
