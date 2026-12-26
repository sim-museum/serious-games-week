# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
unset XDG_CONFIG_HOME XDG_DATA_HOME XDG_CACHE_HOME XDG_STATE_HOME SGW_HOME SGW_ROOT BOB_HOME BOB_PLAYER_DIR SGW_BOB_RUN KRAMNIK_ENGINE GO_KATAGO_BUILD
export BOB_JOY=none BOB_HEADTRACK=0
export SGW_LOG=verbose
cd "$WINEPREFIX/drive_c/${SGW_WIN_DIR:-$(cd "$WINEPREFIX/drive_c" && ls -dt SGW-* | head -1)}"
export WGPU_BACKEND=vulkan
