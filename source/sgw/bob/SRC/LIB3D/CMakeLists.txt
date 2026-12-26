# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
add_library(bob_lib3d STATIC
    ALLOC.C
    RADIX.C
    L3DGUID.CPP
    GETDXVER.CPP
    LIB3D.CPP
    ${BOB_SRC}/3D/MONOTXT.CPP
)
target_include_directories(bob_lib3d PUBLIC
    ${BOB_SRC}/compat
    ${BOB_SRC}/H
    ${CMAKE_CURRENT_SOURCE_DIR}
)
