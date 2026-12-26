# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
add_library(bob_missman STATIC
    DEBRIEF.CPP
    INTRMISS.CPP
    NODEBOB.CPP
    NODEKILL.CPP
    ONEMISS.CPP
    PEACMISS.CPP
    SO51MISS.CPP
    PACKAGES.CPP
    SAVEGAME.CPP
    UIMSG.CPP
    FORMATN.CPP
    MISSINIT.CPP
    SQDDIARY.CPP
)
target_include_directories(bob_missman PUBLIC ${BOB_SRC}/compat ${BOB_SRC}/H)
