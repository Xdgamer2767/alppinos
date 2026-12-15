import QtQuick 2.15
import QtQuick.Controls 2.15

Button {
    id: root
    property string iconSource: ""
    property string toolTip: ""
    property string action: ""
    property color iconColor: "#EBEBF5"
    property color hoverColor: "#38383A"
    property color pressColor: "#48484A"
    property color destructiveHoverColor: "#FF453A33"
    property color destructivePressColor: "#FF453A4D"
    property bool destructive: false
    property bool enabled: true

    width: 44
    height: 44
    padding: 0
    enabled: root.enabled

    background: Rectangle {
        id: bg
        radius: 22
        color: root.hovered ? (root.destructive ? root.destructiveHoverColor : root.hoverColor)
                     : (root.pressed ? (root.destructive ? root.destructivePressColor : root.pressColor)
                                     : "transparent")
        border.width: 0
        Behavior on color {
            ColorAnimation { duration: 100; easing.type: Easing.OutCubic }
        }
    }

    contentItem: Image {
        source: root.iconSource
        width: root.destructive ? 18 : 22
        height: root.destructive ? 18 : 22
        color: root.destructive ? "#FF453A" : root.iconColor
        fillMode: Image.PreserveAspectFit
        smooth: true
        anchors.centerIn: parent
    }

    hoverEnabled: true

    onClicked: {
        switch (root.action) {
        case "shutdown":
            sddm.poweroff()
            break
        case "reboot":
            sddm.reboot()
            break
        case "sleep":
            sddm.suspend()
            break
        case "hibernate":
            sddm.hibernate()
            break
        }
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