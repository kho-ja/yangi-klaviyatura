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
add_library(yangi_klaviyatura_tsf SHARED tsf_text_service.cpp)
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
