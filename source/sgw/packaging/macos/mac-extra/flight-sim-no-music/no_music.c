/* The music stand-in: "new" calls answer "not available", the rest do nothing. */
#include "fluidsynth.h"
fluid_settings_t* new_fluid_settings(void) { return 0; }
void delete_fluid_settings(fluid_settings_t* s) { (void)s; }
int fluid_settings_setnum(fluid_settings_t* s, const char* n, double v) { (void)s; (void)n; (void)v; return FLUID_FAILED; }
int fluid_settings_setstr(fluid_settings_t* s, const char* n, const char* v) { (void)s; (void)n; (void)v; return FLUID_FAILED; }
fluid_synth_t* new_fluid_synth(fluid_settings_t* s) { (void)s; return 0; }
void delete_fluid_synth(fluid_synth_t* s) { (void)s; }
int fluid_synth_sfload(fluid_synth_t* s, const char* f, int r) { (void)s; (void)f; (void)r; return FLUID_FAILED; }
int fluid_synth_system_reset(fluid_synth_t* s) { (void)s; return FLUID_FAILED; }
void fluid_synth_set_gain(fluid_synth_t* s, float g) { (void)s; (void)g; }
fluid_audio_driver_t* new_fluid_audio_driver(fluid_settings_t* s, fluid_synth_t* y) { (void)s; (void)y; return 0; }
void delete_fluid_audio_driver(fluid_audio_driver_t* d) { (void)d; }
fluid_player_t* new_fluid_player(fluid_synth_t* s) { (void)s; return 0; }
void delete_fluid_player(fluid_player_t* p) { (void)p; }
int fluid_player_add_mem(fluid_player_t* p, const void* b, size_t n) { (void)p; (void)b; (void)n; return FLUID_FAILED; }
int fluid_player_play(fluid_player_t* p) { (void)p; return FLUID_FAILED; }
int fluid_player_stop(fluid_player_t* p) { (void)p; return FLUID_FAILED; }
int fluid_player_get_status(fluid_player_t* p) { (void)p; return FLUID_PLAYER_DONE; }
