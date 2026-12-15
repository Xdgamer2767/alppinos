import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15

TextField {
    id: root
    property alias text: textInput.text
    property alias placeholderText: textInput.placeholderText
    property alias enabled: textInput.enabled
    property alias echoMode: textInput.echoMode
    property bool showPassword: false

    width: 360
    height: 56
    background: Rectangle {
        id: bg
        radius: 16
        color: root.enabled ? "#2C2C2E" : "#1D1D1F"
        border.width: 1
        border.color: textInput.focus ? "#007AFF" : "#38383A"
        layer.enabled: textInput.focus
        layer.effect: DropShadow {
            horizontalOffset: 0
            verticalOffset: 0
            radius: 12
            samples: 16
            color: "#007AFF4D"
            visible: textInput.focus
        }
    }

    contentItem: TextInput {
        id: textInput
        anchors.fill: parent
        anchors.margins: 16
        font.family: "Inter"
        font.pixelSize: 18
        font.weight: Font.Normal
        color: "#FFFFFF"
        selectionColor: "#007AFF4D"
        selectedTextColor: "#FFFFFF"
        cursorVisible: true
        cursorDelegate: Rectangle {
            width: 2
            height: 24
            color: "#007AFF"
            y: (parent.height - height) / 2
        }
        placeholderTextColor: "#EBEBF54D"
        horizontalAlignment: Qt.AlignHCenter
        verticalAlignment: Qt.AlignVCenter
        echoMode: root.showPassword ? TextInput.Normal : TextInput.Password
        onAccepted: root.accepted()
    }

    // Toggle password visibility button
    Button {
        id: toggleButton
        anchors.right: parent.right
        anchors.verticalCenter: parent.verticalCenter
        anchors.rightMargin: 12
        width: 28
        height: 28
        padding: 0
        background: Rectangle { color: "transparent"; radius: 14 }
        contentItem: Image {
            id: eyeIcon
            source: root.showPassword ? "assets/eye-off.svg" : "assets/eye.svg"
            width: 20
            height: 20
            color: "#EBEBF599"
        }
        onClicked: {
            root.showPassword = !root.showPassword
            eyeIcon.source = root.showPassword ? "assets/eye-off.svg" : "assets/eye.svg"
        }
        visible: textInput.text.length > 0 && root.enabled
        hoverEnabled: true
    }

    // Clear button
    Button {
        id: clearButton
        anchors.right: toggleButton.left
        anchors.verticalCenter: parent.verticalCenter
        anchors.rightMargin: 8
        width: 28
        height: 28
        padding: 0
        background: Rectangle { color: "transparent"; radius: 14 }
        contentItem: Image {
            source: "assets/clear.svg"
            width: 18
            height: 18
            color: "#EBEBF599"
        }
        onClicked: textInput.text = ""
        visible: textInput.text.length > 0 && root.enabled
        hoverEnabled: true
    }

    // Focus animation
    Behavior on background.border.color {
        ColorAnimation { duration: 150; easing.type: Easing.OutCubic }
    }
    Behavior on background.color {
        ColorAnimation { duration: 150; easing.type: Easing.OutCubic }
    }
}