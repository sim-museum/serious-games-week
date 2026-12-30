#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -e
here=$(cd "$(dirname "$0")/.." && pwd); out=${1:?out dir}
(cd "$here" && cargo build --release --target x86_64-pc-windows-gnu -p vu_view)
mkdir -p "$out/assets"
cp "$here/target/x86_64-pc-windows-gnu/release/vancouver-ultimate.exe" "$out/"
x86_64-w64-mingw32-strip "$out/vancouver-ultimate.exe"
(cd "$here/../assets" && tar cf - --exclude='*.import' --exclude='*.uid' fonts players) | tar xf - -C "$out/assets"
printf '@echo off\r\nstart "" "%%~dp0vancouver-ultimate.exe" --fullscreen %%*\r\n' > "$out/handheld.bat"
