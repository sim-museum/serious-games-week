// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_GPUWARN_LOGIC_H
#define BOB_GPUWARN_LOGIC_H

#include <string.h>
#include <ctype.h>

struct BobGpuWarnFrame {
	double dt;
	bool   flying;
	bool   paused;
	bool   loading;
	bool   focusedVisible;
	bool   software;
};

class BobGpuWarnWatch {
public:
	enum Cause { NONE = 0, SOFTWARE = 1, LOW_FPS = 2 };
	double lowFps, windowSecs, maxGap, settleSecs;

	BobGpuWarnWatch() : lowFps(8.0), windowSecs(5.0), maxGap(2.0), settleSecs(3.0) { resetFlight(); }

	int step(const BobGpuWarnFrame& f) {
		if (!f.flying) { if (wasFlying_) resetFlight(); return NONE; }
		wasFlying_ = true;
		const bool gapOk = f.dt > 0.0 && f.dt <= maxGap;
		if (gapOk && !f.paused && !f.loading) {
			fps_ = fps_ <= 0.0 ? 1.0 / f.dt : fps_ * 0.9 + (1.0 / f.dt) * 0.1;
		}
		if (showing_ || dismissed_) return NONE;
		if (f.software) { showing_ = true; cause_ = SOFTWARE; return SOFTWARE; }
		const bool eligible = gapOk && !f.paused && !f.loading && f.focusedVisible;
		if (!eligible) { winT_ = 0.0; winN_ = 0; if (!gapOk) settled_ = 0.0; return NONE; }
		if (settled_ < settleSecs) { settled_ += f.dt; return NONE; }
		winT_ += f.dt; winN_++;
		if (winT_ >= windowSecs) {
			const double fps = (double)winN_ / winT_;
			winT_ = 0.0; winN_ = 0;
			if (fps < lowFps) { showing_ = true; cause_ = LOW_FPS; lastWindowFps_ = fps; return LOW_FPS; }
		}
		return NONE;
	}
	void dismiss() { if (showing_) { showing_ = false; dismissed_ = true; } }
	bool showing() const { return showing_; }
	bool dismissed() const { return dismissed_; }
	int cause() const { return cause_; }
	double runningFps() const { return fps_; }
	double windowFps() const { return lastWindowFps_; }

	static bool isSoftwareRenderer(const char* r) {
		if (!r) return false;
		static const char* const names[] = { "llvmpipe", "softpipe", "swrast", "software rasterizer" };
		for (unsigned i = 0; i < sizeof(names) / sizeof(names[0]); i++) if (containsNoCase(r, names[i])) return true;
		return false;
	}

private:
	bool showing_, dismissed_, wasFlying_;
	int cause_, winN_;
	double winT_, settled_, fps_, lastWindowFps_;
	void resetFlight() {
		showing_ = dismissed_ = wasFlying_ = false; cause_ = NONE; winN_ = 0;
		winT_ = settled_ = fps_ = lastWindowFps_ = 0.0;
	}
	static bool containsNoCase(const char* hay, const char* needle) {
		const size_t n = strlen(needle);
		for (const char* h = hay; *h; h++) {
			size_t i = 0;
			while (i < n && h[i] && tolower((unsigned char)h[i]) == tolower((unsigned char)needle[i])) i++;
			if (i == n) return true;
		}
		return false;
	}
};

#endif
