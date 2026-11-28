#[cxx_qt::bridge]
pub mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!(<QtGui/QTextDocument>);
        type QTextDocument;

        #[rust_name = "to_raw_text"]
        fn toRawText(self: &QTextDocument) -> QString;

        include!(<QtQuick/QQuickTextDocument>);
        type QQuickTextDocument;

        #[rust_name = "text_document"]
        fn textDocument(self: &QQuickTextDocument) -> *mut QTextDocument;
    }
}

pub use ffi::{QQuickTextDocument, QTextDocument};

pub unsafe fn document_text(document: *mut QQuickTextDocument) -> Option<String> {
    let quick = unsafe { document.as_ref()? };
    let text_doc = unsafe { quick.text_document().as_ref()? };
    let raw = String::from(&text_doc.to_raw_text());
    Some(raw.replace('\u{2029}', "\n"))
}
