// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <stdint.h>
#include <float.h>
#include <math.h>
#if defined(__APPLE__)
#include <machine/endian.h>
#define __BYTE_ORDER BYTE_ORDER
#define __LITTLE_ENDIAN LITTLE_ENDIAN
#define __BIG_ENDIAN BIG_ENDIAN
#else
#include <endian.h>
#endif
#undef __FP_FAST_FMA
#define hidden __attribute__((__visibility__("hidden")))
#define sin madet_sin
#define cos madet_cos
#define tan madet_tan
#define asin madet_asin
#define acos madet_acos
#define atan madet_atan
#define atan2 madet_atan2
#define exp madet_exp
#define log madet_log
#define pow madet_pow
#define hypot madet_hypot
#define sqrt madet_sqrt
#define __sin madet___sin
#define __cos madet___cos
#define __tan madet___tan
#define __rem_pio2 madet___rem_pio2
#define __rem_pio2_large madet___rem_pio2_large
#define __math_oflow madet___math_oflow
#define __math_uflow madet___math_uflow
#define __math_xflow madet___math_xflow
#define __math_invalid madet___math_invalid
#define __math_divzero madet___math_divzero
#define __exp_data madet___exp_data
#define __log_data madet___log_data
#define __pow_log_data madet___pow_log_data
#define __sinl madet___sinl
#define __cosl madet___cosl
#define __tanl madet___tanl
#define __rem_pio2l madet___rem_pio2l
#define __polevll madet___polevll
#define __p1evll madet___p1evll
#define __lgamma_r madet___lgamma_r
#define __lgammaf_r madet___lgammaf_r
#define __expo2 madet___expo2
#define __expo2f madet___expo2f
#define __sindf madet___sindf
#define __cosdf madet___cosdf
#define __tandf madet___tandf
#define __rem_pio2f madet___rem_pio2f
#define __math_xflowf madet___math_xflowf
#define __math_uflowf madet___math_uflowf
#define __math_oflowf madet___math_oflowf
#define __math_divzerof madet___math_divzerof
#define __math_invalidf madet___math_invalidf
#define __math_invalidl madet___math_invalidl
double madet_sqrt(double);
double madet_sin(double), madet_cos(double), madet_tan(double), madet_asin(double), madet_acos(double), madet_atan(double),
       madet_atan2(double, double), madet_exp(double), madet_log(double), madet_pow(double, double), madet_hypot(double, double);
