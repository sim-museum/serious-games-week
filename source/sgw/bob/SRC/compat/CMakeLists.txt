# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
add_library(bob_compat STATIC
    cstring_impl.cpp
    bob_stubs.cpp
    bob_video.cpp
    bob_scenery.cpp
    bob_cliffs.cpp
    bob_landmarks.cpp
    bob_airfield_dress.cpp
    bob_period_ground.cpp
    bob_period_maproads.cpp
    bob_period_rivers.cpp
    bob_period_sky.cpp
    bob_period_paving.cpp
    bob_period_surf.cpp
    bob_period_haze.cpp
    bob_weather.cpp
    bob_period_sea.cpp
    bob_period_london.cpp
    bob_period_traffic.cpp
    bob_period_ships.cpp
    bob_period_shadows.cpp
    bob_period_convoys.cpp
    bob_period_routes.cpp
    bob_period_cirrus.cpp
    bob_period_smoke.cpp
    bob_period_bombsmoke.cpp
    bob_period_cumulus.cpp
    bob_screens.cpp
    bob_acmi.cpp
    bob_replaylab_pane.cpp
    bob_live_replaylab.cpp
    bob_aids.cpp
    bob_padlock_hud.cpp
    bob_ffb.cpp
    bob_msgmap.cpp
    bob_resources.cpp
    bob_threads.cpp
    bob_gdi_font.cpp
    bob_controls.cpp
    bob_gpuwarn.cpp
    bob_gdi_blit.cpp
    openal_dsound.cpp
    bob_dlgtemplate.cpp
    bob_music.cpp
    bob_dplay.cpp
    rowan_bdg.cpp
    rowan_headtrack.cpp
    sgw_link.cpp
    bob_eventsink.cpp
    port_handle.cpp
)
target_include_directories(bob_compat PUBLIC ${BOB_SRC}/compat ${BOB_SRC}/H)
set_source_files_properties(bob_dlgtemplate.cpp PROPERTIES
    COMPILE_DEFINITIONS "BOB_SRC_DIR=\"${BOB_SRC}\"")
if(NOT BOB_WIN64)
target_include_directories(bob_compat PUBLIC /usr/include/SDL2)
endif()
