# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. /b/env.sh; J=4; mkdir -p /b/log /b/inst; git config --global --add safe.directory '*' 2>/dev/null || { export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=safe.directory GIT_CONFIG_VALUE_0='*'; }
p_fsf(){ cd /third/fsf/src && make -j$J build ARCH=x86-64-modern COMP=gcc COMPCXX=g++-12 && strip --strip-debug -o /b/inst/fairy-stockfish-kramnik stockfish; }
p_lc0o(){ rm -rf /b/lc0-ocl; p_lc0; }
p_lc0(){ rm -rf /b/lc0-cpu; cd /third/lc0; local a="['-DLC0_KRAMNIK','-march=x86-64-v3','-mtune=generic']"
  mkdir -p /third/ocl-sdk/lib; ln -sf /usr/lib/x86_64-linux-gnu/libOpenCL.so.1 /third/ocl-sdk/lib/libOpenCL.so
  CXXFLAGS="$PM" meson setup /b/lc0-cpu --wrap-mode=nodownload --buildtype release -Dgtest=false -Dnative_arch=false "-Dcpp_args=$a" -Dopencl=false -Dcudnn=false -Dplain_cuda=false -Ddx=false -Donednn=false &&
  ninja -C /b/lc0-cpu -j$J && cp /b/lc0-cpu/lc0 /b/inst/lc0-kramnik &&
  CXXFLAGS="$PM" meson setup /b/lc0-ocl --wrap-mode=nodownload --buildtype release -Dgtest=false -Dnative_arch=false "-Dcpp_args=$a" -Dopencl=true -Dopencl_include=/third/ocl-sdk/include -Dopencl_libdirs=/third/ocl-sdk/lib -Dcudnn=false -Dplain_cuda=false -Ddx=false -Donednn=false &&
  ninja -C /b/lc0-ocl -j$J && cp /b/lc0-ocl/lc0 /b/inst/lc0-kramnik-opencl; }
p_kata(){ mkdir -p /b/kata && cd /b/kata && cmake /third/KataGo/cpp -DUSE_BACKEND=EIGEN -DUSE_AVX2=1 -DNO_LIBZIP=1 -DCMAKE_BUILD_TYPE=Release -DCMAKE_CXX_FLAGS="$PM" && make -j$J && cp katago /b/inst/katago-cpu; }
p_sdl(){ mkdir -p /b/sdl && cd /b/sdl && CFLAGS="-O2 $PM" /third/SDL2-2.32.10/configure --prefix=/usr --libdir=/usr/lib/x86_64-linux-gnu --disable-static --disable-rpath --enable-pulseaudio-shared --enable-alsa-shared --enable-wayland-shared --enable-x11-shared --enable-pipewire-shared --enable-libdecor-shared && make -j$J && make install DESTDIR=/b/inst/sdl; }
p_al(){ cmake -S /third/openal-soft-1.25.2 -B /b/al -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX=/usr -DCMAKE_INSTALL_LIBDIR=lib/x86_64-linux-gnu -DALSOFT_EXAMPLES=OFF -DALSOFT_UTILS=OFF -DCMAKE_C_FLAGS="$PM" -DCMAKE_CXX_FLAGS="$PM" && ninja -C /b/al -j$J && DESTDIR=/b/inst/al ninja -C /b/al install; }
p_ht(){ export OUT=/b HT_SRC=/third/linuxtrack; sed 's/make -j"$(nproc)"/make -j4/' $S/packaging/headtracker_build.sh > /b/ht_build.sh; sed -i "s#^SGW=.*#SGW=$S#" /b/ht_build.sh; CC=gcc-12 bash /b/ht_build.sh /b/inst/headtrack; }
p_ocv(){ local T=/third
  cmake -S $T/opencv-4.12.0 -B /b/ocv -G Ninja -DCMAKE_BUILD_TYPE=Release -DCMAKE_INSTALL_PREFIX=/sgw-opencv -DBUILD_LIST=core,imgproc,imgcodecs,videoio,calib3d,features2d,flann,highgui,video \
   -DWITH_FFMPEG=OFF -DWITH_GSTREAMER=OFF -DWITH_IPP=OFF -DWITH_OPENCL=OFF -DWITH_TBB=OFF -DWITH_OPENMP=OFF -DWITH_GTK=OFF -DWITH_QT=OFF -DWITH_V4L=ON -DWITH_ITT=OFF -DWITH_TIFF=OFF -DWITH_WEBP=OFF -DWITH_OPENJPEG=OFF -DWITH_JASPER=OFF -DWITH_OPENEXR=OFF -DWITH_LAPACK=OFF -DWITH_EIGEN=OFF -DWITH_PROTOBUF=OFF -DWITH_ADE=OFF -DWITH_VA=OFF -DWITH_1394=OFF -DWITH_OBSENSOR=OFF \
   -DBUILD_JPEG=ON -DBUILD_PNG=ON -DBUILD_ZLIB=ON -DBUILD_TESTS=OFF -DBUILD_PERF_TESTS=OFF -DBUILD_EXAMPLES=OFF -DBUILD_opencv_apps=OFF -DBUILD_opencv_python3=OFF -DBUILD_JAVA=OFF -DCPU_BASELINE=SSE3 \
   -DCMAKE_C_FLAGS=-ffile-prefix-map=/third=/third-party -DCMAKE_CXX_FLAGS=-ffile-prefix-map=/third=/third-party && ninja -C /b/ocv -j$J && DESTDIR=/b/inst/ocv ninja -C /b/ocv install; }
p_ot(){ local X=/third/onnxruntime-linux-x64-1.23.2 F="-O3 -march=x86-64-v2 -mtune=generic -DNDEBUG $PM"
  cmake -S /third/opentrack -B /b/ot -G Ninja -DCMAKE_BUILD_TYPE=RELEASE -D__otr_compile_flags_set=TRUE -DCMAKE_C_FLAGS=-Wall -DCMAKE_CXX_FLAGS=-Wall "-DCMAKE_C_FLAGS_RELEASE=$F" "-DCMAKE_CXX_FLAGS_RELEASE=$F" -DCMAKE_INSTALL_PREFIX=/b/otb/build/ot-install \
   -DONNXRuntime_DIR=$X -DONNXRuntime_INCLUDE_DIR=$X/include -DONNXRuntime_LIBRARY=$X/lib/libonnxruntime.so -DOpenCV_DIR=/b/inst/ocv/sgw-opencv/lib/cmake/opencv4 && ninja -C /b/ot -j$J install; }
p_otb(){ export OPENTRACK_TOP=/b/otb; mkdir -p /b/otb/build/opencv-dest /b/otb/src/ext; cp -a /b/inst/ocv/sgw-opencv /b/otb/build/opencv-dest/; cp -a /third/onnxruntime-linux-x64-1.23.2 /b/otb/src/ext/; cp -a /third/ot-files /b/otb/files; bash $S/packaging/opentrack/make-bundle.sh; }
for p in "$@"; do s=$SECONDS; ( set -eo pipefail; p_$p ) > /b/log/$p.log 2>&1 && r=ok || r=FAILED; echo "$p $r $((SECONDS-s))s"; done
