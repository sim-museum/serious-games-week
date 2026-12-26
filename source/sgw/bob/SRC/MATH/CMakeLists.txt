# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
if(BOB_ARCH64)
    add_library(bob_math STATIC MATH.CPP MATRIX.CPP matr_c.cpp)
else()
    add_library(bob_math STATIC MATH.CPP MATRIX.CPP matr_c.cpp matrasm.nasm)
endif()
target_include_directories(bob_math PUBLIC
    ${BOB_SRC}/compat
    ${BOB_SRC}/H
)
