import QtQuick 2.15
import QtQuick.Controls 2.15

Button {
    id: root
    property string iconSource: ""
    property string toolTip: ""
    property color iconColor: "#EBEBF5"
    property color hoverColor: "#38383A"
    property color pressColor: "#48484A"
    property bool enabled: true

    width: 44
    height: 44
    padding: 0
    enabled: root.enabled

    background: Rectangle {
        id: bg
        radius: 22
        color: root.hovered ? root.hoverColor : (root.pressed ? root.pressColor : "transparent")
        border.width: 0
        Behavior on color {
            ColorAnimation { duration: 100; easing.type: Easing.OutCubic }
        }
    }

    contentItem: Image {
        source: root.iconSource
        width: 22
        height: 22
        color: root.iconColor
        fillMode: Image.PreserveAspectFit
        smooth: true
        anchors.centerIn: parent
    }

    hoverEnabled: true
    onHoveredChanged: {
        // Handled by background binding
    }

    // Tooltip
    ToolTip {
        text: root.toolTip
        delay: 500
        timeout: 5000
        font.family: "Inter"
        font.pixelSize: 12
        contentItem: Rectangle {
            radius: 8
            color: "#1D1D1F"
            border.width: 1
            border.color: "#38383A"
            padding: 8
            Text {
                text: root.toolTip
                color: "#FFFFFF"
                font.family: "Inter"
                font.pixelSize: 12
            }
        }
    }

    // Focus indicator
    Rectangle {
        id: focusRing
        anchors.fill: bg
        radius: 22
        border.width: 2
        border.color: "#007AFF"
        visible: root.focus
        opacity: root.focus ? 1 : 0
        Behavior on opacity {
            NumberAnimation { duration: 150; easing.type: Easing.OutCubic }
        }
    }
}