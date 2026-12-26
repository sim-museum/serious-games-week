#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
import argparse
import socket
import struct
import time


def load(path):
    out = []
    for line in open(path):
        line = line.strip()
        if not line or line.startswith("#") or line.startswith("t,"):
            continue
        v = [float(x) for x in line.split(",")]
        out.append((v[0], v[1:7]))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port", type=int, required=True)
    ap.add_argument("--csv")
    ap.add_argument("--loop", action="store_true")
    ap.add_argument("--hold", type=float, nargs=3, metavar=("YAW", "PITCH", "ROLL"))
    ap.add_argument("--lean", type=float, nargs=3, default=[0.0, 0.0, 0.0], metavar=("X", "Y", "Z"))
    ap.add_argument("--seconds", type=float, default=20.0)
    ap.add_argument("--rate", type=float, default=100.0)
    a = ap.parse_args()
    if a.port == 4242:
        raise SystemExit("use a port of its own (VU_TRACK_PORT), not 4242")
    s = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    dst = ("127.0.0.1", a.port)
    end = time.monotonic() + a.seconds
    sent = 0
    if a.csv:
        trace = load(a.csv)
        while time.monotonic() < end:
            t0 = time.monotonic()
            for t, pose in trace:
                while time.monotonic() - t0 < t:
                    time.sleep(0.002)
                s.sendto(struct.pack("<6d", *pose), dst)
                sent += 1
            if not a.loop:
                break
    else:
        yaw, pitch, roll = a.hold or (0.0, 0.0, 0.0)
        pk = struct.pack("<6d", a.lean[0], a.lean[1], a.lean[2], yaw, pitch, roll)
        while time.monotonic() < end:
            s.sendto(pk, dst)
            sent += 1
            time.sleep(1.0 / a.rate)
    print(f"head_pose_feeder: {sent} poses to {dst[0]}:{dst[1]}")


if __name__ == "__main__":
    main()
