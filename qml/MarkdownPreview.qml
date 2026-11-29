import QtQuick
import QtQuick.Controls

Rectangle {
    id: root

    property string source
    property url baseUrl
    property real fontSize: 12
    property real scrollRatio: 0
    property color textColor: "white"
    property color linkColor: "#61afef"

    clip: true

    Timer {
        id: refresh
        interval: 150
        onTriggered: view.text = root.source
    }

    onSourceChanged: refresh.restart()
    Component.onCompleted: view.text = root.source
    onScrollRatioChanged: {
        const range = flick.contentHeight - flick.height
        if (range > 0)
            flick.contentY = range * root.scrollRatio
    }

    Flickable {
        id: flick
        anchors.fill: parent
        contentWidth: width
        contentHeight: view.implicitHeight + 48
        boundsBehavior: Flickable.StopAtBounds

        ScrollBar.vertical: ScrollBar {}

        Text {
            id: view
            x: 24
            y: 20
            width: flick.width - 48
            textFormat: Text.MarkdownText
            wrapMode: Text.Wrap
            baseUrl: root.baseUrl
            color: root.textColor
            linkColor: root.linkColor
            font.pointSize: root.fontSize
            onLinkActivated: (link) => Qt.openUrlExternally(link)

            HoverHandler {
                cursorShape: view.hoveredLink.length > 0 ? Qt.PointingHandCursor : Qt.ArrowCursor
            }
        }
    }
}
