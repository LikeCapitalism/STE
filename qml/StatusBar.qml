import QtQuick
import QtQuick.Layouts

Rectangle {
    id: root

    property string path
    property int line: 1
    property int column: 1
    property string lineEnding
    property string encoding
    property string language
    property color textColor: "white"
    property color dimColor: "gray"
    property color borderColor: "black"

    implicitHeight: 26

    Rectangle {
        anchors { left: parent.left; right: parent.right; top: parent.top }
        height: 1
        color: root.borderColor
    }

    RowLayout {
        anchors.fill: parent
        anchors.leftMargin: 12
        anchors.rightMargin: 12
        spacing: 18

        Text {
            Layout.fillWidth: true
            text: root.path.length > 0 ? root.path : "Untitled"
            color: root.dimColor
            elide: Text.ElideMiddle
            font.pointSize: 10
        }
        Text { text: "Ln " + root.line + ", Col " + root.column; color: root.textColor; font.pointSize: 10 }
        Text { text: root.lineEnding; color: root.textColor; font.pointSize: 10 }
        Text { text: root.encoding; color: root.textColor; font.pointSize: 10 }
        Text { text: root.language; color: root.textColor; font.pointSize: 10; font.bold: true }
    }
}
