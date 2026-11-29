use std::path::{Path, PathBuf};
use std::pin::Pin;

use cxx_qt::CxxQtType;
use cxx_qt_lib::{QString, QUrl};

use crate::bridge::qt;
use crate::core::document::Document;
use crate::core::syntax;
use crate::core::theme::{Palette, THEME};

#[cxx_qt::bridge]
pub mod qobject {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;

        include!("cxx-qt-lib/qurl.h");
        type QUrl = cxx_qt_lib::QUrl;

        include!(<QtQuick/QQuickTextDocument>);
        type QQuickTextDocument = crate::bridge::qt::QQuickTextDocument;
    }

    #[auto_cxx_name]
    unsafe extern "RustQt" {
        #[qobject]
        #[qml_element]
        #[qproperty(QString, file_path)]
        #[qproperty(QString, file_name)]
        #[qproperty(QString, language)]
        #[qproperty(QString, line_ending)]
        #[qproperty(QString, encoding)]
        #[qproperty(bool, modified)]
        #[qproperty(QString, background, READ, CONSTANT)]
        #[qproperty(QString, foreground, READ, CONSTANT)]
        #[qproperty(QString, selection, READ, CONSTANT)]
        #[qproperty(QString, line_highlight, READ, CONSTANT)]
        #[qproperty(QString, gutter, READ, CONSTANT)]
        #[qproperty(QString, gutter_foreground, READ, CONSTANT)]
        #[qproperty(QString, caret, READ, CONSTANT)]
        #[qproperty(QString, mono_font, READ, CONSTANT)]
        type Backend = super::BackendRust;

        #[qsignal]
        fn error_occurred(self: Pin<&mut Backend>, message: QString);

        #[qinvokable]
        fn new_document(self: Pin<&mut Backend>);

        #[qinvokable]
        fn open(self: Pin<&mut Backend>, url: &QUrl) -> bool;

        #[qinvokable]
        fn take_text(self: Pin<&mut Backend>) -> QString;

        #[qinvokable]
        unsafe fn save(self: Pin<&mut Backend>, document: *mut QQuickTextDocument) -> bool;

        #[qinvokable]
        unsafe fn save_as(
            self: Pin<&mut Backend>,
            url: &QUrl,
            document: *mut QQuickTextDocument,
        ) -> bool;

        #[qinvokable]
        unsafe fn rename(
            self: Pin<&mut Backend>,
            name: &QString,
            document: *mut QQuickTextDocument,
        ) -> bool;

        #[qinvokable]
        fn startup_url(self: &Backend) -> QString;

        #[qinvokable]
        fn file_url(self: &Backend) -> QUrl;

        #[qinvokable]
        fn folder_url(self: &Backend) -> QUrl;
    }
}

pub struct BackendRust {
    document: Document,
    pending_text: String,
    file_path: QString,
    file_name: QString,
    language: QString,
    line_ending: QString,
    encoding: QString,
    modified: bool,
    background: QString,
    foreground: QString,
    selection: QString,
    line_highlight: QString,
    gutter: QString,
    gutter_foreground: QString,
    caret: QString,
    mono_font: QString,
}

impl Default for BackendRust {
    fn default() -> Self {
        let palette = Palette::from_theme(&THEME);
        let document = Document::default();
        BackendRust {
            file_path: QString::default(),
            file_name: QString::from(document.file_name().as_str()),
            language: QString::from(syntax::PLAIN_TEXT),
            line_ending: QString::from(document.line_ending.label()),
            encoding: QString::from(document.encoding_label()),
            modified: false,
            background: QString::from(palette.background.as_str()),
            foreground: QString::from(palette.foreground.as_str()),
            selection: QString::from(palette.selection.as_str()),
            line_highlight: QString::from(palette.line_highlight.as_str()),
            gutter: QString::from(palette.gutter.as_str()),
            gutter_foreground: QString::from(palette.gutter_foreground.as_str()),
            caret: QString::from(palette.caret.as_str()),
            mono_font: QString::from(monospace_family()),
            document,
            pending_text: String::new(),
        }
    }
}

fn monospace_family() -> &'static str {
    if cfg!(target_os = "macos") {
        "Menlo"
    } else if cfg!(target_os = "windows") {
        "Consolas"
    } else {
        "monospace"
    }
}

fn url_to_path(url: &QUrl) -> Option<PathBuf> {
    if let Some(local) = url.to_local_file() {
        let local = String::from(&local);
        if !local.is_empty() {
            return Some(PathBuf::from(local));
        }
    }
    let raw = String::from(&url.to_qstring());
    (!raw.is_empty() && !raw.contains("://")).then(|| PathBuf::from(raw))
}

impl qobject::Backend {
    fn new_document(mut self: Pin<&mut Self>) {
        self.as_mut().apply_document(Document::default(), "");
    }

    fn open(mut self: Pin<&mut Self>, url: &QUrl) -> bool {
        let Some(path) = url_to_path(url) else {
            self.error_occurred(QString::from("Only local files can be opened."));
            return false;
        };
        match Document::load(&path) {
            Ok((document, text)) => {
                let lossy = document.lossy;
                let first_line = text.lines().next().unwrap_or("").to_owned();
                self.as_mut().apply_document(document, &first_line);
                self.as_mut().rust_mut().pending_text = text;
                if lossy {
                    self.error_occurred(QString::from(
                        "The file is not valid UTF-8. Invalid bytes were replaced and will be lost on save.",
                    ));
                }
                true
            }
            Err(e) => {
                let message = format!("Could not open {}:\n{e}", path.display());
                self.error_occurred(QString::from(message.as_str()));
                false
            }
        }
    }

    fn take_text(self: Pin<&mut Self>) -> QString {
        let text = std::mem::take(&mut self.rust_mut().pending_text);
        QString::from(text.as_str())
    }

    unsafe fn save(mut self: Pin<&mut Self>, document: *mut qobject::QQuickTextDocument) -> bool {
        if self.document.path.is_none() {
            return false;
        }
        let Some(text) = (unsafe { qt::document_text(document) }) else {
            return false;
        };
        match self.document.save(&text) {
            Ok(()) => {
                self.as_mut().set_modified(false);
                true
            }
            Err(e) => {
                let path = self.document.path.as_deref().unwrap_or(Path::new("")).display();
                let message = format!("Could not save {path}:\n{e}");
                self.error_occurred(QString::from(message.as_str()));
                false
            }
        }
    }

    unsafe fn save_as(
        mut self: Pin<&mut Self>,
        url: &QUrl,
        document: *mut qobject::QQuickTextDocument,
    ) -> bool {
        let Some(path) = url_to_path(url) else {
            self.error_occurred(QString::from("Only local files can be saved."));
            return false;
        };
        let previous = self.as_mut().rust_mut().document.path.replace(path);
        if unsafe { self.as_mut().save(document) } {
            let mut renamed = self.document.clone();
            renamed.lossy = false;
            let text = unsafe { qt::document_text(document) }.unwrap_or_default();
            let first_line = text.lines().next().unwrap_or("").to_owned();
            self.as_mut().apply_document(renamed, &first_line);
            true
        } else {
            self.as_mut().rust_mut().document.path = previous;
            false
        }
    }

    unsafe fn rename(
        mut self: Pin<&mut Self>,
        name: &QString,
        document: *mut qobject::QQuickTextDocument,
    ) -> bool {
        let name = String::from(name);
        let mut renamed = self.document.clone();
        if let Err(e) = renamed.rename(&name) {
            let message = format!("Could not rename to \"{}\":\n{e}", name.trim());
            self.error_occurred(QString::from(message.as_str()));
            return false;
        }
        let text = unsafe { qt::document_text(document) }.unwrap_or_default();
        let first_line = text.lines().next().unwrap_or("").to_owned();
        let modified = self.modified;
        self.as_mut().apply_document(renamed, &first_line);
        self.as_mut().set_modified(modified);
        true
    }

    fn startup_url(&self) -> QString {
        let Some(arg) = std::env::args_os().nth(1) else {
            return QString::default();
        };
        let path = PathBuf::from(arg);
        let path = std::path::absolute(&path).unwrap_or(path);
        let url = QUrl::from_local_file(&QString::from(path.to_string_lossy().as_ref()));
        url.to_qstring()
    }

    fn file_url(&self) -> QUrl {
        let path = match (self.document.path.as_deref(), self.document.name.as_deref()) {
            (Some(path), _) => path.to_path_buf(),
            (None, Some(name)) => PathBuf::from(String::from(&self.folder_url().to_local_file().unwrap_or_default())).join(name),
            (None, None) => return QUrl::default(),
        };
        QUrl::from_local_file(&QString::from(path.to_string_lossy().as_ref()))
    }

    fn folder_url(&self) -> QUrl {
        let folder = self
            .document
            .path
            .as_deref()
            .and_then(Path::parent)
            .map(Path::to_path_buf)
            .or_else(|| std::env::current_dir().ok())
            .unwrap_or_default();
        QUrl::from_local_file(&QString::from(folder.to_string_lossy().as_ref()))
    }

    fn apply_document(mut self: Pin<&mut Self>, document: Document, first_line: &str) {
        let path_text = document
            .path
            .as_deref()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        let name_for_detect = document
            .path
            .as_deref()
            .and_then(Path::to_str)
            .or(document.name.as_deref());
        let language = syntax::detect(name_for_detect, first_line)
            .name
            .clone();

        self.as_mut().set_file_path(QString::from(path_text.as_str()));
        self.as_mut().set_file_name(QString::from(document.file_name().as_str()));
        self.as_mut().set_language(QString::from(language.as_str()));
        self.as_mut().set_line_ending(QString::from(document.line_ending.label()));
        self.as_mut().set_encoding(QString::from(document.encoding_label()));
        self.as_mut().set_modified(false);
        self.as_mut().rust_mut().document = document;
    }
}
