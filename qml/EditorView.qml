import QtQuick
import QtQuick.Controls

Rectangle {
    id: root

    property alias text: edit.text
    property alias document: edit.textDocument
    property alias cursorPosition: edit.cursorPosition
    property string fontFamily: "monospace"
    property real fontSize: 12
    property string indentText: "    "
    property bool loading: false

    property color foreground: "white"
    property color selection: "gray"
    property color lineHighlight: "transparent"
    property color gutterColor: color
    property color gutterForeground: "gray"
    property color caretColor: foreground

    readonly property real lineHeight: edit.lineCount > 0
        ? (edit.contentHeight / edit.lineCount) : metrics.height
    readonly property int currentLine: Math.floor((edit.cursorRectangle.y - edit.topPadding) / lineHeight) + 1
    readonly property int currentColumn: {
        const lineStart = edit.positionAt(0, edit.cursorRectangle.y + lineHeight / 2)
        return edit.cursorPosition - lineStart + 1
    }

    readonly property real scrollRatio: flick.contentHeight > flick.height
        ? flick.contentY / (flick.contentHeight - flick.height) : 0

    signal edited()

    function forceEditorFocus() { edit.forceActiveFocus() }
    function undo() { edit.undo() }
    function redo() { edit.redo() }
    function cut() { edit.cut() }
    function copy() { edit.copy() }
    function paste() { edit.paste() }
    function selectAll() { edit.selectAll() }

    function findNext(needle, caseSensitive) {
        if (needle.length === 0)
            return false
        let hay = edit.text
        let n = needle
        if (!caseSensitive) {
            hay = hay.toLowerCase()
            n = n.toLowerCase()
        }
        let from = edit.selectionEnd
        let at = hay.indexOf(n, from)
        if (at < 0)
            at = hay.indexOf(n, 0)
        if (at < 0)
            return false
        edit.select(at, at + needle.length)
        return true
    }

    FontMetrics {
        id: metrics
        font: edit.font
    }

    Rectangle {
        id: gutter
        width: Math.max(3, String(edit.lineCount).length) * metrics.averageCharacterWidth + 24
        anchors { top: parent.top; bottom: parent.bottom; left: parent.left }
        color: root.gutterColor

        ListView {
            anchors.fill: parent
            anchors.topMargin: edit.topPadding
            clip: true
            interactive: false
            model: edit.lineCount
            contentY: flick.contentY
            delegate: Text {
                required property int index
                width: gutter.width - 12
                height: root.lineHeight
                horizontalAlignment: Text.AlignRight
                verticalAlignment: Text.AlignVCenter
                text: index + 1
                font: edit.font
                color: index + 1 === root.currentLine ? root.foreground : root.gutterForeground
            }
        }
    }

    Flickable {
        id: flick
        anchors { top: parent.top; bottom: parent.bottom; left: gutter.right; right: parent.right }
        clip: true
        contentWidth: Math.max(width, edit.contentWidth + edit.leftPadding + edit.rightPadding)
        contentHeight: Math.max(height, edit.contentHeight + edit.topPadding + edit.bottomPadding)
        boundsBehavior: Flickable.StopAtBounds

        ScrollBar.vertical: ScrollBar {}
        ScrollBar.horizontal: ScrollBar {}

        function ensureVisible(r) {
            const pad = root.lineHeight
            if (contentX >= r.x)
                contentX = Math.max(0, r.x - pad)
            else if (contentX + width <= r.x + r.width + pad)
                contentX = r.x + r.width + pad - width
            if (contentY >= r.y)
                contentY = r.y
            else if (contentY + height <= r.y + r.height + edit.topPadding + edit.bottomPadding)
                contentY = r.y + r.height + edit.topPadding + edit.bottomPadding - height
        }

        Rectangle {
            visible: edit.activeFocus || edit.selectedText.length === 0
            x: 0
            y: edit.cursorRectangle.y
            width: flick.contentWidth
            height: root.lineHeight
            color: root.lineHighlight
        }

        TextEdit {
            id: edit
            width: flick.contentWidth
            height: flick.contentHeight
            topPadding: 6
            bottomPadding: 6
            leftPadding: 8
            rightPadding: 8
            focus: true
            selectByMouse: true
            persistentSelection: true
            wrapMode: TextEdit.NoWrap
            textFormat: TextEdit.PlainText
            color: root.foreground
            selectionColor: root.selection
            selectedTextColor: root.foreground
            font.family: root.fontFamily
            font.pointSize: root.fontSize
            tabStopDistance: metrics.averageCharacterWidth * 4

            cursorDelegate: Rectangle {
                width: 2
                color: root.caretColor
                visible: edit.activeFocus
                SequentialAnimation on opacity {
                    loops: Animation.Infinite
                    running: edit.activeFocus
                    NumberAnimation { to: 1; duration: 0 }
                    PauseAnimation { duration: 530 }
                    NumberAnimation { to: 0; duration: 0 }
                    PauseAnimation { duration: 530 }
                }
            }

            onCursorRectangleChanged: flick.ensureVisible(cursorRectangle)
            onTextChanged: if (!root.loading) root.edited()

            Keys.onPressed: (event) => {
                if (event.key === Qt.Key_Tab && event.modifiers === Qt.NoModifier) {
                    replaceSelection(root.indentText)
                    event.accepted = true
                } else if ((event.key === Qt.Key_Return || event.key === Qt.Key_Enter)
                           && event.modifiers === Qt.NoModifier) {
                    const lineStart = positionAt(0, cursorRectangle.y + root.lineHeight / 2)
                    const before = getText(lineStart, selectionStart)
                    const indent = before.match(/^[ \t]*/)[0]
                    replaceSelection("\n" + indent)
                    event.accepted = true
                }
            }

            function replaceSelection(s) {
                if (selectionStart !== selectionEnd)
                    remove(selectionStart, selectionEnd)
                insert(cursorPosition, s)
            }
        }

        MouseArea {
            anchors.fill: parent
            acceptedButtons: Qt.NoButton
            cursorShape: Qt.IBeamCursor
        }
    }
}
