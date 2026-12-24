cmake_minimum_required(VERSION 3.21)
project(anui_qml_harness LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# LGPL modules only. See docs/project/CAPABILITIES.md for the GPL-only modules to avoid.
# 6.12 is the first version with Accessible.expanded.
find_package(Qt6 6.12 REQUIRED COMPONENTS Quick QuickControls2 Test)

add_executable(anui-qml-harness main.cpp)
target_compile_options(anui-qml-harness PRIVATE -Wall -Wextra)
target_link_libraries(anui-qml-harness PRIVATE Qt6::Quick Qt6::QuickControls2 Qt6::Test)
target_compile_definitions(anui-qml-harness PRIVATE ANUI_FONT_DIR="${CMAKE_CURRENT_SOURCE_DIR}/../../assets/fonts")
