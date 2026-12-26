#!/usr/bin/env python3
# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

"""Trace player: watch game footage, follow the disc with the pointer, click its releases and catches, and say each
throw aloud; everything is logged against the video's own clock (ULTIMATE-32, PO 2026-11-14: "I trace the disc
motion with the cursor, while verbally describing the throw").

    trace-player [VIDEO] [--label "women's game 1"] [--out DIR] [--no-mic]

Each session writes a folder (default ~/Documents/<today YYMMDD>/traces/<label>_<HHMMSS>/):
    trace.csv    the pointer, 60 times a second: where it is over the picture (video pixels) and when
    events.csv   clicks (release, catch), undo, play, pause, seek, speed, step, start, stop
    voice.wav    the microphone, from the session's start to its end (pauses too)
    session.json the video, its size and frame rate, the label, the microphone, the times
Every row carries three clocks: wall_ms (since the session started), audio_ms (into voice.wav) and video_ms (the
frame on screen), so a word in the voice, a click and the trace all line up on the video. A seek back starts a new
`pass`: where two passes cover the same stretch of video, the later one is the one meant.

Keys: Space play / pause    [ ]  slower / faster (0.25, 0.5, 0.75, 1)    Left / Right 2 s back / on (Shift: 10 s)
      , .  a frame back / on    Z  undo the last click    M  the video's sound on / off    F1  this help
Mouse: left click the release, right click the catch (or where it lands, or goes out).
No team, player or event names belong in the label: a neutral one ("women's game 1").
"""
import argparse
import csv
import datetime
import json
import re
import sys
from pathlib import Path

from PySide6.QtCore import QElapsedTimer, QPointF, QRectF, QSizeF, Qt, QTimer, QUrl
from PySide6.QtGui import QColor, QFont, QKeySequence, QPainter, QPen, QShortcut
from PySide6.QtMultimedia import (QAudioInput, QAudioOutput, QMediaCaptureSession, QMediaDevices, QMediaFormat,
                                  QMediaMetaData, QMediaPlayer, QMediaRecorder)
from PySide6.QtMultimediaWidgets import QGraphicsVideoItem
from PySide6.QtWidgets import (QApplication, QFileDialog, QGraphicsScene, QGraphicsView, QInputDialog, QLabel,
                               QMainWindow, QMessageBox)

VERSION = 1
SAMPLE_HZ = 60
SPEEDS = [0.25, 0.5, 0.75, 1.0]
START_SPEED = 0.5
TRAIL_S = 0.75
MARK_S = 1.5
SEEK_S, SEEK_BIG_S = 2.0, 10.0
CLOCKS = ["wall_ms", "audio_ms", "video_ms", "pass"]

HELP = __doc__[__doc__.index("Keys:"):__doc__.index("No team")]


def slug(s):
    return re.sub(r"[^a-z0-9]+", "_", s.lower()).strip("_") or "game"


def hms(ms):
    ms = max(0, int(ms))
    return f"{ms // 3600000:d}:{ms // 60000 % 60:02d}:{ms // 1000 % 60:02d}.{ms % 1000 // 100:d}"


class VideoView(QGraphicsView):
    """The picture, fitted to the window; item coordinates are the video's own pixels."""

    def __init__(self, owner):
        super().__init__()
        self.owner = owner
        self.setScene(QGraphicsScene(self))
        self.item = QGraphicsVideoItem()
        self.item.setAspectRatioMode(Qt.AspectRatioMode.IgnoreAspectRatio)
        self.scene().addItem(self.item)
        self.item.nativeSizeChanged.connect(self._native)
        self.setBackgroundBrush(QColor(20, 20, 20))
        self.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self.setVerticalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self.setViewportUpdateMode(QGraphicsView.ViewportUpdateMode.FullViewportUpdate)
        self.setRenderHint(QPainter.RenderHint.Antialiasing)
        self.setMouseTracking(True)
        self.viewport().setMouseTracking(True)
        self.viewport().setCursor(Qt.CursorShape.CrossCursor)
        self.native = QSizeF(0, 0)
        self.pointer = None

    def _native(self, size):
        if size.width() > 0:
            self.native = QSizeF(size)
            self.item.setSize(size)
            self.scene().setSceneRect(QRectF(QPointF(0, 0), size))
            self._fit()

    def _fit(self):
        if self.native.width() > 0:
            self.fitInView(self.item, Qt.AspectRatioMode.KeepAspectRatio)

    def resizeEvent(self, e):
        super().resizeEvent(e)
        self._fit()

    def _to_video(self, pos):
        p = self.mapToScene(pos.toPoint() if hasattr(pos, "toPoint") else pos)
        if self.native.width() <= 0 or not (0 <= p.x() < self.native.width() and 0 <= p.y() < self.native.height()):
            return None
        return p

    def mouseMoveEvent(self, e):
        self.pointer = self._to_video(e.position())

    def leaveEvent(self, e):
        self.pointer = None

    def mousePressEvent(self, e):
        at = self._to_video(e.position())
        if e.button() == Qt.MouseButton.LeftButton:
            self.owner.click("release", at)
        elif e.button() == Qt.MouseButton.RightButton:
            self.owner.click("catch", at)

    def wheelEvent(self, e):
        pass

    def drawForeground(self, painter, rect):
        self.owner.draw_overlay(painter)


class TracePlayer(QMainWindow):
    def __init__(self, video, label, out_root, mic):
        super().__init__()
        self.setWindowTitle(f"Trace player: {label}")
        self.label = label
        self.video = Path(video).resolve()
        stamp = datetime.datetime.now()
        self.dir = Path(out_root) / f"{slug(label)}_{stamp:%H%M%S}"
        self.dir.mkdir(parents=True, exist_ok=False)
        self.started = stamp
        self.clock = QElapsedTimer()
        self.clock.start()
        self.pass_n = 1
        self.frame_ms = None
        self.fps = 30.0
        self.trail = []
        self.marks = []
        self.counts = {"release": 0, "catch": 0}
        self.last_event = ""
        self.help_on = True

        self.view = VideoView(self)
        self.setCentralWidget(self.view)
        self.status = QLabel()
        self.status.setFont(QFont("monospace", 10))
        self.statusBar().addWidget(self.status, 1)

        self.player = QMediaPlayer(self)
        self.sound = QAudioOutput(self)
        self.sound.setMuted(True)
        self.player.setAudioOutput(self.sound)
        self.player.setVideoOutput(self.view.item)
        self.view.item.videoSink().videoFrameChanged.connect(self._frame)
        self.player.errorOccurred.connect(lambda _e, s: self._warn(f"Video: {s}"))
        self.player.mediaStatusChanged.connect(self._media_status)
        self.player.setSource(QUrl.fromLocalFile(str(self.video)))
        self.player.setPlaybackRate(START_SPEED)

        self.recorder = None
        self.mic_name = ""
        if mic:
            dev = QMediaDevices.defaultAudioInput()
            self.mic_name = dev.description()
            self.capture = QMediaCaptureSession(self)
            self.audio_in = QAudioInput(dev, self)
            self.capture.setAudioInput(self.audio_in)
            self.recorder = QMediaRecorder(self)
            self.capture.setRecorder(self.recorder)
            fmt = QMediaFormat(QMediaFormat.FileFormat.Wave)
            fmt.setAudioCodec(QMediaFormat.AudioCodec.Wave)
            self.recorder.setMediaFormat(fmt)
            self.recorder.setQuality(QMediaRecorder.Quality.HighQuality)
            self.recorder.setOutputLocation(QUrl.fromLocalFile(str(self.dir / "voice.wav")))
            self.recorder.errorOccurred.connect(lambda _e, s: self._warn(f"Microphone: {s}"))
            self.recorder.record()

        self.trace_f = open(self.dir / "trace.csv", "w", newline="")
        self.trace_w = csv.writer(self.trace_f)
        self.trace_w.writerow(CLOCKS + ["x", "y", "playing", "rate"])
        self.events_f = open(self.dir / "events.csv", "w", newline="")
        self.events_w = csv.writer(self.events_f)
        self.events_w.writerow(CLOCKS + ["event", "x", "y", "detail"])
        self._write_session()
        self.log_event("start", detail=f"rate {START_SPEED}")

        self.timer = QTimer(self)
        self.timer.setTimerType(Qt.TimerType.PreciseTimer)
        self.timer.timeout.connect(self._sample)
        self.timer.start(int(1000 / SAMPLE_HZ))
        self.flush = QTimer(self)
        self.flush.timeout.connect(self._flush)
        self.flush.start(1000)

        keys = [("Space", self.toggle), ("[", lambda: self.speed(-1)), ("]", lambda: self.speed(1)),
                ("Left", lambda: self.seek(-SEEK_S)), ("Right", lambda: self.seek(SEEK_S)),
                ("Shift+Left", lambda: self.seek(-SEEK_BIG_S)), ("Shift+Right", lambda: self.seek(SEEK_BIG_S)),
                (",", lambda: self.step(-1)), (".", lambda: self.step(1)), ("Z", self.undo),
                ("M", self.mute), ("F1", self.toggle_help)]
        for k, f in keys:
            QShortcut(QKeySequence(k), self, f)
        self.resize(1400, 860)

    def wall_ms(self):
        return self.clock.elapsed()

    def audio_ms(self):
        return self.recorder.duration() if self.recorder is not None else ""

    def video_ms(self):
        return self.frame_ms if self.frame_ms is not None else self.player.position()

    def clocks(self):
        return [self.wall_ms(), self.audio_ms(), self.video_ms(), self.pass_n]

    def _frame(self, frame):
        t = frame.startTime()
        if t is not None and t >= 0:
            self.frame_ms = t / 1000.0

    def log_event(self, kind, at=None, detail=""):
        x, y = (f"{at.x():.1f}", f"{at.y():.1f}") if at is not None else ("", "")
        self.events_w.writerow(self.clocks() + [kind, x, y, detail])
        self.last_event = f"{kind} {hms(self.video_ms())}" + (f" ({detail})" if detail else "")

    def _sample(self):
        playing = self.player.playbackState() == QMediaPlayer.PlaybackState.PlayingState
        p = self.view.pointer
        if playing or p is not None:
            x, y = (f"{p.x():.1f}", f"{p.y():.1f}") if p is not None else ("", "")
            self.trace_w.writerow(self.clocks() + [x, y, int(playing), self.player.playbackRate()])
        now = self.wall_ms()
        if p is not None:
            self.trail.append((now, QPointF(p)))
        self.trail = [(t, q) for t, q in self.trail if now - t < TRAIL_S * 1000]
        self.marks = [m for m in self.marks if now - m[0] < MARK_S * 1000]
        self._status(playing)
        self.view.viewport().update()

    def _flush(self):
        self.trace_f.flush()
        self.events_f.flush()

    def _write_session(self, ended=None):
        md = self.player.metaData()
        fr = md.value(QMediaMetaData.Key.VideoFrameRate)
        if fr:
            self.fps = float(fr)
        info = {"version": VERSION, "label": self.label, "video": str(self.video),
                "video_size": [self.view.native.width(), self.view.native.height()],
                "video_duration_ms": self.player.duration(), "fps": self.fps,
                "started": self.started.isoformat(timespec="seconds"),
                "ended": ended.isoformat(timespec="seconds") if ended else None,
                "microphone": self.mic_name, "voice": "voice.wav" if self.recorder is not None else None,
                "clicks": {"release": "left button", "catch": "right button (or where it lands, or goes out)"},
                "clocks": "wall_ms since the session started; audio_ms into voice.wav; video_ms the frame on screen; "
                          "pass goes up at each seek back (the later pass is the one meant)",
                "counts": self.counts}
        (self.dir / "session.json").write_text(json.dumps(info, indent=1))

    def _media_status(self, st):
        if st == QMediaPlayer.MediaStatus.LoadedMedia:
            self._write_session()
            self.player.pause()
        elif st == QMediaPlayer.MediaStatus.EndOfMedia:
            self.log_event("end of video")

    def click(self, kind, at):
        if at is None:
            return
        self.counts[kind] += 1
        self.log_event(kind, at)
        self.marks.append((self.wall_ms(), kind, QPointF(at)))

    def undo(self):
        self.log_event("undo", detail="the last click is cancelled")
        if self.marks:
            self.marks.pop()

    def toggle(self):
        if self.player.playbackState() == QMediaPlayer.PlaybackState.PlayingState:
            self.player.pause()
            self.log_event("pause")
        else:
            self.help_on = False
            self.player.play()
            self.log_event("play", detail=f"rate {self.player.playbackRate()}")

    def speed(self, by):
        r = self.player.playbackRate()
        i = min(range(len(SPEEDS)), key=lambda k: abs(SPEEDS[k] - r))
        r = SPEEDS[max(0, min(len(SPEEDS) - 1, i + by))]
        self.player.setPlaybackRate(r)
        self.log_event("speed", detail=f"rate {r}")

    def seek(self, s):
        to = max(0, min(self.player.duration(), self.player.position() + int(s * 1000)))
        self._goto(to, f"{s:+.0f} s")

    def step(self, n):
        if self.player.playbackState() == QMediaPlayer.PlaybackState.PlayingState:
            self.player.pause()
            self.log_event("pause")
        to = max(0, int(self.video_ms() + n * 1000.0 / self.fps))
        self._goto(to, f"{n:+d} frame")

    def _goto(self, to, detail):
        if to < self.video_ms() - 1:
            self.pass_n += 1
        self.player.setPosition(to)
        self.frame_ms = None
        self.log_event("seek", detail=f"{detail} to {hms(to)}")

    def mute(self):
        self.sound.setMuted(not self.sound.isMuted())
        self.log_event("video sound", detail="off" if self.sound.isMuted() else "on")

    def toggle_help(self):
        self.help_on = not self.help_on

    def _status(self, playing):
        rec = "REC " + hms(self.audio_ms()) if self.recorder is not None and \
            self.recorder.recorderState() == QMediaRecorder.RecorderState.RecordingState else "no mic"
        self.status.setText(
            f"{rec}  |  video {hms(self.video_ms())} / {hms(self.player.duration())}  |  "
            f"x{self.player.playbackRate():g} {'playing' if playing else 'paused'}  |  pass {self.pass_n}  |  "
            f"releases {self.counts['release']}  catches {self.counts['catch']}  |  {self.last_event}  |  "
            f"F1 help")

    def draw_overlay(self, painter):
        if self.view.native.width() <= 0:
            return
        scale = self.view.native.width() / 1280.0
        if len(self.trail) > 1:
            pen = QPen(QColor(255, 150, 0, 220), 3 * scale)
            pen.setCapStyle(Qt.PenCapStyle.RoundCap)
            painter.setPen(pen)
            for (_, a), (_, b) in zip(self.trail, self.trail[1:]):
                painter.drawLine(a, b)
        f = QFont("sans", int(16 * scale))
        f.setBold(True)
        painter.setFont(f)
        for _t, kind, at in self.marks:
            c = QColor(60, 220, 90) if kind == "release" else QColor(80, 160, 255)
            painter.setPen(QPen(c, 3 * scale))
            r = 14 * scale
            painter.drawEllipse(at, r, r)
            painter.drawText(at + QPointF(r + 4 * scale, -r), "R" if kind == "release" else "C")
        if self.help_on:
            box = QRectF(20 * scale, 20 * scale, 760 * scale, 230 * scale)
            painter.fillRect(box, QColor(0, 0, 0, 190))
            painter.setPen(QColor(255, 255, 255))
            painter.setFont(QFont("monospace", int(11 * scale)))
            text = (f"{self.label}   (recording to {self.dir.name})\n\n" + HELP.strip() +
                    "\n\nSay each throw as it leaves the hand; say the outcome (drop, block, out, goal...)."
                    "\nSpace to start.")
            painter.drawText(box.adjusted(14 * scale, 10 * scale, -10 * scale, -10 * scale),
                             Qt.TextFlag.TextWordWrap, text)

    def _warn(self, text):
        self.log_event("error", detail=text)
        QMessageBox.warning(self, "Trace player", text)

    def closeEvent(self, e):
        self.log_event("stop")
        self.timer.stop()
        self.player.stop()
        if self.recorder is not None:
            self.recorder.stop()
        self._flush()
        self.trace_f.close()
        self.events_f.close()
        self._write_session(ended=datetime.datetime.now())
        print(f"saved {self.dir}")
        super().closeEvent(e)


def main():
    ap = argparse.ArgumentParser(description="Trace the disc over game footage (see the module's help).")
    ap.add_argument("video", nargs="?")
    ap.add_argument("--label")
    ap.add_argument("--out", help="the folder sessions go in (default ~/Documents/<today>/traces)")
    ap.add_argument("--no-mic", action="store_true")
    args = ap.parse_args()
    app = QApplication(sys.argv)
    video = args.video
    if not video:
        video, _ = QFileDialog.getOpenFileName(None, "Game video", str(Path.home()),
                                               "Video (*.mp4 *.mkv *.mov *.webm *.avi *.m4v);;All files (*)")
        if not video:
            return 0
    label = args.label
    if not label:
        label, ok = QInputDialog.getText(None, "Trace player",
                                         "A neutral label for this game (no team or event names):",
                                         text="women's game 1")
        if not ok or not label.strip():
            return 0
    out = Path(args.out) if args.out else Path.home() / "Documents" / datetime.date.today().strftime("%y%m%d") / "traces"
    w = TracePlayer(video, label.strip(), out, not args.no_mic)
    w.show()
    return app.exec()


if __name__ == "__main__":
    sys.exit(main())
