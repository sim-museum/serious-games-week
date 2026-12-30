# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
add_library(bob_input STATIC
    ANALOGUE.CPP
    KEYLIST.CPP
)
if(TRUE)
    set_source_files_properties(KEYLIST.CPP PROPERTIES HEADER_FILE_ONLY ON)
endif()
target_include_directories(bob_input PUBLIC ${BOB_SRC}/compat ${BOB_SRC}/H)
