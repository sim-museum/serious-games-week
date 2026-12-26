// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_SCENERY_H
#define BOB_SCENERY_H
#ifdef __cplusplus
extern "C" {
#endif
int  bob_scenery_hides_woods(void);
int  bob_scenery_hides_towns(void);
int  bob_sim_towns_flat(void);
void bob_scenery_exclude_buildings(double u_m, double v_m, double radius_m);
void bob_scenery_arm(void);
void bob_scenery_endscene(int usew, float zfactor, const float* p16);
void bob_scenery_depth_sample(const float* xyzrhw, int land);
int  bob_scenery_trace_on(void);
int  bob_scenery_ground_cm(long x, long z, long* alt_cm, unsigned char* type);

struct BobScnState {
	long  lookFrame, frameNo;
	float R[9];
	float p11, p22, p34, p44;
	float sx, sy, cx, cy;
	double vx, vy, vz;
	float sun[3];
	int   scrW, scrH, inRT;
	float fogStart, fogEnd, fogDensity, fogColor[3];
	int   fogMode, fogOn;
	int   lookParts; float lookVis;
};
int  bob_video_scenery_state(struct BobScnState* s);
#ifdef __cplusplus
}
#endif
#endif
