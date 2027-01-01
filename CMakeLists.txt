cmake_minimum_required(VERSION 3.24)
project(KrysaXrayTun LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

set(CMAKE_PREFIX_PATH "C:/Qt/6.8.3/mingw_64")
find_package(Qt6 REQUIRED COMPONENTS Core Gui Quick QuickControls2)

# Интеграция с Cargo (CXX-Qt)
# CXX-Qt предоставляет CMake-интеграцию через Corrosion или собственные модули.
# Простой способ - использовать FetchContent для cxx-qt-cmake.
include(FetchContent)
FetchContent_Declare(
    cxx_qt_cmake
    GIT_REPOSITORY https://github.com/KDAB/cxx-qt-cmake.git
    GIT_TAG main # или конкретный тег версии
)
FetchContent_MakeAvailable(cxx_qt_cmake)

add_executable(KrysaXrayTun cpp/main.cpp)

target_link_libraries(KrysaXrayTun PRIVATE
        Qt6::Core
        Qt6::Gui
        Qt6::Qml
        Qt6::Quick
        Qt6::QuickControls2
)