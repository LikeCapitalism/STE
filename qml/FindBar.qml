import QtQuick
import QtQuick.Controls
import QtQuick.Layouts

Rectangle {
    id: root

    property color borderColor: "black"
    property color textColor: "white"
    property bool notFound: false

    signal findRequested(string text, bool caseSensitive)
    signal closed()

    function activate(initial) {
        visible = true
        if (initial.length > 0 && initial.indexOf("\n") < 0)
            field.text = initial
        field.selectAll()
        field.forceActiveFocus()
    }

    implicitHeight: 38
    visible: false

    Rectangle {
        anchors { left: parent.left; right: parent.right; top: parent.top }
        height: 1
        color: root.borderColor
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 10
        anchors.rightMargin: 10
        spacing: 8

        TextField {
            id: field
            Layout.preferredWidth: 320
            placeholderText: "Find"
            onTextChanged: root.notFound = false
            onAccepted: root.findRequested(text, caseBox.checked)
            Keys.onEscapePressed: root.closed()
        }
        Button {
            text: "Next"
            onClicked: root.findRequested(field.text, caseBox.checked)
        }
        CheckBox {
            id: caseBox
            text: "Match case"
        }
        Label {
            visible: root.notFound
            text: "No matches"
            color: "#e06c75"
        }
        Item { Layout.fillWidth: true }
        ToolButton {
            text: "✕"
            onClicked: root.closed()
        }
    }
}
