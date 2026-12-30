# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
add_library(bob_files STATIC
    DOSFILE.CPP
    LOADLIST.CPP
    DISKIO.CPP
    LOADLIB.CPP
    WINFILE.CPP
    FILEMAN.CPP
)
target_include_directories(bob_files PUBLIC ${BOB_SRC}/compat ${BOB_SRC}/H)
