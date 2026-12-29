cmake_minimum_required(VERSION 3.24)
project(yangi_klaviyatura_tsf_smoke LANGUAGES CXX)

# Build-only ABI smoke test. This intentionally does not register a TSF
# profile or install a keyboard hook; those need a reviewed TSF implementation.
add_library(yangi_klaviyatura_tsf_smoke SHARED smoke.cpp)
target_compile_features(yangi_klaviyatura_tsf_smoke PRIVATE cxx_std_17)
target_compile_definitions(yangi_klaviyatura_tsf_smoke PRIVATE UNICODE _UNICODE)
target_include_directories(yangi_klaviyatura_tsf_smoke PRIVATE include)

add_executable(yangi_klaviyatura_tsf_abi_test smoke_test.cpp)
target_compile_features(yangi_klaviyatura_tsf_abi_test PRIVATE cxx_std_17)
target_compile_definitions(yangi_klaviyatura_tsf_abi_test PRIVATE UNICODE _UNICODE)
target_link_libraries(yangi_klaviyatura_tsf_abi_test PRIVATE yangi_klaviyatura_tsf_smoke)

if(NOT DEFINED RUST_CORE_LIB OR NOT EXISTS "${RUST_CORE_LIB}")
  message(FATAL_ERROR "Set RUST_CORE_LIB to the built Rust core .lib")
endif()
if(NOT DEFINED RUST_ENGINE_LIB OR NOT EXISTS "${RUST_ENGINE_LIB}")
  message(FATAL_ERROR "Set RUST_ENGINE_LIB to the built Rust engine .lib")
endif()
enable_language(RC)
configure_file(profile.rc.in profile.rc @ONLY)
add_library(yangi_klaviyatura_tsf SHARED tsf_text_service.cpp tsf_exports.def "${CMAKE_CURRENT_BINARY_DIR}/profile.rc")
target_compile_features(yangi_klaviyatura_tsf PRIVATE cxx_std_17)
target_compile_definitions(yangi_klaviyatura_tsf PRIVATE UNICODE _UNICODE)
target_include_directories(yangi_klaviyatura_tsf PRIVATE include)
target_link_libraries(yangi_klaviyatura_tsf PRIVATE ole32 uuid advapi32 "${RUST_ENGINE_LIB}" bcrypt iphlpapi kernel32 ntdll synchronization userenv user32 ws2_32)

# Smoke target: links the Rust core static lib. Keep this link block
# immediately after add_library so it is not lost when editing targets.
target_link_libraries(yangi_klaviyatura_tsf_smoke PRIVATE
  "${RUST_CORE_LIB}"
  advapi32
  bcrypt
  iphlpapi
  kernel32
  ntdll
  ole32
  synchronization
  userenv
  user32
  ws2_32
)
option(YK_ENGLISH_PROBE "Build isolated English TSF experiment" OFF)
if(YK_ENGLISH_PROBE)
  add_library(yk_en_test SHARED tsf_text_service.cpp tsf_exports.def)
  target_compile_features(yk_en_test PRIVATE cxx_std_17)
  target_compile_definitions(yk_en_test PRIVATE UNICODE _UNICODE YK_ENGLISH_PROBE)
  target_include_directories(yk_en_test PRIVATE include)
  get_filename_component(YK_LIB_DIR "${RUST_ENGINE_LIB}" DIRECTORY)
  set(YK_UI_LIB "${YK_LIB_DIR}/yk_tsf_ui.lib")
  target_link_libraries(yk_en_test PRIVATE "${YK_UI_LIB}" gdi32 dwrite shell32 oleaut32 $<TARGET_PROPERTY:yangi_klaviyatura_tsf,LINK_LIBRARIES>)
  add_executable(yk_host_test host_test.cpp)
  target_compile_features(yk_host_test PRIVATE cxx_std_17)
  target_link_libraries(yk_host_test PRIVATE ole32 uuid user32)
  add_dependencies(yk_host_test yk_en_test)
  add_executable(yk_panel_test panel_test.cpp)
  target_compile_features(yk_panel_test PRIVATE cxx_std_17)
  target_link_libraries(yk_panel_test PRIVATE "${YK_UI_LIB}" gdi32 dwrite shell32 oleaut32 ole32 uuid advapi32 bcrypt iphlpapi kernel32 ntdll synchronization userenv user32 ws2_32)
  add_executable(english_probe english_probe.cpp)
  target_compile_features(english_probe PRIVATE cxx_std_17)
  target_link_libraries(english_probe PRIVATE ole32 uuid user32)
  add_dependencies(english_probe yangi_klaviyatura_tsf)
endif()
