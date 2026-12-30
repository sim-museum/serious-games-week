// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
int chown(const char*p,int u,int g){return 0;}
int lchown(const char*p,int u,int g){return 0;}
int fchown(int f,int u,int g){return 0;}
int fchownat(int d,const char*p,int u,int g,int l){return 0;}
int setgroups(unsigned long n,const void*l){return 0;}
int initgroups(const char*u,int g){return 0;}
