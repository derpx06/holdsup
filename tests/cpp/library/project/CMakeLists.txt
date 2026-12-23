cmake_minimum_required(VERSION 3.20)
project(shop CXX)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_EXTENSIONS OFF)
enable_testing()

add_executable(contracts_test contracts_test.cpp)
# The folder with holdsup.h and holdsup_test.h.
target_include_directories(contracts_test PRIVATE third_party/holdsup)
target_compile_options(contracts_test PRIVATE -Wall -Wextra -Wpedantic -Werror)
add_test(NAME contracts COMMAND contracts_test WORKING_DIRECTORY ${CMAKE_CURRENT_SOURCE_DIR})
