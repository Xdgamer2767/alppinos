import QtQuick 2.15
import QtQuick.Controls 2.15

Item {
    id: root
    property string username: ""
    property string realName: ""
    property string avatarPath: ""
    property bool isCurrent: false
    property bool hovered: false
    signal clicked(string username)

    width: 320
    height: 88

    Rectangle {
        id: bg
        anchors.fill: parent
        radius: 16
        color: root.isCurrent ? "#2C2C2E" : (root.hovered ? "#2C2C2E" : "transparent")
        border.width: root.isCurrent ? 2 : 0
        border.color: root.isCurrent ? "#007AFF" : "transparent"

        MouseArea {
            anchors.fill: parent
            hoverEnabled: true
            onEntered: root.hovered = true
            onExited: root.hovered = false
            onClicked: root.clicked(root.username)
        }
    }

    Row {
        anchors.fill: parent
        anchors.margins: 12
        spacing: 16

        // Avatar
        Rectangle {
            id: avatarRect
            width: 64
            height: 64
            radius: 32
            border.width: 1
            border.color: "#38383A"
            clip: true

            Image {
                id: avatarImg
                anchors.fill: parent
                source: root.avatarPath
                fillMode: Image.PreserveAspectCrop
                asynchronous: true
            }

            Text {
                anchors.centerIn: parent
                text: root.username.length > 0 ? root.username[0].toUpperCase() : "?"
                font.family: "Inter"
                font.weight: Font.Medium
                font.pixelSize: 24
                color: "#FFFFFF"
                visible: avatarImg.status !== Image.Ready
            }
        }

        // User info
        Column {
            spacing: 4
            anchors.verticalCenter: parent.verticalCenter

            Text {
                text: root.realName.length > 0 ? root.realName : root.username
                font.family: "Inter"
                font.weight: Font.Medium
                font.pixelSize: 16
                color: "#FFFFFF"
                elide: Text.ElideRight
            }

            Text {
                text: root.username
                font.family: "Inter"
                font.weight: Font.Normal
                font.pixelSize: 13
                color: "#EBEBF599"
                elide: Text.ElideRight
            }
        }
    }

    // Focus indicator
    Rectangle {
        id: focusRect
        anchors.fill: bg
        radius: 16
        border.width: 2
        border.color: "#007AFF"
        visible: root.isCurrent
        opacity: 0
        Behavior on opacity {
            NumberAnimation { duration: 200; easing.type: Easing.OutCubic }
        }
    }

    // Hover effect
    Behavior on bg.color {
        ColorAnimation { duration: 150; easing.type: Easing.OutCubic }
    }
    Behavior on bg.border.color {
        ColorAnimation { duration: 150; easing.type: Easing.OutCubic }
    }
}