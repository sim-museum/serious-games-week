# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
add_library(bob_aircraft STATIC
    AIRCRAFT.CPP
    CD_BOB.CPP
    DT_BF109.CPP
    DT_BF110.CPP
    DT_HURRI.CPP
    DT_JU87B.CPP
    DT_OTHER.CPP
    DT_SPITF.CPP
)
if(TRUE)
    set_source_files_properties(CD_BOB.CPP DT_BF109.CPP DT_BF110.CPP DT_HURRI.CPP DT_JU87B.CPP DT_OTHER.CPP DT_SPITF.CPP
                                PROPERTIES HEADER_FILE_ONLY ON)
endif()
target_include_directories(bob_aircraft PUBLIC
    ${BOB_SRC}/compat
    ${BOB_SRC}/H
)
