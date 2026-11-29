import QtQuick
import QtQuick.Controls
import QtQuick.Dialogs
import QtQuick.Layouts
import ste

ApplicationWindow {
    id: window

    readonly property color chrome: Qt.darker(backend.background, 1.18)
    readonly property color border: Qt.darker(backend.background, 1.45)
    readonly property color dim: backend.gutterForeground
    readonly property real defaultFontSize: Qt.platform.os === "osx" ? 13 : 11

    property real fontSize: defaultFontSize
    property bool showPreview: true
    readonly property bool isMarkdown: backend.language.indexOf("Markdown") >= 0
    property bool allowClose: false
    property var pendingAction: null
    property var afterSave: null

    width: 1100
    height: 720
    minimumWidth: 480
    minimumHeight: 320
    visible: true
    title: (backend.modified ? "● " : "") + backend.fileName + " — STE"
    color: backend.background

    palette {
        window: window.chrome
        windowText: backend.foreground
        base: backend.background
        alternateBase: window.chrome
        text: backend.foreground
        button: Qt.lighter(window.chrome, 1.25)
        buttonText: backend.foreground
        brightText: "#ffffff"
        highlight: backend.selection
        highlightedText: backend.foreground
        placeholderText: window.dim
        toolTipBase: window.chrome
        toolTipText: backend.foreground
        light: Qt.lighter(window.chrome, 1.5)
        midlight: Qt.lighter(window.chrome, 1.3)
        mid: window.border
        dark: window.border
        shadow: "#000000"
        link: "#61afef"
    }

    Backend {
        id: backend
        onErrorOccurred: (message) => {
            errorDialog.text = message
            errorDialog.open()
        }
        onLanguageChanged: highlighter.setLanguage(language)
    }

    SyntaxHighlighter {
        id: highlighter
    }

    function whenSafe(action) {
        if (!backend.modified) {
            action()
            return
        }
        pendingAction = action
        unsavedDialog.open()
    }

    function newFile() {
        editor.loading = true
        editor.text = ""
        editor.loading = false
        backend.newDocument()
        editor.forceEditorFocus()
    }

    function openUrl(url) {
        if (!backend.open(url))
            return
        editor.loading = true
        editor.text = backend.takeText()
        editor.loading = false
        editor.cursorPosition = 0
        backend.modified = false
        editor.forceEditorFocus()
    }

    function save(then) {
        if (backend.filePath.length === 0) {
            saveAs(then)
            return
        }
        if (backend.save(editor.document) && then)
            then()
    }

    function saveAs(then) {
        afterSave = then || null
        saveDialog.currentFolder = backend.folderUrl()
        if (backend.filePath.length > 0)
            saveDialog.selectedFile = backend.fileUrl()
        saveDialog.open()
    }

    onClosing: (close) => {
        if (backend.modified && !allowClose) {
            close.accepted = false
            whenSafe(() => {
                allowClose = true
                window.close()
            })
        }
    }

    Component.onCompleted: {
        highlighter.attach(editor.document)
        const startup = backend.startupUrl()
        if (startup.length > 0)
            openUrl(startup)
        editor.forceEditorFocus()
    }

    menuBar: MenuBar {
        Menu {
            title: qsTr("&File")
            Action { text: qsTr("&New"); shortcut: StandardKey.New; onTriggered: whenSafe(newFile) }
            Action {
                text: qsTr("&Open…")
                shortcut: StandardKey.Open
                onTriggered: whenSafe(() => {
                    openDialog.currentFolder = backend.folderUrl()
                    openDialog.open()
                })
            }
            MenuSeparator {}
            Action { text: qsTr("&Save"); shortcut: StandardKey.Save; onTriggered: save(null) }
            Action { text: qsTr("Save &As…"); shortcut: "Ctrl+Shift+S"; onTriggered: saveAs(null) }
            MenuSeparator {}
            Action { text: qsTr("&Quit"); shortcut: StandardKey.Quit; onTriggered: window.close() }
        }
        Menu {
            title: qsTr("&Edit")
            Action { text: qsTr("&Undo"); shortcut: StandardKey.Undo; onTriggered: editor.undo() }
            Action { text: qsTr("&Redo"); shortcut: StandardKey.Redo; onTriggered: editor.redo() }
            MenuSeparator {}
            Action { text: qsTr("Cu&t"); shortcut: StandardKey.Cut; onTriggered: editor.cut() }
            Action { text: qsTr("&Copy"); shortcut: StandardKey.Copy; onTriggered: editor.copy() }
            Action { text: qsTr("&Paste"); shortcut: StandardKey.Paste; onTriggered: editor.paste() }
            Action { text: qsTr("Select &All"); shortcut: StandardKey.SelectAll; onTriggered: editor.selectAll() }
            MenuSeparator {}
            Action { text: qsTr("&Find…"); shortcut: StandardKey.Find; onTriggered: findBar.activate("") }
        }
        Menu {
            title: qsTr("&View")
            Action { text: qsTr("Zoom &In"); shortcut: StandardKey.ZoomIn; onTriggered: fontSize = Math.min(48, fontSize + 1) }
            Action { text: qsTr("Zoom &Out"); shortcut: StandardKey.ZoomOut; onTriggered: fontSize = Math.max(6, fontSize - 1) }
            Action { text: qsTr("&Reset Zoom"); shortcut: "Ctrl+0"; onTriggered: fontSize = defaultFontSize }
            MenuSeparator {}
            Action {
                text: qsTr("Markdown &Preview")
                shortcut: "Ctrl+Shift+M"
                checkable: true
                checked: showPreview
                enabled: isMarkdown
                onTriggered: showPreview = checked
            }
        }
    }

    ColumnLayout {
        anchors.fill: parent
        spacing: 0

        FileTab {
            id: fileTab
            Layout.fillWidth: true
            color: window.chrome
            tabColor: backend.background
            textColor: backend.foreground
            dimColor: window.dim
            borderColor: window.border
            fileName: backend.fileName
            modified: backend.modified
            onRenameRequested: (name) => backend.rename(name, editor.document)
            onFinished: editor.forceEditorFocus()
        }

        SplitView {
            id: split
            Layout.fillWidth: true
            Layout.fillHeight: true
            orientation: Qt.Horizontal

            handle: Rectangle {
                implicitWidth: 1
                color: window.border
                containmentMask: Item {
                    x: -3
                    width: 7
                    height: split.height
                }
            }

            EditorView {
                id: editor
                SplitView.fillWidth: true
                SplitView.minimumWidth: 200
                color: backend.background
                foreground: backend.foreground
                selection: backend.selection
                lineHighlight: backend.lineHighlight
                gutterColor: backend.gutter
                gutterForeground: backend.gutterForeground
                caretColor: backend.caret
                fontFamily: backend.monoFont
                fontSize: window.fontSize
                indentText: backend.language === "Makefile" ? "\t" : "    "
                onEdited: backend.modified = true
            }

            MarkdownPreview {
                visible: isMarkdown && showPreview
                SplitView.preferredWidth: split.width / 2
                SplitView.minimumWidth: 200
                color: backend.background
                textColor: backend.foreground
                source: visible ? editor.text : ""
                baseUrl: backend.filePath.length > 0 ? backend.folderUrl() + "/" : ""
                fontSize: window.fontSize
                scrollRatio: editor.scrollRatio
            }
        }

        FindBar {
            id: findBar
            Layout.fillWidth: true
            color: window.chrome
            borderColor: window.border
            onFindRequested: (text, caseSensitive) => {
                notFound = !editor.findNext(text, caseSensitive)
            }
            onClosed: {
                visible = false
                editor.forceEditorFocus()
            }
        }

        StatusBar {
            Layout.fillWidth: true
            color: window.chrome
            borderColor: window.border
            textColor: backend.foreground
            dimColor: window.dim
            path: backend.filePath
            line: editor.currentLine
            column: editor.currentColumn
            lineEnding: backend.lineEnding
            encoding: backend.encoding
            language: backend.language
        }
    }

    DropArea {
        anchors.fill: parent
        onDropped: (drop) => {
            if (drop.hasUrls && drop.urls.length > 0) {
                const url = drop.urls[0]
                whenSafe(() => openUrl(url))
                drop.accept()
            }
        }
    }

    FileDialog {
        id: openDialog
        title: qsTr("Open File")
        fileMode: FileDialog.OpenFile
        onAccepted: openUrl(selectedFile)
    }

    FileDialog {
        id: saveDialog
        title: qsTr("Save As")
        fileMode: FileDialog.SaveFile
        onAccepted: {
            if (backend.saveAs(selectedFile, editor.document) && afterSave)
                afterSave()
            afterSave = null
        }
        onRejected: afterSave = null
    }

    MessageDialog {
        id: unsavedDialog
        title: qsTr("Unsaved changes")
        text: qsTr("Save changes to \"%1\"?").arg(backend.fileName)
        informativeText: qsTr("Your changes will be lost if you don't save them.")
        buttons: MessageDialog.Save | MessageDialog.Discard | MessageDialog.Cancel
        onButtonClicked: (button, role) => {
            const action = pendingAction
            pendingAction = null
            if (button === MessageDialog.Save)
                save(action)
            else if (button === MessageDialog.Discard && action)
                action()
        }
    }

    MessageDialog {
        id: errorDialog
        title: qsTr("STE")
        buttons: MessageDialog.Ok
    }
}
