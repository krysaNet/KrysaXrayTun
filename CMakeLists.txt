cmake_minimum_required(VERSION 3.24)
project(KrysaXrayTunApp LANGUAGES CXX)

# --- Настройки компилятора ---
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

# Важно: задаём runtime ДО создания целей и только для MSVC
if(MSVC)
    set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreadedDLL")
endif()

# --- Поиск Qt ---
# Указываем корень MSVC-сборки Qt (поправьте путь под свою установку)
set(CMAKE_PREFIX_PATH "C:/Qt/6.8.3/msvc2022_64")

find_package(Qt6 REQUIRED COMPONENTS Core Gui Qml Quick QuickControls2)

# --- Подключение CXX-Qt (через FetchContent) ---
include(FetchContent)
FetchContent_Declare(
        CxxQt
        GIT_REPOSITORY https://github.com/KDAB/cxx-qt-cmake.git
        GIT_TAG main
)
FetchContent_MakeAvailable(CxxQt)

# --- Импорт Rust-крейта и QML-модуля ---
cxx_qt_import_crate(
        MANIFEST_PATH ${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml
        CRATES KrysaXrayTun
        LOCKED
        QT_MODULES Qt::Core Qt::Gui Qt::Qml Qt::QuickControls2
)

cxx_qt_import_qml_module(
        KrysaXrayTun_qml_module
        URI "org.example.myapp"
        SOURCE_CRATE KrysaXrayTun
)

add_executable(KrysaXrayTunApp cpp/main.cpp)

target_link_libraries(KrysaXrayTunApp PRIVATE
        KrysaXrayTun_qml_module
        Qt6::Core
        Qt6::Gui
        Qt6::Qml
        Qt6::Quick
        Qt6::QuickControls2
)

# Если CLion всё равно не видит заголовки, добавьте явно:
target_include_directories(KrysaXrayTunApp PRIVATE
        ${CMAKE_PREFIX_PATH}/include
)
