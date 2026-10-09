cmake_minimum_required(VERSION 3.14)
project(fluorite_ecs_core LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

add_library(fluorite_ecs_core SHARED
    fluorite_ecs_core.cpp
)

target_include_directories(fluorite_ecs_core PUBLIC
    ${CMAKE_CURRENT_SOURCE_DIR}
)

if (WIN32)
    set_target_properties(fluorite_ecs_core PROPERTIES
        WINDOWS_EXPORT_ALL_SYMBOLS ON
    )
endif()
