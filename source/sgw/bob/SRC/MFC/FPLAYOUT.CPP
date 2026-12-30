/*
	 Battle of Britain
	 Copyright (C) 2000, 2001 Empire Interactive (Europe) Ltd,
	 677 High Road, North Finchley, London N12 0DA

	 Please see the document licence.doc for the full licence agreement

2. LICENCE
 2.1 	
 	Subject to the provisions of this Agreement we now grant to you the 
 	following rights in respect of the Source Code:
  2.1.1 
  	the non-exclusive right to Exploit  the Source Code and Executable 
  	Code on any medium; and 
  2.1.2 
  	the non-exclusive right to create and distribute Derivative Works.
 2.2 	
 	Subject to the provisions of this Agreement we now grant you the
	following rights in respect of the Object Code:
  2.2.1 
	the non-exclusive right to Exploit the Object Code on the same
	terms and conditions set out in clause 3, provided that any
	distribution is done so on the terms of this Agreement and is
	accompanied by the Source Code and Executable Code (as
	applicable).

3. GENERAL OBLIGATIONS
 3.1 
 	In consideration of the licence granted in clause 2.1 you now agree:
  3.1.1 
	that when you distribute the Source Code or Executable Code or
	any Derivative Works to Recipients you will also include the
	terms of this Agreement;
  3.1.2 
	that when you make the Source Code, Executable Code or any
	Derivative Works ("Materials") available to download, you will
	ensure that Recipients must accept the terms of this Agreement
	before being allowed to download such Materials;
  3.1.3 
	that by Exploiting the Source Code or Executable Code you may
	not impose any further restrictions on a Recipient's subsequent
	Exploitation of the Source Code or Executable Code other than
	those contained in the terms and conditions of this Agreement;
  3.1.4 
	not (and not to allow any third party) to profit or make any
	charge for the Source Code, or Executable Code, any
	Exploitation of the Source Code or Executable Code, or for any
	Derivative Works;
  3.1.5 
	not to place any restrictions on the operability of the Source 
	Code;
  3.1.6 
	to attach prominent notices to any Derivative Works stating
	that you have changed the Source Code or Executable Code and to
	include the details anddate of such change; and
  3.1.7 
  	not to Exploit the Source Code or Executable Code otherwise than
	as expressly permitted by  this Agreement.

questions about this file may be asked at bob@rowansoftware.com a
better place to ask is http://www.simhq.com/ or even :-
http://www.simhq.com/cgi-bin/boards/cgi-bin/forumdisplay.cgi?action=topics&forum=Battle+of+Britain&number=40&DaysPrune=20&LastLogin=
*/

#include "STDAFX.H"
#include "FULLPANE.H"

typedef FullScreen::Resolutions::Dial DIAL;
typedef FullScreen::Align ALIGN;

FullScreen RFullPanelDial::introsmack=
{
	{
		{
			FIL_NULL,
			{{110,180}},
			0,0
		},
		{
			FIL_NULL,
			{{100,130}},
			0,0
		},
		{
			FIL_NULL,
			{{270,370}},
			0,0
		},
		{
			FIL_NULL,
			{{70,70}},
			0,0
		},
	},
	FullScreen::Align::CENTRE,
			{{0,&title,&RFullPanelDial::CheckLobby}},
	&RFullPanelDial::IntroSmackInit
};
FullScreen RFullPanelDial::endwarreview=
{
#ifndef	BOB_DEMO_VER
	{
		{
			FIL_NULL,
			{{220,180}},
			0,0
		},
		{
			FIL_NULL,
			{{70,70}},
			0,0
		},
		{
			FIL_NULL,
			{{300,370}},
			0,0
		},
		{
			FIL_NULL,
			{{70,70}},
			0,0
		},
	},
	FullScreen::Align::CENTRE,
			{{0,&lastdayreview, &RFullPanelDial::ExitLastDay}},
	&RFullPanelDial::EndWarInit
#else
	{	{	FIL_NULL	}	}
#endif
};
FullScreen RFullPanelDial::Blank={	{	{	FIL_NULL	}	}	};

FullScreen RFullPanelDial::credits=
{
	{
		{
			FIL_NULL,
 			{{0,0},{100,50}},
			0,200
		},
		{
			FIL_NULL,
			{{80,250},{80,10}},
			0,200
		},
		{
			FIL_NULL,
			{{192,350},{200,100}},
			0,200
		},
		{
			FIL_NULL,
			{{320,350},{300,100}},
			0,300
		},
	},
	FullScreen::Align::CENTRE,
	{{0,&title,&RFullPanelDial::CheckForDemo}},
	&RFullPanelDial::IntroSmackInitForCredits
};


FullScreen RFullPanelDial::title=
{
	{
		{
			FIL_TITLE_1024,
			{{100,100}},
			900,0
		},
		{
			FIL_TITLE_1024,
			{{200,180}},
			900,0
		},
		{
			FIL_TITLE_1024,
			{{100,100,FullScreen::Resolutions::Dial::X2}},
			210,220
		},
		{
			FIL_TITLE_1024,
			{{200,200,FullScreen::Resolutions::Dial::X2}},
			810,370
		},
	},
	FullScreen::Align(FullScreen::Align::CENTRE+FullScreen::Align::MID),
	{
#ifndef	 BOB_DEMO_VER
		{IDS_QUICKSHOTS,&quickmission,&RFullPanelDial::SetQuickState},
		{IDS_CAMPAIGNS,&singleplayer},
		{IDS_TITLE3,&selectservice,&RFullPanelDial::StartComms},
		{IDS_LOADGAME,&loadgame},
		{IDS_REPLAYTITLE,&replayload,&RFullPanelDial::InitReplay},
		{IDS_MACHINECONFIG,&options3d},
		{IDS_CONFIGGAME,&flightoptions},
		{IDS_CREDITSTITLE,&credits},
		{IDS_TITLE7,NULL,&RFullPanelDial::ConfirmExit},
#ifndef NDEBUG
		{IDS_HOTSHOT,&quickmissionflight,SetUpHotShot}
#else
		{IDS_WEBSITE,NULL,&RFullPanelDial::JumpToWebSite}
#endif
#else
		{IDS_QUICKSHOTS,&quickmission,&RFullPanelDial::SetQuickState},
		{IDS_MACHINECONFIG,&options3d},
		{IDS_CONFIGGAME,&flightoptions},
		{IDS_CREDITSTITLE,&credits},
		{IDS_TITLE7,NULL,&RFullPanelDial::ConfirmExit},
		{IDS_NONE},
		{IDS_NONE},
		{IDS_NONE},
		{IDS_NONE},
		{IDS_NOT_REPLAY}
#endif
	},
	&RFullPanelDial::TitleInit
};

#ifdef	 BOB_DEMO_VER
FullScreen RFullPanelDial::singleplayer={	{	{	FIL_NULL	}	}	};
#endif
#ifndef	 BOB_DEMO_VER
FullScreen RFullPanelDial::loadcommsgame=
{
	{
		{
			FIL_LOADSAVE_640,
			{{100,100}},
			425,170
		},
		{
			FIL_LOADSAVE_800,
			{{30,200}},
			20,560
		},
		{
			FIL_LOADSAVE,
			{{40,260}},
			35,720
		},
		{
			FIL_LOADSAVE_1280,
			{{30,520}},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_BACK,&multiplayer},
		{IDS_LOAD,&readyroomhostcampaign,&RFullPanelDial::DoLoadCommsGame}
	},
	&RFullPanelDial::SetUpLoadGame
};

FullScreen RFullPanelDial::loadgame=
{
	{
		{
			FIL_LOADSAVE_640,
			{{100,100}},
			425,170
		},
		{
			FIL_LOADSAVE_800,
			{{30,180}},
			20,560
		},
		{
			FIL_LOADSAVE,
			{{40,260}},
			35,720
		},
		{
			FIL_LOADSAVE_1280,
			{{30,520}},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_RAF,NULL,&RFullPanelDial::SetUpRafLoadGame},
		{IDS_LUFTWAFFE,NULL,&RFullPanelDial::SetUpLWLoadGame},

		{IDS_BACK,&title},
		{IDS_LOAD,NULL,&RFullPanelDial::DoLoadGame}
	},
	&RFullPanelDial::SetUpLoadGame
};

#endif

FullScreen RFullPanelDial::replayload=
{
	{
		{
			FIL_REPLAY_640,
			{{15,15}},
			15,440
		},
		{
			FIL_REPLAY_800,
			{{4,150}},
			20,560
		},
		{
			FIL_REPLAY,
			{{40,260}},
			50,700
		},
		{
			FIL_REPLAY_1280,
			{{40,325}},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_QUICKMISSION1,&title,&RFullPanelDial::ReplayLoadBack},
		{IDS_LOAD,&quickmissionflight,&RFullPanelDial::ReplayLoad},
#if defined(BOB_LINUX)
		{0xEF9A,NULL,&RFullPanelDial::ReplayLab},
#endif
	},
	&RFullPanelDial::ReplayLoadInit
};

#ifndef	 BOB_DEMO_VER

FullScreen RFullPanelDial::replaysave=
{
	{
		{
			FIL_REPLAY_640,
			{{15,15}},
			15,440
		},
		{
			FIL_REPLAY_800,
			{{4,150}},
			20,560
		},
		{
			FIL_REPLAY,
			{{40,260}},
			50,700
		},
		{
			FIL_REPLAY_1280,
			{{40,325}},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_QUICKMISSION1,&quickmission,&RFullPanelDial::ReplaySaveBack},
		{IDS_SAVE,&replaysave,&RFullPanelDial::ReplaySave},
		{IDS_VIEW,&quickmissionflight,&RFullPanelDial::ReplayView},
	},
	&RFullPanelDial::ReplaySaveInit
};

FullScreen RFullPanelDial::singleplayer=
{
	{
		{
			FIL_TITLE_1024,
			{{0}},
			300,400
		},
		{
			FIL_TITLE_1024,
			{{0}},
			300,550
		},
		{
			FIL_SIDESELECT,
			{{0}},
			500,700
		},
		{
			FIL_TITLE_1024,
			{{0}},
			600,980
		},
	},
	FullScreen::Align::HORIZ,
	{
		{0,&campaignselect,&RFullPanelDial::SetUpRAF},
		{0,&campaignselect,&RFullPanelDial::SetUpLW},
		{0,&title},
	},
	&RFullPanelDial::SinglePlayerInit
};

FullScreen RFullPanelDial::gametype=
{
	{
		{
			FIL_TITLE_1024,
			{{0}},
			300,400
		},
		{
			FIL_TITLE_1024,
			{{0}},
			400,550
		},
		{
			FIL_GAMESELECT,
			{{0}},
			500,700
		},
		{
			FIL_TITLE_1024,
			{{0}},
			600,950
		},
	},
	FullScreen::Align::HORIZ,
	{
		{0,&campaignselect,&RFullPanelDial::SetUpCommander},
		{0,&campaignselect,&RFullPanelDial::SetUpPilot},
		{0,&title},
	},
	&RFullPanelDial::GameTypeInit
};


FullScreen RFullPanelDial::selectservice=
{
	{
		{
			FIL_LOCKERROOM_640,
			{
				{15,180}
			},
			15,440
		},
		{
			FIL_LOCKERROOM_800,
			{
				{20,280}
			},
			20,560
		},
		{
			FIL_LOCKERROOM,
			{
				{25,50}
			},
			25,720
		},
		{
			FIL_LOCKERROOM_1280,
			{
				{40,680}
			},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_QUICKMISSION1,&title,&RFullPanelDial::CleanUpComms},
		{IDS_CREATEGAME,&multiplayer,&RFullPanelDial::CreateCommsGame},
		{IDS_JOINGAME,&selectsession,&RFullPanelDial::GetSessions},

	},
	&RFullPanelDial::SelectServiceInit
};

FullScreen RFullPanelDial::selectsession=
{
	{
		{
			FIL_LOCKERROOM_640,
			{
				{15,180}
			},
			15,440
		},
		{
			FIL_LOCKERROOM_800,
			{
				{20,280}
			},
			20,560
		},
		{
			FIL_LOCKERROOM,
			{
				{25,50}
			},
			25,720
		},
		{
			FIL_LOCKERROOM_1280,
			{
				{40,680}
			},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_QUICKMISSION1,&selectservice,&RFullPanelDial::ReInitCommsInterface},
		{IDS_SELECT,&multiplayer,&RFullPanelDial::JoinCommsGame},
	},
	&RFullPanelDial::SelectSessionInit
};

FullScreen RFullPanelDial::multiplayer=
{
	{
		{
			FIL_LOCKERROOM_640,
			{{15,180}},
			15,440
		},
		{
			FIL_LOCKERROOM_800,
			{{20,240}},
			20,560
		},
		{
			FIL_LOCKERROOM,
			{{25,50}},
			25,720
		},
		{
			FIL_LOCKERROOM_1280,
			{{40,620}},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_QUICKMISSION1,&selectsession,&RFullPanelDial::LobbyCheck},
		{IDS_CONTINUE,&readyroomhostmatch,&RFullPanelDial::CreatePlayer},
		{IDS_LOADGAME,&loadcommsgame, &RFullPanelDial::LoadCampaign},
	},
	&RFullPanelDial::LockerRoomInit
};

FullScreen RFullPanelDial::visitorsbook=
{
	{
		{
			FIL_PAINTSHOP_640,
			{{15,180}},
			15,440
		},
		{
			FIL_PAINTSHOP_800,
			{{20,250}},
			20,560
		},
		{
			FIL_VISITORS,
			{{25,50}},
			25,720
		},
		{
			FIL_PAINTSHOP_1280,
			{{40,450}},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_QUICKMISSION1,&readyroomhostmatch, &RFullPanelDial::SelectReadyRoom},
	},
	&RFullPanelDial::VisitorsBookInit
};

FullScreen RFullPanelDial::commsfrag=
{
	{
		{
			FIL_READYROOM_640,
			{{70,50}},
			15,440
		},
		{
			FIL_READYROOM_800,
			{	{60,16},
				{16,117},
			},
			20,560
		},
		{
			FIL_READYROOM,
			{
				{20,20},
				{25,450},
			},
			25,720
		},
		{
			FIL_READYROOM_1280,
			{{100,24},
			{25,188},
			},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_QUICKMISSION1,&readyroomhostmatch, &RFullPanelDial::SelectReadyRoom},
		{IDS_FLY,&quickmissionflight, &RFullPanelDial::FragFly}
	},
	&RFullPanelDial::BoBFragInit
};

FullScreen RFullPanelDial::radio=
{
	{
		{
			FIL_PAINTSHOP_640,
			{{15,180}},
			15,440
		},
		{
			FIL_PAINTSHOP_800,
			{{20,230}},
			20,570
		},
		{
			FIL_RADIO,
			{{25,50}},
			25,720
		},
		{
			FIL_PAINTSHOP_1280,
			{{40,400}},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_CONTINUE,&readyroomhostmatch, &RFullPanelDial::SelectReadyRoomFromRadio},
		{IDS_RESETMSG,&radio, &RFullPanelDial::ResetMessages},
	},
	&RFullPanelDial::RadioInit
};

FullScreen RFullPanelDial::paintshop=
{
	{
		{
			FIL_PAINTSHOP_640,
			{{15,180},
			{25,354},
			{320,374}},
			15,440
		},
		{
			FIL_PAINTSHOP_800,
			{{32,200},
			{32,464},
			{32,544}},
			20,570
		},
		{
			FIL_NULL,
			{{86,330},
			{86,600},
			{86,680}},
			25,720
		},
		{
			FIL_PAINTSHOP_1280,
			{{40,450},
			{40,800},
			{40,910}},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_CONTINUE,&readyroomhostmatch, &RFullPanelDial::SelectReadyRoom},
	},
	&RFullPanelDial::PaintShopInit
};

#define READYROOMLAYOUT										\
	{														 \
		{													  \
			FIL_READYROOM_640,								\
			{{70,50}},										 \
			15,440											  \
		},													   \
		{														\
			FIL_READYROOM_800,									 \
			{{60,15}},										  \
			20,560												   \
		},															\
		{															 \
			FIL_RAFFRAG,										  \
			{{15,15},{20,400}},			   \
			25,720														\
		},																 \
		{																  \
			FIL_READYROOM_1280,											   \
			{{100,20}},					\
			40,960															 \
		},																	  \
	}																		   

FullScreen RFullPanelDial::readyroomhostmatch=
{
	READYROOMLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_TITLE7,&title,&RFullPanelDial::CleanUpComms},
		{IDS_FLY,&quickmissionflight,&RFullPanelDial::CommsSelectFly},
		{IDS_VISITORS,&visitorsbook},
		{IDS_SETUP,&radio},
		{IDS_CPS_PREFS,&options3d},
	},
	&RFullPanelDial::ReadyRoomInit
};
FullScreen RFullPanelDial::readyroomguestmatch=
{
	READYROOMLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_TITLE7,&title,&RFullPanelDial::CleanUpComms},
		{IDS_FLY,&quickmissionflight,&RFullPanelDial::CanGuestJoin},
		{IDS_SETUP,&radio},
		{IDS_CPS_PREFS,&options3d},
	},
	&RFullPanelDial::ReadyRoomInit
};
FullScreen RFullPanelDial::readyroomhostmatchred=
{
	READYROOMLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_TITLE7,&title,&RFullPanelDial::CleanUpComms},
		{IDS_FLY,&quickmissionflight,&RFullPanelDial::CommsSelectFly},
		{IDS_VISITORS,&visitorsbook},
		{IDS_SETUP,&radio},
		{IDS_CPS_PREFS,&options3d},
	},
	&RFullPanelDial::ReadyRoomInit
};
FullScreen RFullPanelDial::readyroomguestmatchred=
{
	READYROOMLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_TITLE7,&title,&RFullPanelDial::CleanUpComms},
		{IDS_FLY,&quickmissionflight,&RFullPanelDial::CanGuestJoin},
		{IDS_SETUP,&radio},
		{IDS_CPS_PREFS,&options3d},
	},
	&RFullPanelDial::ReadyRoomInit
};

FullScreen RFullPanelDial::readyroomhostqmission=
{
	READYROOMLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_TITLE7,&title,&RFullPanelDial::CleanUpComms},
		{IDS_FRAG,&commsfrag},
		{IDS_VISITORS,&visitorsbook},
		{IDS_SETUP,&radio},
		{IDS_EDITMISSION,&commsquick},
		{IDS_CPS_PREFS,&options3d},
	},
	&RFullPanelDial::ReadyRoomInit
};
FullScreen RFullPanelDial::readyroomguestqmission=
{
	READYROOMLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_TITLE7,&title,&RFullPanelDial::CleanUpComms},
		{IDS_FRAG,&commsfrag},
		{IDS_SETUP,&radio},
		{IDS_VIEWMISSION,&quickview},
		{IDS_CPS_PREFS,&options3d},
	},
	&RFullPanelDial::ReadyRoomInit
};
FullScreen RFullPanelDial::readyroomhostqmissionred=
{
	READYROOMLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_TITLE7,&title,&RFullPanelDial::CleanUpComms},
		{IDS_FRAG,&commsfrag},
		{IDS_VISITORS,&visitorsbook},
		{IDS_RADIO,&radio},
		{IDS_EDITMISSION,&commsquick},
		{IDS_CPS_PREFS,&options3d},
	},
	&RFullPanelDial::ReadyRoomInit
};
FullScreen RFullPanelDial::readyroomguestqmissionred=
{
	READYROOMLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_TITLE7,&title,&RFullPanelDial::CleanUpComms},
		{IDS_FRAG,&commsfrag},
		{IDS_RADIO,&radio},
		{IDS_VIEWMISSION,&quickview},
		{IDS_CPS_PREFS,&options3d},
	},
	&RFullPanelDial::ReadyRoomInit
};


FullScreen RFullPanelDial::readyroomhostcampaign=
{
	READYROOMLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_TITLE7,&title,&RFullPanelDial::CleanUpComms},
		{IDS_FRAG,&commsfrag},
		{IDS_VISITORS,&visitorsbook},
		{IDS_SETUP,&radio},
		{IDS_CPS_PREFS,&options3d},

	},
	&RFullPanelDial::ReadyRoomInit
};
FullScreen RFullPanelDial::readyroomguestcampaign=
{
	READYROOMLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_TITLE7,&title,&RFullPanelDial::CleanUpComms},
		{IDS_FRAG,&commsfrag},
		{IDS_SETUP,&radio},
		{IDS_CPS_PREFS,&options3d},
	},
	&RFullPanelDial::ReadyRoomInit
};

FullScreen RFullPanelDial::readyroomhostcampaignred=
{
	READYROOMLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_TITLE7,&title,&RFullPanelDial::CleanUpComms},
		{IDS_FRAG,&commsfrag},
		{IDS_VISITORS,&visitorsbook},
		{IDS_RADIO,&radio},
		{IDS_CPS_PREFS,&options3d},

	},
	&RFullPanelDial::ReadyRoomInit
};
FullScreen RFullPanelDial::readyroomguestcampaignred=
{
	READYROOMLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_TITLE7,&title,&RFullPanelDial::CleanUpComms},
		{IDS_FRAG,&commsfrag},
		{IDS_RADIO,&radio},
		{IDS_CPS_PREFS,&options3d},
	},
	&RFullPanelDial::ReadyRoomInit
};


FullScreen RFullPanelDial::campaignselect=
{
	{
		{
			FIL_CAMPAIGNSELECT_640,
			{{5,370},
			{50,30},
			{0,0}
			},
			540,10
		},
		{
			FIL_CAMPAIGNSELECT_800,
			{{7,380},
			{30,60},
			{30,20}
			},
			20,560
		},
		{
			FIL_PHASESELECT,
			{{150,10},
			{250,500},
			{316,144}
			},
			35,710
		},
		{
			FIL_CAMPAIGNSELECT_1280,
			{{40,800},	
			{120,150},
			{60,150}
			},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_BACK,&title},
		{IDS_BEGIN,&campaignentername},
	},
	&RFullPanelDial::CampaignSelectInit
};

FullScreen RFullPanelDial::campaignentername=
{
	{
		{
			FIL_CAMPAIGNSELECT_640,
			{{5,370},
			{50,30},
			{0,0}
			},
			540,10
		},
		{
			FIL_CAMPAIGNSELECT_800,
			{{7,380},
			{30,60},
			{30,20}
			},
			20,560
		},
		{
			FIL_PHASESELECT,
			{{316,88},
			{250,500},
			{316,144}
			},
			35,710
		},
		{
			FIL_CAMPAIGNSELECT_1280,
			{{40,800},	
			{120,150},
			{60,150}
			},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_BACK,&title},
		{IDS_BEGIN,NULL,&RFullPanelDial::LaunchMapFirstTime},
		{0,&campaignselect},
		{0,&gametype},
		{0,&singleplayer},
	},
	&RFullPanelDial::CampaignEnterNameInit
};

FullScreen RFullPanelDial::enddayreview=
{
	{
		{
			FIL_CAMPAIGNSELECT_640,
			{{5,370},
			{50,30},
			{0,0}
			},
			540,10
		},
		{
			FIL_CAMPAIGNSELECT_800,
			{{7,380},
			{30,60},
			{30,20}
			},
			20,560
		},
		{
			FIL_ENDOFDAYREVIEW,
			{{10,30},
			{513, 437},
			{507, 72}
			},
			35,710
		},
		{
			FIL_CAMPAIGNSELECT_1280,
			{{40,800},	
			{120,150},
			{60,150}
			},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
#ifndef BOB_PREVIEW_VER
		{IDS_CONTINUE,NULL,&RFullPanelDial::ReturnToMapAfterReview},
#else
		{IDS_CONTINUE,&title},
		{IDS_DISABLEDEMO,&title},
#endif
	},
	&RFullPanelDial::EndDayReviewInit
};
FullScreen RFullPanelDial::lastdayreview=
{
	{
		{
			FIL_CAMPAIGNSELECT_640,
			{{5,370},
			{50,30},
			{0,0}
			},
			540,10
		},
		{
			FIL_CAMPAIGNSELECT_800,
			{{7,380},
			{30,60},
			{30,20}
			},
			20,560
		},
		{
			FIL_ENDOFDAYREVIEW,
			{{10,30},
			{513, 437},
			{507, 72}
			},
			35,710
		},
		{
			FIL_CAMPAIGNSELECT_1280,
			{{40,800},	
			{120,150},
			{60,150}
			},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_CONTINUE,&title},
	},
	&RFullPanelDial::EndDayReviewInit
};

FullScreen RFullPanelDial::campover=
{
	{
		{
			FIL_CAMPAIGNSELECT_640,
			{{5,370},
			{5,5},
			{5,5}
			},
			20,560
		},
		{
			FIL_CAMPAIGNSELECT_800,
			{{7,500},
			{5,5},
			{5,5}
			},
			20,560
		},
		{
			FIL_NULL,
			{{0,0},
			{100,50},
			{5,5}
			},
			25,720
		},
		{
			FIL_CAMPAIGNSELECT_1280,
			{{40,800},
			{5,5},
			{5,5}
			},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_BACK,&title},
	},
	&RFullPanelDial::CampaignOverInit
};
#define  MAPSPECIALLAYOUT									   \
	{															\
		{														 \
			FIL_CAMPAIGNSELECT_640,								  \
			{{5,370},											   \
			{5,5},													\
			{5,5}													 \
			},														  \
			540,10													   \
		},																\
		{																 \
			FIL_CAMPAIGNSELECT_800,										  \
			{{7,500},													   \
			{10,24},															\
			{10,320}															 \
			},																  \
			20,560															   \
		},																		\
		{																		 \
			FIL_NULL,											  \
			{{10,500},						   \
			{80,40},																\
			{80,360}							 \
			},																		  \
			25,720																	   \
		},																				\
		{														\
			FIL_CAMPAIGNSELECT_1280,							 \
			{{40,800},		  \
			{100,50},												   \
			{100,450}				\
			},														 \
			40,960													  \
		},															   \
	}

FullScreen RFullPanelDial::mapspecials=
{
	MAPSPECIALLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_CONTINUE,NULL,&RFullPanelDial::LaunchMapIfAlive},
	},
	&RFullPanelDial::MapSpecialsInit
};

FullScreen RFullPanelDial::deadpilot=
{
	MAPSPECIALLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_TITLE7,&singleplayer,&RFullPanelDial::CleanUpComms},
		{IDS_CONTINUE,NULL,&RFullPanelDial::ContinueAlthoughDead},
		{IDS_LOADGAME,NULL,&RFullPanelDial::ReloadBecauseDead},
	},
	&RFullPanelDial::DeadPilotInit
};
FullScreen RFullPanelDial::specialdebrief=
{
	MAPSPECIALLAYOUT,
	FullScreen::Align::HORIZ,
	{
		{IDS_CONTINUE,NULL,&RFullPanelDial::ContinueAfterSpecialDebrief},
	},
};


FullScreen RFullPanelDial::quickview=
{
	{
		{
			FIL_QUICKMISSION_640,
			{{15,15}},
			15,440
		},
		{
			FIL_QUICKMISSION_800,
			{{20,20}},
			20,560
		},
		{
			FIL_QUICKSHOTMAIN,
			{
				{25,20},
			},
			25,710
		},
		{
			FIL_QUICKMISSION_1280,
			{{40,100}},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_READYROOM,&readyroomhostmatch, &RFullPanelDial::SelectReadyRoom}
	},
	&RFullPanelDial::QuickViewInit
};


FullScreen RFullPanelDial::commsquick=
{
	{
		{
			FIL_QUICKMISSION_640,
			{{15,15}},
			15,440
		},
		{
			FIL_QUICKMISSION_800,
			{{20,20},{20,234}},
			20,560
		},
		{
			FIL_QUICKSHOTMAIN,
			
			{{25,20},{25,300},{600,300}},
			
			25,710
		},
		{
			FIL_QUICKMISSION_1280,
			{{40,100},{40,375}},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_TITLE7,&title,&RFullPanelDial::AllowExitFromComms},
		{IDS_READYROOM,&readyroomhostmatch, &RFullPanelDial::SelectReadyRoom}
	},
	&RFullPanelDial::QuickMissionInit
};

#endif

FullScreen RFullPanelDial::quickmission=
{
	{
		{
			FIL_QUICKMISSION_640,
			{{15,15},{15,200}},
			15,440
		},
		{
			FIL_QUICKMISSION_800,
			{{20,20},{20,234},{400,400}},
			20,560
		},
		{
			FIL_QUICKSHOTMAIN,
			{{25,20},{25,250},{600,300}},
			25,710
		},
		{
			FIL_QUICKMISSION_1280,
			{{40,100},{40,375}},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_BACK,&title,&RFullPanelDial::CheckForDemo},
		{IDS_FLY,&bobfrag,&RFullPanelDial::CheckForMissingMission}
	},
	&RFullPanelDial::QuickMissionInit
};
FullScreen RFullPanelDial::bobfrag=
{
	{
		{
			FIL_QUICKMISSION_640,
			{{15,15},{15,200}},
			15,440
		},
		{
			FIL_QUICKMISSION_800,
			{{20,20},{20,234}},
			20,560
		},
		{
			FIL_LWFRAG,
			{{20,20},{20,800}},
			25,710
		},
		{
			FIL_QUICKMISSION_1280,
			{{40,100},{40,375}},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_BACK,&quickmission,&RFullPanelDial::ReturnToMap},
		{IDS_CONFIGGAME,&flightoptions,&RFullPanelDial::FragBackupOptions},
		{IDS_FLY,&quickmissionflight,&RFullPanelDial::FragFly2}
	},
	&RFullPanelDial::BoBFragInit
};
FullScreen RFullPanelDial::quickmissionflight=
{

	{	{FIL_NULL,{0,0},50,400},
		{FIL_NULL,{0,0},50,600},
		{FIL_NULL,{0,0},50,700},
		{FIL_NULL,{0,0},50,1000}
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_QUICKMISSION2,NULL,&RFullPanelDial::QuitFlying}
	},
	&RFullPanelDial::StartFlying
};

FullScreen RFullPanelDial::quickmissiondebrief=
{
	{
		{
			FIL_QUICKMISSION_640,
			{
				{15,15},
				{15,190}
			},
			15,440
		},
		{
			FIL_QUICKMISSION_800,
			{
				{20,20},
				{20,234}
			},
			20,560
		},
		{
			FIL_QUICKSHOTDEBRIEF,
			{
				{25,25},
				{25,300},
			},
			25,710
		},
		{
			FIL_QUICKMISSION_1280,
			{
				{40,100},
				{40,380},
			},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_QUICKMISSION1,&quickmission,&RFullPanelDial::IfCommsToReadyRoom},
		{IDS_REPORT,NULL},
		{IDS_DIARY,&quickmissiondebriefgrnd},
#ifndef	 BOB_DEMO_VER
		{IDS_REPLAYTITLE,&replaysave,&RFullPanelDial::DebriefReplayCheck}
#endif
	},
	&RFullPanelDial::QuickMissionDebriefInit
};
	
FullScreen RFullPanelDial::quickmissiondebriefgrnd=
{
	{
		{
			FIL_QUICKMISSION_640,
			{
				{15,15},
				{15,190}
			},
			15,440
		},
		{
			FIL_QUICKMISSION_800,
			{
				{20,20},
				{20,234}
			},
			20,560
		},
		{
			FIL_QUICKSHOTDEBRIEF,
			{
				{25,25},
				{25,300},
			},
			25,710
		},
		{
			FIL_QUICKMISSION_1280,
			{
				{40,100},
				{40,380},
			},
			40,960
		},
	},
	FullScreen::Align::HORIZ,
	{
		{IDS_QUICKMISSION1,&quickmission,&RFullPanelDial::IfCommsToReadyRoom},
		{IDS_REPORT,&quickmissiondebrief},
		{IDS_DIARY,NULL},
#ifndef	 BOB_DEMO_VER
		{IDS_REPLAYTITLE,&replaysave,&RFullPanelDial::DebriefReplayCheck}
#endif
	},
	&RFullPanelDial::QuickMissionDebriefGrndInit
};
