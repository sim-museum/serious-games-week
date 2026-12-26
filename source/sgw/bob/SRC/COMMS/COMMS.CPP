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

#define	F_COMMON
#define IDIRECTPLAY2_OR_GREATER
#include	"DOSDEFS.H"
#include	<stdio.h>
#include	<stdlib.h>

#include 	<windows.h>
#include	"dplay.h"
#include	"dplobby.h"

#include	"MYERROR.H"

#include	"WORLDINC.H"
#include	"UNIQUEID.H"
#include	"FILES.G"
#include	"3DINSTR.H"
#include	"SAVEGAME.H"
#include	"WINMOVE.H"


#include	"MISSSUB.H"
#include	"COMMS.H"

#include	"CBUFFER.H"
#include	"AGGRGTOR.H"
#include	"MISSMAN2.H"
#include	"MYTIME.H"
#include	"GLOBREFS.H"
#include	"STUB3D.H"
#include	"CTIMEOUT.H"
#include	"../MFC/RESOURCE.H"
#include	"REPLAY.H"
#include	"BSTREAM.H"
#include	"RCHATTER.H"
#include	"PERSONS2.H"
#include	"OVERLAY.H"
#include	"MILES.H"
#include	"MYMATH.H"

#if defined(BOB_LINUX)
extern int bob_mpcamp_guest_hostpack, bob_mpcamp_guest_hostsq; void bob_mpcamp_opposite_side(int hostpack);
unsigned long bob_savegame_rx_ms=0;
int bob_mpcamp_hostpack=-1, bob_mpcamp_hostsq=-1;
extern ULong bob_savegame_to;
extern ULong bob_earlygo_ms[];
#endif

H2HPlayerInfo DPlay::H2H_Player[MAXPLAYERS];

DPlay _DPlay;

#ifndef	BOB_DEMO_VER
DEFINE_GUID(BOB_GUID); 
#else
DEFINE_GUID(BOB_GUID); 
#endif 

BOOL WINAPI	EnumConnectionsCallback(LPCGUID lpguidSP, LPVOID lpConnection, DWORD dwConnectionSize,
									LPCDPNAME lpName, DWORD dwFlags, LPVOID pContext);

BOOL WINAPI EnumSessionsCallback(LPCDPSESSIONDESC2 lpSessionDesc, LPDWORD lpdwTimeOut,
								DWORD dwFlags, LPVOID lpContext);

BOOL WINAPI EnumSessionsDataCallback(LPCDPSESSIONDESC2 lpSessionDesc, LPDWORD lpdwTimeOut,
								DWORD dwFlags, LPVOID lpContext);

void DPlay::ExitDirectPlay ()
{
	PlayerCreated = FALSE;
	Implemented = FALSE;
	singlesession=false;
	SideSelected=false;
	Host=FALSE;
	csync=false;	

	delete [] CommsPacketPtr;
	CommsPacketPtr=NULL;
	CommsPacketLength=0;

	lpAppGuid=NULL;

	if (lpDP4)
	{
		lpDP4->CancelMessage(0,0);
		lpDP4->Close();
		lpDP4->Release();
		lpDP4=NULL;
	}

	DeleteAIACPositionsList();

	DeleteSessionList();

	DeleteServiceList();

	DeleteLobbyInfo();

	ClearDeadPilots();
}

Bool DPlay::UIMultiPlayInit ()
{
	Lobbied=FALSE;

	if (!CreateDPlayInterface())
		return FALSE;

	return TRUE;
}

Bool DPlay::UISelectServiceProvider(char* servicename)
{
	HRESULT res=DPERR_INVALIDPARAMS;
	LPENUMSERVICE temp;

	temp=ServiceList;

	while (temp)
	{
		if (!strcmp(servicename,temp->sname))
		{
			res=lpDP4->InitializeConnection(temp->connection,0);

			if (res==DP_OK)
			{
				if (temp->sid==DPSPGUID_MODEM)
				{

					RateDivider=3;
 					CommsTimeoutLength=20000;
					singlesession=false;
				}
				else if (temp->sid==DPSPGUID_TCPIP)
				{

					RateDivider=3;
					CommsTimeoutLength=20000;
					singlesession=false;
				}
				else if (temp->sid==DPSPGUID_SERIAL)
				{

					RateDivider=1;
					CommsTimeoutLength=5000;
					singlesession=true;
				}
				else if (temp->sid==DPSPGUID_IPX)
				{

					RateDivider=2;
					CommsTimeoutLength=50000;
					singlesession=false;
				}
				else
				{

					RateDivider=3;
					CommsTimeoutLength=20000;
					singlesession=false;
				}
			}
			break;
		}
		temp=temp->Next;
	}

	if (res!=DP_OK)										
		return FALSE;

	return TRUE;
}

bool DPlay::UIGetSessionListUpdate ()
{
	HRESULT res=DP_OK;						
	DPSESSIONDESC2 DPSessionDesc2;

	DeleteSessionList();

#if defined(BOB_LINUX)
	if (!lpAppGuid || !lpDP4)
	{
		static int _rep = 0;
		if (_rep++ < 3 || getenv("BOB_TRACE_DPLAY"))
			fprintf(stderr, "[dplay] UIGetSessionListUpdate: not initialised "
			                "(lpAppGuid=%p lpDP4=%p) -- poll skipped\n",
			        (void*)lpAppGuid, (void*)lpDP4);
		return false;
	}
#endif
	ZeroMemory( &DPSessionDesc2,sizeof(DPSESSIONDESC2));

	DPSessionDesc2.dwSize = sizeof (DPSESSIONDESC2);
 	DPSessionDesc2.guidApplication=*lpAppGuid;					

	if (lpDP4)
		res = lpDP4->EnumSessions (
			(LPDPSESSIONDESC2)&DPSessionDesc2,
			(DWORD)0,
			EnumSessionsCallback,
			(LPVOID)NULL,
			(DWORD)(DPENUMSESSIONS_AVAILABLE|DPENUMSESSIONS_ASYNC)
			);

#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_SESSIONS")) {
		int n = 0;
		for (LPENUMSESSION e = SessionList; e; e = e->Next) {
			fprintf(stderr, "[sessions] %d: \"%s\"\n", n, e->sname ? e->sname : "(null)");
			n++;
		}
		fprintf(stderr, "[sessions] UIGetSessionListUpdate -> %d session(s), res=%s\n",
		        n, res == DP_OK ? "DP_OK" : "FAIL");
		fflush(stderr);
	}
#endif

	if (res!=DP_OK) 
		return false;

	return true;
}

bool DPlay::UIAssignServices()
{
	HRESULT res;

	DeleteServiceList();

#if defined(BOB_LINUX)
	if (!lpDP4 || !lpAppGuid)
	{
		if (getenv("BOB_TRACE_DPLAY"))
			fprintf(stderr, "[dplay] UIAssignServices: not initialised "
			                "(lpAppGuid=%p lpDP4=%p)\n", (void*)lpAppGuid, (void*)lpDP4);
		return false;
	}
#endif
	res=lpDP4->EnumConnections(lpAppGuid,EnumConnectionsCallback,NULL,0);

	if (res!=DP_OK)
		return false;

	return true;
}

Bool DPlay::UINewPlayer (char* Name, char* SessionName)
{
#if defined(BOB_LINUX)
	if (!lpAppGuid || !lpDP4)
	{
		fprintf(stderr, "[dplay] UINewPlayer: DirectPlay not initialised "
		                "(lpAppGuid=%p lpDP4=%p) -- refusing\n",
		        (void*)lpAppGuid, (void*)lpDP4);
		return FALSE;
	}
#endif
	HRESULT res;
	DPSESSIONDESC2 DPSessionDesc2;

	if (!strlen(Name))
		return FALSE;

	if (UIPlayerType==PLAYER_HOST)
	{

		ZeroMemory(&DPSessionDesc2, sizeof(DPSESSIONDESC2));

		DPSessionDesc2.dwSize = sizeof (DPSESSIONDESC2);
		DPSessionDesc2.dwMaxPlayers = MAXPLAYERS+1;
		DPSessionDesc2.guidApplication=*lpAppGuid;				
		DPSessionDesc2.dwCurrentPlayers=0;

		DPSessionDesc2.lpszSessionNameA=new char[PLAYERNAMELEN];
		strcpy( DPSessionDesc2.lpszSessionNameA, _DPlay.SessionName);
		
		DPSessionDesc2.dwFlags|=DPSESSION_DIRECTPLAYPROTOCOL
								|DPSESSION_KEEPALIVE
								| DPSESSION_OPTIMIZELATENCY;
								
		res=lpDP4->Open(&DPSessionDesc2,DPOPEN_CREATE);

		delete [] DPSessionDesc2.lpszSessionNameA;

		if (res!=DP_OK)
			return FALSE;

		Host = TRUE;
	}
	else if (UIPlayerType==PLAYER_GUEST)
	{

		if (!strlen(SessionName))
			return FALSE;
	
		ZeroMemory( &DPSessionDesc2, sizeof(DPSESSIONDESC2));

		DPSessionDesc2.dwSize = sizeof (DPSESSIONDESC2);

		DPSessionDesc2.guidApplication = *lpAppGuid;
		DPSessionDesc2.lpszSessionNameA=new char[PLAYERNAMELEN];
		strcpy( DPSessionDesc2.lpszSessionNameA, _DPlay.SessionName);
		
		res = lpDP4->EnumSessions (
			(LPDPSESSIONDESC2)&DPSessionDesc2,
			(DWORD)0,
			EnumSessionsDataCallback,
			(LPVOID)SessionName,
			(DWORD)(DPENUMSESSIONS_AVAILABLE|DPENUMSESSIONS_ASYNC)
			);

		delete [] DPSessionDesc2.lpszSessionNameA;

		if (tempdpsessdesc2!=NULL)
		{
			CopyMemory(&DPSessionDesc2,tempdpsessdesc2,sizeof(DPSESSIONDESC2));
			delete [] tempdpsessdesc2;
			tempdpsessdesc2=NULL;
		}

		if (res!=DP_OK)
			return FALSE;

		res=lpDP4->Open ( &DPSessionDesc2,DPOPEN_JOIN );

		if (res!=DP_OK)
			return FALSE;

		Host = FALSE;
	}
	else
		return FALSE;

	if (!SetUpPlayer())
		return FALSE;

	return TRUE;
}

#if defined(BOB_LINUX)
extern "C" { extern char bob_join_refused_host_note[400]; extern unsigned bob_join_refused_host_seq; extern char bob_join_refused_host_lines[2][100]; }
const char* bob_mp_refused_note(void) { return bob_join_refused_host_note; }
extern "C" int bob_mp_places(void);
extern "C" int bob_mp_qm_now(void);
void bob_mp_show_refused_join(void)
{
	static unsigned shown = 0;
	if (!_DPlay.Host || bob_join_refused_host_seq == shown || !bob_join_refused_host_note[0]) return;
	shown = bob_join_refused_host_seq;
	char who[] = "Game";
	for (int l = 0; l < 2; l++)
	{
		char line[100]; snprintf(line, sizeof line, "%s", bob_join_refused_host_lines[l]);
		if (!line[0]) continue;
		_DPlay.DisplayChatDialogue(who, line);
		_DPlay.AddChatMessageToBuffer(who, line);
	}
	fprintf(stderr, "[mp] shown to the host: %s\n", bob_join_refused_host_note); fflush(stderr);
}
#endif
void DPlay::UIUpdateMainSheet ()
{
	char* RecPacket;
	ULong RecPacketLen=0;
	ULong n,from;
	Bool	stop=TRUE;
	Bool	retval;

	if (LeaveCommsFlag)
		return;
#if defined(BOB_LINUX)
	bob_mp_show_refused_join();
#endif

	{
		static int oldclear = -1;
		if (oldclear < 0) oldclear = getenv("BOB_MP5_OLDCLEAR") ? 1 : 0;
		if (oldclear || !GameRunning)
			Implemented=FALSE;
		else if (getenv("BOB_TRACE_DPLAY"))
		{
			static long kept = 0;
			if (kept++ < 4)
				fprintf(stderr, "[mp] UIUpdateMainSheet: KEPT Implemented=1 (GameRunning) -- the"
				                " pre-launch tick no longer wipes the SendInitPacket gate\n"),
				fflush(stderr);
		}
	}

	if (FlyNowFlag)
		return;

	for (n=0;n<MAXPLAYERS;n++)
	{
		if ((H2H_Player+n)->status==CPS_3D)
			stop=FALSE;
	}

	if (stop)
	{
		GameRunning=FALSE;
	}

#if defined(BOB_LINUX)
	if (Implemented && mySlot >= 0 && mySlot < MAXPLAYERS
	    && (H2H_Player[mySlot].status == CPS_3D || (Inst3d::InThe3D() && !getenv("BOB_MP_UIPUMP_STATUSONLY")))
	    && !getenv("BOB_MP_UIPUMP_IN3D"))
	{
		if (getenv("BOB_TRACE_AGG")) { static long n = 0; static time_t last = 0; time_t now = time(0); n++;
			if (now != last) { last = now; fprintf(stderr, "[agg] UIUpdateMainSheet: in 3-D, pump left to the 3-D dispatcher (%ld ticks/s)\n", n); fflush(stderr); n = 0; } }
		return;
	}
#endif
	{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:564"; }
	while (ReceiveNextMessageToMe(RecPacket,RecPacketLen,from,DPRECEIVE_TOPLAYER))
	{
		if (from==DPID_SYSMSG)
			retval=ProcessSystemMessage(RecPacket);
		else
		{

#if defined(BOB_LINUX)
			if (getenv("BOB_TRACE_DPLAY"))
			{
				fprintf(stderr,"[mp] UIUpdateMainSheet: packet from=%lu aggID=%lu len=%lu -> %s\n",
					(unsigned long)from,(unsigned long)aggID,(unsigned long)RecPacketLen,
					(from!=aggID)?"dispatch":"DROPPED as aggregator traffic");
				fflush(stderr);
			}
#endif
			if (from!=aggID)
			{
				retval=ProcessPlayerMessage(RecPacket,RecPacketLen,from);
				if (!retval) 
					break;
			}
		}
	}

	if (Host)
		EmptyAggregatorQueue();

	if (MainSheetCount) 
	{

		InitMainSheetInfo();
		MainSheetCount=0;
	}
}

void DPlay::UILeavingMainSheet ()
{
	if (PlayerCreated)
	{

		GENERIC data;

		data.PacketID=PID_PLAYERQUIT;
		data.PlayerID=myDPlayID;

		lpDP4->SendEx (myDPlayID,playergroupID,DPSEND_NOSENDCOMPLETEMSG|DPSEND_GUARANTEED,&data,sizeof(GENERIC),0,0,NULL,NULL);

		MyTeamKills=0;
		MyTeamDeaths=0;
		EnemyTeamKills=0;
		EnemyTeamDeaths=0;

		if (!Host)
			_Replay.RestorePrefs(true);
		else
			RestoreHostPrefs();
	}
}

Bool DPlay::UISendPrefs (ULong to)
{
	UIPREFSDATA UIPrefsData;

	if (PlayerCreated && Host)
	{
		UIPrefsData.PacketID = PID_PREFSDATA;

		UIPrefsData.PlayerID = myDPlayID;

		Save_Data.gamedifficulty|=GD_VULNERABLE;
		Save_Data.gamedifficulty|=GD_GROUNDCOLLISIONS;

		Save_Data.gamedifficulty|=GD_COLLISIONS;			

		Save_Data.flightdifficulty%=FD_ENGINEMANAGMENT;
#if defined(BOB_LINUX)
		{
			extern int bob_aids_off();
			if (bob_aids_off())
			{
				Save_Data.gamedifficulty|=GD_PADLOCKONLYWHENVIS;
				Save_Data.gamedifficulty%=GD_TACTICALRANGE;
				Save_Data.gamedifficulty%=GD_PERFECTRADARASSISTEDGUNSIGHT;
				Save_Data.gamedifficulty%=GD_REALISTICRADARASSISTEDGUNSIGHT;
				Save_Data.gamedifficulty%=GD_VISIBLEMIGSCHEAT;
				Save_Data.gamedifficulty%=GD_AUTOVECTORING;
				Save_Data.gamedifficulty%=GD_UNLIMITEDARM;
				Save_Data.gamedifficulty|=GC_MULTIPLAYERVIEWRESTRICTED;
				Save_Data.gamedifficulty%=GD_AUTOPADLOCKTOG;
				Save_Data.detail_3d%=DETAIL3D_PADLOCKCHEAT;
				Save_Data.detail_3d|=DETAIL3D_PADLOCKCLOUD;
			}
		}
#endif

		UIPrefsData.flightdifficulty	=	Save_Data.flightdifficulty;
		UIPrefsData.gamedifficulty		=	Save_Data.gamedifficulty;
		UIPrefsData.targetsize			=	Save_Data.targetsize;
		UIPrefsData.autopilotskillLW	= 	Save_Data.autopilotskillLW;
		UIPrefsData.autopilotskillRAF	= 	Save_Data.autopilotskillRAF;

		UIPrefsData.GEffects=Save_Data.hardwareconfig[HW_GEFFECTS];
		UIPrefsData.InjuryEffects=Save_Data.hardwareconfig[HW_INJURYEFFECTS];
		UIPrefsData.WhiteOuts=Save_Data.hardwareconfig[HW_WHITEOUT];
		UIPrefsData.ACNames=Save_Data.detail_3d[DETAIL3D_PADLOCKCHEAT];
		UIPrefsData.Clouds=Save_Data.hardwareconfig[HW_FLUFFYCLOUDS];

		if (SendMessageToPlayer((char*)&UIPrefsData,sizeof(UIPREFSDATA),to))
			return TRUE;
	}
	return FALSE;
}

void DPlay::UISendDialogue (char* Text)
{
	UIPLAYERDATA UIPlayerData;
	ULong UIPlayerSize;

	strncpy( &((H2H_Player+mySlot)->dialogue[0]),Text,99);
	H2H_Player[mySlot].dialogue[99]='\0';

	CopyMemory((char*)(&UIPlayerData.playerinfo),(char*)(H2H_Player+mySlot),sizeof(H2HPlayerInfo));

	UIPlayerData.PlayerID=sendtowho;

	UIPlayerData.PacketID = PID_MESSAGE;

	UIPlayerSize = sizeof (UIPLAYERDATA);
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_DPLAY"))
		fprintf(stderr,"[chat] tx \"%s\" (to=%lu)\n",H2H_Player[mySlot].dialogue,(unsigned long)sendtowho), fflush(stderr);
#endif

	SendMessageToGroup((char*)&UIPlayerData,UIPlayerSize);
}

#if defined(BOB_LINUX)
extern "C" void bob_mp_seed_quickdef(int gameIndex, int isHost);
#endif

Bool DPlay::UINetworkSelectFly ()
{
#if defined(BOB_LINUX)
	bob_mp_seed_quickdef((int)GameIndex, (int)Host);
#endif
	HRESULT res;
	UIPLAYERDATA UIPlayerData;
	ULong UIPlayerSize;
	char* RecPacket;
	ULong RecPacketLen,From;
	H2HPlayerInfo* thisH2H_Player;
	ULong	n;

#ifdef CTRACE
	FILE* fp=fopen("ctrace.txt","at");
	fprintf(fp,"UINetworkSelectFly\n");
	fprintf(fp,"==================\n");
#endif


	CountPlayers(false);									
															
	if (Host)												
	{														
		if (GameType>TEAMPLAY)								
		{													
			if (!AllPlayersHaveSlots())						
			{												
				CommsMessage(IDS_NOTSLOTS);					
				return FALSE;								
			}												
		}													
		else												
		{													
			for (n=0;n<MAXPLAYERS;n++)						
			{												
				if (H2H_Player[n].status!=CPS_NONE && H2H_Player[n].status!=CPS_READYROOM)
				{
#if defined(BOB_LINUX)
					fprintf(stderr, "[mp] UINetworkSelectFly: REFUSED -- player %lu status=%d (want CPS_NONE=%d or CPS_READYROOM=%d)\n",
					        (unsigned long)n, (int)H2H_Player[n].status, (int)CPS_NONE, (int)CPS_READYROOM);
					fflush(stderr);
#endif
					return FALSE;
				}
			}													
		}														
	}															

	if (!PlayerCreated)
	{
#ifdef CTRACE
		fprintf(fp,"PlayerNotCreated\n");
		fclose(fp);
#endif
#if defined(BOB_LINUX)
		fprintf(stderr, "[mp] UINetworkSelectFly: REFUSED -- PlayerCreated is false\n"); fflush(stderr);
#endif
		return FALSE;
	}

	Joining=FALSE;
	JustJoined=FALSE;
	SimulateExitKey=FALSE;

	ResetAllocPacket();

		#if defined(BOB_LINUX)
	if (GameType<COMMSCAMPAIGN)
#endif
		ClearPackages();

	if (Host)
	{
		if (!UISendFlyNow())
 		{
#ifdef CTRACE
			fprintf(fp,"SendFlyNow message failed\n");
			fclose(fp);
#endif
#if defined(BOB_LINUX)
			fprintf(stderr, "[mp] UINetworkSelectFly: REFUSED -- UISendFlyNow() failed\n"); fflush(stderr);
#endif
			return FALSE;
		}

		if (!GetAllGoResponses())
		{
#if defined(BOB_LINUX)
			fprintf(stderr, "[mp] UINetworkSelectFly: REFUSED -- GetAllGoResponses() returned false\n"); fflush(stderr);
#endif
			return FALSE;
		}
		else
			SendHostGo();
	}
	else
	{
		SendGoResponse();
#if defined(BOB_LINUX)
		if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[go] guest: sent go, waiting for the host's go\n");
		{ bool hg=GetHostGo(); if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[go] guest: host go %s\n", hg?"received":"TIMED OUT"); if (!hg) return FALSE; }
#else
		if (!GetHostGo())
			return FALSE;
#endif
	}
#ifdef CTRACE
		fprintf(fp,"begin info collection\n");
		fflush(fp);
#endif

	for (n=0;n<MAXPLAYERS;n++)
	{
		if (H2H_Player[n].status!=CPS_NONE)
		{
			H2H_Player[n].status=CPS_3D;
		}

		H2H_Player[n].kills=0;
		H2H_Player[n].deaths=0;
		H2H_Player[n].assists=0;
		MyTeamKills=0;		
		MyTeamDeaths=0;
		EnemyTeamKills=0;		
		EnemyTeamDeaths=0;
	}

	csync=false;

	UpdateMessages();

	if (GameType<COMMSQUICKMISSION)
	{
		if (!UpdateMissionConditions())
		{
#ifdef CTRACE
			fprintf(fp,"updatemissionconds FAILED\n");
			fclose(fp);
#endif
			return FALSE;
		}
	}

	if (GameType==COMMSQUICKMISSION)
	{
		if (Host)
		{
			if (!SendCampaignStruc(false))
			{
				return FALSE;
			}
		}
		else
		{
			if (!ReceiveCampaignStruc())
			{
				return FALSE;
			}
		}
	}
#if defined(BOB_LINUX)
	if (GameType==COMMSCAMPAIGN)
	{
		if (Host)
		{
			if (!SendSaveGame(false,false))
				return FALSE;
		}
		else
		{
			if (bob_savegame_rx_ms && timeGetTime()-bob_savegame_rx_ms < CommsTimeoutLength*2)
			{
				if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] launch: host savegame already loaded %lu ms ago\n",(unsigned long)(timeGetTime()-bob_savegame_rx_ms));
			}
			else if (!ReceiveStartupSaveGame(false))
			{
				if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] launch: no host savegame -- not launching\n");
				return FALSE;
			}
			if (!getenv("BOB_MP_GUESTBIN_OLD"))
			{
				Todays_Packages.SaveBin();
				if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] launch: the runtime packs written from the host's savegame\n");
			}
		}
	}
#endif

#ifdef CTRACE
	fclose(fp);
#endif

	ULong	squads[PT_GER_NONFLY+1];

	if (GameType<COMMSQUICKMISSION)
	{
		FillCSQuickStruc();

		for (n=0;n<=PT_GER_NONFLY;n++)
		{
			squads[n]=0;
		}

		for (n=0;n<MAXPLAYERS;n++)
		{
			H2H_Player[n].position=squads[H2H_Player[n].squadron];
			squads[H2H_Player[n].squadron]++;
		}
	}

	#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] launch: my seat squadron %d aircraft %d\n",(int)H2H_Player[mySlot].squadron,(int)H2H_Player[mySlot].position);
#endif
#if defined(BOB_LINUX)
	MMC.playersquadron=BobH2HSq(H2H_Player[mySlot]);
#else
	MMC.playersquadron=H2H_Player[mySlot].squadron;
#endif
	MMC.playeracnum=H2H_Player[mySlot].position;

	GR_amberstrength = MAXPLAYERS;

	InitialFlagReset();

	return TRUE;
}

void DPlay::DeleteServiceList()
{
	LPENUMSERVICE temp1,temp2;
	temp1=ServiceList;

	while (temp1)
	{
		delete[]temp1->sname;
		delete[]temp1->connection;

		temp2=temp1->Next;
		temp1->Next=NULL;

		delete temp1;

		temp1=temp2;
	}
	ServiceList=NULL;
}

Bool	DPlay::CreateDPlayInterface()
{
	HRESULT res;

	res = CoCreateInstance( CLSID_DirectPlay, NULL, CLSCTX_INPROC_SERVER, 
		IID_IDirectPlay4A, (LPVOID*)&lpDP4);
	
	lpAppGuid=(LPGUID)&BOB_GUID;		

	if (res!=DP_OK)
		return FALSE;

	return TRUE;
}

void	DPlay::CountPlayers(bool joining)
{
	CurrPlayers=0;

	for (ULong n=0;n<MAXPLAYERS;n++)
	{
		if (joining)
		{
			if (H2H_Player[n].status==CPS_3D)
				CurrPlayers++;
		}
		else
		{
			if (H2H_Player[n].status!=CPS_NONE)
				CurrPlayers++;
		}
	}

	if (joining)
		CurrPlayers++;
}

BOOL WINAPI	EnumConnectionsCallback(LPCGUID lpguidSP,
									LPVOID lpConnection,
									DWORD dwConnectionSize,
									LPCDPNAME lpName,
									DWORD dwFlags,
									LPVOID pContext)
{
	ULong namelen;
	LPENUMSERVICE temp=_DPlay.ServiceList;

	if (lpguidSP)
	{
		if (_DPlay.ValidService(lpName->lpszShortNameA))
		{
			LPENUMSERVICE nextservice=new ENUMSERVICE;

			nextservice->Next=NULL;

			nextservice->sid=*lpguidSP;

			namelen=strlen(lpName->lpszShortNameA);
			nextservice->sname=new char[namelen+1];

			strcpy(nextservice->sname,lpName->lpszShortNameA);

			nextservice->connsize=dwConnectionSize;
			nextservice->connection=new UByte[dwConnectionSize];

			CopyMemory(nextservice->connection,lpConnection,dwConnectionSize);

			if (_DPlay.ServiceList==NULL)
			{
				_DPlay.ServiceList=nextservice;
			}
			else
			{
				while (temp->Next)
					temp=temp->Next;

				temp->Next=nextservice;
			}

			nextservice=NULL;
		}
	}

	return TRUE;
}

BOOL WINAPI EnumSessionsCallback(LPCDPSESSIONDESC2 lpSessionDesc,
								LPDWORD lpdwTimeOut,
								DWORD dwFlags,
								LPVOID lpContext)
{
	ULong namelen;
	LPENUMSESSION temp=_DPlay.SessionList;

	if (lpSessionDesc)
	{
		LPENUMSESSION newsess=new ENUMSESSION;

		newsess->Next=NULL;
		namelen=strlen(lpSessionDesc->lpszSessionNameA);
		newsess->sname=new char[namelen+1];

		strcpy(newsess->sname,lpSessionDesc->lpszSessionNameA);

		if (_DPlay.SessionList==NULL)
		{
			_DPlay.SessionList=newsess;
		}
		else
		{
			while (temp->Next)
				temp=temp->Next;

			temp->Next=newsess;
		}

		newsess=NULL;

		return TRUE;
	}
	return FALSE;
}

BOOL WINAPI EnumSessionsDataCallback(LPCDPSESSIONDESC2 lpSessionDesc,
								LPDWORD lpdwTimeOut,
								DWORD dwFlags,
								LPVOID lpContext)
{
	if (lpSessionDesc)
	{
		if (!strcmp((char*)lpContext, lpSessionDesc->lpszSessionNameA))
		{
			_DPlay.tempdpsessdesc2=new char[sizeof(DPSESSIONDESC2)];
			CopyMemory(_DPlay.tempdpsessdesc2,lpSessionDesc,sizeof(DPSESSIONDESC2));

			return FALSE;
		}
		return TRUE;
	}
	return FALSE;
}

Bool	DPlay::ProcessSystemMessage(char* message)
{
	LPDPMSG_GENERIC Mess,Mess2;
	ULong n;
	
	Mess=(LPDPMSG_GENERIC)message;

	switch (Mess->dwType)
	{
		case DPSYS_ADDGROUPTOGROUP:
			LPDPMSG_ADDGROUPTOGROUP Mess2;

			Mess2=(LPDPMSG_ADDGROUPTOGROUP)message;
			break;

		case DPSYS_ADDPLAYERTOGROUP:
			LPDPMSG_ADDPLAYERTOGROUP Mess3;

			Mess3=(LPDPMSG_ADDPLAYERTOGROUP)message;

			lpDP4->AddPlayerToGroup(Mess3->dpIdGroup,Mess3->dpIdPlayer);
			break;

		case DPSYS_CHAT:
			LPDPMSG_CHAT Mess4;

			Mess4=(LPDPMSG_CHAT)message;
			break;

		case DPSYS_CREATEPLAYERORGROUP:
			LPDPMSG_CREATEPLAYERORGROUP Mess5;

			Mess5=(LPDPMSG_CREATEPLAYERORGROUP)message;
			break;

		case DPSYS_DELETEGROUPFROMGROUP:
			LPDPMSG_DELETEGROUPFROMGROUP Mess6;

			Mess6=(LPDPMSG_DELETEGROUPFROMGROUP)message;
			break;

		case DPSYS_DELETEPLAYERFROMGROUP:
			LPDPMSG_DELETEPLAYERFROMGROUP Mess7;

			Mess7=(LPDPMSG_DELETEPLAYERFROMGROUP)message;

			lpDP4->DeletePlayerFromGroup(Mess7->dpIdGroup,Mess7->dpIdPlayer);

			break;

		case DPSYS_DESTROYPLAYERORGROUP:
			LPDPMSG_DESTROYPLAYERORGROUP Mess8;

			Mess8=(LPDPMSG_DESTROYPLAYERORGROUP)message;

			if (Mess8->dwPlayerType==DPPLAYERTYPE_PLAYER)
			{
				n=DPID2Slot(Mess8->dpId);

				if (n==MAXPLAYERS)
					break;

				bool	wasin3d=false;
				ULong	slot=DPID2Slot(Mess8->dpId);

				if (slot<MAXPLAYERS)
				{
					if (H2H_Player[slot].status==CPS_3D)
						wasin3d=true;
				}
				
				ProcessPlayerGone(Mess8->dpId,TRUE); 
				ProcessPlayerGone(Mess8->dpId,FALSE); 

				if (H2H_Player[mySlot].status==CPS_READYROOM)
					DisplayInfo=TRUE;

				if (Mess8->dpId==H2H_Player[0].dpid)
				{

					SimulateExitKey=TRUE;
					LeaveCommsFlag=TRUE;
					HostQuitFlag=TRUE;
				}
				else if (Host && ResyncPhase && wasin3d)
				{

					Initiator=TRUE;
					BeginSyncPhase();
				}
			}
			break;

		case DPSYS_HOST:
			LPDPMSG_HOST Mess9;

			Mess9=(LPDPMSG_HOST)message;

			LeaveCommsFlag=TRUE;
			HostQuitFlag=TRUE;

			break;

		case DPSYS_SECUREMESSAGE:
			LPDPMSG_SECUREMESSAGE Mess10;

			Mess10=(LPDPMSG_SECUREMESSAGE)message;
			break;

		case DPSYS_SESSIONLOST:
			LPDPMSG_SESSIONLOST Mess11;

			Mess11=(LPDPMSG_SESSIONLOST)message;

			SimulateExitKey=TRUE;
			LeaveCommsFlag=TRUE;
			HostQuitFlag=TRUE;

			break;

		case DPSYS_SETPLAYERORGROUPDATA:
			LPDPMSG_SETPLAYERORGROUPDATA Mess12;

			Mess12=(LPDPMSG_SETPLAYERORGROUPDATA)message;
			break;

		case DPSYS_SETPLAYERORGROUPNAME:
			LPDPMSG_SETPLAYERORGROUPNAME Mess13;

			Mess13=(LPDPMSG_SETPLAYERORGROUPNAME)message;
			break;

		case DPSYS_SETSESSIONDESC:
			LPDPMSG_SETSESSIONDESC Mess14;

			Mess14=(LPDPMSG_SETSESSIONDESC)message;
			break;

		case DPSYS_STARTSESSION:
			LPDPMSG_STARTSESSION Mess15;

			Mess15=(LPDPMSG_STARTSESSION)message;
			break;

		case DPSYS_SENDCOMPLETE:
			LPDPMSG_SENDCOMPLETE Mess16;

			Mess16=(LPDPMSG_SENDCOMPLETE)message;

			break;

		case DPSYS_SETGROUPOWNER:
			LPDPMSG_SETGROUPOWNER Mess17;

			Mess17=(LPDPMSG_SETGROUPOWNER)message;

			break;

		default:
			break;
	}

	return TRUE;
}

#if defined(BOB_LINUX)
struct BOB_PendingIAmIn { ULong slot; ULong playerid; ULong id; Bool used; };
static BOB_PendingIAmIn bob_pending_iamin[MAXPLAYERS];
static long bob_pending_parked = 0;
static long bob_pending_drained = 0;
#endif

Bool	DPlay::ProcessPlayerMessage(char* message,ULong size,ULong from)
{
	Bool	retval=TRUE;

	LPGENERIC pack=(LPGENERIC)message;

#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_DPLAY"))
	{
		fprintf(stderr,"[mp] ProcessPlayerMessage: PacketID=%d size=%lu from=%lu (PID_PASSWORD=%d)\n",
			(int)pack->PacketID,(unsigned long)size,(unsigned long)from,(int)PID_PASSWORD);
		fflush(stderr);
	}
#endif
#if defined(BOB_LINUX)
	if (!getenv("BOB_MP_OLDJOIN") && H2H_Player[mySlot].status==CPS_3D)
	{
		ULong pn;
		for (pn=0;pn<MAXPLAYERS;pn++)
		{
			if (!bob_pending_iamin[pn].used)
				continue;
			bob_pending_iamin[pn].used=FALSE;
			bob_pending_drained++;
			if (getenv("BOB_TRACE_ADDPLAYER"))
				fprintf(stderr,"[iamin] draining parked announcement slot=%lu (parked=%ld drained=%ld)\n",
					(unsigned long)bob_pending_iamin[pn].slot,bob_pending_parked,bob_pending_drained),
					fflush(stderr);
			H2H_Player[bob_pending_iamin[pn].slot].status=CPS_3D;
			AddPlayerToGame(bob_pending_iamin[pn].slot,bob_pending_iamin[pn].playerid,bob_pending_iamin[pn].id);
		}
	}
#endif

	switch (pack->PacketID)
	{
	case PID_CSSTRUCINIT:
		Process_PM_CSStruc(message,true);
		break;

	case PID_CSSTRUCNEW:
		Process_PM_CSStruc(message,false);
		break;
			
	case PID_UNIQUEID:
		Process_PM_UniqueID(message,from);
		break;

	case PID_RANDOMLIST:
		{
			Process_PM_RandomList(message);
		}
		break;

	case PID_RANDREQUEST:
		Process_PM_RandRequest();
		break;

	case PID_SINGLEPILOTSTATUS:
		ProcessPilotStatusPacket(true,(UByteP)message,size);
		break;

	case PID_ALLPILOTSSTATUS:
		ProcessPilotStatusPacket(false,(UByteP)message,size);
		break;

	case PID_RESTARTWORLDSYNC:
		RestartWorldSync=true;
		break;

	case PID_PLAYERUPDATE:
		Process_PM_PlayerUpdate(message);
		break;

	case PID_IMHERE:
		Process_PM_ImHere(message,from);
		break;

	case PID_IDREQUEST:
		ProcessIDRequest();
		break;

	case PID_PLAYERQUIT:
		if (!Process_PM_PlayerQuit(from))
			retval=FALSE;
		break;

	case PID_MESSAGE:
#ifndef	BOB_DEMO_VER
		Process_PM_Message(message);
#endif #ifndef	BOB_DEMO_VER
		break;

	case PID_DATAREQUEST:
		Process_PM_DataRequest(from);
		break;

	case PID_STATUSCHANGE:
		Process_PM_ScreenChange(pack->PlayerID,from);
		break;

	case PID_PREFSDATA:
		Process_PM_PrefsData(message);
		break;

	case PID_FLYNOW:
		if (!Process_PM_FlyNow())
			retval=FALSE;
		break;

	case PID_IAMIN:
		Process_PM_IAmIn(message,from);
		break;

	case PID_PASSWORD:
		Process_PM_Password(message,from);
		break;

	case PID_VISITORUPDATE:
		Process_PM_VisitorUpdate(message);
		break;

	case PID_NEEDRESYNC:
		if (!Process_PM_NeedResync())
			retval=FALSE;
		break;

	case PID_PREFSREQUEST:
		Process_PM_PrefsRequest(from);
		break;

	case PID_BFIELDREQUEST:
		Process_PM_BfieldsRequest();
		break;

	case PID_SLOTREQUEST:
		ProcessPlayerSlotRequest(message,from);
		break;

	case PID_SLOTINFOUPDATE:
		ProcessSlotInfoUpdate(message);
		break;

	case PID_GAMEDETAILSREQUEST:
		SendGameDetails(from);
		break;

	case PID_PLAYERINFOREQUEST:
		SendMyPlayerInfo(true);
		break;

	case PID_CSQUICKREQUEST:
		Process_PM_CSQuickRequest(from);
		break;

	case PID_MISSCONDSREQUEST:
		SendMissionConditions(true);
		break;

	case PID_MESSAGES:
		ReceiveMessages(message,from);
		break;

	case PID_MESSAGESREQUEST:
		SendMyMessages(true);
		break;

	case PID_SAVEGAME:
		Process_PM_SaveGame(message);
		break;

	case PID_RESYNC:
		Process_PM_Resync(message,from);
		break;

	case PID_READYWORLD:
		SyncData.wsrgot+=1<<DPID2Slot(from);
		break;

	case PID_HOSTLEAVING:
		SimulateExitKey=TRUE;
		break;

	case PID_GUESTLEAVING:
		ProcessGuestLeavingMessage(from);
		break;

	case PID_GAMEDETAILSINFO:
	case PID_PASSWORDVALID:
 	case PID_ITEMDATA:
 	case PID_NUMACANIMS:
 	case PID_NUMMOBANIMS:
 	case PID_NUMITEMANIMS:
 	case PID_ITEMANIM:
	case PID_BFIELDPACKETIDENT:
	case PID_SAVEGAMEBINARY:
	case PID_CAMPAIGNSTRUC:
	case PID_CAMPAIGNSTRUCBINARY:
	case PID_MISSIONCONDITIONS:
	case PID_CSSTRUCBINARY:
		break;

	case PID_HOSTLETSGO:
		INT3;
		break;
	case PID_PLAYERLETSGO:
#if defined(BOB_LINUX)
		if (Host) { ULong sl=DPID2Slot(from); if (sl<MAXPLAYERS) bob_earlygo_ms[sl]=timeGetTime();
			if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[go] early go from slot %lu remembered\n",(unsigned long)sl); }
#else
		INT3;
#endif
		break;

	default:
		break;
	}

	return retval;
}

Bool	DPlay::UISendFlyNow()
{
	UIPLAYERDATA UIPlayerData;

	UIPlayerData.PlayerID = myDPlayID;
	UIPlayerData.Slot = mySlot;
	UIPlayerData.PacketID = PID_FLYNOW;
	
	if (!SendMessageToGroup((char*)&UIPlayerData,sizeof(UIPLAYERDATA)))
	{
		return FALSE;
	}
	return TRUE;
}

void	DPlay::InitMainSheetInfo()
{
	UIPLAYERDATA UIPlayerData;

	if (MainSheetCount==2)
	{

		(H2H_Player + mySlot)->status = CPS_READYROOM;

		CopyMemory((char*)(&UIPlayerData.playerinfo),(char*)(H2H_Player+mySlot),sizeof(H2HPlayerInfo));

		UIPlayerData.PlayerID = myDPlayID;
		UIPlayerData.Slot=mySlot;

		UIPlayerData.PacketID = PID_PLAYERUPDATE;

		SendMessageToGroup((char*)&UIPlayerData,sizeof(UIPLAYERDATA));
	}

	UIPlayerData.PlayerID = myDPlayID;
	UIPlayerData.Slot=mySlot;
	UIPlayerData.PacketID = PID_DATAREQUEST;

	SendMessageToGroup((char*)&UIPlayerData,sizeof(UIPLAYERDATA));

	DisplayInfo=TRUE;
}

Bool	DPlay::StartCommsSession()
{
	if (!UIMultiPlayInit())
		return FALSE;

	UIAssignServices();

	return TRUE;
}

Bool	DPlay::LaunchedByLobbyCheck()
{
	HRESULT res;
	DWORD	size=0;

	CommsTimeoutLength=30000;
	RateDivider=3;

	res=CoCreateInstance(CLSID_DirectPlayLobby,NULL,CLSCTX_INPROC_SERVER,
		IID_IDirectPlayLobby3A,(LPVOID*)&lpDPL);

	if (res!=DP_OK)
	{
		ExitDirectPlay();
		return FALSE;
	}

	res=lpDPL->GetConnectionSettings(0,NULL,&size);

	if (res!=DP_OK && res!=DPERR_BUFFERTOOSMALL)
	{
		ExitDirectPlay();
		return FALSE;
	}

	templpDPC=(new char[size]);

	LPDPLCONNECTION lpDPC=(LPDPLCONNECTION)templpDPC;

	if (lpDPL->GetConnectionSettings(0,lpDPC,&size)!=DP_OK)
	{
		lpDPC=NULL;
		ExitDirectPlay();
		return FALSE;
	}

	lpDPC->lpSessionDesc->dwFlags=DPSESSION_DIRECTPLAYPROTOCOL
								|DPSESSION_KEEPALIVE
								| DPSESSION_OPTIMIZELATENCY;

	lpDPC->lpSessionDesc->dwMaxPlayers=MAXPLAYERS+1;

	res=lpDPL->SetConnectionSettings(0,0,lpDPC);

	if (res!=DP_OK)
	{
		lpDPC=NULL;
		ExitDirectPlay();
		return FALSE;
	}

	lpDPC=NULL;
	PossibleLobby=true;

	_Replay.Record=FALSE;
	_Replay.Playback=FALSE;
	_Replay.BackupPrefs(true);										
	BackupHostPrefs();
 	Save_Data.gamedifficulty|=GD_VULNERABLE;
 	Save_Data.gamedifficulty|=GD_GROUNDCOLLISIONS;			
 	Save_Data.gamedifficulty|=GD_COLLISIONS;			
	Save_Data.flightdifficulty%=FD_ENGINEMANAGMENT;

	return TRUE;
}

Bool DPlay::ConnectToLobby()
{
	HRESULT res;

	if (!PossibleLobby)
		return FALSE;

	LPDPLCONNECTION lpDPC=(LPDPLCONNECTION)templpDPC;

	if (!(lpDPC->dwFlags&DPLCONNECTION_CREATESESSION))
	{
		if (false)
		{
			if (lpDPL->ConnectEx(0,IID_IDirectPlay4A,(void**)&lpDP4,NULL)!=DP_OK)
			{
				lpDPC=NULL;
				ExitDirectPlay();
				return FALSE;
			}
		}
		else
		{
			res=DPERR_CONNECTING;

			res=lpDPL->ConnectEx(DPCONNECT_RETURNSTATUS,IID_IDirectPlay4A,(void**)&lpDP4,NULL);

			if (res!=DP_OK)
			{
				lpDPC=NULL;
				return FALSE;
			}
		}
	}

	lpDPC=NULL;
	return TRUE;
}

Bool DPlay::FinishLobbySetup()
{
	LPDPLCONNECTION lpDPC=(LPDPLCONNECTION)templpDPC;

	lpAppGuid=(LPGUID)&BOB_GUID;						

	if (lpDPC->dwFlags&DPLCONNECTION_CREATESESSION)
	{
		UIPlayerType=PLAYER_HOST;
		Host=TRUE;
	}
	else
	{
		UIPlayerType=PLAYER_GUEST;
		Host=FALSE;
	}

	if (lpDPC->lpPlayerName->lpszShortNameA)
	{
		strncpy (PlayerName,(char*)lpDPC->lpPlayerName->lpszShortNameA,59);
		PlayerName[59]=NULL;
	}
	else
	{
		strcpy(PlayerName,"Unnamed Player");
	}

	if (lpDPC->lpSessionDesc->lpszSessionNameA)
	{
		strncpy (SessionName, (char*)lpDPC->lpSessionDesc->lpszSessionName, SESSIONNAMELEN - 1);
		SessionName[SESSIONNAMELEN - 1] = '\0';
	}
	else
	{
		strcpy(SessionName,"Lobbied Game");
	}

	if (!Host)
	{
		if (!SetUpPlayer())
		{
			lpDPC=NULL;
			ExitDirectPlay();
			return FALSE;
		}

		if (UIPlayerType==PLAYER_GUEST)
		{
			if (!_DPlay.GetGameDetails())
			{
				lpDPC=NULL;
				CommsMessage(IDS_HOSTBUSY);
				ExitDirectPlay();
				return FALSE;
			}
		}
	}

	lpDPC=NULL;
	Lobbied=TRUE;

	return TRUE;
}

Bool	DPlay::SetUpPlayerInfo(char* name)
{

	DPCAPS dpCaps;

	dpCaps.dwSize=sizeof(DPCAPS);

	if (lpDP4->GetCaps(&dpCaps,0)!=DP_OK)
		return FALSE;

	if (Host) 
	{
		mySlot=0;
	}

	if (lpDP4->AddPlayerToGroup(playergroupID,myDPlayID))
		return FALSE;

	InitH2HPArray();

	(H2H_Player+mySlot)->dpid=myDPlayID;

	if (!strcmp(name,""))
		strcpy ((H2H_Player + mySlot)->name, "Unnamed Player");
	else
		strcpy ((H2H_Player + mySlot)->name, name);

	(H2H_Player + mySlot)->status = CPS_READYROOM;
	strcpy ((H2H_Player + mySlot)->dialogue, "");

	if (_DPlay.GameType!=DEATHMATCH)
	{
		if (Side)
			(H2H_Player+mySlot)->MyTeam=TS_BLUE;
		else
			(H2H_Player+mySlot)->MyTeam=TS_RED;
	}
	else
	{
		(H2H_Player+mySlot)->MyTeam=TS_NONE;
	}

	FlyNowFlag = FALSE;

	sendtowho=0;

	if (GameType==DEATHMATCH)
	{
		H2H_Player[mySlot].squadron=0;
	}
	else if (GameType==TEAMPLAY)
	{
		if (Side)
		{
			H2H_Player[mySlot].squadron=0;
		}
		else
		{
			H2H_Player[mySlot].squadron=PT_GER_FLYABLE;
		}
	}

	if (!Host)
	{
		SendImHereMessage();
	}

	ChatBuffer.InitBuffer();

	MainSheetCount=1;

	return TRUE;
}

void	DPlay::AddNameToVisitorsBook(char* name)
{
	if (Host && Password[0])
	{
		if (VisitorsBook)
		{
			LPVISITORINFO temp=VisitorsBook;

			while (temp)
			{
				if (!strcmp(temp->vis_name,name))
					return;

				temp=temp->next;
			}

			temp=VisitorsBook;

			while (temp->next)
			{
				temp=temp->next;
			}

			LPVISITORINFO a=new VISITORINFO;

			a->vis_status=FALSE;
			a->vis_name=new char[strlen(name)+1];
			strcpy(a->vis_name,name);
			a->next=NULL;
			temp->next=a;
			a=NULL;

			char temptext[256];
			strcpy(&temptext[0],name);
			strcat(&temptext[0]," has added name to visitor book");

			DisplayChatDialogue("VISITOR",&temptext[0]);
		}
		else
		{
			VisitorsBook=new VISITORINFO;

			VisitorsBook->vis_name=new char[strlen(name)+1];

			strcpy(VisitorsBook->vis_name,name);
			VisitorsBook->vis_status=FALSE;
			VisitorsBook->next=NULL;

			char temptext[256];
			strcpy(&temptext[0],name);
			strcat(&temptext[0]," has added name to visitor book");

			DisplayChatDialogue("VISITOR",&temptext[0]);
		}
	}
}

void	DPlay::RemoveNameFromVisitorsBook(char* name)
{
	if (Host)
	{
		if (VisitorsBook)
		{
			LPVISITORINFO a,b;

			a=b=VisitorsBook;

			a=a->next;

			if (!strcmp(b->vis_name,name))
			{
				b->next=NULL;
				delete [] b->vis_name;
				delete b;
				VisitorsBook=a;
			}
			else
			{
				while (a)
				{
					if (!strcmp(a->vis_name,name))
					{
						b->next=a->next;

						a->next=NULL;
						delete [] a->vis_name;
						delete a;
						
						break;
					}
					a=a->next;
					b=b->next;
				}
			}
		}
	}
}

void	DPlay::ToggleVisitorStatus(char* name)
{
	LPVISITORINFO a=VisitorsBook;

	while (a)
	{
		if (!strcmp(a->vis_name,name))
		{
			if (a->vis_status)
				a->vis_status=FALSE;
			else
				a->vis_status=TRUE;

			break;
		}

		a=a->next;
	}
}

void	DPlay::SendUpdateToVisitorsBook(char* name,Bool status)
{
	INITINFO info;
	ULong	from=myDPlayID,to=DPID_ALLPLAYERS;
	HRESULT res;

	info.ID=status;
	strcpy(info.Name,name);
	info.PacketID=PID_VISITORUPDATE;

	res=lpDP4->Send(from,to,DPSEND_GUARANTEED,&info,sizeof(INITINFO));
}

void	DPlay::DeleteLobbyInfo()
{
	if (lpDPL)
		lpDPL->Release();
	lpDPL=NULL;

	if (templpDPC)
		delete [] templpDPC;
	templpDPC=NULL;
}

void	DPlay::DeleteVisitorBook()
{
	LPVISITORINFO a,b;

	a=VisitorsBook;

	while (a)
	{
		delete [] a->vis_name;
		b=a->next;
		delete a;
		a=b;
	}
	VisitorsBook=NULL;
}

void DPlay::DeleteSessionList()
{
	LPENUMSESSION temp1,temp2;
	temp1=SessionList;

	while (temp1)
	{
		delete[]temp1->sname;

		temp2=temp1->Next;
		temp1->Next=NULL;

		delete temp1;

		temp1=temp2;
	}
	SessionList=NULL;
}

void DPlay::CheckPassword(char* pword,char* name,ULong player)
{
	bool pwordOK=false;
	HRESULT res;
	GAMESTUFF pack;

#if defined(BOB_LINUX) || defined(MA_LINUX) || (defined(__linux__) || defined(__APPLE__))
	if (true || !Password[0] || !strcmp(pword,&Password[0]))
#else
	if (!strcmp(pword,&Password[0]))
#endif
		pwordOK=true;
	else
	{

		LPVISITORINFO	temp=_DPlay.VisitorsBook;

		while (temp)
		{
			if (!strcmp(temp->vis_name,name))
			{

				if (temp->vis_status)
					pwordOK=true;

				break;
			}
			temp=temp->next;
		}
	}

	pack.PacketID=PID_PASSWORDVALID;

	SLong nextslot=GetNextAvailableSlot();
#if defined(BOB_LINUX)
	{
		const char* mx = getenv("BOB_MP_MAX");
		int cap = (mx && atoi(mx) > 0) ? atoi(mx) : 8;
		if (cap > MAXPLAYERS) cap = MAXPLAYERS;
		if (nextslot >= cap)
		{
			fprintf(stderr,"[mp] CheckPassword: \"%s\" refused, the game has its %d players (BOB_MP_MAX)\n", name?name:"", cap);
			nextslot = -1;
			pwordOK = false;
		}
		const int places = bob_mp_places();
		if (nextslot >= 0 && places > 0 && nextslot >= places)
		{
			const int qm = bob_mp_qm_now();
			const char* what = qm == 12 ? "One on One is for two pilots, one RAF and one Luftwaffe" : "this training flight is for one flight of four pilots";
			fprintf(stderr,"[mp] CheckPassword: \"%s\" refused, %s (mission %d, %d places)\n", name?name:"", what, qm, places);
			fflush(stderr);
			snprintf(bob_join_refused_host_note, sizeof bob_join_refused_host_note, "%s could not join: %s, and the game has them.", (name && *name) ? name : "A player", what);
			snprintf(bob_join_refused_host_lines[0], sizeof bob_join_refused_host_lines[0], "%.40s could not join:", (name && *name) ? name : "A player");
			snprintf(bob_join_refused_host_lines[1], sizeof bob_join_refused_host_lines[1], qm == 12 ? "One on One is for two pilots." : "this flight is for four pilots.");
			bob_join_refused_host_seq++;
			nextslot = -1;
			pwordOK = false;
		}
	}
#endif

#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_DPLAY"))
	{
		fprintf(stderr,"[mp] CheckPassword name=\"%s\" player=%lu -> slot=%ld pwordOK=%d\n",
			name?name:"(null)",(unsigned long)player,(long)nextslot,(int)pwordOK);
		fflush(stderr);
	}
#endif
	if (nextslot>=0)
	{
		pack.pwordOK=pwordOK;
		pack.newslot=nextslot;
		pack.groupID=playergroupID;
		pack.aggID=aggID;
	}
	else
	{
		pack.PlayerID=0;
#if defined(BOB_LINUX)
		pack.pwordOK=false;
		pack.newslot=(ULong)-1;
		pack.groupID=0;
		pack.aggID=0;
#endif
	}

	SendMessageToPlayer((char*)&pack,sizeof(GAMESTUFF),player);
}

Bool DPlay::SetUpPlayer()
{
	if(Host)
	{

		if (lpDP4->CreatePlayer ( &aggID, NULL, Master_3d.htable[Master_3d.EVENT_AGGREGATOR], NULL,0,0)!=DP_OK)
			return FALSE;

		if (lpDP4->CreateGroup( &playergroupID,NULL,NULL,0,0)!=DP_OK)
			return FALSE;
	}

	if (lpDP4->CreatePlayer ( &myDPlayID, NULL, NULL, NULL,0,0)!=DP_OK)
		return FALSE;

	PlayerCreated=TRUE;

	return TRUE;
}

ULong DPlay::AttemptToJoin()
{
 	HRESULT res;
	PASSWORDPACK pack;
	ULong from=myDPlayID,to=DPID_ALLPLAYERS;
	char* Buffer;
	ULong	Buflen;
	LPGAMESTUFF gs;
	Bool	result=FALSE;
	
	pack.PacketID=PID_PASSWORD;
	pack.PlayerID=myDPlayID;
#if defined(BOB_LINUX) || defined(MA_LINUX) || (defined(__linux__) || defined(__APPLE__))
	memset(&pack.pword[0],0,sizeof pack.pword);
#else
	strncpy(&pack.pword[0],&Password[0],10);
#endif
	strcpy(&pack.name[0],&PlayerName[0]);


	res=lpDP4->Send(from,to,DPSEND_GUARANTEED,&pack,sizeof(PASSWORDPACK));

	if (res!=DP_OK)
		return FALSE;

	ULong now=timeGetTime();

	CommsTimeout time(now,CommsTimeoutLength);

	res=DPERR_INVALIDPARAM;

	while (!result)
	{
		now=timeGetTime();

		if (time.TimedOut(now))
#if defined(BOB_LINUX)
		{
			fprintf(stderr,"[mp] AttemptToJoin: the host did not answer (timeout) -- join refused\n"); fflush(stderr);
			return getenv("BOB_MP_JOINTIMEOUT_OK") ? FALSE : (ULong)0x88770118;
		}
#else
			return FALSE;
#endif

		{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:2208"; }
		if (ReceiveNextMessageToMe(Buffer,Buflen,from,0))
		{
			if (from==0)
			{

			}
			gs=(LPGAMESTUFF)Buffer;

			if (gs->PacketID==PID_PASSWORDVALID)
			{
				if (gs->pwordOK)
				{
					mySlot=gs->newslot;
					playergroupID=gs->groupID;
					aggID=gs->aggID;
					result=TRUE;
					res=DP_OK;
				}
				else
				{
#if defined(BOB_LINUX)
					if (gs->newslot==(ULong)-1)
					{
						fprintf(stderr,"[mp] AttemptToJoin: the host's game has no place for another pilot -- join refused\n"); fflush(stderr);
						return (ULong)0x88770119;
					}
#endif
					break;
				}
			}
		}
	}

	return res;
}

Bool	DPlay::ReceiveNextMessageToMe(char*&data, ULong& len, ULong& from,ULong flags)
{
	HRESULT res;
	ULong To=myDPlayID;

	if (!PlayerCreated) 
		return FALSE;

	while (true)
	{
		res=lpDP4->Receive(&from, &To, flags, CommsPacketPtr, &CommsPacketLength);
		if (res==DPERR_BUFFERTOOSMALL)
		{
			delete [] CommsPacketPtr;
			CommsPacketPtr=NULL;
			CommsPacketPtr=new char[CommsPacketLength];
			if (!CommsPacketPtr)
				_Error.EmitSysErr("Out of memory");
		}
		else if (res==DP_OK)
		{
			data=CommsPacketPtr;
			len=CommsPacketLength;
			return TRUE;
		}
		else
			break;
	}

	return FALSE;
}

void	DPlay::SendGameDetails(ULong from)
{
	GAMEDETAILS pack;
	GENERIC	cpack;

	if (Host)
	{
		pack.PacketID=PID_GAMEDETAILSINFO;
		pack.GameType=GameType;
		pack.GameIndex=GameIndex;
		pack.DataRate=RateDivider;

		SendMessageToPlayer((char*)&pack,sizeof(GAMEDETAILS),from);
	}
}

Bool	DPlay::UpdatePlayerInfo()
{
	char* RecPacket;
	ULong from;
	ULong RecPacketLen;

#ifdef CTRACE
	FILE* fp=fopen("ctrace.txt","at");
	fprintf(fp,"in UpdatePlayerInfo\n");
#endif

	if (!SendMyPlayerInfo (true))
	{
#ifdef CTRACE
		fprintf(fp,"Send failed\n\n");
		fclose(fp);
#endif
		return FALSE;
	}
#ifdef CTRACE
	fprintf(fp,"UpdatePlayerInfo TRUE\n\n");
	fclose(fp);
#endif
	return TRUE;
}

bool	DPlay::SendMyPlayerInfo(bool request)
{
	UIPLAYERDATA pack;

	pack.PacketID=PID_PLAYERUPDATE;
	pack.Slot=mySlot; 

	CopyMemory((char*)&pack.playerinfo,(char*)&H2H_Player[mySlot],sizeof(H2HPlayerInfo));

	SendMessageToGroup((char*)&pack,sizeof(UIPLAYERDATA));

	return true;
}

SLong	DPlay::GetNextAvailableSlot()
{
	ULong n;

	for (n=0;n<MAXPLAYERS;n++)
	{
		if (H2H_Player[n].status==CPS_NONE)
			return n;
	}

	return -1;
}

void	DPlay::ProcessPrefsPacket(char* pack)
{
	PUIPREFSDATA pUIPrefsData;

	pUIPrefsData = (PUIPREFSDATA)pack;

	bool	autopadlock;

	autopadlock=Save_Data.gamedifficulty[GD_AUTOPADLOCKTOG];

	Save_Data.flightdifficulty	=	pUIPrefsData->flightdifficulty;
	Save_Data.gamedifficulty	=	pUIPrefsData->gamedifficulty;
	Save_Data.targetsize		=	pUIPrefsData->targetsize;
	Save_Data.autopilotskillLW	=	pUIPrefsData->autopilotskillLW;
	Save_Data.autopilotskillRAF	=	pUIPrefsData->autopilotskillRAF;

	if (pUIPrefsData->GEffects)
		Save_Data.hardwareconfig|=HW_GEFFECTS;
	else
		Save_Data.hardwareconfig%=HW_GEFFECTS;

	if (pUIPrefsData->InjuryEffects)
		Save_Data.hardwareconfig|=HW_INJURYEFFECTS;
	else
		Save_Data.hardwareconfig%=HW_INJURYEFFECTS;

	if (pUIPrefsData->WhiteOuts)
		Save_Data.hardwareconfig|=HW_WHITEOUT;
	else
		Save_Data.hardwareconfig%=HW_WHITEOUT;

	if (autopadlock)
		Save_Data.gamedifficulty|=GD_AUTOPADLOCKTOG;
	else
		Save_Data.gamedifficulty%=GD_AUTOPADLOCKTOG;
#if defined(BOB_LINUX)
	{
		extern int bob_aids_off();
		if (bob_aids_off())
		{
			Save_Data.gamedifficulty%=GD_AUTOPADLOCKTOG;
			Save_Data.detail_3d|=DETAIL3D_PADLOCKCLOUD;
		}
	}
#endif

	if (pUIPrefsData->ACNames)
		Save_Data.detail_3d|=DETAIL3D_PADLOCKCHEAT;
	else
		Save_Data.detail_3d%=DETAIL3D_PADLOCKCHEAT;

	if (pUIPrefsData->Clouds)
		Save_Data.hardwareconfig|=HW_FLUFFYCLOUDS;
	else
		Save_Data.hardwareconfig%=HW_FLUFFYCLOUDS;
}

Bool	DPlay::AllPlayersHaveSlots()
{
	UByte num=0,n;

	for (n=0;n<MAXPLAYERS;n++)
	{
		if (H2H_Player[n].position!=-1 && H2H_Player[n].squadron!=-1)
		{
			num++;
		}
	}

	if (num==CurrPlayers)
		return TRUE;

	return FALSE;
}

void	DPlay::SendCS(UByte* info,ULong size, Bool init)
{
	GENERIC g;
	ULong n;

	if (!init)
	{

		for (n=0;n<MAXPLAYERS;n++)
		{
			H2H_Player[n].squadron=-1;
			H2H_Player[n].position=-1;
		}

		MMC.playersquadron=-1;
		MMC.playeracnum=-1;
	}

#ifndef NDEBUG
	if (size>CSSIZE)
		INT3;
#endif

	ULong numpackets=size/500;

	if (size%500)
		numpackets++;

	g.PlayerID=numpackets;
	g.Slot=size;

	if (init)
	{
		g.PacketID=PID_CSSTRUCINIT;
		SendMessageToPlayer((char*)&g, sizeof(GENERIC),0);
	}
	else
	{
		g.PacketID=PID_CSSTRUCNEW;
		SendMessageToGroup((char*)&g, sizeof(GENERIC));
	}

	ULong	index=0;
	ULong	copysize;
	CSSTRUCPART csp;
	UByteP ptr=info;

	while (numpackets--)
	{
		csp.PacketID=PID_CSSTRUCBINARY;
		csp.index=index++;

		if (numpackets)
			copysize=500;
		else
			copysize=size%500;

		csp.size=copysize;
		csp.newmissionnum=GameIndex;

		CopyMemory(&csp.data,ptr,copysize);
		ptr+=copysize;

		if (init)
		{
			SendMessageToPlayer((char*)&csp,sizeof(CSSTRUCPART),0);
		}
		else
		{
			SendMessageToGroup((char*)&csp,sizeof(CSSTRUCPART));
		}
	}
}

Bool	DPlay::GetCS()
{
	char* Buffer;
	ULong	BufferLen=0;
	Bool	Got=FALSE;
	ULong From;
	ULong size,numparts;

	ULong now=timeGetTime();
	CommsTimeout time(now,CommsTimeoutLength);

	while(!Got)
	{
		now=timeGetTime();

		if (time.TimedOut(now))
			return FALSE;
		
		{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:2543"; }
		if (ReceiveNextMessageToMe(Buffer,BufferLen,From,0))
		{
			if (From==DPID_SYSMSG)
			{
				ProcessSystemMessage(Buffer);
			}
			else if (BufferLen!=sizeof(AGGSENDPACKET))
			{
				if (((LPGENERIC)Buffer)->PacketID == PID_CSSTRUCINIT)
				{
					size=((LPGENERIC)Buffer)->Slot;
					numparts=((LPGENERIC)Buffer)->PlayerID;
					Got=TRUE;
				}
			}
		}
	}

	ULong rec=0;
	UByte*	struc=new UByte[size];

	time.Init(now,(CommsTimeoutLength*2));

	while (rec!=numparts)
	{
		now=timeGetTime();

		if (time.TimedOut(now))
		{
			delete [] struc;
			return FALSE;
		}

		{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:2578"; }
		if (ReceiveNextMessageToMe (Buffer, BufferLen,From,DPRECEIVE_TOPLAYER))
		{

			if (From!=0 && BufferLen!=sizeof(AGGSENDPACKET))
			{
				if(((LPGENERIC)Buffer)->PacketID == PID_CSSTRUCBINARY)
				{
					LPCSSTRUCPART csp=(LPCSSTRUCPART)Buffer;

					GameIndex=csp->newmissionnum;

					UByteP temp=struc;

					temp+=(csp->index)*500;

					CopyMemory(temp,csp->data,csp->size);

					rec++;
				}
			}
		}
	}

	UpdateCSQuick((UByte*)struc,GameIndex);

	delete [] struc;
	return TRUE;
}

void	DPlay::SendCSRequest()
{
	GENERIC p;
	p.PacketID=PID_CSQUICKREQUEST;
	ULong retries=10;

	while(!SendRequestMessage((char*)&p,sizeof(GENERIC)))
	{
		ULong end=timeGetTime()+100;

		while (timeGetTime()<end)
		{
			Sleep(0);
		}
		retries--;

		if (!retries)
			break;
	}
}

bool	DPlay::SendMyMessages(bool request)
{
	MESSAGEPACKET p;
	ULong n;

	p.PacketID=PID_MESSAGES;

	for (n=0;n<NUMRADIOMESSAGES;n++)
	{
		strcpy (p.messages[n],Messages[mySlot][n]);
	}

	return (SendMessageToGroup((char*)&p,sizeof(MESSAGEPACKET)));
}

void	DPlay::ReceiveMessages(char* p,ULong from)
{
	ULong n,slot=DPID2Slot(from);
	LPMESSAGEPACKET m=(LPMESSAGEPACKET)p;

	if (slot!=MAXPLAYERS)
	{
		for (n=0;n<NUMRADIOMESSAGES;n++)
		{
			strcpy(Messages[slot][n],m->messages[n]);
		}
	}
}

void	DPlay::SelectPlayerToChatTo(ULong playerslot)
{
	SLong slot=-1;

	if (_DPlay.GameType==DEATHMATCH)
	{
		slot=playerslot;
	}
	else
	{
		ULong count=0,n;

		for (n=0;n<MAXPLAYERS;n++)
		{
			if ((H2H_Player+n)->MyTeam==TS_BLUE || (H2H_Player+n)->MyTeam==TS_NONE)
			{
				if (count==playerslot)
				{
					slot=n;
					break;
				}
						  	
				count++;
			}
		}

		if (n==MAXPLAYERS)
		{
			for (n=0;n<MAXPLAYERS;n++)
			{
				if ((H2H_Player+n)->MyTeam==TS_RED)
				{
					if (count==playerslot)
					{
						slot=n;
						break;
					}
					count++;
				}
			}
		}
	}

	if (slot!=-1)
		sendtowho=H2H_Player[slot].dpid;
}

void	DPlay::ResetAllocPacket()
{
	ULong n;

	for (n=0;n<MAXPLAYERS;n++)
	{
		AllocPacket[n]=0;
	}
}

void	DPlay::ResetCommsGame()
{
	ULong n;

	SimulateExitKey=FALSE;

	if (GameType>TEAMPLAY)
	{
		for(n=0;n<MAXPLAYERS;n++)
		{
			H2H_Player[n].squadron=-1;
			H2H_Player[n].position=-1;
		}
		MMC.playersquadron=-1;
	}
}

bool	DPlay::UpdateMessages()
{
	char* RecPacket;
	ULong from;
	ULong RecPacketLen;

#ifdef CTRACE
	FILE* fp=fopen("ctrace.txt","at");
	fprintf(fp,"In UpdateMessages\n");
#endif

	if (!SendMyMessages(false))
	{
#ifdef CTRACE
		fprintf(fp,"Failed to send\n\n");
		fclose(fp);
#endif
		return false;
	}
#ifdef CTRACE
	fprintf(fp,"UpdateMessages TRUE\n\n");
	fclose(fp);
#endif

	return TRUE;
}

Bool	DPlay::UpdateMissionConditions()
{
	ULong RecPacketLen;
	ULong from;
	char* RecPacket;

	if (Host)
	{
		if (!SendMissionConditions (false))
			return FALSE;
	}
	else
	{

		ULong now=timeGetTime();

		CommsTimeout time(now,CommsTimeoutLength);

		for (;;)
		{
			now=timeGetTime();

			if (time.TimedOut(now))
				_Error.SayAndQuit("Timed out (UMC)");

			{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:2811"; }
			if (ReceiveNextMessageToMe(RecPacket, RecPacketLen,from,DPRECEIVE_TOPLAYER))
			{
				if (from==DPID_SYSMSG)
				{
					ProcessSystemMessage(RecPacket);
				}
				else if (from!=aggID)
				{
					PUIPLAYERDATA pUIPlayerData = (PUIPLAYERDATA)RecPacket;

					if (pUIPlayerData->PacketID == PID_MISSIONCONDITIONS)
				   	{
						ProcessConditionsPacket(RecPacket);
						break;

					}
					else
					{
						ProcessPlayerMessage(RecPacket,RecPacketLen,from);
					}
				}
			}
		}
	}
	return TRUE;
}

Bool	DPlay::SendMissionConditions(bool request)
{
	CONDITIONSDATA 	cd;
	MISSIONCONDS	mc;
	int i;

	if (PlayerCreated && Host)
	{
		cd.PacketID=PID_MISSIONCONDITIONS;

		mc.TempVar=MMC.Sky.TempVar;
		mc.Temp0=MMC.Sky.Temp0;
		mc.Press0=MMC.Sky.Press0;
		mc.Density0=MMC.Sky.Density0;
		mc.wind0=MMC.Sky.wind0;
		mc.dir0=MMC.Sky.dir0;				
		mc.windalt=MMC.Sky.windalt;			
		mc.diralt=MMC.Sky.diralt;				
		mc.Wind0=MMC.Sky.Wind0;				
		mc.WindAlt=MMC.Sky.WindAlt;			
		mc.WindAltHeight=MMC.Sky.WindAltHeight;		
		mc.MinDuration=MMC.Sky.MinDuration;		
		mc.MaxDuration=MMC.Sky.MaxDuration;		
		mc.MinMagnitude=MMC.Sky.MinMagnitude;		
		mc.MaxMagnitude=MMC.Sky.MaxMagnitude;		
		mc.Frequency=MMC.Sky.Frequency;		
		mc.ContrailBandCentre=MMC.Sky.ContrailBandCentre;
		mc.ContrailBandWidth=MMC.Sky.ContrailBandWidth;
		mc.Visibility=MMC.Sky.Visibility;			
		mc.Conditions=MMC.Sky.Conditions;			
		mc.CloudLayer=MMC.Sky.CloudLayer;

		for (i=0;i<3;i++)
		{
			mc.Layer[i].AltBase=MMC.Sky.Layer[i].AltBase;
			mc.Layer[i].AltTop=MMC.Sky.Layer[i].AltTop;
			mc.Layer[i].Cover=MMC.Sky.Layer[i].Cover;
		}

		mc.FluffyCloud.AltBase=MMC.Sky.FluffyCloud.AltBase;
		mc.FluffyCloud.AltTop=MMC.Sky.FluffyCloud.AltTop;
		mc.FluffyCloud.Cover=MMC.Sky.FluffyCloud.Cover;

		mc.MistInValley=MMC.Sky.MistInValley;

		if (sizeof(MISSIONCONDS)>CONDSSIZE)
			_Error.SayAndQuit("Mission Conditions>CONDSZIE (%d)",sizeof(MISSIONCONDS));

		CopyMemory(&cd.conds,&mc,sizeof(MISSIONCONDS));

		if (request)
		{
			if (SendRequestMessage((char*)&cd, sizeof(CONDITIONSDATA)))
				return TRUE;
		}
		else
		{
			if (SendMessageToGroup((char*)&cd, sizeof(CONDITIONSDATA)))
				return TRUE;
		}
	}

	return FALSE;
}

void	DPlay::ProcessConditionsPacket(char* message)
{
	LPCONDITIONSDATA 	cd;
	LPMISSIONCONDS	mc;
	int i;

	cd=(LPCONDITIONSDATA)message;
	mc=(LPMISSIONCONDS)cd->conds;

	MMC.Sky.TempVar=mc->TempVar;
	MMC.Sky.Temp0=mc->Temp0;
	MMC.Sky.Press0=mc->Press0;
	MMC.Sky.Density0=mc->Density0;
	MMC.Sky.wind0=mc->wind0;
	MMC.Sky.dir0=mc->dir0;
	MMC.Sky.windalt=mc->windalt;
	MMC.Sky.diralt=mc->diralt;
	MMC.Sky.Wind0=mc->Wind0;
	MMC.Sky.WindAlt=mc->WindAlt;
	MMC.Sky.WindAltHeight=mc->WindAltHeight;	
	MMC.Sky.MinDuration=mc->MinDuration;
	MMC.Sky.MaxDuration=mc->MaxDuration ;
	MMC.Sky.MinMagnitude=mc->MinMagnitude;
	MMC.Sky.MaxMagnitude=mc->MaxMagnitude;
	MMC.Sky.Frequency=mc->Frequency;
	MMC.Sky.ContrailBandCentre=mc->ContrailBandCentre;
	MMC.Sky.ContrailBandWidth=mc->ContrailBandWidth;
	MMC.Sky.Visibility=mc->Visibility;
	MMC.Sky.Conditions=mc->Conditions;
	MMC.Sky.CloudLayer=mc->CloudLayer;

	for (i=0;i<3;i++)
	{
		MMC.Sky.Layer[i].AltBase=mc->Layer[i].AltBase;
		MMC.Sky.Layer[i].AltTop=mc->Layer[i].AltTop;
		MMC.Sky.Layer[i].Cover=mc->Layer[i].Cover;
	}

	MMC.Sky.FluffyCloud.AltBase=mc->FluffyCloud.AltBase;
	MMC.Sky.FluffyCloud.AltTop=mc->FluffyCloud.AltTop;
	MMC.Sky.FluffyCloud.Cover=mc->FluffyCloud.Cover;

	MMC.Sky.MistInValley=mc->MistInValley;
}

void	DPlay::DisplayPlayerJoiningMessage(ULong slot)
{
	AirStrucPtr ac=*Persons2::ConvertPtrUID((UniqueID)AllocPacket[slot]);

	DisplayPlayerMessage(ac,ac,ST_PLAYERJOINING,0);
}

#if defined(BOB_LINUX)
ULong	bob_savegame_to=0;
#else
#define bob_savegame_to 0
#endif
bool	DPlay::SendSaveGame(bool score,bool startup)
{

	GENERIC cd;
	char savedgamename[150];
	ULong	savesize,numpackets;
	HANDLE	savegame;

	strcpy(savedgamename,"dcomms.dat");

	GetCommsSavename(savedgamename);

	if (H2H_Player[mySlot].status!=CPS_3D)
		_Replay.SaveTempSaveGame("dcomms.dat");

	savegame=CreateFile(
		savedgamename,
		GENERIC_READ,
		FILE_SHARE_READ,
		NULL,
		OPEN_EXISTING,
		NULL,
		NULL);

	#if defined(BOB_LINUX)
	if (savegame==INVALID_HANDLE_VALUE && getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] SendSaveGame: cannot open \"%s\"\n",savedgamename);
#endif
	if (savegame!=INVALID_HANDLE_VALUE)
	{
		savesize=GetFileSize(savegame,NULL);
		numpackets=savesize/500;
		if (savesize%500)
			numpackets++;

		cd.PacketID=PID_SAVEGAME;

		cd.PlayerID=numpackets;
		cd.Slot=savesize;
#if defined(BOB_LINUX)
		{
			int hp = bob_mpcamp_hostpack>=0 ? bob_mpcamp_hostpack : (int)Todays_Packages.hipack;
			int hs = bob_mpcamp_hostpack>=0 ? bob_mpcamp_hostsq   : (int)Todays_Packages.hisquad;
			if (bob_mpcamp_hostpack<0 && H2H_Player[mySlot].status==CPS_MAP && !getenv("BOB_MP2_MAPHILIGHT"))
				hp = -1;
			if (GameType==COMMSCAMPAIGN && hp>=0 && !getenv("BOB_NO_MPCAMP_HILIGHT"))
				cd.PlayerID = (numpackets & 0xFFFF) | 0x80000000u | ((ULong)(UByte)hp << 16) | ((ULong)((UByte)hs & 0x7F) << 24);
		}
#endif
#if defined(BOB_LINUX)
		if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] SendSaveGame(score=%d,startup=%d) \"%s\" %lu bytes -> %lu packets\n",
			(int)score,(int)startup,savedgamename,(unsigned long)savesize,(unsigned long)numpackets);
#endif

		if (startup)
		{
			if (!SendMessageToPlayer((char*)&cd, sizeof(GENERIC),bob_savegame_to)	)
				return false;
		}
		else
		{
			if (!SendMessageToGroup((char*)&cd, sizeof(GENERIC)))
				return false;
		}

		ULong	index=0;
		SAVEGAMEPACKET sgp;
		ULong	readsize;
		ULong	numread;

		while (numpackets--)
		{
			sgp.PacketID=PID_SAVEGAMEBINARY;
			sgp.index=index++;

			if (numpackets)
				readsize=500;
			else
				readsize=savesize%500;

			sgp.size=readsize;

			ReadFile(
				savegame,
				&sgp.data,
				readsize,
				&numread,
				NULL);

			if (startup)
			{
				if (!SendMessageToPlayer((char*)&sgp,sizeof(SAVEGAMEPACKET),bob_savegame_to))
					return false;
			}
			else
			{
				if (!SendMessageToGroup((char*)&sgp,sizeof(SAVEGAMEPACKET)))
					return false;
			}
		}
	}

	return true;
}

#if defined(BOB_LINUX)
bool	DPlay::campaignloaded=false;

bool	DPlay::ReceiveStartupSaveGame(bool realstartup)
{
	char* packet;
	ULong packlen=0,from;
	ULong now=timeGetTime();
	CommsTimeout time(now,(CommsTimeoutLength*2));
	while (true)
	{
		now=timeGetTime();
		if (time.TimedOut(now))
		{
			if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] ReceiveStartupSaveGame(%d): timed out\n",(int)realstartup);
			return false;
		}
		{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:ReceiveStartupSaveGame"; }
		if (!ReceiveNextMessageToMe(packet,packlen,from,realstartup?0:DPRECEIVE_TOPLAYER))
			continue;
		if (from==DPID_SYSMSG)
		{
			if (!realstartup) ProcessSystemMessage(packet);
			continue;
		}
		if (packlen==sizeof(AGGSENDPACKET) || from==aggID)
			continue;
		if (((LPGENERIC)packet)->PacketID==PID_SAVEGAME)
		{
			ULong npk=((LPGENERIC)packet)->PlayerID, nby=((LPGENERIC)packet)->Slot;
			bool ok=ReceiveSaveGame(true,npk,nby);
			if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] host savegame received (%lu packets, %lu bytes): %s\n",(unsigned long)(npk&0xFFFF),(unsigned long)nby, ok?"loaded":"FAILED");
			if (ok) return true;
		}
		else if (!realstartup)
			ProcessPlayerMessage(packet,packlen,from);
	}
}
#endif
#if defined(BOB_LINUX)
extern int bob_squad_actype(int squadnum);
static bool bob_sq_flyable(int p,int s)
{
	int st=(int)Todays_Packages[p][s].status;
	if (!(Todays_Packages[p][s].instance && st>(int)Profile::PS_ACTIVE_MIN && st<(int)Profile::PS_REFUELLING)) return false;
	int pt=bob_squad_actype((int)Todays_Packages[p][s].squadnum);
	return pt<(int)PT_BRIT_NONFLY || (pt>=(int)PT_GER_FLYABLE && pt<(int)PT_GER_NONFLY);
}
static bool bob_pack_is_lw(int p) { return (int)Todays_Packages[p].attackmethod>=(int)Profile::AM_LWPACKS; }
int	bob_mpcamp_guest_hostpack=-1, bob_mpcamp_guest_hostsq=-1;
int	bob_mpcamp_nothing_flyable=0;
void	bob_mpcamp_opposite_side(int hostpack);
void	bob_mpcamp_guest_frag_init(void)
{
	if (_DPlay.GameType!=DPlay::COMMSCAMPAIGN || _DPlay.Host || bob_mpcamp_guest_hostpack<0) return;
	Todays_Packages.hipack=(char)bob_mpcamp_guest_hostpack; Todays_Packages.hisquad=(char)bob_mpcamp_guest_hostsq;
	Todays_Packages.localplayer = bob_pack_is_lw(bob_mpcamp_guest_hostpack) ? NAT_LUF : NAT_RAF;
	bob_mpcamp_opposite_side(bob_mpcamp_guest_hostpack);
	extern int bob_mp_chosen_pack, bob_mp_chosen_sq;
	int cp=bob_mp_chosen_pack;
	if (cp>=0 && cp<Profile::MAX_PACKS && Todays_Packages[cp].packagestatus!=Profile::PS_SPARE && bob_pack_is_lw(cp)==!_DPlay.Side
	    && bob_mp_chosen_sq<(int)(ULong)Todays_Packages[cp].squadlist && bob_sq_flyable(cp,bob_mp_chosen_sq))
	{
		Todays_Packages.hipack=(char)cp; Todays_Packages.hisquad=(char)bob_mp_chosen_sq;
		Todays_Packages.localplayer = bob_pack_is_lw(cp) ? NAT_LUF : NAT_RAF;
		if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] guest frag: the package chosen from the seat list, pack %d sq %d\n",cp,bob_mp_chosen_sq);
	}
}
void	bob_mpcamp_opposite_side(int hostpack)
{
	if (getenv("BOB_NO_MPCAMP_OPPOSITE") || hostpack<0 || hostpack>=Profile::MAX_PACKS) return;
	bool guestLW=!_DPlay.Side, hostLW=bob_pack_is_lw(hostpack);
	if (guestLW==hostLW) return;
	Todays_Packages.localplayer = guestLW ? NAT_LUF : NAT_RAF;
	int found=-1, foundsq=-1; const char* how="";
	if (!hostLW)
	{
		UniqueID tgt=(UniqueID)Todays_Packages[hostpack].packagetarget[0].currentid;
		for (int p=0;p<Profile::MAX_PACKS && found<0;p++)
			if (Todays_Packages[p].packagestatus!=Profile::PS_SPARE && bob_pack_is_lw(p))
				for (int q=0;q<(int)(ULong)Todays_Packages[p].squadlist;q++)
					if (Todays_Packages[p][q].instance==tgt)
					{
						for (int r=0;r<(int)(ULong)Todays_Packages[p].squadlist;r++) if (bob_sq_flyable(p,r)) { found=p; break; }
						if (found>=0) how="the raid the host intercepts";
						else if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] opposite side: the intercepted raid (pack %d) has no squadron a player may fly\n",p);
						break;
					}
	}
	else
	{
		for (int p=0;p<Profile::MAX_PACKS && found<0;p++)
			if (Todays_Packages[p].packagestatus!=Profile::PS_SPARE && !bob_pack_is_lw(p))
				for (int q=0;q<(int)(ULong)Todays_Packages[hostpack].squadlist;q++)
					if (Todays_Packages[hostpack][q].instance && (UniqueID)Todays_Packages[p].packagetarget[0].currentid==Todays_Packages[hostpack][q].instance)
					{
						for (int r=0;r<(int)(ULong)Todays_Packages[p].squadlist;r++) if (bob_sq_flyable(p,r)) { found=p; break; }
						if (found>=0) how="the interception of the host's raid";
						break;
					}
	}
	if (found<0 && getenv("BOB_MPCAMP_ANYPACK"))
		for (int p=0;p<Profile::MAX_PACKS && found<0;p++)
			if (Todays_Packages[p].packagestatus!=Profile::PS_SPARE && bob_pack_is_lw(p)==guestLW)
				for (int q=0;q<(int)(ULong)Todays_Packages[p].squadlist;q++)
					if (bob_sq_flyable(p,q)) { found=p; how="any flyable package of the guest's side"; break; }
	if (found>=0)
	{
		for (int q=0;q<(int)(ULong)Todays_Packages[found].squadlist;q++) if (bob_sq_flyable(found,q)) { foundsq=q; break; }
		if (foundsq<0) foundsq=0;
		if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] opposite side: squadron %d type %d\n",(int)Todays_Packages[found][foundsq].squadnum,bob_squad_actype((int)Todays_Packages[found][foundsq].squadnum));
		Todays_Packages.hipack=(char)found; Todays_Packages.hisquad=(char)foundsq;
	}
	if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] opposite side: guest %s vs host pack %d (%s) -> pack %d sq %d (%s)\n",
		guestLW?"Luftwaffe":"RAF", hostpack, hostLW?"LW":"RAF", found, foundsq, found>=0?how:"NOTHING FLYABLE");
#if defined(BOB_LINUX)
	bob_mpcamp_nothing_flyable = (found < 0);
	if (found < 0 && !getenv("BOB_MP2_NO_NOTICE"))
	{
		static int last = -99;
		if (hostpack != last)
		{
			last = hostpack;
			char who[] = "Game";
			char none[] = "Nothing on your side can take part in the host's mission this time. Wait for the next one, or change sides in the Locker Room.";
			_DPlay.DisplayChatDialogue(who, none);
			_DPlay.AddChatMessageToBuffer(who, none);
			if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] guest notice: %s\n", none);
		}
	}
#endif
}
#endif
#if defined(BOB_LINUX)
void	bob_modal_service_comms(void)
{
	if (getenv("BOB_NO_MODAL_COMMS") || !_DPlay.PlayerCreated || _DPlay.Implemented) return;
	static int depth = 0;
	if (depth) return;
	depth++;
	_DPlay.UIUpdateMainSheet();
	depth--;
}
#endif
bool	DPlay::ReceiveSaveGame(bool startup,ULong num,ULong size)
{
#if defined(BOB_LINUX)
	int mpc_pack=-1, mpc_sq=-1;
	if (num & 0x80000000u) { mpc_pack=(int)((num>>16)&0xFF); mpc_sq=(int)((num>>24)&0x7F); num &= 0xFFFF; }
#endif
	char* RecPacket;
	ULong RecPacketLen=0,from;
	ULong now=timeGetTime();
	ULong rec=0;
	UByte*	save=new UByte[size];

	CommsTimeout time(now,(CommsTimeoutLength*2));

	while (rec!=num)
	{
		now=timeGetTime();

		if (time.TimedOut(now))
		{
			delete [] save;
			return false;
		}

		{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:3085"; }
		if (ReceiveNextMessageToMe (RecPacket, RecPacketLen,from,DPRECEIVE_TOPLAYER))
		{
			if (startup)
			{

				if (from!=0 && RecPacketLen!=sizeof(AGGSENDPACKET))
				{
					if(((LPGENERIC)RecPacket)->PacketID == PID_SAVEGAMEBINARY)
					{
						rec++;
						UpdateSaveGame(save,RecPacket);
					}
				}
			}
			else
			{
				if (from==DPID_SYSMSG)
				{
					ProcessSystemMessage(RecPacket);
				}
				else if (from!=aggID)
				{
					if(((LPGENERIC)RecPacket)->PacketID == PID_SAVEGAMEBINARY)
					{
						rec++;
						UpdateSaveGame(save,RecPacket);
					}
					else
					{
						ProcessPlayerMessage(RecPacket,RecPacketLen,from);
					}
				}
			}
		}
	}

	bool retval=SaveDummyCommsSaveGame(save,size);

	if (retval)
	{
#if defined(BOB_LINUX)
		char bob_myname[sizeof(Save_Data.CommsPlayerName)];
		memcpy(bob_myname, Save_Data.CommsPlayerName, sizeof bob_myname);
#endif
		retval=LoadDummySavegame("dcomms.dat");
#if defined(BOB_LINUX)
		if (!getenv("BOB_MP_GUESTNAME_OLD")) memcpy(Save_Data.CommsPlayerName, bob_myname, sizeof bob_myname);
#endif
#if defined(BOB_LINUX)
		if (retval) bob_savegame_rx_ms=timeGetTime();
		if (retval && mpc_pack>=0)
		{
			Todays_Packages.hipack=(char)mpc_pack;
			Todays_Packages.hisquad=(char)mpc_sq;
			if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] guest frags the host's flight: pack %d sq %d\n",mpc_pack,mpc_sq);
			if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] after load: pack0 status=%d pack%d status=%d squads=%d\n",(int)Todays_Packages[0].packagestatus,mpc_pack,(int)Todays_Packages[mpc_pack].packagestatus,(int)(ULong)Todays_Packages[mpc_pack].squadlist);
			bob_mpcamp_guest_hostpack=mpc_pack; bob_mpcamp_guest_hostsq=mpc_sq;
			if (_DPlay.SideSelected) bob_mpcamp_opposite_side(mpc_pack);
		}
#endif

		if (H2H_Player[mySlot].status==CPS_FRAG)	
			FragChanged=true;		
#if defined(BOB_LINUX)
		if (retval && GameType==COMMSCAMPAIGN && !Host && !getenv("BOB_MP2_NO_NOTICE"))
		{
			static int last = -2;
			int now = mpc_pack >= 0 ? 1 : 0;
			if (now && bob_mpcamp_nothing_flyable) now = 2;
			if (now == 2) last = 2;
			else if (now != last)
			{
				last = now;
				char who[] = "Game";
				char planning[] = "The host is choosing a mission on the map. When the host takes a flight, press Frag to choose your seat in it.";
				char taken[] = "The host has taken a flight. Press Frag to choose your seat in it.";
				DisplayChatDialogue(who, now ? taken : planning);
				AddChatMessageToBuffer(who, now ? taken : planning);
				if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mpcamp] guest notice: %s\n", now ? taken : planning);
			}
		}
#endif
	}

	delete [] save;
	return retval;
}

void	DPlay::UpdateSaveGame(UByte* savegamedata,char* pack)
{
	LPSAVEGAMEPACKET sgp;
	UByteP temp=savegamedata;

	sgp=(LPSAVEGAMEPACKET)pack;

	temp+=((sgp->index)*500);

	CopyMemory(temp,sgp->data,sgp->size);
}

bool	DPlay::SaveDummyCommsSaveGame(UByte* data,ULong size)
{
	char	dummyname[150];
	HANDLE	dummyfile;
	ULong temp;
	bool	retval=false;

	strcpy(dummyname,"dcomms.dat");

	GetCommsSavename(dummyname);

	dummyfile=CreateFile(
		dummyname,
		GENERIC_WRITE,
		FILE_SHARE_WRITE,
		NULL,
		CREATE_ALWAYS,
		NULL,
		NULL);

	if (dummyfile!=INVALID_HANDLE_VALUE)
	{
		WriteFile(
			dummyfile,
			data,
			size,
			&temp,
			NULL);

		retval=true;
	}

	CloseHandle(dummyfile);

	return retval;
}

#if defined(BOB_LINUX)
extern "C" void bob_comms_shutdown(void)
{
    if (!_DPlay.PlayerCreated || !_DPlay.lpDP4) return;
    fprintf(stderr, "[dplay] shutdown: destroying player %lu and closing the session\n",
            (unsigned long)_DPlay.myDPlayID);
    fflush(stderr);
    _DPlay.lpDP4->DestroyPlayer(_DPlay.myDPlayID);
    _DPlay.lpDP4->Close();
    _DPlay.PlayerCreated = FALSE;
}
#endif

#if defined(BOB_LINUX)
extern "C" int bob_join_refused_build;
#endif
Bool	DPlay::JoinComms()
{
	_DPlay.UIPlayerType = PLAYER_GUEST;

	strcpy(_DPlay.PlayerName,"temp name");

	if (_DPlay.UINewPlayer(_DPlay.PlayerName,_DPlay.SessionName))
	{

		strcpy (_DPlay.PlayerName,"");

		if (_DPlay.GetGameDetails())
		{
			return TRUE;
		}
		CommsMessage(IDS_HOSTBUSY);
	}

#if defined(BOB_LINUX)
	if (bob_join_refused_build) { bob_join_refused_build = 0; CommsMessage(IDS_NOTSESSION); }
#endif
	SessionName[0]='/0';					
	strcpy(_DPlay.PlayerName,"");

	_DPlay.lpDP4->DestroyPlayer(_DPlay.myDPlayID);
	_DPlay.lpDP4->Close();

	return FALSE;
}

Bool	DPlay::FindGoodSession()
{
	ULong now=timeGetTime();
	CommsTimeout	time(now,CommsTimeoutLength);

	while (!time.TimedOut(timeGetTime()))
	{
		_DPlay.UIGetSessionListUpdate();

		if (_DPlay.SessionList)
		{
			strncpy(_DPlay.SessionName, _DPlay.SessionList->sname, SESSIONNAMELEN - 1);
			_DPlay.SessionName[SESSIONNAMELEN - 1] = '\0';

			return TRUE;
		}
	}

	return FALSE;
}

bool	DPlay::SendCampaignStruc(bool startup)
{
	GENERIC cd;
	ULong numpackets;
	ULong campsize=sizeof(Campaign);

	numpackets=campsize/500;
	if (campsize%500)
		numpackets++;

	cd.PacketID=PID_CAMPAIGNSTRUC;
	cd.PlayerID=numpackets;

	if (startup)
		SendMessageToPlayer((char*)&cd,sizeof(GENERIC),0);
	else
		SendMessageToGroup((char*)&cd, sizeof(GENERIC));

	ULong	index=0;
	ULong	copysize;
	ULong	numread;
	SAVEGAMEPACKET sgp;
	UByteP temp=(UByteP)&MMC;

	while (numpackets--)
	{
		sgp.PacketID=PID_CAMPAIGNSTRUCBINARY;
		sgp.index=index++;

		if (numpackets)
			copysize=500;
		else
			copysize=campsize%500;

		sgp.size=copysize;

		CopyMemory(&sgp.data,temp,copysize);
		temp+=copysize;

		if (startup)
		{
			SendMessageToPlayer((char*)&sgp,sizeof(SAVEGAMEPACKET),0);
		}
		else
		{
			if (!SendMessageToGroup((char*)&sgp,sizeof(SAVEGAMEPACKET)))
				return false;
		}
	}

	return true;
}

bool	 DPlay::ReceiveCampaignStruc()
{
	char* buffer;
	ULong buflen=0,from;
	ULong now=timeGetTime();
	ULong rec=0,num;
	bool	got=false;

	CommsTimeout time(now,CommsTimeoutLength);

	while (!got)
	{
		now=timeGetTime();

		if (time.TimedOut(now))
			return false;

		{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:3359"; }
		if (ReceiveNextMessageToMe(buffer,buflen,from,DPRECEIVE_TOPLAYER))
		{
			if (from==DPID_SYSMSG)
			{
				ProcessSystemMessage(buffer);
			}
			else if (from!=aggID)
			{
				if (((LPGENERIC)buffer)->PacketID==PID_CAMPAIGNSTRUC)
				{
					got=true;
					num=((LPGENERIC)buffer)->PlayerID;
				}
				else
				{
				 	ProcessPlayerMessage(buffer,buflen,from);
				}
			}
		}
	}

	now=timeGetTime();
	time.Init(now,(CommsTimeoutLength*2));

	while (rec!=num)
	{
		now=timeGetTime();

		if (time.TimedOut(now))
			return false;

		{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:3390"; }
		if (ReceiveNextMessageToMe (buffer, buflen,from,DPRECEIVE_TOPLAYER))
		{
			if (from==DPID_SYSMSG)
			{
				ProcessSystemMessage(buffer);
			}
			else if (from!=aggID)
			{
				LPSAVEGAMEPACKET sgp=(LPSAVEGAMEPACKET)buffer;

				if (sgp->PacketID==PID_CAMPAIGNSTRUCBINARY)
				{
					rec++;
					UByteP temp=(UByteP)&MMC;

					temp+=(500*(sgp->index));

					CopyMemory(temp,sgp->data,sgp->size);
				}
				else
				{
				 	ProcessPlayerMessage(buffer,buflen,from);
				}
			}
		}
	}

	return true;
}

void	DPlay::InitialFlagReset()
{

	FirstResurrectFrame=true;
	resyncbar=true;
	joiningplayerslot=-1;
	SuicideTime=0;
	AllowSuicide=TRUE;
	GameRunning=TRUE;
	deadplayers=0;
	Implemented = TRUE;								
	firsttimein = TRUE; 
	synched=FALSE; 
	csync=false; 
	ResyncPhase=FALSE; 
	Initiator=FALSE; 
	realfirsttimein=TRUE; 
	resyncsgot=0; 
	SimulateExitKey=FALSE; 
	InitSyncData(true); 
	FrameCount = 0; 
	ResetSync=true; 
	resetreceivesync=false;
	resyncsgot=0;
	PlayerSync=false;
	resurrectend=false;

	BFieldToProcess=0;
	_Replay.DeleteFileAndGlobRefList(_Replay.bfgrlist);

	BufferSize=128;

	for (int n=0;n<MAXPLAYERS;n++)
		CommsKiller[n]=255;

	hitResurrect = false;

	Save_Data.flightdifficulty%=FD_WINDEFFECTS;
	Save_Data.flightdifficulty%=FD_WINDGUSTS;
}

void	DPlay::SendBackupRandomList(bool request)
{
	ULong n,packsize=sizeof(ULong)
					+(RNDPACKETSIZE*sizeof(UWord));

	UByteP pack=new UByte[packsize];
	UByteP temp=pack;

	*(ULong*)temp=PID_RANDOMLIST;
	temp+=sizeof(ULong);

	for (n=0;n<(RNDPACKETSIZE);n++)
	{
		*(UWord*)temp=_Replay.BackupRndPacket[n];
		temp+=sizeof(UWord);
	}

	SendMessageToGroup((char*)pack,packsize);

	Process_PM_RandomList((char*)pack);

	delete [] pack;
}

void	DPlay::Process_PM_RandomList(char* packet)
{
	UWord RndPacket [RNDPACKETSIZE];
	ULong n;

	packet+=sizeof(ULong);

	for (n=0; n<RNDPACKETSIZE; n++)
	{
		RndPacket[n] = *(UWord*)packet;
		packet+=sizeof(UWord);
	}

	for (n=0; n<(RNDPACKETSIZE - 2); n++)
		Math_Lib.SetRndLookUp(n,RndPacket[n]);

	Math_Lib.Setbval(RndPacket[(RNDPACKETSIZE - 2)]);
	Math_Lib.Setcval(RndPacket[(RNDPACKETSIZE - 1)]);
}

void DPlay::Process_PM_RandRequest()
{
	if (Host)
	{
		if (CommsStage[STAGE_RANDOMLIST][0])
		{
			SendBackupRandomList(true);
		}
		else
		{
			CommsStage[STAGE_RANDOMLIST][1]=true;
		}
	}
}

void DPlay::Process_PM_PlayerUpdate(char* message)
{
#if defined(BOB_LINUX)
	if ((ULong)((PUIPLAYERDATA)message)->Slot>=MAXPLAYERS)
	{ fprintf(stderr,"[mp] PlayerUpdate with slot %lu ignored (not a player packet)\n",(unsigned long)((PUIPLAYERDATA)message)->Slot); return; }
#endif
	CopyMemory(&H2H_Player[((PUIPLAYERDATA)message)->Slot],&((PUIPLAYERDATA)message)->playerinfo,sizeof(H2HPlayerInfo));

	if (H2H_Player[mySlot].status==CPS_READYROOM)
		DisplayInfo=TRUE;
}

void DPlay::Process_PM_ImHere(char* message,ULong from)
{
	ULong n;
	PUIPLAYERDATA p=(PUIPLAYERDATA)message;
#if defined(BOB_LINUX)
	if ((ULong)p->Slot>=MAXPLAYERS)
	{ fprintf(stderr,"[mp] ImHere with slot %lu ignored (not a player packet)\n",(unsigned long)p->Slot); return; }
#endif
#if defined(BOB_LINUX)
	if (!Host && (ULong)p->Slot==(ULong)mySlot && from!=myDPlayID && !getenv("BOB_MP_IMHERE_SELF"))
	{
		if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[mp] ImHere from pid %lu claims MY slot %lu -- ignored (provisional slot)\n",(unsigned long)from,(unsigned long)p->Slot);
		return;
	}
#endif

	CopyMemory(&H2H_Player[p->Slot],&(p->playerinfo),sizeof(H2HPlayerInfo));

	for (n=0;n<MAXPLAYERS;n++)
	{
		if (n==p->Slot)
		{
			H2H_Player[n].dpid=from;
			H2H_Player[n].status=CPS_READYROOM;

			break;
		}
	}
}

bool DPlay::Process_PM_PlayerQuit(ULong from)
{
	UByte senders_slot=DPID2Slot(from);

	if (senders_slot==0)
	{

		MyTeamKills=0;
		MyTeamDeaths=0;

		EnemyTeamKills=0;
		EnemyTeamDeaths=0;

		SimulateExitKey=TRUE; 
		LeaveCommsFlag=TRUE;

		return false;
	}
	else
	{
		ProcessPlayerGone(from,FALSE);

		if (H2H_Player[mySlot].status==CPS_READYROOM)
			DisplayInfo=TRUE;
		UpdateFrag=TRUE;
	}

	return true;
}

void DPlay::Process_PM_Message(char* m)
{
	PUIPLAYERDATA pUIPlayerData=(PUIPLAYERDATA)m;
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_DPLAY"))
		fprintf(stderr,"[chat] rx from \"%s\": \"%s\" (to=%lu)\n",pUIPlayerData->playerinfo.name,
			pUIPlayerData->playerinfo.dialogue,(unsigned long)pUIPlayerData->PlayerID), fflush(stderr);
#endif

	if (pUIPlayerData->PlayerID==0
	|| (pUIPlayerData->PlayerID==1 && pUIPlayerData->playerinfo.MyTeam==H2H_Player[mySlot].MyTeam)
	|| (pUIPlayerData->PlayerID==H2H_Player[mySlot].dpid))
	{
		DisplayChatDialogue(pUIPlayerData->playerinfo.name,pUIPlayerData->playerinfo.dialogue);
		AddChatMessageToBuffer(pUIPlayerData->playerinfo.name,pUIPlayerData->playerinfo.dialogue);
	}
}

void DPlay::Process_PM_DataRequest(ULong from)
{

	SendMyPlayerInfo(true);

	if (Host)
	{
		UISendPrefs (from);
		if (GameType==COMMSQUICKMISSION)
		{

			SendCSQuickStrucToPlayers(TRUE);
		}
	}
}

void DPlay::Process_PM_ScreenChange(ULong screen, ULong from)
{
	UByte senders_slot=DPID2Slot(from);

	if (senders_slot!=MAXPLAYERS)
	{
		H2H_Player[senders_slot].status=screen;
	 	DisplayInfo=TRUE;
	}
}

void DPlay::Process_PM_PrefsData(char* message)
{
	if (H2H_Player[mySlot].status!=CPS_3D)
	{
		ProcessPrefsPacket(message);
	}
}

bool DPlay::Process_PM_FlyNow()
{
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[go] FlyNow received: Host=%d my status=%d (CPS_FRAG=%d)\n",(int)Host,(int)H2H_Player[mySlot].status,(int)CPS_FRAG);
	bob_savegame_rx_ms=0;
#endif
	if (!Host
	&& 	((GameType<COMMSQUICKMISSION && H2H_Player[mySlot].status==CPS_READYROOM)
	|| (GameType>=COMMSQUICKMISSION && H2H_Player[mySlot].status==CPS_FRAG)))
	{
		FlyNowFlag = TRUE;
		return FALSE;
	}
	return TRUE;
}

void DPlay::Process_PM_PlayerLeavingGame(ULong from)
{
	UByte slot=DPID2Slot(from);

	if (slot!=MAXPLAYERS)
		H2H_Player[slot].status=CPS_READYROOM;
}

void DPlay::Process_PM_IAmIn(char* message, ULong from)
{
	UByte senders_slot=DPID2Slot(from);

	if (H2H_Player[mySlot].status==CPS_3D)
	{
		ULong slot;
		LPGENERIC pack=(LPGENERIC)message;
		
		slot=DPID2Slot(from);
		H2H_Player[slot].status=CPS_3D;
		AddPlayerToGame(slot,pack->PlayerID,pack->Slot);
		DisplayPlayerJoiningMessage(senders_slot);
	}
	else
	{
		if (senders_slot!=-1)
			H2H_Player[senders_slot].status=CPS_3D;
#if defined(BOB_LINUX)
		if (!getenv("BOB_MP_OLDJOIN") && senders_slot!=(UByte)-1 && senders_slot<MAXPLAYERS)
		{
			LPGENERIC ppack=(LPGENERIC)message;
			bob_pending_iamin[senders_slot].slot=senders_slot;
			bob_pending_iamin[senders_slot].playerid=ppack->PlayerID;
			bob_pending_iamin[senders_slot].id=ppack->Slot;
			bob_pending_iamin[senders_slot].used=TRUE;
			bob_pending_parked++;
			if (getenv("BOB_TRACE_ADDPLAYER"))
				fprintf(stderr,"[iamin] parked announcement from slot=%d (we are not flying yet; parked=%ld)\n",
					(int)senders_slot,bob_pending_parked), fflush(stderr);
			if (Implemented && !getenv("BOB_MP_PARKBIT_OLD"))
			{
				ActivePlayers |= (1<<senders_slot);
				if (!AllocPacket[senders_slot]) AllocPacket[senders_slot]=(UWord)ppack->Slot;
				if (getenv("BOB_TRACE_ADDPLAYER"))
					fprintf(stderr,"[iamin] slot=%d counted in the game at once (ActivePlayers=0x%lx uid=%u)\n",
						(int)senders_slot,(unsigned long)ActivePlayers,(unsigned)AllocPacket[senders_slot]), fflush(stderr);
			}
		}
#endif
	}
}

void DPlay::Process_PM_Password(char* message, ULong from)
{
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_DPLAY"))
	{
		fprintf(stderr,"[mp] Process_PM_Password from=%lu Host=%d\n",(unsigned long)from,(int)Host);
		fflush(stderr);
	}
#endif
	if (Host)
	{
		LPPASSWORDPACK ppack=(LPPASSWORDPACK)message;

		CheckPassword(ppack->pword,ppack->name,from);
	}
}

void DPlay::Process_PM_VisitorUpdate(char* message)
{
	if (Host)
	{
		PINITINFO ipack=(PINITINFO)message;
		AddNameToVisitorsBook(ipack->Name);
	}
}

bool DPlay::Process_PM_NeedResync()
{
	if (H2H_Player[mySlot].status==CPS_3D && !Joining)
	{
		if (!ResyncPhase)
		{ 
			BeginSyncPhase();
			return false;
		}
	}
	return true;
}

void DPlay::Process_PM_PrefsRequest(ULong from)
{
	if (Host)
	{
		if (!UISendPrefs(from))
			_Error.SayAndQuit("Error sending prefs");
	}
}

void DPlay::Process_PM_BfieldsRequest()
{
	if (Host)
	{
		if (CommsStage[STAGE_BFIELDS][0])
		{
			SendBFieldsToPlayers(true);
		}
	}
}

void DPlay::Process_PM_CSQuickRequest(ULong requestfrom)
{
	if (Host)
	{
			
#if defined(BOB_LINUX)
		if (GameType!=COMMSCAMPAIGN)
#endif
			SendCSQuickStrucToPlayers(TRUE);
		if (GameType>TEAMPLAY)
			SendPilotsStatus(false,requestfrom);
		if (GameType==COMMSQUICKMISSION)
			SendCampaignStruc(true);
#if defined(BOB_LINUX)
		else if (GameType==COMMSCAMPAIGN)
		{
			bob_savegame_to=requestfrom;
			SendSaveGame(false,true);
			bob_savegame_to=0;
		}
#endif
	}
}

void DPlay::Process_PM_SaveGame(char* message)
{
	if (!Host && H2H_Player[mySlot].status!=CPS_3D)
 		ReceiveSaveGame(false,((LPGENERIC)message)->PlayerID,((LPGENERIC)message)->Slot);

	if (H2H_Player[mySlot].status==CPS_FRAG)
		FragChanged=true;
}

void DPlay::Process_PM_Resync(char* message,ULong from)
{
	UByte slot=DPID2Slot(from);

	if (H2H_Player[mySlot].status==CPS_3D)
		ProcessResyncPacket((LPACSTATEPACKET)message,slot);
}

void DPlay::AddChatMessageToBuffer(char* name, char* chat)
{
	strcpy(ChatBuffer.GetNext()->name,name);
	strcpy(ChatBuffer.GetNext()->chat,chat);

	ChatBuffer.AddEntryAndUpdateNext();

	if (ChatBuffer.GetNext()==ChatBuffer.GetCurr())
		ChatBuffer.UpdateCurr();
}

void DPlay::UpdateChatBox()
{
	ChatBuffer.SetTempCurr();

	while (ChatBuffer.GetTemp()!=ChatBuffer.GetNext())
	{
		DisplayChatDialogue(ChatBuffer.GetTemp()->name,ChatBuffer.GetTemp()->chat);
		ChatBuffer.UpdateTemp();
	}
}

Bool DPlay::LobbyConnect()
{
	Bool res=TRUE;;
	
	if (lpDPL->ConnectEx(0,IID_IDirectPlay4A,(void**)&_DPlay.lpDP4,NULL)!=DP_OK)
		res=FALSE;

	if (!res)
	{
		lpDPL->Release();
		lpDPL=NULL;
		lpDP4=NULL;
	}
	else
	{
		res=_DPlay.SetUpPlayer();
	}

	return res;
}

void	DPlay::SendImHereMessage()
{

	UIPLAYERDATA uipd;

	H2H_Player[mySlot].status=CPS_READYROOM;

	CopyMemory(&(uipd.playerinfo),&H2H_Player[mySlot],sizeof(H2HPlayerInfo));

	uipd.PacketID=PID_IMHERE;
	uipd.Slot=mySlot;

	SendMessageToGroup((char*)&uipd,sizeof(UIPLAYERDATA));
}

void	DPlay::SendIDRequest()
{
	GENERIC g;

	g.PacketID=PID_IDREQUEST;

	SendMessageToGroup((char*)&g,sizeof(GENERIC));
}

void	DPlay::ProcessIDRequest()
{
	if (Implemented)
	{
		SendMyUniqueID(Persons2::PlayerSeenAC->uniqueID.count);
	}
}

bool DPlay::ValidService(char* name)
{
	char* temp1;
	char* temp2;
	bool valid=true;

	temp1=new char[strlen(name)+1];

	strcpy(temp1,name);

	for (temp2=temp1; temp2<temp1+strlen(temp1);temp2++)
	{
		*temp2=toupper(*temp2);
	}

	if (strstr(temp1,"MPLAYER")!=NULL)
	{
		valid=false;
	}
	else if (strstr(temp1,"WIREPLAY")!=NULL)
	{
		valid=false;
	}

	delete [] temp1;

	return valid;
}

void	DPlay::SendStatusChange(ULong status)
{
	GENERIC pack;

	if (status==CPS_MAP && !PlayerCreated)
		return;

	H2H_Player[mySlot].status=status;
#if defined(BOB_LINUX)
	if (status==CPS_MAP && Host && !getenv("BOB_MP2_MAPHILIGHT"))
		bob_mpcamp_hostpack=bob_mpcamp_hostsq=-1;
#endif

	pack.PacketID=PID_STATUSCHANGE;
	pack.PlayerID=status;

	SendMessageToGroup((char*)&pack,sizeof(GENERIC));
}

bool	DPlay::ReceivePacketWithReRequest(ULong WantPID, ULong ReqPID, char*& packet, ULong& len, ULong to)
{

	if (TimeoutReceive(WantPID,packet,len))
		return true;

	GENERIC p;

	p.PacketID=ReqPID;

	SendMessageToPlayer((char*)&p,sizeof(GENERIC),to);

	if (TimeoutReceive(WantPID,packet,len))
		return true;

	return false;
}

bool	DPlay::TimeoutReceive(ULong WantPID, char*& packet, ULong& len)
{
	ULong now=timeGetTime();
	char* RecPacket;
	ULong RecPacketLen=0,from;
	CommsTimeout time(now,(CommsTimeoutLength*2));

	while (!time.TimedOut(now))
	{
		{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:3966"; }
		if (ReceiveNextMessageToMe (RecPacket, RecPacketLen,from,DPRECEIVE_TOPLAYER))
		{
			if (from==DPID_SYSMSG)
			{
				ProcessSystemMessage(RecPacket);
			}
			else if (from!=aggID)
			{
				if(((LPGENERIC)RecPacket)->PacketID == WantPID)
				{
					packet=RecPacket;
					len=RecPacketLen;
					return true;
				}
				else
				{
					ProcessPlayerMessage(RecPacket,RecPacketLen,from);
				}
			}
		}
		now=timeGetTime();
	}
	return false;
}

bool	DPlay::SendMessageToGroup(char* data, ULong len, bool onego)
{
	return SendCommsMessage(data,len,playergroupID,onego);
}

bool	DPlay::SendMessageToPlayer(char* data, ULong len, ULong pid, bool onego)
{
	return SendCommsMessage(data,len,pid,onego);
}

bool	DPlay::SendRequestMessage(char* data, ULong len, bool onego)
{
	return SendCommsMessage(data,len,0,onego);
}

bool	DPlay::SendCommsMessage(char* data, ULong len, ULong to_id,bool onego)
{
	HRESULT res=DPERR_SENDTOOBIG;
	ULong now=timeGetTime();
	CommsTimeout time(now,CommsTimeoutLength);

	if (!PlayerCreated)
		return false;

	if (csync || ResyncPhase || WorldSyncPhase)
	{
		res=lpDP4->SendEx (myDPlayID,to_id,DPSEND_ASYNC|DPSEND_NOSENDCOMPLETEMSG,data,len,0,0,NULL,NULL);
	}
	else
	{
		while (res!=DP_OK && res!=DPERR_PENDING && !onego)
		{
			now=timeGetTime();
			if (time.TimedOut(now)) 
			{
				return false;
			}

			{

				res=lpDP4->SendEx (myDPlayID,to_id,DPSEND_ASYNC|DPSEND_NOSENDCOMPLETEMSG|DPSEND_GUARANTEED,data,len,0,0,NULL,NULL);
			}
		}
	}

	return true;
}

void	DPlay::ProcessPlayerMessages()
{
	DWORD	BufferLen;
	char* Buffer;
	DPID	From=0;

	{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:4050"; }
	while (ReceiveNextMessageToMe(Buffer,BufferLen,From,DPRECEIVE_TOPLAYER))
	{
		if (From==DPID_SYSMSG)
		{
			ProcessSystemMessage(Buffer);
		}
		else if (From!=aggID)
		{
			ProcessPlayerMessage(Buffer,BufferLen,From);
		}
	}
}

void	DPlay::Process_PM_CSStruc(char* pack, bool init)
{
	ULong size,numparts;
	char* Buffer;
	ULong	BufferLen=0;
	ULong From,n;
	ULong rec=0;

	if (PlayerCreated && H2H_Player[mySlot].status==CPS_3D)
		return;

	if (!Host)
	{
		if (!init)
		{

			for (n=0;n<MAXPLAYERS;n++)
			{
				H2H_Player[n].squadron=-1;
				H2H_Player[n].position=-1;
			}

			MMC.playersquadron=-1;
			MMC.playeracnum=-1;

			if (H2H_Player[mySlot].status==CPS_FRAG)
				FragChanged=true;

			DisplayInfo=TRUE;
		}
	}

	size=((LPGENERIC)pack)->Slot;
	numparts=((LPGENERIC)pack)->PlayerID;

	UByte*	struc=new UByte[size];

	ULong now=timeGetTime();
	CommsTimeout time(now,(CommsTimeoutLength*2));

	while (rec!=numparts)
	{
		now=timeGetTime();

		if (time.TimedOut(now))
		{
			delete [] struc;
			return;
		}

		{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:4118"; }
		if (ReceiveNextMessageToMe (Buffer, BufferLen,From,DPRECEIVE_TOPLAYER))
		{

			if (From!=0 && BufferLen!=sizeof(AGGSENDPACKET))
			{
				if(((LPGENERIC)Buffer)->PacketID == PID_CSSTRUCBINARY)
				{
					LPCSSTRUCPART csp=(LPCSSTRUCPART)Buffer;

					GameIndex=csp->newmissionnum;

					UByteP temp=struc;

					temp+=(csp->index)*500;

					CopyMemory(temp,csp->data,csp->size);

					rec++;
				}
			}
		}
	}

	UpdateCSQuick((UByte*)struc,GameIndex);

	delete [] struc;
}

#if defined(BOB_LINUX)
ULong	bob_earlygo_ms[MAXPLAYERS];
#endif
bool	DPlay::GetAllGoResponses()
{
	char* Buffer;
	ULong	Buflen;
	UByte numresponses=0;
	LPGENERIC pack;
	ULong from;
	int n;

	ULong now=timeGetTime();
	CommsTimeout time(now,CommsTimeoutLength);

	if (!AllPlayersStillReady())
		return false;

	#if defined(BOB_LINUX)
	bool counted[MAXPLAYERS]; for (n=0;n<MAXPLAYERS;n++) counted[n]=false;
	for (n=0;n<MAXPLAYERS;n++)
		if (bob_earlygo_ms[n] && now-bob_earlygo_ms[n] < CommsTimeoutLength) { counted[n]=true; numresponses++;
			if (getenv("BOB_TRACE_DPLAY")) fprintf(stderr,"[go] slot %d already said go %lu ms ago -- counted\n",n,(unsigned long)(now-bob_earlygo_ms[n])); }
	for (n=0;n<MAXPLAYERS;n++) bob_earlygo_ms[n]=0;
#endif
	while (numresponses!=(CurrPlayers-1))
	{
		now=timeGetTime();

		if (time.TimedOut(now))
		{
			return FALSE;
		}

		{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:4173"; }
		if (ReceiveNextMessageToMe(Buffer,Buflen,from,DPRECEIVE_TOPLAYER))
		{
			if (from==0)
			{

			}
			else
			{
				pack=(LPGENERIC)Buffer;

				if (pack->PacketID==PID_PLAYERLETSGO)
				{
#if defined(BOB_LINUX)
					ULong sl=DPID2Slot(from);
					if (sl<MAXPLAYERS && counted[sl]) continue;
					if (sl<MAXPLAYERS) counted[sl]=true;
#endif
					numresponses++;
				}
				else
				{
					ProcessPlayerMessage(Buffer,Buflen,from);

					if (!AllPlayersStillReady())
						return false;
				}
			}
		}
	}

	return true;
}

void	DPlay::SendGoResponse()
{
	GENERIC g;

	g.PacketID=PID_PLAYERLETSGO;

	SendMessageToGroup((char*)&g,sizeof(GENERIC));
}

bool	DPlay::GetHostGo()
{
	char* Buffer;
	ULong	Buflen;
	LPGENERIC pack;
	ULong from,n;
	bool gotgo=false;

	if (!AllPlayersStillReady())
		return false;

	ULong now=timeGetTime();
	CommsTimeout time(now,CommsTimeoutLength);

	while (!gotgo)
	{
		now=timeGetTime();

		if (time.TimedOut(now))
		{
			return FALSE;
		}

		{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:4239"; }
		if (ReceiveNextMessageToMe(Buffer,Buflen,from,DPRECEIVE_TOPLAYER))
		{
			if (from==0)
			{

			}
			else
			{
				pack=(LPGENERIC)Buffer;

				if (pack->PacketID==PID_HOSTLETSGO)
				{
					gotgo=true;
				}
				else
				{
					ProcessPlayerMessage(Buffer,Buflen,from);

					if (!AllPlayersStillReady())
						return false;
				}
			}
		}
	}

	return true;
}

void	DPlay::SendHostGo()
{
	GENERIC g;

	g.PacketID=PID_HOSTLETSGO;

	SendMessageToGroup((char*)&g,sizeof(GENERIC));
}

void	DPlay::EmptyAggregatorQueue()
{

	char* Buffer;
	ULong From=aggID,BufferLen;

	{ extern const char* bob_recv_caller; bob_recv_caller = "COMMS.CPP:4287"; }
	while (ReceiveNextMessageToMe(Buffer,BufferLen,From,DPRECEIVE_FROMPLAYER))
	{
	}
}

bool	DPlay::AllPlayersStillReady()
{
	int n;

	for (n=0;n<MAXPLAYERS;n++)
	{						
		if (GameType<COMMSQUICKMISSION)
		{
			if (H2H_Player[n].status!=CPS_NONE && H2H_Player[n].status!=CPS_READYROOM)
			{
				return false;								
			}
		}
		else
		{
			if (H2H_Player[n].status!=CPS_NONE && H2H_Player[n].status!=CPS_FRAG)
			{
				return false;								
			}
		}
	}													
	return true;
}

void	DPlay::CheckPacketSizes()
{
	ULong size=sizeof(ACPACKET);

	if (size==sizeof(INITINFO))
		_Error.SayAndQuit("INITINFO same size as ACPACKET");

	if (size==sizeof(PASSWORDPACK))
		_Error.SayAndQuit("PASSWORDPACK same size as ACPACKET");

	if (size==sizeof(GAMEDETAILS))
		_Error.SayAndQuit("GAMEDETAILS same size as ACPACKET");

	if (size==sizeof(SLOTPOSPACK))
		_Error.SayAndQuit("SLOTPOSPACK same size as ACPACKET");

	if (size==sizeof(UIPREFSDATA))
		_Error.SayAndQuit("UIPREFSDATA same size as ACPACKET");

	if (size==sizeof(ACSTATEPACKET))
		_Error.SayAndQuit("ACSTATEPACKET same size as ACPACKET");

	if (COMMSRADIOMESSAGELEN!=RADIOMESSAGELEN)
		_Error.SayAndQuit("Radio Message Length Changed to %d - change COMMS as well",RADIOMESSAGELEN);
}
