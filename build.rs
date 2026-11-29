use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    let qml = QmlModule::new("ste").qml_files([
        "qml/Main.qml",
        "qml/EditorView.qml",
        "qml/StatusBar.qml",
        "qml/FindBar.qml",
        "qml/FileTab.qml",
        "qml/MarkdownPreview.qml",
    ]);

    CxxQtBuilder::new_qml_module(qml)
        .qt_module("Gui")
        .qt_module("Quick")
        .qt_module("QuickControls2")
        .files([
            "src/bridge/qt.rs",
            "src/bridge/highlighter.rs",
            "src/bridge/backend.rs",
        ])
        .build();

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        embed_resource::compile("packaging/windows/ste.rc", embed_resource::NONE)
            .manifest_optional()
            .expect("failed to embed the Windows icon");
    }
}
