// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <stdio.h>
#include "bob_gpuwarn_logic.h"

static int g_fail = 0;
static void check(bool ok, const char* what) { printf("%s %s\n", ok ? "ok  " : "FAIL", what); if (!ok) g_fail++; }

static BobGpuWarnFrame fr(double dt, bool flying = true, bool paused = false, bool loading = false, bool fv = true, bool sw = false) {
	BobGpuWarnFrame f; f.dt = dt; f.flying = flying; f.paused = paused; f.loading = loading; f.focusedVisible = fv; f.software = sw; return f;
}
static int run(BobGpuWarnWatch& w, double fps, double secs, bool paused = false, bool loading = false, bool fv = true, bool sw = false) {
	int fired = BobGpuWarnWatch::NONE;
	for (double t = 0; t < secs; t += 1.0 / fps) { int c = w.step(fr(1.0 / fps, true, paused, loading, fv, sw)); if (c && !fired) fired = c; }
	return fired;
}

int main() {
	check(BobGpuWarnWatch::isSoftwareRenderer("llvmpipe (LLVM 17.0.6, 256 bits)"), "llvmpipe is software");
	check(BobGpuWarnWatch::isSoftwareRenderer("Mesa softpipe"), "softpipe is software");
	check(BobGpuWarnWatch::isSoftwareRenderer("SWRAST"), "swrast (any case) is software");
	check(BobGpuWarnWatch::isSoftwareRenderer("Apple Software Rasterizer"), "Software Rasterizer is software");
	check(!BobGpuWarnWatch::isSoftwareRenderer("NVIDIA GeForce RTX 3060/PCIe/SSE2"), "a real GPU is not software");
	check(!BobGpuWarnWatch::isSoftwareRenderer(0), "no renderer string is not software");

	{ BobGpuWarnWatch w; check(run(w, 60, 30) == 0 && !w.showing(), "60 fps for 30 s: no warning"); }
	{ BobGpuWarnWatch w; check(run(w, 5, 2) == 0, "5 fps for 2 s: not yet (settling)");
	  check(run(w, 5, 7) == BobGpuWarnWatch::LOW_FPS && w.showing(), "5 fps for 9 s in all: low-fps warning");
	  check(w.windowFps() > 4.5 && w.windowFps() < 5.5, "the window fps it reports is about 5"); }
	{ BobGpuWarnWatch w; check(run(w, 1, 60, false, false, false) == 0 && !w.showing(), "1 fps unfocused/occluded for 60 s: no warning"); }
	{ BobGpuWarnWatch w; check(run(w, 4, 60, true) == 0, "4 fps while paused: no warning"); }
	{ BobGpuWarnWatch w; check(run(w, 4, 60, false, true) == 0, "4 fps while loading: no warning"); }
	{ BobGpuWarnWatch w; int fired = 0;
	  for (int i = 0; i < 20; i++) { fired |= w.step(fr(3.0)); fired |= run(w, 60, 4); }
	  check(fired == 0, "60 fps with a 3 s stall every 4 s: no warning (gaps > 2 s reset)"); }
	{ BobGpuWarnWatch w; int fired = 0;
	  for (int i = 0; i < 20; i++) { fired |= run(w, 4, 3); fired |= w.step(fr(0.25, true, false, false, false)); }
	  check(fired == 0, "4 fps but focus lost every 3 s: no warning (timer resets)"); }
	{ BobGpuWarnWatch w; check(w.step(fr(0.016, true, false, false, true, true)) == BobGpuWarnWatch::SOFTWARE, "software renderer: warning on the first flight frame");
	  check(w.cause() == BobGpuWarnWatch::SOFTWARE, "cause is SOFTWARE");
	  w.dismiss(); check(!w.showing() && w.dismissed(), "dismissed: hidden");
	  check(run(w, 4, 30, false, false, true, true) == 0 && !w.showing(), "dismissed: not again that flight (software or low fps)");
	  w.step(fr(0.016, false)); check(!w.dismissed(), "leaving the flight resets");
	  check(w.step(fr(0.016, true, false, false, true, true)) == BobGpuWarnWatch::SOFTWARE, "next flight: shown again"); }
	{ BobGpuWarnWatch w; check(w.step(fr(0.016, false, false, false, true, true)) == 0, "software but not flying (menus): no warning"); }
	{ BobGpuWarnWatch w; run(w, 60, 3); check(run(w, 7.5, 12) == BobGpuWarnWatch::LOW_FPS, "7.5 fps: warning (under 8)"); }
	{ BobGpuWarnWatch w; check(run(w, 9, 30) == 0, "9 fps: no warning (8 or more)"); }

	printf(g_fail ? "%d FAILED\n" : "ALL OK\n", g_fail);
	return g_fail ? 1 : 0;
}
