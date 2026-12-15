import QtQuick 2.15
import QtQuick.Controls 2.15
import QtQuick.Layouts 1.15
import QtGraphicalEffects 1.15
import QtQuick.Window 2.15

Item {
    id: root
    width: Screen.width
    height: Screen.height

    // ============================================================
    // PROPERTIES & STATE
    // ============================================================
    property string username: ""
    property string password: ""
    property bool passwordVisible: false
    property int currentUserIndex: 0
    property bool isAuthenticating: false
    property string errorMessage: ""
    property string clockTime: ""
    property string clockDate: ""
    property real backgroundOpacity: 0.85

    // Colors (macOS Design System)
    property color surfaceColor: "#1D1D1F"
    property color surfaceElevated: "#2C2C2E"
    property color surfaceHover: "#38383A"
    property color primaryColor: "#007AFF"
    property color primaryHover: "#0056CC"
    property color textPrimary: "#FFFFFF"
    property color textSecondary: "#EBEBF599"
    property color textTertiary: "#EBEBF54D"
    property color borderColor: "#38383A"
    property color borderFocus: "#007AFF"
    property color errorColor: "#FF453A"
    property color successColor: "#30D158"
    property color warningColor: "#FF9F0A"

    // ============================================================
    // BACKGROUND
    // ============================================================
    Image {
        id: backgroundImage
        anchors.fill: parent
        source: "assets/background.jpg"
        fillMode: Image.PreserveAspectCrop
        cache: true
        asynchronous: true
        mipmap: true
    }

    // Blur overlay
    Rectangle {
        id: blurOverlay
        anchors.fill: parent
        color: surfaceColor
        opacity: backgroundOpacity
        layer.enabled: true
        layer.effect: FastBlur {
            radius: 40
            samples: 16
        }
    }

    // Gradient overlay for depth
    Rectangle {
        anchors.fill: parent
        gradient: Gradient {
            GradientStop { position: 0.0; color: Qt.rgba(0, 0, 0, 0.3) }
            GradientStop { position: 0.5; color: Qt.rgba(0, 0, 0, 0.1) }
            GradientStop { position: 1.0; color: Qt.rgba(0, 0, 0, 0.4) }
        }
    }

    // ============================================================
    // CLOCK (Top Center)
    // ============================================================
    Column {
        id: clockColumn
        anchors.top: parent.top
        anchors.horizontalCenter: parent.horizontalCenter
        anchors.topMargin: 60
        spacing: 4

        Text {
            id: timeText
            text: clockTime
            font.family: "Inter"
            font.weight: Font.Light
            font.pixelSize: 72
            font.capitalization: Font.AllLowercase
            color: textPrimary
            renderType: Text.NativeRendering
            letterSpacing: -3
        }

        Text {
            id: dateText
            text: clockDate
            font.family: "Inter"
            font.weight: Font.Normal
            font.pixelSize: 16
            color: textSecondary
            renderType: Text.NativeRendering
        }
    }

    // ============================================================
    // USER LIST (Center)
    // ============================================================
    Column {
        id: userColumn
        anchors.centerIn: parent
        spacing: 24
        width: 400

        // User avatar and name
        Column {
            id: userInfo
            spacing: 12
            width: 400

            // Avatar
            Rectangle {
                id: avatarRect
                width: 112
                height: 112
                anchors.horizontalCenter: parent.horizontalCenter
                radius: 56
                border.width: 2
                border.color: borderColor
                clip: true

                Image {
                    id: avatarImage
                    anchors.fill: parent
                    source: "assets/avatar.png"
                    fillMode: Image.PreserveAspectCrop
                    asynchronous: true
                }

                // Fallback initials
                Text {
                    anchors.centerIn: parent
                    text: username.length > 0 ? username[0].toUpperCase() : "?"
                    font.family: "Inter"
                    font.weight: Font.Medium
                    font.pixelSize: 48
                    color: textPrimary
                    visible: avatarImage.status !== Image.Ready
                }
            }

            // Username
            Text {
                id: usernameText
                text: username.length > 0 ? username : "User"
                font.family: "Inter"
                font.weight: Font.Medium
                font.pixelSize: 24
                color: textPrimary
                horizontalAlignment: Text.AlignHCenter
                elide: Text.ElideRight
                width: parent.width
            }

            // Real name (if available)
            Text {
                id: realnameText
                text: ""
                font.family: "Inter"
                font.weight: Font.Normal
                font.pixelSize: 14
                color: textSecondary
                horizontalAlignment: Text.AlignHCenter
                visible: text.length > 0
            }
        }

        // Password field
        PasswordField {
            id: passwordField
            width: parent.width
            placeholderText: "Password"
            onAccepted: {
                if (text.length > 0) {
                    root.username = username
                    root.password = text
                    authenticate()
                }
            }
            onTextChanged: {
                root.errorMessage = ""
                errorLabel.text = ""
            }
        }

        // Error message
        Text {
            id: errorLabel
            text: root.errorMessage
            font.family: "Inter"
            font.weight: Font.Medium
            font.pixelSize: 13
            color: errorColor
            horizontalAlignment: Text.AlignHCenter
            wrapMode: Text.WordWrap
            width: parent.width
            visible: text.length > 0
        }

        // Session selector
        Row {
            id: sessionRow
            anchors.horizontalCenter: parent.horizontalCenter
            spacing: 8
            visible: false // Hidden by default, show on hover or click
        }
    }

    // ============================================================
    // BOTTOM BAR (Session, Power, Accessibility)
    // ============================================================
    Rectangle {
        id: bottomBar
        anchors.bottom: parent.bottom
        anchors.left: parent.left
        anchors.right: parent.right
        height: 80
        color: "transparent"

        Row {
            anchors.fill: parent
            anchors.margins: 24
            spacing: 16

            // Left: Session / Language / Accessibility
            Row {
                id: leftButtons
                spacing: 8

                SessionButton {
                    id: sessionButton
                    iconSource: "assets/session.svg"
                    toolTip: "Session"
                    onClicked: {
                        // Show session menu
                    }
                }

                SessionButton {
                    id: languageButton
                    iconSource: "assets/language.svg"
                    toolTip: "Language"
                    onClicked: {
                        // Show language menu
                    }
                }

                SessionButton {
                    id: accessibilityButton
                    iconSource: "assets/accessibility.svg"
                    toolTip: "Accessibility"
                    onClicked: {
                        // Show accessibility menu
                    }
                }
            }

            // Right: Power buttons
            Row {
                id: rightButtons
                anchors.right: parent.right
                spacing: 8

                PowerButton {
                    id: sleepButton
                    iconSource: "assets/sleep.svg"
                    toolTip: "Sleep"
                    action: "sleep"
                }

                PowerButton {
                    id: restartButton
                    iconSource: "assets/restart.svg"
                    toolTip: "Restart"
                    action: "reboot"
                }

                PowerButton {
                    id: shutdownButton
                    iconSource: "assets/shutdown.svg"
                    toolTip: "Shut Down"
                    action: "shutdown"
                }
            }
        }
    }

    // ============================================================
    // ANIMATIONS
    // ============================================================
    // Fade in animation for main content
    SequentialAnimation {
        id: fadeInAnimation
        running: true

        PauseAnimation { duration: 100 }

        ParallelAnimation {
            PropertyAnimation { target: clockColumn; property: "opacity"; from: 0; to: 1; duration: 400; easing.type: Easing.OutCubic }
            PropertyAnimation { target: clockColumn; property: "y"; from: clockColumn.y + 20; to: clockColumn.y; duration: 400; easing.type: Easing.OutCubic }
            PropertyAnimation { target: userColumn; property: "opacity"; from: 0; to: 1; duration: 400; easing.type: Easing.OutCubic; delay: 100 }
            PropertyAnimation { target: userColumn; property: "y"; from: userColumn.y + 20; to: userColumn.y; duration: 400; easing.type: Easing.OutCubic; delay: 100 }
            PropertyAnimation { target: bottomBar; property: "opacity"; from: 0; to: 1; duration: 400; easing.type: Easing.OutCubic; delay: 200 }
        }
    }

    // Shake animation for failed auth
    SequentialAnimation {
        id: shakeAnimation
        running: false

        PropertyAnimation { target: userColumn; property: "x"; from: userColumn.x; to: userColumn.x - 15; duration: 50; easing.type: Easing.OutQuad }
        PropertyAnimation { target: userColumn; property: "x"; from: userColumn.x - 15; to: userColumn.x + 15; duration: 100; easing.type: Easing.OutQuad }
        PropertyAnimation { target: userColumn; property: "x"; from: userColumn.x + 15; to: userColumn.x - 10; duration: 100; easing.type: Easing.OutQuad }
        PropertyAnimation { target: userColumn; property: "x"; from: userColumn.x - 10; to: userColumn.x + 10; duration: 100; easing.type: Easing.OutQuad }
        PropertyAnimation { target: userColumn; property: "x"; from: userColumn.x + 10; to: userColumn.x - 5; duration: 100; easing.type: Easing.OutQuad }
        PropertyAnimation { target: userColumn; property: "x"; from: userColumn.x - 5; to: userColumn.x; duration: 50; easing.type: Easing.OutQuad }
    }

    // ============================================================
    // FUNCTIONS
    // ============================================================
    function authenticate() {
        isAuthenticating = true
        passwordField.enabled = false
        passwordField.placeholderText = "Authenticating..."

        // Call SDDM authentication
        Qt.callLater(function() {
            // This will be connected to SDDM's authentication
            // For now, simulate
            // sddm.authenticate(username, password)
        })
    }

    function authenticationFailed(message) {
        isAuthenticating = false
        passwordField.enabled = true
        passwordField.placeholderText = "Password"
        passwordField.text = ""
        errorMessage = message || "Authentication failed"
        errorLabel.text = errorMessage
        shakeAnimation.restart()
    }

    function authenticationSuccess() {
        // SDDM handles session start
        isAuthenticating = false
    }

    // Clock update timer
    Timer {
        id: clockTimer
        interval: 1000
        running: true
        repeat: true
        onTriggered: {
            var now = new Date()
            clockTime = now.toLocaleTimeString(Qt.locale("en_US"), "hh:mm")
            clockDate = now.toLocaleDateString(Qt.locale("en_US"), "EEEE, MMMM d")
        }
    }

    Component.onCompleted: {
        clockTimer.trigger()
        // Initialize with first user
        // username = sddm.users[0].name
        // realnameText.text = sddm.users[0].realName
    }

    // Connections to SDDM
    Connections {
        target: sddm
        onAuthenticationFailed: authenticationFailed(message)
        onAuthenticationSuccess: authenticationSuccess()
        onUserChanged: {
            username = sddm.currentUser.name
            realnameText.text = sddm.currentUser.realName
            passwordField.text = ""
            errorMessage = ""
            errorLabel.text = ""
        }
    }
}