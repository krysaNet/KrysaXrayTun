use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};

mod cxxqt_object;

fn main() {
    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();

    // Загрузка QML-файла
    if let Some(engine) = engine.as_mut() {
        engine.load(&QUrl::from("qrc:/qt/qml/org/example/myapp/qml/Main.qml"));
    }

    // Запуск цикла событий
    if let Some(app) = app.as_mut() {
        app.exec();
    }
}