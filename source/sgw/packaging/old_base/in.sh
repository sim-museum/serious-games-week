#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
G="${OLD_BASE:?the folder with jammy/ wt/ build/ third/}"; H="$HOME"
mkdir -p $G/jammy$H/{sgw,bob,.cargo,.rustup} $G/jammy/b $G/jammy/third
exec bwrap --unshare-user --unshare-pid --unshare-net --uid 1000 --gid 1000 --ro-bind $G/jammy / --dev /dev --proc /proc --tmpfs /tmp \
  --bind $G/wt/sgw $H/sgw --bind $G/wt/bob $H/bob --bind $G/build /b --bind $G/third /third --ro-bind $H/.cargo $H/.cargo --ro-bind $H/.rustup $H/.rustup \
  --clearenv --setenv SGW_RELEASE "${SGW_RELEASE:-}" --setenv HOME $H --setenv PATH $H/.cargo/bin:/usr/bin:/bin:/usr/sbin:/sbin --setenv CARGO_NET_OFFLINE true --setenv LANG C.UTF-8 \
  --setenv CC gcc-12 --setenv CXX g++-12 --die-with-parent --chdir /b "$@"
