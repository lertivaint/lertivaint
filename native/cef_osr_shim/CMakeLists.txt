cmake_minimum_required(VERSION 3.16)
project(lertiva_cef_osr LANGUAGES CXX)

if(NOT DEFINED ENV{LERTIVAINT_CEF_ROOT})
  message(FATAL_ERROR "Set LERTIVAINT_CEF_ROOT to unpacked CEF Standard build")
endif()

set(CEF_ROOT "$ENV{LERTIVAINT_CEF_ROOT}")
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

add_library(lertiva_cef_osr SHARED lertiva_cef_osr.cpp)
target_include_directories(lertiva_cef_osr PRIVATE "${CEF_ROOT}")
target_link_directories(lertiva_cef_osr PRIVATE "${CEF_ROOT}/Release")
target_link_libraries(lertiva_cef_osr PRIVATE cef)
set_target_properties(lertiva_cef_osr PROPERTIES
  BUILD_RPATH "${CEF_ROOT}/Release"
  INSTALL_RPATH "${CEF_ROOT}/Release"
)

add_executable(cef_subprocess_helper cef_subprocess_main.cpp)
target_include_directories(cef_subprocess_helper PRIVATE "${CEF_ROOT}")
target_link_directories(cef_subprocess_helper PRIVATE "${CEF_ROOT}/Release")
target_link_libraries(cef_subprocess_helper PRIVATE cef)
set_target_properties(cef_subprocess_helper PROPERTIES
  BUILD_RPATH "${CEF_ROOT}/Release"
  INSTALL_RPATH "${CEF_ROOT}/Release"
  RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}"
)
