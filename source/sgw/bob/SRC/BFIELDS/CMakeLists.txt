# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
add_library(bob_bfields STATIC
    _BFIE.CPP
    BOBROUTES.CPP
)
target_include_directories(bob_bfields PUBLIC ${BOB_SRC}/compat ${BOB_SRC}/H)
