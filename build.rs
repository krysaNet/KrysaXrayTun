use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(
        QmlModule::new("org.example.myapp").qml_file("qml/Main.qml")
    )
        .file("src/cxxqt_object.rs") // Укажите ваш файл с #[cxx_qt::bridge]
        .build();
}