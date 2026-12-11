use std::{cell::RefCell, collections::VecDeque, rc::Rc};

/// One bounded, main-thread log shared by the transport and the native panel.
#[derive(Clone, Default)]
pub struct DiagnosticLog(Rc<RefCell<VecDeque<String>>>);

impl DiagnosticLog {
    pub fn record(&self, line: String) {
        let mut rows = self.0.borrow_mut();
        if rows.len() == 32 {
            rows.pop_front();
        }
        eprintln!("hybrid: {line}");
        rows.push_back(line);
    }

    pub fn latest(&self) -> String {
        self.0.borrow().back().cloned().unwrap_or_default()
    }

    pub fn recent(&self) -> Vec<String> {
        self.0.borrow().iter().rev().cloned().collect()
    }
}
