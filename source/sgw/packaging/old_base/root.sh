#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
R="${OLD_BASE:?the folder that holds jammy/}/jammy"
exec bwrap --unshare-user --unshare-pid --uid 0 --gid 0 --bind $R / --dev /dev --proc /proc --tmpfs /tmp --ro-bind /etc/resolv.conf /etc/resolv.conf --clearenv --setenv PATH /usr/sbin:/usr/bin:/sbin:/bin --setenv HOME /root --setenv LD_PRELOAD /opt/nochown.so --setenv DEBIAN_FRONTEND noninteractive --die-with-parent --chdir / "$@"
