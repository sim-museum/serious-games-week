# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set(CMAKE_SYSTEM_NAME Linux)
list(APPEND CMAKE_TRY_COMPILE_PLATFORM_VARIABLES BOB_ARM64_SYSROOT BOB_ARM64_XINC)
set(CMAKE_SYSTEM_PROCESSOR aarch64)
set(CMAKE_C_COMPILER clang)
set(CMAKE_CXX_COMPILER clang++)
set(CMAKE_C_COMPILER_TARGET aarch64-linux-gnu)
set(CMAKE_CXX_COMPILER_TARGET aarch64-linux-gnu)
set(CMAKE_SYSROOT ${BOB_ARM64_SYSROOT})
set(CMAKE_C_FLAGS_INIT "-fsigned-char -idirafter ${BOB_ARM64_XINC}")
set(CMAKE_CXX_FLAGS_INIT "-fsigned-char -idirafter ${BOB_ARM64_XINC} -ferror-limit=0")
set(CMAKE_TRY_COMPILE_TARGET_TYPE STATIC_LIBRARY)
set(CMAKE_FIND_ROOT_PATH_MODE_PROGRAM NEVER)
set(BOB_MACOS_LIKE ON CACHE BOOL "compile the macOS code paths (arm64 check)" FORCE)
