import QtQuick
import QtQuick.Controls

Rectangle {
    id: root

    property string fileName
    property bool modified: false
    property color tabColor: "black"
    property color textColor: "white"
    property color dimColor: "gray"
    property color accentColor: "#61afef"
    property color borderColor: "black"
    readonly property bool editing: field.visible

    signal renameRequested(string name)
    signal finished()

    function startRename() {
        field.text = root.fileName
        field.visible = true
        field.forceActiveFocus()
        const dot = root.fileName.lastIndexOf(".")
        field.select(0, dot > 0 ? dot : root.fileName.length)
    }

    function stopRename(commit) {
        if (!field.visible)
            return
        const name = field.text.trim()
        field.visible = false
        if (commit && name.length > 0 && name !== root.fileName)
            root.renameRequested(name)
        root.finished()
    }

    implicitHeight: 34

    Rectangle {
        anchors { left: parent.left; right: parent.right; bottom: parent.bottom }
        height: 1
        color: root.borderColor
    }

    Rectangle {
        id: tab
        height: parent.height
        width: Math.min(root.width, Math.max(140, (field.visible ? 220 : label.implicitWidth) + 32))
        color: root.tabColor

        Rectangle {
            anchors { left: parent.left; right: parent.right; top: parent.top }
            height: 2
            color: root.accentColor
        }

        Rectangle {
            anchors { right: parent.right; top: parent.top; bottom: parent.bottom }
            width: 1
            color: root.borderColor
        }

        Text {
            id: label
            visible: !field.visible
            anchors.centerIn: parent
            width: Math.min(implicitWidth, tab.width - 24)
            elide: Text.ElideMiddle
            text: (root.modified ? "● " : "") + root.fileName
            color: hover.hovered ? root.textColor : Qt.lighter(root.dimColor, 1.35)
            font.pointSize: 11
        }

        TextField {
            id: field
            visible: false
            anchors { fill: parent; topMargin: 5; bottomMargin: 4; leftMargin: 8; rightMargin: 8 }
            font.pointSize: 11
            selectByMouse: true
            onAccepted: root.stopRename(true)
            onActiveFocusChanged: if (!activeFocus) root.stopRename(false)
            Keys.onEscapePressed: root.stopRename(false)
        }

        HoverHandler {
            id: hover
            cursorShape: field.visible ? Qt.IBeamCursor : Qt.PointingHandCursor
        }

        TapHandler {
            enabled: !field.visible
            onTapped: root.startRename()
        }

        ToolTip.visible: hover.hovered && !field.visible
        ToolTip.delay: 700
        ToolTip.text: qsTr("Click to rename")
    }
}
