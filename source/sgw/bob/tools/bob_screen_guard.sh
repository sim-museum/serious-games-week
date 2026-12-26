# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
if [ -z "${GATES_ON_PO_SCREEN:-}" ] && [ -z "${BOB_GATES_IN_CAGE:-}" ]; then
  unset WAYLAND_DISPLAY DISPLAY
fi
