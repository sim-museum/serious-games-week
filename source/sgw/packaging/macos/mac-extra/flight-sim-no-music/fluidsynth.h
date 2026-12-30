/* Stand-in for the FluidSynth music library: there is no music. Every call does nothing, and the game carries on silently (sound effects are separate). */
#pragma once
#include <stddef.h>
#ifdef __cplusplus
extern "C" {
#endif
typedef struct fluid_settings_s fluid_settings_t;
typedef struct fluid_synth_s fluid_synth_t;
typedef struct fluid_audio_driver_s fluid_audio_driver_t;
typedef struct fluid_player_s fluid_player_t;
enum { FLUID_OK = 0, FLUID_FAILED = -1 };
enum { FLUID_PLAYER_READY, FLUID_PLAYER_PLAYING, FLUID_PLAYER_STOPPING, FLUID_PLAYER_DONE };
fluid_settings_t* new_fluid_settings(void);
void delete_fluid_settings(fluid_settings_t*);
int fluid_settings_setnum(fluid_settings_t*, const char*, double);
int fluid_settings_setstr(fluid_settings_t*, const char*, const char*);
fluid_synth_t* new_fluid_synth(fluid_settings_t*);
void delete_fluid_synth(fluid_synth_t*);
int fluid_synth_sfload(fluid_synth_t*, const char*, int);
int fluid_synth_system_reset(fluid_synth_t*);
void fluid_synth_set_gain(fluid_synth_t*, float);
fluid_audio_driver_t* new_fluid_audio_driver(fluid_settings_t*, fluid_synth_t*);
void delete_fluid_audio_driver(fluid_audio_driver_t*);
fluid_player_t* new_fluid_player(fluid_synth_t*);
void delete_fluid_player(fluid_player_t*);
int fluid_player_add_mem(fluid_player_t*, const void*, size_t);
int fluid_player_play(fluid_player_t*);
int fluid_player_stop(fluid_player_t*);
int fluid_player_get_status(fluid_player_t*);
#ifdef __cplusplus
}
#endif
