cmake_minimum_required(VERSION 3.16)
project(lertiva_cef_osr LANGUAGES CXX)

if(NOT DEFINED ENV{LERTIVAINT_CEF_ROOT})
  message(FATAL_ERROR "Set LERTIVAINT_CEF_ROOT to unpacked CEF Standard build")
endif()

set(CEF_ROOT "$ENV{LERTIVAINT_CEF_ROOT}")
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

function(lertiva_link_cef target)
  if(APPLE)
    set(cef_fw_dir "${CEF_ROOT}/Release")
    if(NOT EXISTS "${cef_fw_dir}/Chromium Embedded Framework.framework")
      set(cef_fw_dir "${CEF_ROOT}")
    endif()
    set(cef_framework "${cef_fw_dir}/Chromium Embedded Framework.framework")
    if(NOT EXISTS "${cef_framework}")
      message(FATAL_ERROR "CEF framework missing: ${cef_framework}")
    endif()
    target_link_options(${target} PRIVATE "-F${cef_fw_dir}")
    target_link_libraries(${target} PRIVATE "${cef_framework}")
    set_target_properties(${target} PROPERTIES
      BUILD_RPATH "${cef_fw_dir}"
      INSTALL_RPATH "${cef_fw_dir}"
    )
  else()
    target_link_directories(${target} PRIVATE "${CEF_ROOT}/Release")
    target_link_libraries(${target} PRIVATE cef)
    set_target_properties(${target} PROPERTIES
      BUILD_RPATH "${CEF_ROOT}/Release"
      INSTALL_RPATH "${CEF_ROOT}/Release"
    )
  endif()
endfunction()

add_library(lertiva_cef_osr SHARED lertiva_cef_osr.cpp)
target_include_directories(lertiva_cef_osr PRIVATE "${CEF_ROOT}" "${CMAKE_CURRENT_SOURCE_DIR}")
if(APPLE)
  target_sources(lertiva_cef_osr PRIVATE lertiva_cef_osr_mac.mm)
  target_link_libraries(lertiva_cef_osr PRIVATE "-framework Cocoa")
endif()
lertiva_link_cef(lertiva_cef_osr)

add_executable(cef_subprocess_helper cef_subprocess_main.cpp)
target_include_directories(cef_subprocess_helper PRIVATE "${CEF_ROOT}" "${CMAKE_CURRENT_SOURCE_DIR}")
if(APPLE)
  target_sources(cef_subprocess_helper PRIVATE lertiva_cef_osr_mac.mm)
  target_link_libraries(cef_subprocess_helper PRIVATE "-framework Cocoa")
endif()
lertiva_link_cef(cef_subprocess_helper)
set_target_properties(cef_subprocess_helper PROPERTIES
  RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}"
)
