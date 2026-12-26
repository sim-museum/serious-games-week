// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "STDAFX.H"
#include "dsound.h"
#include <AL/al.h>
#include <AL/alc.h>
#include <stdlib.h>
#include <string.h>
#include <stdio.h>
#include <math.h>

static int al_trace() { static int t=-1; if(t<0) t=getenv("BOB_TRACE_SND")?1:0; return t; }
#define SLOG(...) do{ if(al_trace()) fprintf(stderr,"[snd] " __VA_ARGS__); }while(0)

static ALCdevice*  g_alDev = 0;
static ALCcontext* g_alCtx = 0;
static int al_init() {
	if (g_alCtx) return 1;
	if (getenv("BOB_NOSOUND")) return 0;
	g_alDev = alcOpenDevice(NULL);
	if (!g_alDev) { SLOG("alcOpenDevice failed -> silent\n"); return 0; }
	g_alCtx = alcCreateContext(g_alDev, NULL);
	if (!g_alCtx) { alcCloseDevice(g_alDev); g_alDev=0; SLOG("alcCreateContext failed\n"); return 0; }
	alcMakeContextCurrent(g_alCtx);
	ALfloat ori[6] = {0,0,-1, 0,1,0};
	alListener3f(AL_POSITION,0,0,0); alListenerfv(AL_ORIENTATION,ori);
	SLOG("OpenAL up: device=%s\n", alcGetString(g_alDev, ALC_DEVICE_SPECIFIER));
	return 1;
}

static ALenum al_format(int ch, int bits) {
	if (ch >= 2) return bits==8 ? AL_FORMAT_STEREO8 : AL_FORMAT_STEREO16;
	return bits==8 ? AL_FORMAT_MONO8 : AL_FORMAT_MONO16;
}

#ifndef AL_SOFT_callback_buffer
typedef ALsizei (AL_APIENTRY*ALBUFFERCALLBACKTYPESOFT)(ALvoid *userptr, ALvoid *sampledata, ALsizei numbytes);
typedef void (AL_APIENTRY *LPALBUFFERCALLBACKSOFT)(ALuint buffer, ALenum format, ALsizei freq, ALBUFFERCALLBACKTYPESOFT callback, ALvoid *userptr);
#endif
extern "C" unsigned int SDL_GetTicks(void);

static LPALBUFFERCALLBACKSOFT p_alBufferCallbackSOFT = 0;
static int deloop_enabled() {
	static int on = -1;
	if (on < 0) {
		const char* e = getenv("BOB_SND_DELOOP");
		on = (e && *e == '0') ? 0 : 1;
		if (on) {
			if (alIsExtensionPresent("AL_SOFT_callback_buffer"))
				p_alBufferCallbackSOFT = (LPALBUFFERCALLBACKSOFT)alGetProcAddress("alBufferCallbackSOFT");
			if (!p_alBufferCallbackSOFT) on = 0;
		}
		SLOG("deloop %s\n", on ? "ON (AL_SOFT_callback_buffer)" : "OFF (BOB_SND_DELOOP=0 or no callback buffers)");
	}
	return on;
}

#define DL_LAYERS 2
#define DL_CANDS  6
struct DLLayer {
	double pos, npos;
	int    seg_left;
	int    xf_i;
	int    xf_lin;
	float  gain;
	float  rdev, rdev_t;
	int    rdev_left;
};
struct DLVoice {
	int    pitch_bits;
	int    reset_to;
	int    head;
	int    dead;
	float* pcm;
	int    n, ch, rate, xf, minseg, maxseg[DL_LAYERS], gap;
	unsigned int rng;
	DLLayer L[DL_LAYERS];
	float  cdev, cdev_t; int cdev_left;
	float  lvl, lvl_t; int lvl_left;
	float  rough, rough_t; int rough_left;
	float  tilt;
	float  lp[2];
	float  lpc;
	unsigned int dead_at;
	DLVoice* next;
};
static DLVoice* g_dlGrave = 0;
static unsigned int g_dlSeed = 0x9E3779B9u;

static inline unsigned int dl_rand(DLVoice* v) { unsigned int x = v->rng; x ^= x << 13; x ^= x >> 17; x ^= x << 5; v->rng = x; return x; }
static inline float dl_uni(DLVoice* v) { return (float)(dl_rand(v) >> 8) * (1.0f / 16777216.0f); }
static inline float dl_sym(DLVoice* v) { return dl_uni(v) * 2.0f - 1.0f; }
static inline int   dl_range(DLVoice* v, int lo, int hi) { return hi <= lo ? lo : lo + (int)(dl_rand(v) % (unsigned)(hi - lo + 1)); }

static inline float dl_read(const DLVoice* v, double p, int c) {
	int i = (int)p; if (i < 1) i = 1; if (i > v->n - 3) i = v->n - 3;
	float t = (float)(p - i); if (t < 0) t = 0;
	const int ch = v->ch;
	const float* s = v->pcm + (size_t)i * ch + c;
	float xm1 = s[-ch], x0 = s[0], x1 = s[ch], x2 = s[2 * ch];
	float c1 = 0.5f * (x1 - xm1), c2 = xm1 - 2.5f * x0 + 2.0f * x1 - 0.5f * x2, c3 = 0.5f * (x2 - xm1) + 1.5f * (x0 - x1);
	return ((c3 * t + c2) * t + c1) * t + x0;
}
static inline int dl_maxstart(const DLVoice* v, int seg) { int m = v->n - 8 - (seg + v->xf) * 51 / 50; return m < 1 ? 1 : m; }

static void dl_pick(DLVoice* v, DLLayer* L, int seg, double* out, int* lin) {
	int W = v->xf < 640 ? v->xf : 640, maxs = dl_maxstart(v, seg);
	double best = -2.0; int bs = 0;
	for (int k = 0; k < DL_CANDS; k++) {
		int s = dl_range(v, 1, maxs), tries = 0;
		while (tries++ < 8 && (fabs(s - L->pos) < v->gap)) s = dl_range(v, 1, maxs);
		double sxy = 0, sxx = 1e-9, syy = 1e-9;
		for (int j = 0; j < W; j += 2) {
			float x = dl_read(v, L->pos + j, 0), y = v->pcm[(size_t)(s + j) * v->ch];
			sxy += x * y; sxx += x * x; syy += y * y;
		}
		double r = sxy / sqrt(sxx * syy);
		if (r > best) { best = r; bs = s; }
	}
	*out = bs; *lin = best > 0.6 ? 1 : 0;
}

static void dl_start_layer(DLVoice* v, int k, double at) {
	DLLayer* L = &v->L[k];
	int seg = dl_range(v, v->minseg, v->maxseg[k]);
	if (at < 1 || at > dl_maxstart(v, seg)) at = dl_range(v, 1, dl_maxstart(v, seg));
	L->pos = at; L->npos = 0; L->seg_left = seg; L->xf_i = -1; L->xf_lin = 0;
}

static ALsizei AL_APIENTRY dl_callback(ALvoid* user, ALvoid* data, ALsizei bytes) {
	DLVoice* v = (DLVoice*)user;
	short* out = (short*)data;
	int frames = bytes / (2 * v->ch);
	if (__atomic_load_n(&v->dead, __ATOMIC_ACQUIRE)) { memset(data, 0, (size_t)bytes); return bytes; }
	int rs = __atomic_exchange_n(&v->reset_to, -1, __ATOMIC_ACQ_REL);
	if (rs >= 0) dl_start_layer(v, 0, rs);
	union { int i; float f; } pb; pb.i = __atomic_load_n(&v->pitch_bits, __ATOMIC_RELAXED);
	float prel = pb.f < 0.66f ? pb.f * 2.0f : pb.f;
	float tilt_t = 1.0f + 0.6f * (prel - 0.84f);
	if (tilt_t < 0.85f) tilt_t = 0.85f; if (tilt_t > 1.2f) tilt_t = 1.2f;
	const float a_slow = 1.0f / (0.6f * v->rate), a_fast = 1.0f / (0.025f * v->rate);
	for (int f = 0; f < frames; f++) {
		if (--v->cdev_left <= 0) { v->cdev_t = 0.0035f * dl_sym(v); v->cdev_left = dl_range(v, v->rate * 7 / 10, v->rate * 2); }
		if (--v->lvl_left  <= 0) { v->lvl_t  = 0.7f * dl_sym(v);    v->lvl_left  = dl_range(v, v->rate * 6 / 10, v->rate * 3 / 2); }
		if (--v->rough_left <= 0){ v->rough_t = 0.45f * dl_sym(v);  v->rough_left = dl_range(v, v->rate * 4 / 100, v->rate * 9 / 100); }
		v->cdev  += (v->cdev_t - v->cdev) * a_slow;
		v->lvl   += (v->lvl_t - v->lvl) * a_slow;
		v->rough += (v->rough_t - v->rough) * a_fast;
		v->tilt  += (tilt_t - v->tilt) * a_slow;
		float g = powf(10.0f, (v->lvl + v->rough) * 0.05f);
		float acc[2] = {0, 0};
		for (int k = 0; k < DL_LAYERS; k++) {
			DLLayer* L = &v->L[k];
			if (k) {
				if (--L->rdev_left <= 0) { L->rdev_t = 0.0015f * dl_sym(v); L->rdev_left = dl_range(v, v->rate, v->rate * 3); }
				L->rdev += (L->rdev_t - L->rdev) * a_slow;
			}
			double rate = 1.0 + v->cdev + L->rdev;
			if (L->xf_i < 0 && --L->seg_left <= 0) {
				dl_pick(v, L, dl_range(v, v->minseg, v->maxseg[k]), &L->npos, &L->xf_lin);
				L->xf_i = 0;
			}
			if (L->pos > v->n - 3) { L->pos = v->n - 3; }
			for (int c = 0; c < v->ch && c < 2; c++) {
				float s = dl_read(v, L->pos, c);
				if (L->xf_i >= 0) {
					float t = (float)L->xf_i / (float)v->xf, wa, wb;
					if (L->xf_lin) { wa = 1.0f - t; wb = t; }
					else { wa = cosf(t * 1.5707963f); wb = sinf(t * 1.5707963f); }
					s = s * wa + dl_read(v, L->npos, c) * wb;
				}
				acc[c] += s * L->gain;
			}
			L->pos += rate;
			if (L->xf_i >= 0) {
				L->npos += rate;
				if (++L->xf_i >= v->xf) {
					L->pos = L->npos; L->xf_i = -1;
					L->seg_left = dl_range(v, v->minseg, v->maxseg[k]);
					int room = (v->n - 8 - (int)L->pos) * 50 / 51 - v->xf;
					if (L->seg_left > room) L->seg_left = room > 1 ? room : 1;
				}
			}
		}
		for (int c = 0; c < v->ch && c < 2; c++) {
			float x = acc[c] * g;
			v->lp[c] += (x - v->lp[c]) * v->lpc;
			float y = v->lp[c] + (x - v->lp[c]) * v->tilt;
			float ay = fabsf(y);
			if (ay > 0.8f) y = (y < 0 ? -1.0f : 1.0f) * (0.8f + 0.2f * tanhf((ay - 0.8f) * 5.0f));
			int q = (int)lrintf(y * 32767.0f);
			if (q > 32767) q = 32767; if (q < -32768) q = -32768;
			out[f * v->ch + c] = (short)q;
		}
	}
	__atomic_store_n(&v->head, (int)v->L[0].pos, __ATOMIC_RELAXED);
	return bytes;
}

static void dl_sweep_grave(int all) {
	DLVoice** pp = &g_dlGrave; unsigned int now = SDL_GetTicks();
	while (*pp) {
		DLVoice* v = *pp;
		if (all || now - v->dead_at > 1000) { *pp = v->next; free(v->pcm); free(v); }
		else pp = &v->next;
	}
}

static DLVoice* dl_make(const void* pcm, int bytes, int ch, int bits, int rate) {
	if (!pcm || ch < 1 || ch > 2 || (bits != 8 && bits != 16) || rate < 4000) return 0;
	int n = bytes / (ch * bits / 8);
	if (n < rate) return 0;
	DLVoice* v = (DLVoice*)calloc(1, sizeof(DLVoice)); if (!v) return 0;
	v->pcm = (float*)malloc(sizeof(float) * (size_t)n * ch);
	if (!v->pcm) { free(v); return 0; }
	for (int i = 0; i < n * ch; i++)
		v->pcm[i] = bits == 16 ? ((const short*)pcm)[i] * (1.0f / 32768.0f) : (((const unsigned char*)pcm)[i] - 128) * (1.0f / 128.0f);
	v->n = n; v->ch = ch; v->rate = rate;
	v->xf = rate * 9 / 100;
	if (v->xf * 6 > n) v->xf = n / 6;
	v->gap = rate / 5;
	int usable = n - 2 * v->xf - 8;
	v->minseg = usable * 30 / 100;  if (v->minseg < rate / 4) v->minseg = rate / 4;
	v->maxseg[0] = usable * 70 / 100;
	v->maxseg[1] = usable * 55 / 100;
	if (v->maxseg[0] < v->minseg) v->maxseg[0] = v->minseg;
	if (v->maxseg[1] < v->minseg) v->maxseg[1] = v->minseg;
	g_dlSeed = g_dlSeed * 1664525u + 1013904223u;
	v->rng = g_dlSeed ? g_dlSeed : 1u;
	v->L[0].gain = 0.94f; v->L[1].gain = 0.35f;
	v->reset_to = -1; v->tilt = 1.0f;
	v->lpc = 1.0f - expf(-2.0f * 3.14159265f * 1200.0f / (float)rate);
	union { int i; float f; } pb; pb.f = 1.0f; v->pitch_bits = pb.i;
	dl_start_layer(v, 0, 1);
	dl_start_layer(v, 1, -1);
	v->L[0].seg_left = dl_range(v, v->minseg / 2, v->maxseg[0]);
	return v;
}

struct OpenAL3DBuffer;
struct OpenALSoundBuffer {
	IDirectSoundBufferVtbl* lpVtbl;
	int      isPrimary;
	ALuint   buf, src;
	void*    pcm;
	int      bytes;
	int      channels, bits, freq, baseFreq;
	int      relative;
	int      ref;
	OpenAL3DBuffer* d3d;
	int      freqSet;
	ALuint   cbuf;
	DLVoice* dl;
};

static void dl_detach(OpenALSoundBuffer* b) {
	if (!b->dl) return;
	if (b->src) { alSourceStop(b->src); alSourcei(b->src, AL_BUFFER, 0); }
	if (b->cbuf) { alDeleteBuffers(1, &b->cbuf); b->cbuf = 0; }
	__atomic_store_n(&b->dl->dead, 1, __ATOMIC_RELEASE);
	b->dl->dead_at = SDL_GetTicks(); b->dl->next = g_dlGrave; g_dlGrave = b->dl; b->dl = 0;
	if (b->src && b->buf) alSourcei(b->src, AL_BUFFER, b->buf);
	dl_sweep_grave(0);
}
struct OpenAL3DBuffer {
	IDirectSound3DBufferVtbl* lpVtbl;
	OpenALSoundBuffer* owner;
	int ref;
};
struct OpenAL3DListener {
	IDirectSound3DListenerVtbl* lpVtbl;
	int ref;
};
struct OpenALDirectSound {
	IDirectSoundVtbl* lpVtbl;
	int ref;
};

static IDirectSoundVtbl          g_dsVtbl;
static IDirectSoundBufferVtbl    g_dsbVtbl;
static IDirectSound3DBufferVtbl  g_ds3dbVtbl;
static IDirectSound3DListenerVtbl g_ds3dlVtbl;
static void build_vtbls();

static ULONG STDMETHODCALLTYPE DSB_AddRef(IDirectSoundBuffer* This){ return ++((OpenALSoundBuffer*)This)->ref; }
static ULONG STDMETHODCALLTYPE DSB_Release(IDirectSoundBuffer* This){
	OpenALSoundBuffer* b=(OpenALSoundBuffer*)This; if(--b->ref>0) return b->ref;
	if(!b->isPrimary){ dl_detach(b); if(b->src){alSourceStop(b->src);alDeleteSources(1,&b->src);} if(b->buf)alDeleteBuffers(1,&b->buf); free(b->pcm); }
	if(b->d3d) free(b->d3d); free(b); return 0;
}
static HRESULT STDMETHODCALLTYPE DSB_QueryInterface(IDirectSoundBuffer* This, REFIID, void** ppv){
	OpenALSoundBuffer* b=(OpenALSoundBuffer*)This; if(!ppv) return E_FAIL;
	if (b->isPrimary) {
		OpenAL3DListener* l=(OpenAL3DListener*)calloc(1,sizeof(OpenAL3DListener));
		l->lpVtbl=&g_ds3dlVtbl; l->ref=1; *ppv=l; SLOG("QI primary -> 3DListener\n"); return DS_OK;
	}
	if (!b->d3d){ b->d3d=(OpenAL3DBuffer*)calloc(1,sizeof(OpenAL3DBuffer)); b->d3d->lpVtbl=&g_ds3dbVtbl; b->d3d->owner=b; }
	b->d3d->ref++; *ppv=b->d3d; SLOG("QI secondary -> 3DBuffer\n"); return DS_OK;
}
static HRESULT STDMETHODCALLTYPE DSB_Lock(IDirectSoundBuffer* This, DWORD off, DWORD bytes,
		LPVOID* p1, LPDWORD b1, LPVOID* p2, LPDWORD b2, DWORD){
	OpenALSoundBuffer* b=(OpenALSoundBuffer*)This;
	if (!b->pcm && b->bytes>0) b->pcm=calloc(1,b->bytes);
	DWORD n = bytes ? bytes : (DWORD)b->bytes;
	if ((int)(off+n) > b->bytes) n = b->bytes>(int)off ? b->bytes-off : 0;
	if (p1) *p1 = (char*)b->pcm + off; if (b1) *b1 = n;
	if (p2) *p2 = NULL;               if (b2) *b2 = 0;
	return DS_OK;
}
static HRESULT STDMETHODCALLTYPE DSB_Unlock(IDirectSoundBuffer* This, LPVOID, DWORD, LPVOID, DWORD){
	OpenALSoundBuffer* b=(OpenALSoundBuffer*)This;
	if (b->isPrimary || !b->pcm || b->bytes<=0) return DS_OK;
	dl_detach(b); b->freqSet = 0;
	alBufferData(b->buf, al_format(b->channels,b->bits), b->pcm, b->bytes, b->freq);
	alSourcei(b->src, AL_BUFFER, b->buf);
	SLOG("Unlock -> buffered %d bytes %dch/%dbit @%dHz\n", b->bytes,b->channels,b->bits,b->freq);
	return DS_OK;
}
static HRESULT STDMETHODCALLTYPE DSB_Play(IDirectSoundBuffer* This, DWORD, DWORD, DWORD flags){
	OpenALSoundBuffer* b=(OpenALSoundBuffer*)This; if(b->isPrimary||!b->src) return DS_OK;
	if (!b->dl && (flags & DSBPLAY_LOOPING) && b->freqSet && b->pcm && deloop_enabled()) {
		DLVoice* v = dl_make(b->pcm, b->bytes, b->channels, b->bits, b->freq);
		if (v) {
			union { int i; float f; } pb; alGetSourcef(b->src, AL_PITCH, &pb.f); v->pitch_bits = pb.i;
			alGetError();
			alGenBuffers(1, &b->cbuf);
			p_alBufferCallbackSOFT(b->cbuf, b->channels >= 2 ? AL_FORMAT_STEREO16 : AL_FORMAT_MONO16, b->freq, dl_callback, v);
			alSourceStop(b->src); alSourcei(b->src, AL_BUFFER, (ALint)b->cbuf);
			if (alGetError() == AL_NO_ERROR) {
				b->dl = v;
				SLOG("deloop src=%u %d frames (%.3f s) %dch @%dHz\n", b->src, v->n, (double)v->n / b->freq, b->channels, b->freq);
			} else {
				alSourcei(b->src, AL_BUFFER, (ALint)b->buf);
				if (b->cbuf) { alDeleteBuffers(1, &b->cbuf); b->cbuf = 0; }
				free(v->pcm); free(v);
			}
		}
	}
	alSourcei(b->src, AL_LOOPING, (!b->dl && (flags & DSBPLAY_LOOPING)) ? AL_TRUE : AL_FALSE);
	alSourcePlay(b->src);
	SLOG("Play src=%u loop=%d\n", b->src, (flags&DSBPLAY_LOOPING)?1:0);
	return DS_OK;
}
static HRESULT STDMETHODCALLTYPE DSB_Stop(IDirectSoundBuffer* This){
	OpenALSoundBuffer* b=(OpenALSoundBuffer*)This; if(!b->isPrimary&&b->src) alSourceStop(b->src); return DS_OK; }
static HRESULT STDMETHODCALLTYPE DSB_SetVolume(IDirectSoundBuffer* This, LONG dB){
	OpenALSoundBuffer* b=(OpenALSoundBuffer*)This; if(b->isPrimary||!b->src) return DS_OK;
	float gain = dB<=DSBVOLUME_MIN ? 0.f : powf(10.f, dB/2000.f);
	alSourcef(b->src, AL_GAIN, gain); return DS_OK;
}
static HRESULT STDMETHODCALLTYPE DSB_SetPan(IDirectSoundBuffer* This, LONG pan){
	OpenALSoundBuffer* b=(OpenALSoundBuffer*)This; if(b->isPrimary||!b->src) return DS_OK;
	if (!b->relative){ alSourcei(b->src,AL_SOURCE_RELATIVE,AL_TRUE); alSourcef(b->src,AL_ROLLOFF_FACTOR,0.f); b->relative=1; }
	alSource3f(b->src, AL_POSITION, pan/10000.f, 0.f, -0.25f);
	return DS_OK;
}
static HRESULT STDMETHODCALLTYPE DSB_SetFrequency(IDirectSoundBuffer* This, DWORD freq){
	OpenALSoundBuffer* b=(OpenALSoundBuffer*)This; if(b->isPrimary||!b->src||b->baseFreq<=0) return DS_OK;
	float p = (float)freq/(float)b->baseFreq;
	alSourcef(b->src, AL_PITCH, p); b->freqSet = 1;
	if (b->dl) { union { int i; float f; } pb; pb.f = p; __atomic_store_n(&b->dl->pitch_bits, pb.i, __ATOMIC_RELAXED); }
	return DS_OK;
}
static HRESULT STDMETHODCALLTYPE DSB_GetStatus(IDirectSoundBuffer* This, LPDWORD st){
	OpenALSoundBuffer* b=(OpenALSoundBuffer*)This; if(!st) return DS_OK; *st=0;
	if(!b->isPrimary&&b->src){ ALint s=0,l=0; alGetSourcei(b->src,AL_SOURCE_STATE,&s); alGetSourcei(b->src,AL_LOOPING,&l);
		if(s==AL_PLAYING){ *st|=DSBSTATUS_PLAYING; if(l||b->dl) *st|=DSBSTATUS_LOOPING; } }
	return DS_OK;
}
static HRESULT STDMETHODCALLTYPE DSB_GetCurrentPosition(IDirectSoundBuffer* This, LPDWORD play, LPDWORD write){
	OpenALSoundBuffer* b=(OpenALSoundBuffer*)This; ALint off=0;
	if(!b->isPrimary&&b->src) alGetSourcei(b->src,AL_BYTE_OFFSET,&off);
	if(b->dl) off = __atomic_load_n(&b->dl->head, __ATOMIC_RELAXED) * b->channels * (b->bits/8);
	if(play) *play=(DWORD)off; if(write) *write=(DWORD)off; return DS_OK;
}
static HRESULT STDMETHODCALLTYPE DSB_SetCurrentPosition(IDirectSoundBuffer* This, DWORD pos){
	OpenALSoundBuffer* b=(OpenALSoundBuffer*)This;
	if(b->dl){ int fr=(int)(pos/(DWORD)(b->channels*(b->bits/8))); __atomic_store_n(&b->dl->reset_to, fr, __ATOMIC_RELEASE); return DS_OK; }
	if(!b->isPrimary&&b->src) alSourcei(b->src,AL_BYTE_OFFSET,(ALint)pos); return DS_OK; }
static HRESULT STDMETHODCALLTYPE DSB_SetFormat(IDirectSoundBuffer*, LPCWAVEFORMATEX){ return DS_OK; }
static HRESULT STDMETHODCALLTYPE DSB_Restore(IDirectSoundBuffer*){ return DS_OK; }
static HRESULT STDMETHODCALLTYPE DSB_GetCaps(IDirectSoundBuffer*, LPDSBCAPS){ return DS_OK; }
static HRESULT STDMETHODCALLTYPE DSB_GetFormat(IDirectSoundBuffer*, LPWAVEFORMATEX, DWORD, LPDWORD){ return DS_OK; }
static HRESULT STDMETHODCALLTYPE DSB_GetVolume(IDirectSoundBuffer*, LPLONG v){ if(v)*v=0; return DS_OK; }
static HRESULT STDMETHODCALLTYPE DSB_GetPan(IDirectSoundBuffer*, LPLONG v){ if(v)*v=0; return DS_OK; }
static HRESULT STDMETHODCALLTYPE DSB_GetFrequency(IDirectSoundBuffer* This, LPDWORD v){ if(v)*v=((OpenALSoundBuffer*)This)->baseFreq; return DS_OK; }
static HRESULT STDMETHODCALLTYPE DSB_Initialize(IDirectSoundBuffer*, LPDIRECTSOUND, LPCDSBUFFERDESC){ return DS_OK; }

static ULONG STDMETHODCALLTYPE D3DB_AddRef(IDirectSound3DBuffer* This){ return ++((OpenAL3DBuffer*)This)->ref; }
static ULONG STDMETHODCALLTYPE D3DB_Release(IDirectSound3DBuffer* This){ OpenAL3DBuffer* d=(OpenAL3DBuffer*)This; return --d->ref>0?d->ref:0; }
static HRESULT STDMETHODCALLTYPE D3DB_QI(IDirectSound3DBuffer*, REFIID, void** p){ if(p)*p=0; return E_FAIL; }
static ALuint d3db_src(IDirectSound3DBuffer* This){ OpenAL3DBuffer* d=(OpenAL3DBuffer*)This; return d->owner?d->owner->src:0; }
static HRESULT STDMETHODCALLTYPE D3DB_SetPosition(IDirectSound3DBuffer* This, D3DVALUE x,D3DVALUE y,D3DVALUE z,DWORD){
	ALuint s=d3db_src(This); if(s){ OpenAL3DBuffer* d=(OpenAL3DBuffer*)This; if(d->owner) d->owner->relative=0;
		alSourcei(s,AL_SOURCE_RELATIVE,AL_FALSE); alSource3f(s,AL_POSITION,x,y,z); } return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DB_SetVelocity(IDirectSound3DBuffer* This, D3DVALUE x,D3DVALUE y,D3DVALUE z,DWORD){
	ALuint s=d3db_src(This); if(s) alSource3f(s,AL_VELOCITY,x,y,z); return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DB_SetMinDistance(IDirectSound3DBuffer* This, D3DVALUE d,DWORD){
	ALuint s=d3db_src(This); if(s) alSourcef(s,AL_REFERENCE_DISTANCE,d); return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DB_SetMaxDistance(IDirectSound3DBuffer* This, D3DVALUE d,DWORD){
	ALuint s=d3db_src(This); if(s) alSourcef(s,AL_MAX_DISTANCE,d); return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DB_SetMode(IDirectSound3DBuffer* This, DWORD mode,DWORD){
	ALuint s=d3db_src(This); if(s) alSourcei(s,AL_SOURCE_RELATIVE, mode==1 ?AL_TRUE:AL_FALSE); return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DB_ok(IDirectSound3DBuffer*){ return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DB_okv(IDirectSound3DBuffer*, D3DVECTOR* v){ if(v){v->x=v->y=v->z=0;} return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DB_okd(IDirectSound3DBuffer*, LPDWORD v){ if(v)*v=0; return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DB_okf(IDirectSound3DBuffer*, D3DVALUE* v){ if(v)*v=0; return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DB_okl(IDirectSound3DBuffer*, LPLONG v){ if(v)*v=0; return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DB_okall(IDirectSound3DBuffer*, LPDS3DBUFFER){ return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DB_okca(IDirectSound3DBuffer*, LPDWORD a, LPDWORD b){ if(a)*a=0; if(b)*b=0; return DS_OK; }

static ULONG STDMETHODCALLTYPE D3DL_AddRef(IDirectSound3DListener* This){ return ++((OpenAL3DListener*)This)->ref; }
static ULONG STDMETHODCALLTYPE D3DL_Release(IDirectSound3DListener* This){ OpenAL3DListener* l=(OpenAL3DListener*)This; int r=--l->ref; if(r<=0){free(l);return 0;} return r; }
static HRESULT STDMETHODCALLTYPE D3DL_QI(IDirectSound3DListener*, REFIID, void** p){ if(p)*p=0; return E_FAIL; }
static HRESULT STDMETHODCALLTYPE D3DL_SetPosition(IDirectSound3DListener*, D3DVALUE x,D3DVALUE y,D3DVALUE z,DWORD){ alListener3f(AL_POSITION,x,y,z); return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DL_SetVelocity(IDirectSound3DListener*, D3DVALUE x,D3DVALUE y,D3DVALUE z,DWORD){ alListener3f(AL_VELOCITY,x,y,z); return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DL_SetOrientation(IDirectSound3DListener*, D3DVALUE fx,D3DVALUE fy,D3DVALUE fz,D3DVALUE tx,D3DVALUE ty,D3DVALUE tz,DWORD){
	ALfloat o[6]={fx,fy,fz,tx,ty,tz}; alListenerfv(AL_ORIENTATION,o); return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DL_SetDistanceFactor(IDirectSound3DListener*, D3DVALUE,DWORD){ return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DL_SetRolloffFactor(IDirectSound3DListener*, D3DVALUE, DWORD){ return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DL_SetDopplerFactor(IDirectSound3DListener*, D3DVALUE f,DWORD){ alDopplerFactor(f); return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DL_Commit(IDirectSound3DListener*){ return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DL_okf(IDirectSound3DListener*, D3DVALUE* v){ if(v)*v=0; return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DL_okv(IDirectSound3DListener*, D3DVECTOR* v){ if(v){v->x=v->y=v->z=0;} return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DL_okvv(IDirectSound3DListener*, D3DVECTOR* a, D3DVECTOR* b){ if(a){a->x=a->y=a->z=0;} if(b){b->x=b->y=b->z=0;} return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DL_okall(IDirectSound3DListener*, LPDS3DLISTENER){ return DS_OK; }
static HRESULT STDMETHODCALLTYPE D3DL_okallc(IDirectSound3DListener*, LPCDS3DLISTENER, DWORD){ return DS_OK; }

static ULONG STDMETHODCALLTYPE DS_AddRef(IDirectSound* This){ return ++((OpenALDirectSound*)This)->ref; }
static ULONG STDMETHODCALLTYPE DS_Release(IDirectSound* This){ OpenALDirectSound* d=(OpenALDirectSound*)This; int r=--d->ref; if(r<=0){free(d);return 0;} return r; }
static HRESULT STDMETHODCALLTYPE DS_QueryInterface(IDirectSound* This, REFIID, void** p){ if(p)*p=This; return DS_OK; }
static HRESULT STDMETHODCALLTYPE DS_CreateSoundBuffer(IDirectSound*, LPCDSBUFFERDESC d, LPDIRECTSOUNDBUFFER* out, IUnknown*){
	if(!out||!d) return E_FAIL;
	OpenALSoundBuffer* b=(OpenALSoundBuffer*)calloc(1,sizeof(OpenALSoundBuffer));
	b->lpVtbl=&g_dsbVtbl; b->ref=1;
	if (d->dwFlags & DSBCAPS_PRIMARYBUFFER) { b->isPrimary=1; *out=(IDirectSoundBuffer*)b; SLOG("CreateSoundBuffer PRIMARY\n"); return DS_OK; }
	b->bytes=(int)d->dwBufferBytes;
	WAVEFORMATEX* w=d->lpwfxFormat;
	b->channels = w?w->nChannels:1; b->bits = w?w->wBitsPerSample:16;
	b->freq = w?(int)w->nSamplesPerSec:22050; b->baseFreq=b->freq;
	if (al_init()){ alGenBuffers(1,&b->buf); alGenSources(1,&b->src); alSourcef(b->src,AL_PITCH,1.f); alSourcef(b->src,AL_GAIN,1.f); }
	*out=(IDirectSoundBuffer*)b;
	SLOG("CreateSoundBuffer %d bytes %dch/%dbit @%dHz flags=0x%lx\n", b->bytes,b->channels,b->bits,b->freq,(unsigned long)d->dwFlags);
	return DS_OK;
}
static HRESULT STDMETHODCALLTYPE DS_GetCaps(IDirectSound*, LPDSCAPS c){
	if(c){ DWORD sz=c->dwSize; memset(c,0,sz); c->dwSize=sz;
		c->dwFlags=DSCAPS_PRIMARYSTEREO|DSCAPS_PRIMARY16BIT|DSCAPS_SECONDARYSTEREO|DSCAPS_SECONDARY16BIT|DSCAPS_CONTINUOUSRATE; }
	return DS_OK;
}
static HRESULT STDMETHODCALLTYPE DS_DuplicateSoundBuffer(IDirectSound*, LPDIRECTSOUNDBUFFER orig, LPDIRECTSOUNDBUFFER* dup){
	OpenALSoundBuffer* s=(OpenALSoundBuffer*)orig; if(!s||!dup) return E_FAIL;
	OpenALSoundBuffer* b=(OpenALSoundBuffer*)calloc(1,sizeof(OpenALSoundBuffer));
	*b=*s; b->ref=1; b->d3d=0; b->pcm=0; b->dl=0; b->cbuf=0; b->freqSet=0;
	if(al_init()){ alGenSources(1,&b->src); alSourcei(b->src,AL_BUFFER,s->buf); } b->buf=s->buf;
	*dup=(IDirectSoundBuffer*)b; return DS_OK;
}
static HRESULT STDMETHODCALLTYPE DS_SetCooperativeLevel(IDirectSound*, HWND, DWORD){ return DS_OK; }
static HRESULT STDMETHODCALLTYPE DS_Compact(IDirectSound*){ return DS_OK; }
static HRESULT STDMETHODCALLTYPE DS_GetSpeakerConfig(IDirectSound*, LPDWORD c){ if(c)*c=0; return DS_OK; }
static HRESULT STDMETHODCALLTYPE DS_SetSpeakerConfig(IDirectSound*, DWORD){ return DS_OK; }
static HRESULT STDMETHODCALLTYPE DS_Initialize(IDirectSound*, const GUID*){ return DS_OK; }

static void build_vtbls(){
	static int done=0; if(done) return; done=1;
	g_dsVtbl.QueryInterface=DS_QueryInterface; g_dsVtbl.AddRef=DS_AddRef; g_dsVtbl.Release=DS_Release;
	g_dsVtbl.CreateSoundBuffer=DS_CreateSoundBuffer; g_dsVtbl.GetCaps=DS_GetCaps;
	g_dsVtbl.DuplicateSoundBuffer=DS_DuplicateSoundBuffer; g_dsVtbl.SetCooperativeLevel=DS_SetCooperativeLevel;
	g_dsVtbl.Compact=DS_Compact; g_dsVtbl.GetSpeakerConfig=DS_GetSpeakerConfig; g_dsVtbl.SetSpeakerConfig=DS_SetSpeakerConfig;
	g_dsVtbl.Initialize=DS_Initialize;

	g_dsbVtbl.QueryInterface=DSB_QueryInterface; g_dsbVtbl.AddRef=DSB_AddRef; g_dsbVtbl.Release=DSB_Release;
	g_dsbVtbl.GetCaps=DSB_GetCaps; g_dsbVtbl.GetCurrentPosition=DSB_GetCurrentPosition; g_dsbVtbl.GetFormat=DSB_GetFormat;
	g_dsbVtbl.GetVolume=DSB_GetVolume; g_dsbVtbl.GetPan=DSB_GetPan; g_dsbVtbl.GetFrequency=DSB_GetFrequency;
	g_dsbVtbl.GetStatus=DSB_GetStatus; g_dsbVtbl.Initialize=DSB_Initialize; g_dsbVtbl.Lock=DSB_Lock;
	g_dsbVtbl.Play=DSB_Play; g_dsbVtbl.SetCurrentPosition=DSB_SetCurrentPosition; g_dsbVtbl.SetFormat=DSB_SetFormat;
	g_dsbVtbl.SetVolume=DSB_SetVolume; g_dsbVtbl.SetPan=DSB_SetPan; g_dsbVtbl.SetFrequency=DSB_SetFrequency;
	g_dsbVtbl.Stop=DSB_Stop; g_dsbVtbl.Unlock=DSB_Unlock; g_dsbVtbl.Restore=DSB_Restore;

	g_ds3dbVtbl.QueryInterface=D3DB_QI; g_ds3dbVtbl.AddRef=D3DB_AddRef; g_ds3dbVtbl.Release=D3DB_Release;
	g_ds3dbVtbl.GetAllParameters=D3DB_okall; g_ds3dbVtbl.GetConeAngles=D3DB_okca; g_ds3dbVtbl.GetConeOrientation=D3DB_okv;
	g_ds3dbVtbl.GetConeOutsideVolume=D3DB_okl; g_ds3dbVtbl.GetMaxDistance=D3DB_okf; g_ds3dbVtbl.GetMinDistance=D3DB_okf;
	g_ds3dbVtbl.GetMode=D3DB_okd; g_ds3dbVtbl.GetPosition=D3DB_okv; g_ds3dbVtbl.GetVelocity=D3DB_okv;
	g_ds3dbVtbl.SetAllParameters=(HRESULT(STDMETHODCALLTYPE*)(IDirectSound3DBuffer*,LPCDS3DBUFFER,DWORD))D3DB_ok;
	g_ds3dbVtbl.SetConeAngles=(HRESULT(STDMETHODCALLTYPE*)(IDirectSound3DBuffer*,DWORD,DWORD,DWORD))D3DB_ok;
	g_ds3dbVtbl.SetConeOrientation=(HRESULT(STDMETHODCALLTYPE*)(IDirectSound3DBuffer*,D3DVALUE,D3DVALUE,D3DVALUE,DWORD))D3DB_ok;
	g_ds3dbVtbl.SetConeOutsideVolume=(HRESULT(STDMETHODCALLTYPE*)(IDirectSound3DBuffer*,LONG,DWORD))D3DB_ok;
	g_ds3dbVtbl.SetMaxDistance=D3DB_SetMaxDistance; g_ds3dbVtbl.SetMinDistance=D3DB_SetMinDistance;
	g_ds3dbVtbl.SetMode=D3DB_SetMode; g_ds3dbVtbl.SetPosition=D3DB_SetPosition; g_ds3dbVtbl.SetVelocity=D3DB_SetVelocity;

	g_ds3dlVtbl.QueryInterface=D3DL_QI; g_ds3dlVtbl.AddRef=D3DL_AddRef; g_ds3dlVtbl.Release=D3DL_Release;
	g_ds3dlVtbl.GetAllParameters=D3DL_okall; g_ds3dlVtbl.GetDistanceFactor=D3DL_okf; g_ds3dlVtbl.GetDopplerFactor=D3DL_okf;
	g_ds3dlVtbl.GetOrientation=D3DL_okvv; g_ds3dlVtbl.GetPosition=D3DL_okv; g_ds3dlVtbl.GetRolloffFactor=D3DL_okf;
	g_ds3dlVtbl.GetVelocity=D3DL_okv; g_ds3dlVtbl.SetAllParameters=D3DL_okallc; g_ds3dlVtbl.SetDistanceFactor=D3DL_SetDistanceFactor;
	g_ds3dlVtbl.SetDopplerFactor=D3DL_SetDopplerFactor; g_ds3dlVtbl.SetOrientation=D3DL_SetOrientation;
	g_ds3dlVtbl.SetPosition=D3DL_SetPosition; g_ds3dlVtbl.SetRolloffFactor=D3DL_SetRolloffFactor;
	g_ds3dlVtbl.SetVelocity=D3DL_SetVelocity; g_ds3dlVtbl.CommitDeferredSettings=D3DL_Commit;
}

extern "C" HRESULT DirectSoundCreate(GUID* , LPDIRECTSOUND* ppDS, IUnknown*) {
	if (!ppDS) return E_FAIL;
	if (!al_init()) { *ppDS=NULL; return E_FAIL; }
	build_vtbls();
	OpenALDirectSound* d=(OpenALDirectSound*)calloc(1,sizeof(OpenALDirectSound));
	d->lpVtbl=&g_dsVtbl; d->ref=1; *ppDS=(IDirectSound*)d;
	SLOG("DirectSoundCreate -> OpenAL\n");
	return DS_OK;
}
