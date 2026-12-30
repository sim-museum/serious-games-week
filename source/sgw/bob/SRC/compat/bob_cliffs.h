// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_CLIFFS_H
#define BOB_CLIFFS_H
#ifdef __cplusplus
extern "C" {
#endif
int  bob_cliffs_on(void);
int  bob_cliffs_height_cm(long x_cm, long z_cm, long* m_cm);
long bob_cliffs_block_max_cm(int xb, int zb);
long bob_cliffs_ground_cm(long x_cm, long z_cm, long g_cm);
#define CLIFF_TRI_FLOATS 25
int  bob_cliffs_block_tris(int xb, int zb, int lod, const float** tri);
#define CLIFF_IMG_W 256
#define CLIFF_IMG_H 512
void bob_cliffs_chalk_image(unsigned char* body, unsigned char* pal);
int  bob_cliffs_face_near(long x_cm, long z_cm, long r_cm);
int  bob_cliffs_block_has(int xb, int zb);
void bob_cliffs_selftest(int npb, long* nIn, long* nMis, long* worstCm);
void bob_cliffs_count(int ntri);
#ifdef __cplusplus
}
#endif
#endif
