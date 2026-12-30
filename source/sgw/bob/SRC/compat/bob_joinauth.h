// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma once
#include <string.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <time.h>
#include <arpa/inet.h>
#include <netinet/in.h>

#if defined(__x86_64__) && __has_include(<openssl/kdf.h>) && !defined(BOB_NO_OPENSSL)
#define BOB_HAVE_OPENSSL 1
#include <openssl/evp.h>
#include <openssl/kdf.h>
#include <openssl/core_names.h>
#include <openssl/params.h>
#include <openssl/hmac.h>
#include <openssl/rand.h>
#include <openssl/crypto.h>
#ifdef BOB_LIBARGON2
#include <argon2.h>
#endif
#endif

#define JA_MEM 19456u
#define JA_PASSES 2u
#define JA_LANES 1u
#define JA_NEEDS "This game has a password: type the password the host gave you and join again."
#define JA_WRONG "Wrong password: ask the host for it and try again."
#define JA_NOCRYPTO "This copy of the game cannot check passwords."

static void ja_clean(const char* in, char* out, size_t outsz) {
    if (!in) in = "";
    while (*in == ' ' || *in == '\t' || *in == '\n' || *in == '\r') in++;
    size_t n = strlen(in);
    while (n > 0 && (in[n - 1] == ' ' || in[n - 1] == '\t' || in[n - 1] == '\n' || in[n - 1] == '\r')) n--;
    size_t i = 0, cps = 0, o = 0;
    while (i < n && o + 1 < outsz) {
        unsigned char c = (unsigned char)in[i];
        if ((c & 0xC0) != 0x80) { if (cps == 64) break; cps++; }
        out[o++] = in[i++];
    }
    out[o] = 0;
}

static void ja_hex(const unsigned char* b, size_t n, char* out) {
    static const char* d = "0123456789abcdef";
    for (size_t i = 0; i < n; i++) { out[2 * i] = d[b[i] >> 4]; out[2 * i + 1] = d[b[i] & 15]; }
    out[2 * n] = 0;
}

static int ja_unhex(const char* s, unsigned char* out, size_t maxn) {
    size_t n = strlen(s);
    if (n % 2 || n / 2 > maxn) return -1;
    for (size_t i = 0; i < n / 2; i++) {
        unsigned v = 0;
        if (sscanf(s + 2 * i, "%2x", &v) != 1) return -1;
        out[i] = (unsigned char)v;
    }
    return (int)(n / 2);
}

#ifdef BOB_HAVE_OPENSSL
static int ja_argon2id(const char* pw, const unsigned char* salt, size_t saltlen, uint32_t m, uint32_t t, uint32_t p, unsigned char out[32]) {
#ifdef BOB_LIBARGON2
    return argon2id_hash_raw(t, m, p, pw, strlen(pw), salt, saltlen, out, 32) == ARGON2_OK;
#else
    EVP_KDF* kdf = EVP_KDF_fetch(NULL, "ARGON2ID", NULL);
    if (!kdf) return 0;
    EVP_KDF_CTX* ctx = EVP_KDF_CTX_new(kdf);
    EVP_KDF_free(kdf);
    if (!ctx) return 0;
    uint32_t threads = 1, lanes = p, mem = m, iter = t;
    OSSL_PARAM params[] = {
        OSSL_PARAM_construct_octet_string(OSSL_KDF_PARAM_PASSWORD, (void*)pw, strlen(pw)),
        OSSL_PARAM_construct_octet_string(OSSL_KDF_PARAM_SALT, (void*)salt, saltlen),
        OSSL_PARAM_construct_uint32(OSSL_KDF_PARAM_ITER, &iter),
        OSSL_PARAM_construct_uint32(OSSL_KDF_PARAM_THREADS, &threads),
        OSSL_PARAM_construct_uint32(OSSL_KDF_PARAM_ARGON2_LANES, &lanes),
        OSSL_PARAM_construct_uint32(OSSL_KDF_PARAM_ARGON2_MEMCOST, &mem),
        OSSL_PARAM_construct_end(),
    };
    int ok = EVP_KDF_derive(ctx, out, 32, params) == 1;
    EVP_KDF_CTX_free(ctx);
    return ok;
#endif
}

static int ja_proof(const unsigned char key[32], const unsigned char* nonce, size_t nlen, unsigned char out[32]) {
    unsigned char msg[12 + 4 + 64];
    size_t l = 0;
    memcpy(msg + l, "sgw-join-v1", 12); l += 12;
    memcpy(msg + l, "bob", 4); l += 4;
    if (nlen > 64) return 0;
    memcpy(msg + l, nonce, nlen); l += nlen;
    unsigned int ol = 0;
    return HMAC(EVP_sha256(), key, 32, msg, l, out, &ol) != NULL && ol == 32;
}
#endif

struct JaPending { struct sockaddr_in a; unsigned char nonce[16]; int used; };
struct JaPeer { uint32_t ip; uint32_t fails; double at; int ok; uint16_t port; };
static struct {
    int init, locked;
    unsigned char salt[16], key[32];
    struct JaPending pend[64]; int npend;
    struct JaPeer peers[256]; int npeers;
    double recent[32]; int nrecent;
} ja;

static double ja_now(void) { struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts); return ts.tv_sec + ts.tv_nsec * 1e-9; }

static const char* ja_password(void) {
    static char pw[300];
    ja_clean(getenv("BOB_NET_PASSWORD"), pw, sizeof pw);
    return pw;
}

static int bob_auth_locked(void) {
    if (!ja.init) {
        ja.init = 1;
        ja.locked = ja_password()[0] != 0;
#ifdef BOB_HAVE_OPENSSL
        if (ja.locked && (RAND_bytes(ja.salt, 16) != 1 || !ja_argon2id(ja_password(), ja.salt, 16, JA_MEM, JA_PASSES, JA_LANES, ja.key)))
            fprintf(stderr, "[net] the session password could not be prepared: every join is refused\n"), fflush(stderr);
#endif
    }
    return ja.locked;
}

static struct JaPeer* ja_peer(const struct sockaddr_in* a, int make) {
    for (int i = 0; i < ja.npeers; i++) if (ja.peers[i].ip == a->sin_addr.s_addr) return &ja.peers[i];
    if (!make) return NULL;
    if (ja.npeers == 256) ja.npeers = 0;
    struct JaPeer* p = &ja.peers[ja.npeers++];
    memset(p, 0, sizeof *p); p->ip = a->sin_addr.s_addr;
    return p;
}

static int ja_wait(const struct sockaddr_in* a) {
    double now = ja_now(), until = 0;
    struct JaPeer* p = ja_peer(a, 0);
    if (p && p->fails) { unsigned f = p->fails - 1; if (f > 6) f = 6; double w = (double)(1u << f); if (w > 60) w = 60; if (p->at + w > now) until = p->at + w; }
    int k = 0; for (int i = 0; i < ja.nrecent; i++) if (now - ja.recent[i] < 60) ja.recent[k++] = ja.recent[i];
    ja.nrecent = k;
    if (ja.nrecent >= 20) { double f = ja.recent[0] + 60; if (f > until) until = f; }
    if (until <= now) return 0;
    int s = (int)(until - now + 0.999); return s < 1 ? 1 : s;
}

static int bob_auth_ok(const struct sockaddr_in* a) {
    if (!bob_auth_locked()) return 1;
    struct JaPeer* p = ja_peer(a, 0);
    return p && p->ok && p->port == a->sin_port;
}

static int bob_auth_challenge(const struct sockaddr_in* a, char* out, size_t outsz) {
#ifndef BOB_HAVE_OPENSSL
    snprintf(out, outsz, "%s", JA_NOCRYPTO); (void)a; return 0;
#else
    int w = ja_wait(a);
    if (w) { snprintf(out, outsz, "Too many wrong passwords from this computer: try again in %d second%s.", w, w == 1 ? "" : "s"); return 0; }
    struct JaPending* p = NULL;
    for (int i = 0; i < ja.npend; i++) if (ja.pend[i].a.sin_addr.s_addr == a->sin_addr.s_addr && ja.pend[i].a.sin_port == a->sin_port) p = &ja.pend[i];
    if (!p) { if (ja.npend == 64) ja.npend = 0; p = &ja.pend[ja.npend++]; }
    p->a = *a; p->used = 0;
    if (RAND_bytes(p->nonce, 16) != 1) { snprintf(out, outsz, "%s", JA_NOCRYPTO); return 0; }
    char sh[33], nh[33]; ja_hex(ja.salt, 16, sh); ja_hex(p->nonce, 16, nh);
    snprintf(out, outsz, "sgw-auth1 %s %s %u %u %u", sh, nh, JA_MEM, JA_PASSES, JA_LANES);
    return 1;
#endif
}

static int bob_auth_check(const struct sockaddr_in* a, const char* answer, char* why, size_t whysz, int* wrong) {
    *wrong = 0;
#ifndef BOB_HAVE_OPENSSL
    (void)a; (void)answer; snprintf(why, whysz, "%s", JA_NOCRYPTO); return 0;
#else
    struct JaPending* p = NULL;
    for (int i = 0; i < ja.npend; i++) if (!ja.pend[i].used && ja.pend[i].a.sin_addr.s_addr == a->sin_addr.s_addr && ja.pend[i].a.sin_port == a->sin_port) p = &ja.pend[i];
    if (!p || !answer || !*answer) { snprintf(why, whysz, "%s", JA_NEEDS); return 0; }
    int w = ja_wait(a);
    if (w) { snprintf(why, whysz, "Too many wrong passwords from this computer: try again in %d second%s.", w, w == 1 ? "" : "s"); return 0; }
    p->used = 1;
    unsigned char want[32], got[32];
    int ok = ja_proof(ja.key, p->nonce, 16, want) && ja_unhex(answer, got, 32) == 32 && CRYPTO_memcmp(want, got, 32) == 0;
    struct JaPeer* pe = ja_peer(a, 1);
    if (ok) { pe->ok = 1; pe->port = a->sin_port; pe->fails = 0; return 1; }
    pe->fails++; pe->at = ja_now();
    if (ja.nrecent < 32) ja.recent[ja.nrecent++] = pe->at;
    *wrong = 1;
    snprintf(why, whysz, "%s", JA_WRONG);
    return 0;
#endif
}

static int bob_auth_answer(const char* challenge, char* out, size_t outsz) {
    const char* pw = ja_password();
    if (!*pw) { snprintf(out, outsz, "%s", JA_NEEDS); return 0; }
#ifndef BOB_HAVE_OPENSSL
    (void)challenge; snprintf(out, outsz, "%s", JA_NOCRYPTO); return 0;
#else
    char tag[16], sh[140], nh[140]; unsigned m = 0, t = 0, p = 0;
    if (sscanf(challenge, "%15s %139s %139s %u %u %u", tag, sh, nh, &m, &t, &p) != 6 || strcmp(tag, "sgw-auth1")
        || m < 8192 || m > 65536 || t < 1 || t > 4 || p < 1 || p > 4) {
        snprintf(out, outsz, "The host asked for the password in a way this release does not accept."); return 0; }
    unsigned char salt[64], nonce[16], key[32], pr[32];
    int sl = ja_unhex(sh, salt, sizeof salt);
    if (sl < 8 || ja_unhex(nh, nonce, sizeof nonce) != 16) { snprintf(out, outsz, "The host's password question could not be read."); return 0; }
    if (!ja_argon2id(pw, salt, (size_t)sl, m, t, p, key) || !ja_proof(key, nonce, 16, pr)) { snprintf(out, outsz, "%s", JA_NOCRYPTO); return 0; }
    if (outsz < 65) return 0;
    ja_hex(pr, 32, out);
    return 1;
#endif
}
