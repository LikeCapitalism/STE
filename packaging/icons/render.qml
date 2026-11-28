import QtQuick
import QtQuick.Window

Window {
    id: window

    readonly property var args: Qt.application.arguments
    readonly property string source: args[args.length - 3]
    readonly property string outDir: args[args.length - 2]
    readonly property var sizes: args[args.length - 1].split(",").map(Number)
    property int index: 0

    width: 1024
    height: 1024
    color: "transparent"
    visible: true

    Image {
        id: image
        width: window.sizes[window.index]
        height: width
        sourceSize.width: width
        sourceSize.height: width
        source: "file://" + window.source
        smooth: true
        onStatusChanged: if (status === Image.Ready) grabTimer.restart()
    }

    Timer {
        id: grabTimer
        interval: 100
        onTriggered: {
            const size = window.sizes[window.index]
            image.grabToImage(result => {
                result.saveToFile(window.outDir + "/" + size + ".png")
                if (window.index + 1 < window.sizes.length)
                    window.index += 1
                else
                    Qt.quit()
            }, Qt.size(size, size))
        }
    }
}
