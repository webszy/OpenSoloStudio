//! Current page. This is the whole navigation model for Phase 00.2.

/// Pages the shell can show. These are development checks, not product modules.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    NativeDemo,
    WebDemo,
    HybridDemo,
    Settings,
}

impl Page {
    pub const ALL: [Self; 4] = [
        Self::NativeDemo,
        Self::WebDemo,
        Self::HybridDemo,
        Self::Settings,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Self::NativeDemo => "native-demo",
            Self::WebDemo => "web-demo",
            Self::HybridDemo => "hybrid-demo",
            Self::Settings => "settings",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::NativeDemo => "Native Demo",
            Self::WebDemo => "Web Demo",
            Self::HybridDemo => "Hybrid Demo",
            Self::Settings => "Settings",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pages_have_distinct_ids_and_titles() {
        let mut ids = Page::ALL.map(Page::id).to_vec();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), Page::ALL.len());

        for page in Page::ALL {
            assert!(!page.id().is_empty());
            assert!(!page.title().is_empty());
        }
    }
}
