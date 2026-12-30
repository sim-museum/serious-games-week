# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
add_library(bob_rlistbox STATIC
    RLISTBXC.CPP
    ${BOB_SRC}/RCOMBO/RCOMBOC.CPP
    ${BOB_SRC}/RSTATIC/RSTATICC.CPP
    ${BOB_SRC}/RBUTTON/RBUTTONC.CPP
    ${BOB_SRC}/REDIT/REDITCTL.CPP
    ${BOB_SRC}/RRADIO/RRADIOC.CPP
    ${BOB_SRC}/REDTBT/REDTBTC.CPP
    ${BOB_SRC}/RSPINBUT/RSPINBTC.CPP
    ${BOB_SRC}/RTABS/RTABSCTL.CPP
    bob_ole.cpp
    bob_ole_rlistbox.cpp
    ${BOB_SRC}/RCOMBO/bob_ole_rcombo.cpp
    ${BOB_SRC}/RSTATIC/bob_ole_rstatic.cpp
    ${BOB_SRC}/RBUTTON/bob_ole_rbutton.cpp
    ${BOB_SRC}/REDIT/bob_ole_redit.cpp
    ${BOB_SRC}/RRADIO/bob_ole_rradio.cpp
    ${BOB_SRC}/REDTBT/bob_ole_redtbt.cpp
    ${BOB_SRC}/RSPINBUT/bob_ole_rspinbut.cpp
    ${BOB_SRC}/RSCRLBAR/RSCRLBRC.CPP
    ${BOB_SRC}/RSCRLBAR/bob_ole_rscrlbar.cpp
    ${BOB_SRC}/RTABS/bob_ole_rtabs.cpp
    ${BOB_SRC}/RBUTTON/GETFILE.CPP
    ${BOB_SRC}/MFC/GETSHADW.CPP
    ${BOB_SRC}/MFC/GETRESRC.CPP
)
target_include_directories(bob_rlistbox PUBLIC
    ${BOB_SRC}/compat ${BOB_SRC}/H ${BOB_SRC}/MFC ${BOB_SRC}/RLISTBOX ${BOB_SRC}/RCOMBO ${BOB_SRC}/RSTATIC ${BOB_SRC}/RBUTTON ${BOB_SRC}/REDIT ${BOB_SRC}/RRADIO ${BOB_SRC}/REDTBT ${BOB_SRC}/RSPINBUT ${BOB_SRC}/RSCRLBAR)
set_source_files_properties(${BOB_SRC}/RBUTTON/GETFILE.CPP PROPERTIES
    COMPILE_DEFINITIONS "BOB_SRC_DIR=\"${BOB_SRC}\"")
