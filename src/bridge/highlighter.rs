use std::pin::Pin;

use cxx_qt::CxxQtType;
use cxx_qt_lib::{QColor, QString};

use crate::core::syntax::{self, LineHighlighter};

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qcolor.h");
        type QColor = cxx_qt_lib::QColor;

        include!(<QtCore/QObject>);
        type QObject;

        include!(<QtGui/QSyntaxHighlighter>);
        type QSyntaxHighlighter;

        include!(<QtGui/QTextDocument>);
        type QTextDocument = crate::bridge::qt::QTextDocument;

        include!(<QtQuick/QQuickTextDocument>);
        type QQuickTextDocument = crate::bridge::qt::QQuickTextDocument;
    }

    #[auto_cxx_name]
    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[base = QSyntaxHighlighter]
        type SyntaxHighlighter = super::SyntaxHighlighterRust;

        #[qinvokable]
        unsafe fn attach(self: Pin<&mut SyntaxHighlighter>, document: *mut QQuickTextDocument);

        #[qinvokable]
        fn set_language(self: Pin<&mut SyntaxHighlighter>, name: &QString);

        #[cxx_override]
        fn highlight_block(self: Pin<&mut SyntaxHighlighter>, text: &QString);

        #[inherit]
        fn set_format(self: Pin<&mut SyntaxHighlighter>, start: i32, count: i32, color: &QColor);

        #[inherit]
        fn previous_block_state(self: &SyntaxHighlighter) -> i32;

        #[inherit]
        fn set_current_block_state(self: Pin<&mut SyntaxHighlighter>, state: i32);

        #[inherit]
        unsafe fn set_document(self: Pin<&mut SyntaxHighlighter>, document: *mut QTextDocument);

        #[inherit]
        fn rehighlight(self: Pin<&mut SyntaxHighlighter>);
    }

    impl cxx_qt::Constructor<(), BaseArguments = (*mut QObject,)> for SyntaxHighlighter {}
}

pub struct SyntaxHighlighterRust {
    engine: LineHighlighter,
}

impl Default for SyntaxHighlighterRust {
    fn default() -> Self {
        SyntaxHighlighterRust { engine: LineHighlighter::new(syntax::by_name(syntax::PLAIN_TEXT)) }
    }
}

impl cxx_qt::Constructor<()> for qobject::SyntaxHighlighter {
    type NewArguments = ();
    type BaseArguments = (*mut qobject::QObject,);
    type InitializeArguments = ();

    fn route_arguments(_: ()) -> ((), (*mut qobject::QObject,), ()) {
        ((), (std::ptr::null_mut(),), ())
    }

    fn new(_: ()) -> SyntaxHighlighterRust {
        SyntaxHighlighterRust::default()
    }
}

impl qobject::SyntaxHighlighter {
    unsafe fn attach(self: Pin<&mut Self>, document: *mut qobject::QQuickTextDocument) {
        let Some(quick) = (unsafe { document.as_ref() }) else { return };
        let text_doc = quick.text_document();
        unsafe { self.set_document(text_doc) };
    }

    fn set_language(mut self: Pin<&mut Self>, name: &QString) {
        let name = String::from(name);
        if self.engine.syntax_name() == name {
            return;
        }
        self.as_mut().rust_mut().engine = LineHighlighter::new(syntax::by_name(&name));
        self.rehighlight();
    }

    fn highlight_block(mut self: Pin<&mut Self>, text: &QString) {
        if self.engine.is_plain_text() {
            return;
        }
        let previous = self.previous_block_state();
        let line = String::from(text);
        let (spans, state) = self.as_mut().rust_mut().engine.highlight(previous, &line);
        for span in spans {
            let (r, g, b) = span.rgb;
            let color = QColor::from_rgb(r.into(), g.into(), b.into());
            self.as_mut().set_format(span.start as i32, span.len as i32, &color);
        }
        self.as_mut().set_current_block_state(state);
    }
}
