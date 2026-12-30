# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
cmake_minimum_required(VERSION 3.16)
option(BOB_ARCH64 "native 64-bit build (x86_64 Linux; the macOS arm64 port builds on it)" OFF)
option(BOB_PIE "position-independent 64-bit bob (image above 4 GB, as on macOS)" OFF)
option(BOB_MACOS_LIKE "compile the macOS code paths on a non-Apple host (arm64 compile check)" OFF)
project(BattleOfBritain C CXX)
if(APPLE OR BOB_MACOS_LIKE)
    set(BOB_MACOS ON)
    set(BOB_ARCH64 ON CACHE BOOL "native 64-bit build" FORCE)
else()
    set(BOB_MACOS OFF)
endif()
if(WIN32)
    set(BOB_WIN64 ON)
    set(BOB_ARCH64 ON CACHE BOOL "native 64-bit build" FORCE)
    set(BOB_WIN_DEPS "${CMAKE_SOURCE_DIR}/../deps" CACHE PATH "folder with the Windows SDL2 (sdl2/), OpenAL Soft (openal/), FluidSynth (fluidsynth/)")
else()
    set(BOB_WIN64 OFF)
endif()
if(NOT BOB_ARCH64)
    set(CMAKE_ASM_NASM_OBJECT_FORMAT elf32)
    enable_language(ASM_NASM)
endif()
if(CMAKE_OSX_ARCHITECTURES MATCHES "arm64" OR CMAKE_SYSTEM_PROCESSOR MATCHES "^(aarch64|arm64|ARM64)$")
    set(BOB_X86 OFF)
else()
    set(BOB_X86 ON)
endif()

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED OFF)
set(CMAKE_CXX_EXTENSIONS ON)
set(CMAKE_C_STANDARD 11)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

if(NOT CMAKE_BUILD_TYPE)
    set(CMAKE_BUILD_TYPE Release)
endif()

if(BOB_MACOS)
elseif(BOB_WIN64)
    add_link_options(-Wl,--stack,8388608 -static-libgcc -static-libstdc++ -static)
    add_link_options(-Wl,--image-base,0x10000000 -Wl,--disable-high-entropy-va)
elseif(BOB_ARCH64 AND BOB_PIE)
    add_compile_options($<$<COMPILE_LANGUAGE:C,CXX>:-m64> $<$<COMPILE_LANGUAGE:C,CXX>:-fpie>)
    add_link_options(-m64 -pie)
elseif(BOB_ARCH64)
    add_compile_options($<$<COMPILE_LANGUAGE:C,CXX>:-m64> $<$<COMPILE_LANGUAGE:C,CXX>:-fno-pie>)
    add_link_options(-m64 -no-pie)
else()
    add_compile_options($<$<COMPILE_LANGUAGE:C,CXX>:-m32> $<$<COMPILE_LANGUAGE:C,CXX>:-fno-pie>)
    add_link_options(-m32 -no-pie)
endif()
if(NOT (BOB_ARCH64 AND BOB_PIE))
    set(CMAKE_POSITION_INDEPENDENT_CODE OFF)
endif()

option(BOB_X87 "PORT64-P2 opt-out: i386 x87 floating point (80-bit intermediates) instead of SSE2" OFF)
add_compile_options($<$<COMPILE_LANGUAGE:C,CXX>:-ffp-contract=off>)
if(NOT BOB_X87 AND BOB_X86)
    add_compile_options($<$<COMPILE_LANGUAGE:C,CXX>:-msse2> $<$<COMPILE_LANGUAGE:C,CXX>:-mfpmath=sse>)
endif()
if(CMAKE_CXX_COMPILER_ID MATCHES "Clang")
    add_compile_options($<$<COMPILE_LANGUAGE:CXX>:-fms-extensions> $<$<COMPILE_LANGUAGE:CXX>:-Wno-c++11-narrowing>
                        $<$<COMPILE_LANGUAGE:CXX>:-Wno-register> $<$<COMPILE_LANGUAGE:CXX>:-Wno-address-of-temporary>)
endif()
if(BOB_MACOS)
    add_compile_definitions(BOB_MACOS GL_SILENCE_DEPRECATION)
    set(BOB_BREW_PREFIX "/opt/homebrew" CACHE PATH "Homebrew prefix (macOS)")
    set(BOB_OPENAL_PREFIX "${BOB_BREW_PREFIX}/opt/openal-soft" CACHE PATH "openal-soft prefix (macOS)")
    if(APPLE)
        include_directories(AFTER ${CMAKE_SOURCE_DIR}/SRC/compat/mac)
        include_directories(${BOB_OPENAL_PREFIX}/include ${BOB_BREW_PREFIX}/include ${BOB_BREW_PREFIX}/include/SDL2)
    endif()
endif()

option(BOB_ASAN "Build with AddressSanitizer (heap-corruption diagnostics)" OFF)
if(BOB_ASAN)
    add_compile_options($<$<COMPILE_LANGUAGE:C,CXX>:-fsanitize=address>
                        $<$<COMPILE_LANGUAGE:C,CXX>:-fsanitize-recover=address>
                        $<$<COMPILE_LANGUAGE:C,CXX>:-g>
                        $<$<COMPILE_LANGUAGE:C,CXX>:-fno-omit-frame-pointer>)
    add_link_options(-fsanitize=address)
endif()

set(BOB_SRC ${CMAKE_SOURCE_DIR}/SRC)
if(BOB_WIN64)
    file(GLOB BOB_WIN_SDL2 ${BOB_WIN_DEPS}/sdl2/SDL2-*/x86_64-w64-mingw32)
    file(GLOB BOB_WIN_OPENAL ${BOB_WIN_DEPS}/openal/openal-soft-*-bin)
    file(GLOB BOB_WIN_FLUID ${BOB_WIN_DEPS}/fluidsynth/fluidsynth-*-win10-x64*)
    include_directories(SYSTEM ${BOB_WIN_SDL2}/include ${BOB_WIN_SDL2}/include/SDL2 ${BOB_WIN_OPENAL}/include ${BOB_WIN_FLUID}/include)
    add_compile_definitions(BOB_WIN64 SDL_MAIN_HANDLED NOMINMAX __USE_MINGW_ACCESS)
    include_directories(AFTER ${BOB_SRC}/compat/win64)
elseif(BOB_ARCH64 AND NOT BOB_MACOS AND NOT EXISTS /usr/include/x86_64-linux-gnu/SDL2/_real_SDL_config.h AND
   EXISTS /usr/include/i386-linux-gnu/SDL2/_real_SDL_config.h)
    file(COPY /usr/include/i386-linux-gnu/SDL2/_real_SDL_config.h DESTINATION ${CMAKE_BINARY_DIR}/sysinc64/SDL2)
    add_compile_options($<$<COMPILE_LANGUAGE:C,CXX>:-idirafter${CMAKE_BINARY_DIR}/sysinc64>
                        $<$<COMPILE_LANGUAGE:C,CXX>:-idirafter/usr/include/SDL2>)
endif()

add_compile_definitions(
    BOB_LINUX _LINUX
    FF_LINUX
    stricmp=strcasecmp strnicmp=strncasecmp strcmpi=strcasecmp strcmpni=strncasecmp
)

add_compile_options(
    $<$<COMPILE_LANGUAGE:C,CXX>:-fpermissive>
    $<$<COMPILE_LANGUAGE:C,CXX>:-fno-strict-aliasing>
    $<$<COMPILE_LANGUAGE:C,CXX>:-fno-delete-null-pointer-checks>
    "$<$<COMPILE_LANGUAGE:C,CXX>:SHELL:-include ${CMAKE_SOURCE_DIR}/SRC/compat/port_sysheaders.h>"
    $<$<COMPILE_LANGUAGE:C,CXX>:-ffp-contract=off>
    $<$<COMPILE_LANGUAGE:C,CXX>:-w>
    $<$<COMPILE_LANGUAGE:CXX>:-Wno-write-strings>
)

include_directories(${BOB_SRC}/compat ${BOB_SRC}/H)

find_package(Threads REQUIRED)

add_compile_definitions(BOB_ONEDEF)
add_subdirectory(SRC)
if(BOB_WIN64)
    add_library(bob_winposix STATIC ${BOB_SRC}/compat/port_win.cpp)
    set_property(TARGET bob_winposix PROPERTY INCLUDE_DIRECTORIES "")
    set_property(TARGET bob_winposix PROPERTY COMPILE_OPTIONS -O2 -w)
    set_property(TARGET bob_winposix PROPERTY COMPILE_DEFINITIONS "")
endif()
if(BOB_WIN64)
    target_compile_definitions(bob_compat PRIVATE BOB_NO_OPENSSL=1)
elseif(BOB_ARCH64 AND NOT APPLE AND CMAKE_SYSTEM_PROCESSOR MATCHES "x86_64|AMD64")
    find_package(OpenSSL 3.2 COMPONENTS Crypto)
    if(OpenSSL_FOUND)
        target_link_libraries(bob_compat PUBLIC OpenSSL::Crypto)
    elseif(EXISTS /usr/include/argon2.h AND EXISTS /usr/include/openssl/kdf.h)
        find_package(OpenSSL 3.0 REQUIRED COMPONENTS Crypto)
        target_compile_definitions(bob_compat PRIVATE BOB_LIBARGON2=1)
        target_link_libraries(bob_compat PUBLIC OpenSSL::Crypto argon2)
    else()
        target_compile_definitions(bob_compat PRIVATE BOB_NO_OPENSSL=1)
    endif()
else()
    target_compile_definitions(bob_compat PRIVATE BOB_NO_OPENSSL=1)
endif()
add_subdirectory(SRC/replaylab)

add_custom_target(check_notes_sync ALL
    COMMAND bash ${CMAKE_SOURCE_DIR}/tools/check_notes_sync.sh
    WORKING_DIRECTORY ${CMAKE_SOURCE_DIR}
    COMMENT "Checking shared lessons doc is in sync with the MiG Alley port")

set(BOB_MODULE_LIBS
    bob_compat bob_math bob_lib3d bob_aircraft bob_general bob_files
    bob_input bob_missman bob_3d bob_ai bob_movecode bob_model
    bob_hardware bob_comms bob_mfc bob_bfields bob_rlistbox)
if(BOB_WIN64)
    list(APPEND BOB_MODULE_LIBS bob_winposix)
endif()
if(BOB_MACOS)
    if(APPLE)
        set(BOB_SYSLIBS -L${BOB_OPENAL_PREFIX}/lib -L${BOB_BREW_PREFIX}/lib -lSDL2 -lopenal -lfluidsynth "-framework OpenGL")
    else()
        set(BOB_SYSLIBS -lSDL2 -lGL -lopenal -lfluidsynth)
    endif()
elseif(BOB_WIN64)
    set(BOB_SYSLIBS ${BOB_WIN_SDL2}/lib/libSDL2.dll.a ${BOB_WIN_OPENAL}/libs/Win64/libOpenAL32.dll.a
        ${BOB_WIN_FLUID}/bin/libfluidsynth-3.dll opengl32 ws2_32 iphlpapi winmm dbghelp)
elseif(BOB_ARCH64)
    set(BOB_SYSLIBS -lGL)
    foreach(l SDL2-2.0 openal fluidsynth)
        file(GLOB BOB_LIB64_${l} /usr/lib/x86_64-linux-gnu/lib${l}.so.[0-9]*)
        list(GET BOB_LIB64_${l} 0 BOB_LIB64_${l}_ONE)
        list(APPEND BOB_SYSLIBS ${BOB_LIB64_${l}_ONE})
    endforeach()
else()
    set(BOB_SYSLIBS -L/usr/lib/i386-linux-gnu -lSDL2 -lGL -lopenal -lfluidsynth)
endif()
add_executable(bob ${BOB_SRC}/compat/bob_main.cpp ${BOB_SRC}/compat/bob_newfill.cpp)
option(BOB_DETMATH "PORT64-P2: deterministic vendored libm for the simulation (OFF = system libm)" ON)
if(BOB_DETMATH)
    file(GLOB BOB_DETMATH_MUSL ${BOB_SRC}/compat/detmath/musl/*.c)
    add_library(bob_detmath STATIC ${BOB_DETMATH_MUSL} ${BOB_SRC}/compat/detmath/madet_wrap.c)
    if(BOB_X86)
        target_compile_options(bob_detmath PRIVATE -O2 -std=gnu99 -msse2 -mfpmath=sse -ffp-contract=off -fno-math-errno -w)
    else()
        target_compile_options(bob_detmath PRIVATE -O2 -std=gnu99 -ffp-contract=off -fno-math-errno -w)
    endif()
    target_compile_definitions(bob_detmath PRIVATE MADET_OPTOUT_ENV="BOB_LIBM_SYSTEM")
    set_source_files_properties(${BOB_SRC}/compat/detmath/madet_wrap.c PROPERTIES COMPILE_OPTIONS "-D_GNU_SOURCE")
    target_include_directories(bob_detmath PRIVATE ${BOB_SRC}/compat/detmath/musl)
    set_source_files_properties(${BOB_DETMATH_MUSL} PROPERTIES COMPILE_OPTIONS "-include;${BOB_SRC}/compat/detmath/madet_rename.h")
    if(APPLE)
        target_link_libraries(bob -Wl,-force_load,$<TARGET_FILE:bob_detmath> bob_detmath dl)
    elseif(BOB_WIN64)
        target_link_libraries(bob -Wl,--whole-archive bob_detmath -Wl,--no-whole-archive)
    else()
        target_link_libraries(bob -Wl,--whole-archive bob_detmath -Wl,--no-whole-archive dl)
    endif()
endif()
if(APPLE)
    # the game's packed (#pragma pack) tables hold pointers that are not on 8-byte boundaries; chained fixups refuse them
    target_link_libraries(bob -Wl,-no_fixup_chains)
    foreach(l ${BOB_MODULE_LIBS})
        target_link_libraries(bob -Wl,-force_load,$<TARGET_FILE:${l}> ${l})
    endforeach()
    target_link_libraries(bob replaylab_view ${BOB_SYSLIBS} Threads::Threads m)
elseif(BOB_WIN64)
    set(BOB_WIN_REV ${BOB_MODULE_LIBS})
    list(REVERSE BOB_WIN_REV)
    foreach(l ${BOB_WIN_REV})
        target_sources(bob PRIVATE "$<LIST:REVERSE,$<TARGET_OBJECTS:${l}>>")
        add_dependencies(bob ${l})
    endforeach()
    target_link_libraries(bob replaylab_view ${BOB_SYSLIBS} Threads::Threads m)
else()
target_link_libraries(bob
    -Wl,--whole-archive ${BOB_MODULE_LIBS} -Wl,--no-whole-archive
    replaylab_view
    ${BOB_SYSLIBS}
    Threads::Threads m)
endif()
