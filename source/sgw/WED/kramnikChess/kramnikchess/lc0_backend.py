# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import glob
import json
import os
import subprocess
import sys
import threading
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
ENGINE = os.path.join(ROOT, "engine")
NETS = os.path.join(ENGINE, "nets")
CPU = os.path.join(ENGINE, "lc0-kramnik")
CUDA = os.path.join(ENGINE, "lc0-kramnik-gpu")
OPENCL = os.path.join(ENGINE, "lc0-kramnik-opencl")
CACHE = os.path.join(os.environ.get("XDG_CACHE_HOME") or os.path.expanduser("~/.cache"), "kramnikChess",
                     "lc0_backends.json")
PROBE_SECONDS = 240
VENDORS = {"0x10de": "nvidia", "0x1002": "amd", "0x8086": "intel"}


def gpu_vendors():
    out = set()
    for f in glob.glob("/sys/class/drm/card[0-9]*/device/vendor"):
        try:
            with open(f) as fh:
                v = fh.read().strip().lower()
        except OSError:
            continue
        out.add(VENDORS.get(v, v))
    return out


def run_env(backend):
    env = dict(os.environ)
    if backend == "opencl" and "amd" in gpu_vendors():
        env.setdefault("RUSTICL_ENABLE", "radeonsi")
    return env


def _candidates():
    vendors = gpu_vendors()
    out = []
    if "nvidia" in vendors:
        out.append((CUDA, "cuda-fp16"))
    if os.path.exists("/etc/OpenCL/vendors") or os.environ.get("OCL_ICD_VENDORS"):
        out.append((OPENCL, "opencl"))
    return [(b, k) for b, k in out if os.access(b, os.X_OK)]


def _probe_net():
    nets = glob.glob(os.path.join(NETS, "kramnik-*.pb.gz"))
    return min(nets, key=os.path.getsize) if nets else None


def search_once(binary, backend, net, timeout=PROBE_SECONDS):
    try:
        p = subprocess.Popen([binary, "--weights=" + net, "--backend=" + backend, "--threads=1"],
                             stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True,
                             env=run_env(backend))
    except OSError:
        return False
    timer = threading.Timer(timeout, p.kill)
    timer.start()
    ok = False
    try:
        p.stdin.write("uci\nisready\nposition startpos\ngo nodes 1\n")
        p.stdin.flush()
        for line in p.stdout:
            if line.startswith("bestmove"):
                ok = line.split()[1] not in ("(none)", "0000")
                break
        p.stdin.write("quit\n")
        p.stdin.flush()
    except (OSError, ValueError):
        ok = False
    finally:
        timer.cancel()
        for f in (p.stdin, p.stdout):
            try:
                f.close()
            except OSError:
                pass
        try:
            p.wait(timeout=10)
        except subprocess.TimeoutExpired:
            p.kill()
    return ok


def _key(binary, backend):
    real = os.path.realpath(binary)
    try:
        st = os.stat(real)
    except OSError:
        return None
    return "%s|%s|%d|%d" % (real, backend, st.st_size, int(st.st_mtime))


def _load_cache():
    try:
        with open(CACHE) as fh:
            return json.load(fh)
    except (OSError, ValueError):
        return {}


def _save_cache(cache):
    try:
        os.makedirs(os.path.dirname(CACHE), exist_ok=True)
        tmp = CACHE + ".tmp"
        with open(tmp, "w") as fh:
            json.dump(cache, fh, indent=1)
        os.replace(tmp, CACHE)
    except OSError:
        pass


def works(binary, backend, fresh=False):
    key, net = _key(binary, backend), _probe_net()
    if key is None or net is None:
        return False
    cache = _load_cache()
    if not fresh and key in cache:
        return bool(cache[key])
    ok = search_once(binary, backend, net)
    cache[key] = ok
    _save_cache(cache)
    return ok


_choice = None
_lock = threading.Lock()


def choose():
    global _choice
    with _lock:
        if _choice is None:
            if os.environ.get("KRAMNIK_LC0"):
                be = os.environ.get("KRAMNIK_LC0_BACKEND", "blas")
                _choice = (os.environ["KRAMNIK_LC0"], be, be != "blas")
            else:
                _choice = next(((b, k, True) for b, k in _candidates() if works(b, k)), (CPU, "blas", False))
        return _choice


def warm(log=print):
    for b, k in _candidates():
        log("%s --backend=%s: %s" % (os.path.basename(b), k, "works" if works(b, k, fresh=True) else "does not run here"))
    binary, backend, gpu = choose()
    log("Leela opponents use %s --backend=%s%s" % (os.path.basename(binary), backend, "" if gpu else " (no GPU)"))
    if backend == "opencl":
        for net in sorted(glob.glob(os.path.join(NETS, "*.pb.gz")), key=os.path.getsize):
            t = time.time()
            ok = search_once(binary, backend, net, timeout=900)
            log("  tuned for %s: %s (%.0f s)" % (os.path.basename(net), "ok" if ok else "FAILED", time.time() - t))


if __name__ == "__main__":
    if "--warm" in sys.argv:
        warm()
    else:
        b, k, g = choose()
        print("cards: %s" % (", ".join(sorted(gpu_vendors())) or "none found"))
        print("Leela opponents: %s --backend=%s (%s)" % (b, k, "GPU" if g else "CPU"))
