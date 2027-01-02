import QtQuick
import QtQuick.Controls
import org.example.myapp 1.0 // URI из build.rs

ApplicationWindow {
    visible: true
    width: 400
    height: 300
    title: "Rust + QML"

    MyObject {
        id: myObject
    }

    Column {
        anchors.centerIn: parent
        spacing: 10

        Text {
            text: "Counter: " + myObject.counter
            font.pixelSize: 24
        }

        Button {
            text: "Increment"
            onClicked: myObject.increment()
        }
    }
}