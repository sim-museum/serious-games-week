// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdlib.h>
#include <stdio.h>

#ifndef MADET_OPTOUT_ENV
#define MADET_OPTOUT_ENV "MA_LIBM_SYSTEM"
#endif
#define H __attribute__((__visibility__("hidden")))

double madet_sin(double), madet_cos(double), madet_tan(double), madet_asin(double), madet_acos(double),
       madet_atan(double), madet_atan2(double, double), madet_exp(double), madet_log(double),
       madet_pow(double, double), madet_hypot(double, double);

H double madet_sqrt(double x) { return __builtin_sqrt(x); }

static int madet_sys;
typedef double (*d1)(double);
typedef double (*d2)(double, double);
typedef float (*f1)(float);
typedef float (*f2)(float, float);
static d1 s_sin, s_cos, s_tan, s_asin, s_acos, s_atan, s_exp, s_log;
static d2 s_atan2, s_pow, s_hypot;
static f1 s_sinf, s_cosf, s_tanf, s_asinf, s_acosf, s_atanf, s_expf, s_logf;
static f2 s_atan2f, s_powf;

__attribute__((constructor)) static void madet_init(void)
{
	const char* e = getenv(MADET_OPTOUT_ENV);
	if (!e || !*e || *e == '0') return;
#define L(v, n) v = (__typeof__(v))dlsym(RTLD_NEXT, n); if (!v) return
	L(s_sin, "sin"); L(s_cos, "cos"); L(s_tan, "tan"); L(s_asin, "asin"); L(s_acos, "acos"); L(s_atan, "atan");
	L(s_exp, "exp"); L(s_log, "log"); L(s_atan2, "atan2"); L(s_pow, "pow"); L(s_hypot, "hypot");
	L(s_sinf, "sinf"); L(s_cosf, "cosf"); L(s_tanf, "tanf"); L(s_asinf, "asinf"); L(s_acosf, "acosf"); L(s_atanf, "atanf");
	L(s_expf, "expf"); L(s_logf, "logf"); L(s_atan2f, "atan2f"); L(s_powf, "powf");
#undef L
	madet_sys = 1;
	fprintf(stderr, "[detmath] %s: the system libm, not the deterministic one\n", MADET_OPTOUT_ENV);
}

H double sin(double x) { return madet_sys ? s_sin(x) : madet_sin(x); }
H double cos(double x) { return madet_sys ? s_cos(x) : madet_cos(x); }
H double tan(double x) { return madet_sys ? s_tan(x) : madet_tan(x); }
H double asin(double x) { return madet_sys ? s_asin(x) : madet_asin(x); }
H double acos(double x) { return madet_sys ? s_acos(x) : madet_acos(x); }
H double atan(double x) { return madet_sys ? s_atan(x) : madet_atan(x); }
H double atan2(double y, double x) { return madet_sys ? s_atan2(y, x) : madet_atan2(y, x); }
H double exp(double x) { return madet_sys ? s_exp(x) : madet_exp(x); }
H double log(double x) { return madet_sys ? s_log(x) : madet_log(x); }
H double pow(double x, double y) { return madet_sys ? s_pow(x, y) : madet_pow(x, y); }
H double hypot(double x, double y) { return madet_sys ? s_hypot(x, y) : madet_hypot(x, y); }
H double sqrt(double x) { return __builtin_sqrt(x); }

H float sinf(float x) { return madet_sys ? s_sinf(x) : (float)madet_sin(x); }
H float cosf(float x) { return madet_sys ? s_cosf(x) : (float)madet_cos(x); }
H float tanf(float x) { return madet_sys ? s_tanf(x) : (float)madet_tan(x); }
H float asinf(float x) { return madet_sys ? s_asinf(x) : (float)madet_asin(x); }
H float acosf(float x) { return madet_sys ? s_acosf(x) : (float)madet_acos(x); }
H float atanf(float x) { return madet_sys ? s_atanf(x) : (float)madet_atan(x); }
H float atan2f(float y, float x) { return madet_sys ? s_atan2f(y, x) : (float)madet_atan2(y, x); }
H float expf(float x) { return madet_sys ? s_expf(x) : (float)madet_exp(x); }
H float logf(float x) { return madet_sys ? s_logf(x) : (float)madet_log(x); }
H float powf(float x, float y) { return madet_sys ? s_powf(x, y) : (float)madet_pow(x, y); }
H float sqrtf(float x) { return __builtin_sqrtf(x); }

H unsigned long long madet_selfcheck(void)
{
	static const double a[] = { 0.5, 1.0, 2.0, 3.14159, 100.0, -0.75, 1e-3, 12345.678 };
	unsigned long long h = 1469598103934665603ULL;
	for (unsigned i = 0; i < sizeof a / sizeof a[0]; i++) {
		const double v[] = { madet_sin(a[i]), madet_cos(a[i]), madet_tan(a[i]), madet_atan2(a[i], 0.3), madet_exp(a[i] * 0.01),
		                     madet_log(a[i] < 0 ? -a[i] : a[i]), madet_pow(a[i] < 0 ? -a[i] : a[i], 1.37), madet_hypot(a[i], 2.5),
		                     madet_acos(a[i] / 20000.0), madet_asin(a[i] / 20000.0) };
		const unsigned char* b = (const unsigned char*)v;
		for (unsigned j = 0; j < sizeof v; j++) { h ^= b[j]; h *= 1099511628211ULL; }
	}
	return h;
}
