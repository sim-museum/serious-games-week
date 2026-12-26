Input scripts for VU_INPUT_SCRIPT (format: src/script.rs). Headless run, no window:
  VU_SETTINGS=<scratch copy of settings.cfg> VU_INPUT_SCRIPT=<file> VU_INPUT_RUN=<frames> vancouver-ultimate [--pull]
pad_pull.txt, keyboard_defence.txt need --pull (the human's team pulls first) and own_slot=3 in the settings copy;
pad_lock_and_throw.txt, keyboard_throw.txt need thrower_ctrl=true in the settings copy (the human is the thrower);
cutter_steer.txt steers the own player (default settings). VU_INPUT_TARGETS=1 lists the snap targets in the log.
pick_two_pads.txt: VU_PICK_TEST=match|pickup (opens the seat pick at frame 1), two pads; see its header.
