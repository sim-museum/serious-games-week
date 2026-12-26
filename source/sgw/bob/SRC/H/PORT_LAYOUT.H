// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef PORT_LAYOUT_Included
#define PORT_LAYOUT_Included
#define PORT_P32(T, n)	(sizeof(T) - (n) * (sizeof(void*) - 4))
#ifdef PORT_LAYOUT_SELFTEST
#define PORT_LAYOUT_ST + PORT_LAYOUT_SELFTEST
#define PORT_LAYOUT(T, N)	static_assert(sizeof(T) == (N) + PORT_LAYOUT_SELFTEST, #T)
#define PORT_LAYOUT_P(T, n, N)	static_assert(PORT_P32(T, n) == (N) + PORT_LAYOUT_SELFTEST, #T)
#else
#define PORT_LAYOUT_ST
#define PORT_LAYOUT(T, N)	static_assert(sizeof(T) == (N), "on-disk/network layout of " #T " drifted from the i386 build")
#define PORT_LAYOUT_P(T, n, N)	static_assert(PORT_P32(T, n) == (N), "i386 file layout of " #T " drifted")
#endif
#define PORT_LAYOUT_PE(e, n, N)	static_assert(sizeof(e) - (n) * (sizeof(void*) - 4) == (N) PORT_LAYOUT_ST, "i386 file layout of " #e " drifted")
#endif

#if defined(ANIMDATA_Included) && !defined(PORT_LAYOUT_ANIMDATA)
#define PORT_LAYOUT_ANIMDATA
PORT_LAYOUT(MinAnimData, 1);
PORT_LAYOUT(AircraftAnimData, 159);
PORT_LAYOUT(SimpleAircraftAnimData, 31);
PORT_LAYOUT(PolyPitAnimData, 314);
PORT_LAYOUT(MissileAnimData, 12);
PORT_LAYOUT(SmokeTrailAnimData, 37);
PORT_LAYOUT(MoveGunAnimData, 21);
PORT_LAYOUT(TwoGunAnimData, 41);
PORT_LAYOUT(BlastAnimData, 252);
PORT_LAYOUT(ThugAnimData, 33);
PORT_LAYOUT(ParachuteAnimData, 10);
PORT_LAYOUT(WeapAnimData, 20);
PORT_LAYOUT(TroopAnimData, 28);
PORT_LAYOUT(TrainAnimData, 21);
PORT_LAYOUT(BalloonAnimData, 8);
PORT_LAYOUT(FingerAnimData, 30);
#endif

#if defined(WINMOVE_Included) && !defined(PORT_LAYOUT_WINMOVE)
#define PORT_LAYOUT_WINMOVE
PORT_LAYOUT(_basic_packet, 14);
PORT_LAYOUT(_ac_packet, 17);
PORT_LAYOUT(_acstatepacket, 35);
PORT_LAYOUT(_bul_entry, 12);
PORT_LAYOUT(_special_packet, 6);
PORT_LAYOUT(agg_send_packet, 277);
PORT_LAYOUT(send_packet_buff, 22);
PORT_LAYOUT(uidpacket, 5);
#endif

#if defined(COMMS_Included) && !defined(PORT_LAYOUT_COMMS)
#define PORT_LAYOUT_COMMS
PORT_LAYOUT(H2HPlayerInfo, 178);
PORT_LAYOUT(_miss_conds_packet, 143);
#endif

#if defined(MISSMAN2_Included) && defined(PORT_LAYOUT_CAMPAIGN) && !defined(PORT_LAYOUT_MISSMAN2)
#define PORT_LAYOUT_MISSMAN2
PORT_LAYOUT(CampaignZero, 10570);
#endif

#if defined(SAVEGAME_Included) && !defined(PORT_LAYOUT_SAVEGAME)
#define PORT_LAYOUT_SAVEGAME
PORT_LAYOUT(SaveDataLoad, 1503);
PORT_LAYOUT_P(DeadStream::DeadBlock, 1, 1032);
#endif

#if defined(REPLAY_Included) && !defined(PORT_LAYOUT_REPLAY)
#define PORT_LAYOUT_REPLAY
PORT_LAYOUT(ReplayGroupInfo, 12);
PORT_LAYOUT(ReplaySmkStruc, 27);
PORT_LAYOUT_P(_markinfo, 1, 10);
PORT_LAYOUT_P(_grentry, 1, 8);
#endif

#if defined(nodebob_DEFINED_17_11_1999) && defined(DEFAULT_NODEBOB) && !defined(PORT_LAYOUT_NODEBOB)
#define PORT_LAYOUT_NODEBOB
PORT_LAYOUT(Geshwader, 6);
PORT_LAYOUT(IntelBuffer, 22561);
PORT_LAYOUT(ReviewBuffer, 22565);
#endif
