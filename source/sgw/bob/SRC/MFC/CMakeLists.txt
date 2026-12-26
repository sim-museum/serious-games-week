# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
add_library(bob_mfc STATIC
    _MFC.CPP
    _AFX.CPP
    _RAF.CPP
    _LW.CPP
    _SA.CPP
    _TOOL.CPP
    _FULL.CPP
    STUB3D.CPP
    BOBFRAG.CPP
    RMDLDLG.CPP
)
if(TRUE)
    set_source_files_properties(BOBFRAG.CPP RMDLDLG.CPP PROPERTIES HEADER_FILE_ONLY ON)
endif()
target_include_directories(bob_mfc PUBLIC ${BOB_SRC}/compat ${BOB_SRC}/H ${BOB_SRC}/MFC)
