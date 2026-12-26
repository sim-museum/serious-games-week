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

#define F_GRAFIX
#define F_COMMON
#define F_BATTLE
#include	"DOSDEFS.H"
#include	"RADDEF.H"
#include	"WORLDINC.H"
#include	"PLANETYP.H"
#include	"FLYMODEL.H"
#include	"KEYTEST.H"
#include	"MYMATH.H"
#include	"ANALOGUE.H"
#include	"MISSMAN2.H"
#include	"MILES.H"
#include	"RANGES.H"
#include	"WINMOVE.H"
#include	"MODVEC.H"
#include	"MODEL.H"
#include	"SAVEGAME.H"
#include	"REPLAY.H"
#include	"OVERLAY.H"
#include	"INTCOCK.H"
#include	"RCHATTER.H"
#include	"COMMS.H"
#if BOB_LINUX
extern "C" void bob_ffb_flight(double ias, double trimX, double trimY, int type, int onGround, int engineOn, double rpmFrac, int damage);
#endif
#if BOB_LINUX
extern "C" void bob_prop_auto_message();
extern "C" const char* bob_overlay_message_text();
#endif

extern DPlay _DPlay;
#if BOB_LINUX
#define BOB_KEY_STARTENGINE	RESTARTENGINE
#define BOB_KEY_ENGINEMODE	NOPITTOG
#define BOB_KEY_STARTHELP	ALOOKUPNE
extern "C" void bob_message_line(const char* text, int secs);
static int  g_esActive=0;
static FP   g_esT=0;
static int  g_esPrimed=0;
static int  g_helpShow=0;
static int  g_helpAuto=0;
static int  g_helpDismissed=0;
static void* g_helpAC=NULL;
static char g_helpText[8][96];
static int  g_helpN=0;
static FP   g_hintT=0;
static int bob_ek_trace() { static int t=-1; if (t<0) t=getenv("BOB_TRACE_ENGINEKEYS")?1:0; return t; }
static FP bob_engine_frpm(PENGINE e) { return (e && e->Rpm100>0) ? e->Speed*954.9296586/e->Rpm100 : 0; }
static bool bob_engines_running(PMODEL m)
{
	if (!m || !m->EngineList) return false;
	for (PENGINE e=m->EngineList; e; e=e->List.NextItem())
		if (bob_engine_frpm(e) < 0.12 || e->Magnetos==0) return false;
	return true;
}
static void bob_fuelcocks_on(AirStrucPtr ac)
{
	PMODEL m=ac->fly.pModel;
	SWord best=-1; SLong bestfuel=-1;
	for (SWord c=0;c<4;c++) {
		SLong f=0; for (int i=0;i<4;i++) if (m->FuelCockTanks[c][i]) f+=ac->fly.fuel_content[i];
		if (f>bestfuel) { bestfuel=f; best=c; }
	}
	if (m->FuelCockType==FC_2LEVERS) best=3;
	if (best<0) best=0;
	ac->fly.FuelCockPos=best;
	for (int i=0;i<4;i++) ac->fly.use_this_tank[i]=m->FuelCockTanks[best][i];
}
static void bob_help_build(AirStrucPtr ac)
{
	PMODEL m=ac->fly.pModel; PENGINE e=m?m->EngineList:NULL;
	const bool em=Save_Data.flightdifficulty[FD_ENGINEMANAGMENT]!=0, run=bob_engines_running(m);
	const bool inertia=e && e->Starter==ES_INERTIA;
	int n=0;
	snprintf(g_helpText[n++],96,"%s",em?(run?"Engine management: complex. Engine running.":"Engine management: complex. The engine is stopped.")
		:"Engine management: simple (engine and pitch automatic).");
	if (em) snprintf(g_helpText[n++],96,"Ctrl+S  start the engine (throttle opens to 25 %%)%s",inertia?", inertia starter: about 15 s":"");
	if (em) snprintf(g_helpText[n++],96,"   by mouse: right button, then fuel cocks on, primer, magnetos on, hold starter");
	snprintf(g_helpText[n++],96,"Alt+M   engine management %s",em?"simple: the engine runs by itself":"complex: manual pitch, magnetos, starter");
	snprintf(g_helpText[n++],96,"Brakes  hold , (left) and . (right); off when released, no parking brake");
	if (em && e && e->PropType==PT_2PITCH) snprintf(g_helpText[n++],96,"Pitch   Shift+0 fine (take-off), Shift+9 coarse (cruise)");
	else if (em) snprintf(g_helpText[n++],96,"Pitch   Shift+0 most rpm, Shift+9 fewest, Shift+- / Shift+= steps");
	snprintf(g_helpText[n++],96,"Ctrl+H  hide / show this help");
	g_helpN=n;
}
extern "C" int bob_help_copy(char (*out)[96], int maxlines)
{
	if (!g_helpShow) return 0;
	int n=g_helpN; if (n>maxlines) n=maxlines; if (n<0) n=0;
	for (int i=0;i<n;i++) { memcpy(out[i],g_helpText[i],96); out[i][95]=0; }
	return n;
}
static void bob_engine_simple_run(PENGINE e)
{
	if (bob_engine_frpm(e) >= 0.12) { e->Magnetos=3; e->FuelInPipes=1; return; }
	e->Speed = (15.0 + 0.85 * e->ThrottleSetting) * e->Rpm100 * 0.001047197 * 0.01;
	e->SlipVel = 15.0 + 0.55 * e->ThrottleSetting;
	e->PropVel = e->SlipVel / 2.0;
	e->FuelInPipes = 1; e->Temperature = 100; e->Magnetos = 3; e->Starting = false;
}
static void bob_engine_keys(AirStrucPtr ac)
{
	PMODEL m=ac->fly.pModel;
	if (!m || !m->EngineList) return;
	const FP dt=MODEL_DT*0.01;
	if (g_helpAC!=(void*)ac) { g_helpAC=(void*)ac; g_helpAuto=0; g_helpDismissed=0; g_helpShow=0; g_esActive=0; g_hintT=0; }
	bool em=Save_Data.flightdifficulty[FD_ENGINEMANAGMENT]!=0;

	if (Key_Tests.KeyPress3d(BOB_KEY_ENGINEMODE)) {
		if (_DPlay.Implemented)
			bob_message_line("Engine management stays simple in multiplayer flights",5);
		else if (!Save_Data.flightdifficulty[FD_SPINS])
			bob_message_line("Engine management needs the realistic flight model (Realism: spins)",5);
		else if (em) {
			Save_Data.flightdifficulty %= FD_ENGINEMANAGMENT;
			Save_Data.flightdifficulty %= FD_PROPPITCH;
			for (PENGINE e=m->EngineList; e; e=e->List.NextItem()) bob_engine_simple_run(e);
			g_esActive=0; em=false;
			bob_message_line("Engine management: simple. Engine and pitch automatic (Alt+M: complex)",5);
		} else {
			Save_Data.flightdifficulty |= FD_ENGINEMANAGMENT;
			Save_Data.flightdifficulty |= FD_PROPPITCH;
			const bool run=bob_engines_running(m);
			if (run || bob_engine_frpm(m->EngineList)>=0.12) {
				bob_fuelcocks_on(ac);
				for (PENGINE e=m->EngineList; e; e=e->List.NextItem()) { e->Magnetos=3; if (e->Temperature<60) e->Temperature=60; }
			}
			m->ModelPropSetting=SWord(m->EngineList->PropSetting*100.0);
			ac->fly.propsetting=m->ModelPropSetting;
			em=true;
			bob_message_line(run?"Engine management: complex. Engine running, pitch manual: Shift+0 / Shift+9 (Alt+M: simple)"
			                    :"Engine management: complex. Engine stopped: Ctrl+S starts it (Alt+M: simple)",6);
		}
		if (bob_ek_trace()) fprintf(stderr,"[enginekeys] Alt+M -> em=%d frpm=%.3f\n",(int)em,(double)bob_engine_frpm(m->EngineList));
		bob_help_build(ac);
	}

	if (Key_Tests.KeyPress3d(BOB_KEY_STARTENGINE)) {
		if (!em) bob_message_line("The engine is automatic (engine management simple); Alt+M switches",5);
		else if (bob_engines_running(m)) bob_message_line("The engine is running",3);
		else {
			g_esActive=1; g_esT=0; g_esPrimed=0;
			bob_fuelcocks_on(ac);
			for (PENGINE e=m->EngineList; e; e=e->List.NextItem()) e->Magnetos=3;
			bob_message_line("Starting: fuel cocks on, magnetos on, priming ...",4);
			if (bob_ek_trace()) fprintf(stderr,"[enginekeys] Ctrl+S: start sequence (starter %s)\n",m->EngineList->Starter==ES_INERTIA?"inertia":"electric");
		}
	}
	if (g_esActive && em) {
		g_esT+=dt;
		bool allrun=true, primed=true;
		for (PENGINE e=m->EngineList; e; e=e->List.NextItem()) {
			if (e->FuelInPipes < 0.6) e->FuelInPipes += 0.02*MODEL_DT;
			if (e->FuelInPipes > 0.5 && e->Priming < 0.5) { e->Priming += 0.0064*MODEL_DT; primed=false; }
			if (bob_engine_frpm(e) < 0.3) allrun=false;
		}
		if (ac->fly.thrustpercent < 25) ac->fly.thrustpercent = 25;
		const bool inertia=m->EngineList->Starter==ES_INERTIA;
		const FP startAt=1.5, windFor=10.0;
		static FP goodFor=0;
		if (primed) g_esPrimed=1;
		bool crank = g_esPrimed && g_esT>=startAt && (inertia ? g_esT<startAt+windFor : !allrun);
		for (PENGINE e=m->EngineList; e; e=e->List.NextItem()) {
			if (crank && !e->Starting) _Miles.PlayRestart(ac->classtype->enginestartsnd,ItemPtr(NULL));
			e->Starting=crank;
		}
		goodFor = (allrun && !crank) ? goodFor+dt : 0;
		static int lastsec=-1;
		if (bob_ek_trace() && int(g_esT)!=lastsec) { lastsec=int(g_esT);
			fprintf(stderr,"[enginekeys] t=%.1f crank=%d rpm=%d throttle=%d pipes=%.2f priming=%.2f temp=%.0f starterspeed=%.2f\n",(double)g_esT,(int)crank,
				int(m->EngineList->Speed*954.93),(int)m->EngineList->ThrottleSetting,(double)m->EngineList->FuelInPipes,(double)m->EngineList->Priming,
				(double)m->EngineList->Temperature,(double)m->EngineList->StarterSpeed); }
		if (goodFor >= 2.0) {
			g_esActive=0; goodFor=0;
			bob_message_line("Engine running. Close the throttle to taxi",4);
			if (bob_ek_trace()) fprintf(stderr,"[enginekeys] running at t=%.1f rpm=%d\n",(double)g_esT,int(m->EngineList->Speed*954.93));
		} else if (g_esT > startAt+(inertia?windFor+8.0:12.0)) {
			g_esActive=0; goodFor=0; for (PENGINE e=m->EngineList; e; e=e->List.NextItem()) e->Starting=false;
			bob_message_line("The engine did not start: open the throttle a little and press Ctrl+S again",6);
			if (bob_ek_trace()) fprintf(stderr,"[enginekeys] no start, rpm=%d\n",int(m->EngineList->Speed*954.93));
		}
	}

	const bool running=bob_engines_running(m);
	const bool braking=Key_Tests.KeyHeld3d(LEFTWHEELBRAKE)||Key_Tests.KeyHeld3d(RIGHTWHEELBRAKE);
	if (Key_Tests.KeyPress3d(BOB_KEY_STARTHELP)) { g_helpShow=!g_helpShow; g_helpDismissed=!g_helpShow; g_helpAuto=1; }
	if (!g_helpAuto && em && !running && !getenv("BOB_NO_START_HELP")) { g_helpAuto=1; g_helpShow=1; }
	static FP runFor=0;
	runFor = (running && !braking) ? runFor+dt : 0;
	if (g_helpShow && runFor>3.0 && g_helpAuto==1 && !g_helpDismissed) { g_helpShow=0; g_helpAuto=2; }
	if (g_helpShow) bob_help_build(ac);

	if (em && !running && !g_esActive && !g_helpShow) {
		g_hintT-=dt;
		if (g_hintT<=0 && OverLay.messageTimer<=0) { g_hintT=20; bob_message_line("Engine stopped: Ctrl+S starts it, Alt+M simple engine management, Ctrl+H help",6); }
	} else g_hintT=0;
}
#endif

	enum	{
		 	MAXKEY_COUNT 	=	1,
		 	MINSENSITIVITY	=	1,
		 	MAXSENSITIVITY	=	4,
		 	RUDDER_STEP 		=	5 * RUDDERFACTOR,
		 	NEGATIVE		=	0,
		 	ABRPM	=	2000,
		 	MINRPM	=	1000,
			};

SLong	const BIGTHRUSTSTEP =10;
SLong	const SMALLTHRUSTSTEP =1;

void	ManualPilot::GetKeyCommon(AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;

#ifdef PRINT_STICK_RUDDER
SWord temp;
temp = 39 + ControlledAC->fly.aileron / 1000;
PrintString(temp, 0, "      ");
temp = 39 + ControlledAC->fly.rudder / 1000;
PrintString(temp, 23, "      ");
temp = 12 + ControlledAC->fly.elevator / 2700;
PrintString(66, temp, "      ");

temp = 39 + pModel->Aileron / 1000;
PrintString(temp, 1, "      ");
temp = 39 + pModel->Rudder / 1000;
PrintString(temp, 24, "      ");
temp = 12 + pModel->Elevator / 2700;
PrintString(73, temp, "      ");
#endif

	GetStickKeys (ControlledAC2);

#ifdef PRINT_INPUT_DATA
PrintVar(40, 15, "Raw Elev %.0f  ", (FP)ControlledAC->fly.elevator);
PrintVar(40, 16, "Raw Ailn %.0f  ", (FP)ControlledAC->fly.aileron);
PrintVar(40, 17, "Raw Rudd %.0f  ", (FP)ControlledAC->fly.rudder);
#endif

#if BOB_LINUX
	static int smoother = -1;
	if (smoother < 0) { extern int rowan_bdg_int(const char*, int); smoother = rowan_bdg_int("BOB_SMOOTHER_DEADZONE", 0); }
	if (smoother)
	{
		ApplyDeadZone3(ControlledAC, ControlledAC->fly.elevator, pModel->Elevator, _Analogue.tune[AU_ELEVATOR].deadzones);
		ApplyDeadZone3(ControlledAC, ControlledAC->fly.aileron,  pModel->Aileron,  _Analogue.tune[AU_AILERON].deadzones);
		ApplyDeadZone3(ControlledAC, ControlledAC->fly.rudder,   pModel->Rudder,   _Analogue.tune[AU_RUDDER].deadzones);
		if (getenv("BOB_TRACE_DEADZONE")) { static time_t last = 0; if (time(0) - last >= 1) { last = time(0);
			fprintf(stderr, "[deadzone] smoother: stick ail %d -> %d, elev %d -> %d (dead zones %d/%d)\n",
			        (int)ControlledAC->fly.aileron, (int)pModel->Aileron, (int)ControlledAC->fly.elevator, (int)pModel->Elevator,
			        (int)_Analogue.tune[AU_AILERON].deadzones, (int)_Analogue.tune[AU_ELEVATOR].deadzones); } }
	}
	else
	{
#endif
	if(_Analogue.tune[AU_ELEVATOR].mode == AM_REALISTIC)	
		ApplyDeadZone (ControlledAC, ControlledAC->fly.elevator, pModel->Elevator, _Analogue.tune[AU_ELEVATOR].deadzones);
	else
		ApplyDeadZone2(ControlledAC, ControlledAC->fly.elevator, pModel->Elevator, _Analogue.tune[AU_ELEVATOR].deadzones);

	if(_Analogue.tune[AU_AILERON].mode == AM_REALISTIC)	
		ApplyDeadZone (ControlledAC, ControlledAC->fly.aileron,  pModel->Aileron,  _Analogue.tune[AU_AILERON].deadzones);
	else
		ApplyDeadZone2(ControlledAC, ControlledAC->fly.aileron,  pModel->Aileron,  _Analogue.tune[AU_AILERON].deadzones);

	if(_Analogue.tune[AU_RUDDER].mode == AM_REALISTIC)	
		ApplyDeadZone (ControlledAC, ControlledAC->fly.rudder,   pModel->Rudder,   _Analogue.tune[AU_RUDDER].deadzones);
	else
		ApplyDeadZone2(ControlledAC, ControlledAC->fly.rudder,   pModel->Rudder,   _Analogue.tune[AU_RUDDER].deadzones);
#if BOB_LINUX
	}
#endif

	FP temp = 1.0 - pModel->Speed / pModel->ControlLossV1;
	if(temp < 0.0)	temp = 0.0;
	ControlledAC->fly.rudder = temp * ControlledAC->fly.rudder;
	pModel->Rudder = temp * pModel->Rudder;
#if BOB_LINUX
	{
		static int on = -1;
		if (on < 0) { extern int rowan_bdg_int(const char*, int); on = rowan_bdg_int("REDUCE_SURFACE_DEFLECTION", 0); }
		if (getenv("BOB_TRACE_DEFLECTION") || (on && pModel->Speed > 30.0))
		{
			FP f = (pModel->Speed - 30.0) / (300.0 - 30.0);
			f = (f > 0.9) ? 0.1 : 1.0 - f;
			if (!on || pModel->Speed <= 30.0) f = 1.0;
			if (getenv("BOB_TRACE_DEFLECTION")) { static time_t last = 0; if (time(0) - last >= 1) { last = time(0);
				fprintf(stderr, "[deflection] speed %.0f m/s: aileron/elevator x %.2f (model aileron %d -> %d) roll %.0f deg\n",
				        (double)pModel->Speed, (double)f, (int)pModel->Aileron, (int)(f * pModel->Aileron),
				        (double)(SWord)ControlledAC->roll * 180.0 / 32768.0); } }
			pModel->Aileron = f * pModel->Aileron;
			pModel->Elevator = f * pModel->Elevator;
		}
	}
#endif

#if BOB_LINUX
	{
		int type = 5;
		if (ControlledAC->classtype) switch (ControlledAC->classtype->visible) {
			case SPIT: type = 0; break; case HURR: type = 1; break; case ME109: type = 2; break; case ME110: type = 3; break; case JU87: type = 4; break;
			default: break; }
		double rpm = 0; int eng = 0;
		if (pModel->EngineList) {
			PENGINE e = pModel->EngineList;
			const double r = e->Speed * 954.93;
			rpm = e->Rpm100 > 1 ? r / e->Rpm100 : 0;
			eng = e->Starting || r > 0.5 * e->Rpm0;
		}
		int dmg = 0;
		if (AircraftAnimData* ad = (AircraftAnimData*)ControlledAC->Anim) {
			dmg = ad->LEFTWINGOUT + ad->LEFTWINGIN + ad->RIGHTWINGIN + ad->RIGHTWINGOUT + ad->TAIL + ad->CANOPY + ad->OTHER + ad->FINLEFT;
		}
		const double tx = pModel->MaxAileronTrim ? (double)pModel->AileronTrim / pModel->MaxAileronTrim : 0.0;
		const double ty = pModel->MaxElevatorTrim ? (double)pModel->ElevatorTrim / pModel->MaxElevatorTrim : 0.0;
		bob_ffb_flight((double)pModel->Speed, tx, ty, type, pModel->GearTouched ? 1 : 0, eng, rpm, dmg);
	}
#endif
	SecondaryControls (ControlledAC2);
	
	if(Save_Data.flightdifficulty[FD_SPINS])
	{
		if(pModel->BombingPhase == 1)
			pModel->ElevatorTrim = 8192;

		if(pModel->BombingPhase == 2)
		{
			pModel->ElevatorTrim = 0;

			if(pModel->Elevator < -30000)
				pModel->Elevator = pModel->Elevator + 30000;
			else
				pModel->Elevator = 0;
		}

		pModel->Elevator += pModel->ElevatorTrim;
		pModel->Aileron  += pModel->AileronTrim;
		pModel->Rudder   += pModel->RudderTrim;

		if(Save_Data.flightdifficulty [FD_SLIPSTREAMEFFECTS])
			pModel->Rudder += pModel->SlipstreamRudder;
	}

	MODLIMIT(pModel->Elevator, 32767);
	MODLIMIT(pModel->Aileron,  32767);
	MODLIMIT(pModel->Rudder,   32767);

#ifdef PRINT_INPUT_DATA
PrintVar(60, 15, "Mod Elev %.0f  ", (FP)pModel->Elevator);
PrintVar(60, 16, "Mod Ailn %.0f  ", (FP)pModel->Aileron);
PrintVar(60, 17, "Mod Rudd %.0f  ", (FP)pModel->Rudder);
#endif

#ifdef PRINT_STICK_RUDDER
temp = 39 + ControlledAC->fly.aileron / 1000;
PrintVar(temp, 0, "%.0f", FP(ControlledAC->fly.aileron));
temp = 39 + ControlledAC->fly.rudder / 1000;
PrintVar(temp, 23, "%.0f", FP(ControlledAC->fly.rudder));
temp = 12 + ControlledAC->fly.elevator / 2700;
PrintVar(66, temp, "%.0f", FP(ControlledAC->fly.elevator));

temp = 39 + pModel->Aileron / 1000;
PrintVar(temp, 1, "%.0f", FP(pModel->Aileron));
temp = 39 + pModel->Rudder / 1000;
PrintVar(temp, 24, "%.0f", FP(pModel->Rudder));
temp = 12 + pModel->Elevator / 2700;
PrintVar(73, temp, "%.0f", FP(pModel->Elevator));
#endif

	bool ThrottleSettingChanged = FALSE;
	bool PropSettingChanged = FALSE;

	PENGINE pEngine0 = pModel->EngineList;
	PENGINE pEngine1 = pModel->EngineList->List.NextItem();

	if(pEngine0)
	{
		if(Key_Tests.KeyPress3d(FK_THROTTLE0))
		{
			SLong	tmpacthrust = pEngine0->ThrottleSetting;
			SLong	delta = _Interactive.GetDelta(INST_THROTTLE, tmpacthrust);

			tmpacthrust += (delta*100)>>7;
			MODMAXMIN(tmpacthrust,0,100);

			pEngine0->ThrottleSetting		= tmpacthrust;
			pModel->ModelThrottle			= tmpacthrust;
			ControlledAC->fly.thrustpercent = tmpacthrust;
		}
		if(Key_Tests.KeyPress3d(FK_PROPPITCH0))
		{
			SLong	tmpacprop = 100.0 * pEngine0->PropSetting;
			SLong	delta = _Interactive.GetDelta(INST_PROPPITCH, tmpacprop);

			tmpacprop += (delta*100)>>7;
			MODMAXMIN(tmpacprop,0,100);

			pEngine0->PropSetting			= 0.01 * tmpacprop;
			pModel->ModelPropSetting		= tmpacprop;
			ControlledAC->fly.propsetting	= tmpacprop;
		}
	}

	if(pEngine1)
	{
		if(Key_Tests.KeyPress3d(FK_THROTTLE1))
		{
			SLong	tmpacthrust = pEngine1->ThrottleSetting;
			SLong	delta = _Interactive.GetDelta(INST_THROTTLE1, tmpacthrust);

			tmpacthrust += (delta*100)>>7;
			MODMAXMIN(tmpacthrust,0,100);

			pEngine1->ThrottleSetting		= tmpacthrust;
			pModel->ModelThrottle			= tmpacthrust;
			ControlledAC->fly.thrustpercent = tmpacthrust;
		}
		if(Key_Tests.KeyPress3d(FK_PROPPITCH1))
		{
			SLong	tmpacprop = 100.0 * pEngine1->PropSetting;
			SLong	delta = _Interactive.GetDelta(INST_PROPPITCH1, tmpacprop);

			tmpacprop += (delta*100)>>7;
			MODMAXMIN(tmpacprop,0,100);

			pEngine1->PropSetting			= 0.01 * tmpacprop;
			pModel->ModelPropSetting		= tmpacprop;
			ControlledAC->fly.propsetting	= tmpacprop;
		}
	}

	SWord DeltaThrustpercent = ControlledAC->fly.thrustpercent - pModel->ModelThrottle;
	if((DeltaThrustpercent > 1) || (DeltaThrustpercent < -1)) 
	{
		ThrottleSettingChanged = TRUE;
		pModel->ModelThrottle = ControlledAC->fly.thrustpercent;
	}

	FP DeltaPropSetting = ControlledAC->fly.propsetting - pModel->ModelPropSetting;
	if((DeltaPropSetting >= 1) || (DeltaPropSetting < -1)) 
	{
		PropSettingChanged = TRUE;
		pModel->ModelPropSetting = ControlledAC->fly.propsetting;
	}


	if((Save_Data.flightdifficulty[FD_SPINS]) &&(!pModel->BoostCutout))
	{
		const int MAXSAFETHROTTLE = 90;
		if(ControlledAC->fly.thrustpercent > MAXSAFETHROTTLE)	ControlledAC->fly.thrustpercent = MAXSAFETHROTTLE;
		if(pModel->ModelThrottle > MAXSAFETHROTTLE)				pModel->ModelThrottle = MAXSAFETHROTTLE;
		for(PENGINE pEngine = pModel->EngineList; pEngine; pEngine = pEngine->List.NextItem() )
			if(pEngine->ThrottleSetting > MAXSAFETHROTTLE)		pEngine->ThrottleSetting = MAXSAFETHROTTLE;
	}


	for(PENGINE pEngine = pModel->EngineList; pEngine; pEngine = pEngine->List.NextItem() )
		if(		((pModel->EngineSelected == ES_PORT) && (pEngine->pThrustPoint->Pos.x > 0))
			||	((pModel->EngineSelected == ES_STBD) && (pEngine->pThrustPoint->Pos.x < 0)) )
		{
			if(pEngine->ThrottleSetting < 0)
				pEngine->ThrottleSetting += 101;
			if(pEngine->PropSetting < 0)
				pEngine->PropSetting += 101;
		}
		else
		{
			if(pEngine->ThrottleSetting < 0)
				pEngine->ThrottleSetting += 101;
			else
				if(ThrottleSettingChanged)	
					pEngine->ThrottleSetting = pModel->ModelThrottle;

			if(pEngine->PropSetting < 0)
				pEngine->PropSetting += 101;
			else
				if(PropSettingChanged)
					pEngine->PropSetting = FP(pModel->ModelPropSetting) * 0.01;
		}
	
	if(Save_Data.flightdifficulty[FD_ENGINEMANAGMENT])
		GetComplexEngineKeys(ControlledAC);
#if BOB_LINUX
	bob_engine_keys(ControlledAC);
#endif
#ifdef PRINT_STICK_RUDDER
PrintVar(65, 5, "%.0f ", FP(ControlledAC->fly.thrustpercent));
PrintVar(60, 7, "%.0f ", FP(ControlledAC->fly.pModel->EngineList->ThrottleSetting));
if(ControlledAC->fly.pModel->EngineList->List.pNextItem)
	PrintVar(70, 7, "%.0f ", FP(ControlledAC->fly.pModel->EngineList->List.NextItem()->ThrottleSetting));
#endif
}

void ManualPilot::GetComplexEngineKeys(AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;

	if(Key_Tests.KeyPress3d(FK_BOOSTCUTOUT))
	{
		if(pModel->BoostCutout)
			pModel->BoostCutout = false;
		else
			pModel->BoostCutout = true;
	}

	switch(pModel->FuelCockType)
	{
		case FC_2LEVERS:
		{
			SWord val = ControlledAC->fly.FuelCockPos;
			if(Key_Tests.KeyPress3d(FK_FUELCOCK1))
			{
				ControlledAC->fly.FuelCockPos = (val & 0x02) + (0x01 - (val & 0x01));
				for(SWord i = 0; i < 4; i++)
					ControlledAC->fly.use_this_tank[i] = pModel->FuelCockTanks[ControlledAC->fly.FuelCockPos][i];
			}

			if(Key_Tests.KeyPress3d(FK_FUELCOCK2))
			{
				ControlledAC->fly.FuelCockPos = (val & 0x01) + (0x02 - (val & 0x02));
				for(SWord i = 0; i < 4; i++)
					ControlledAC->fly.use_this_tank[i] = pModel->FuelCockTanks[ControlledAC->fly.FuelCockPos][i];
			}

			break;
		}
		case FC_4POSITION:
		{
			if(Key_Tests.KeyPress3d(FK_FUELCOCK1))
			{
				ControlledAC->fly.FuelCockPos++;
				if(ControlledAC->fly.FuelCockPos > 3)
					ControlledAC->fly.FuelCockPos--;
				else
				{
					bool reset = true;
					for(SWord i = 0; i < 4; i++)
						if(pModel->FuelCockTanks[ControlledAC->fly.FuelCockPos][i] == true)
							reset = false;
					if(reset)
						ControlledAC->fly.FuelCockPos--;
				}
				for(SWord i = 0; i < 4; i++)
					ControlledAC->fly.use_this_tank[i] = pModel->FuelCockTanks[ControlledAC->fly.FuelCockPos][i];
			}

			if(Key_Tests.KeyPress3d(FK_FUELCOCK2))
			{
				if(ControlledAC->fly.FuelCockPos > 0)
					ControlledAC->fly.FuelCockPos--;

				for(SWord i = 0; i < 4; i++)
					ControlledAC->fly.use_this_tank[i] = pModel->FuelCockTanks[ControlledAC->fly.FuelCockPos][i];
			}
			break;
		}
		break;
	}

	PENGINE pEngine0 = pModel->EngineList;
	PENGINE pEngine1 = NULL;

	if(pEngine0)
		pEngine1 = pEngine0->List.NextItem();

	if(pEngine0)
	{
		switch(pEngine0->MagType)
		{
			case MT_2SWITCHES:
			{
				if(Key_Tests.KeyPress3d(FK_MAG01))
					pEngine0->Magnetos = (pEngine0->Magnetos & 0x02) + (0x01 - (pEngine0->Magnetos & 0x01));
				if(Key_Tests.KeyPress3d(FK_MAG02))
					pEngine0->Magnetos = (pEngine0->Magnetos & 0x01) + (0x02 - (pEngine0->Magnetos & 0x02));
				break;
			}
			case MT_4POSITION:
			{
				if(Key_Tests.KeyPress3d(FK_MAGS1))
				{
					SLong tmp = pEngine0->PropSetting;
					SLong delta = _Interactive.GetDelta(INST_MAGSLIDE1, tmp);
					tmp += (delta*4)>>7;
					MODMAXMIN(tmp, 0, 3);
					pEngine0->Magnetos = tmp;
				}
				break;
			}
			break;
		}

		if((Key_Tests.KeyHeld3d(FK_PRIMER0)) && (pModel->Inst.C_PrimerPump0 & 0x01))
		{
			pModel->Inst.C_PrimerPump0 -= 5 * MODEL_DT;
			if(pModel->Inst.C_PrimerPump0 < 0)
				pModel->Inst.C_PrimerPump0 = 0;
		}
		else  if((Key_Tests.KeyHeld3d(FK_PRIMER0)) || (pModel->Inst.C_PrimerPump0 < 255))
		{
			pModel->Inst.C_PrimerPump0 += 2.5 * MODEL_DT;
			if(pModel->Inst.C_PrimerPump0 > 255)
				pModel->Inst.C_PrimerPump0 = 255;

			if((pEngine0->FuelInPipes > 0.5) && (pEngine0->Priming < 1))
				pEngine0->Priming += 0.0032 * MODEL_DT;
		}


#if BOB_LINUX
		if (getenv("BOB_TRACE_ENGINE")) {
			static int n = 0;
			if ((n++ % 120) == 0 && ControlledAC)
				fprintf(stderr, "[engine] rpm=%d maxrpm=%d starting=%d held=%d\n",
				        (int)ControlledAC->fly.rpm, (int)ControlledAC->classtype->maxrpm,
				        pEngine0 ? (int)pEngine0->Starting : -1,
				        Key_Tests.KeyHeld3d(FK_ENGINESTARTER0) ? 1 : 0), fflush(stderr);
		}
#endif
		if(Key_Tests.KeyHeld3d(FK_ENGINESTARTER0))
		{
			if (!pEngine0->Starting)
				_Miles.PlayRestart(ControlledAC->classtype->enginestartsnd,ItemPtr(NULL));

			pEngine0->Starting = true;
		}
		else
		{
			pEngine0->Starting = false;
		}
	}

	if(pEngine1)
	{
		switch(pEngine1->MagType)
		{
			case MT_2SWITCHES:
			{
				if(Key_Tests.KeyPress3d(FK_MAG01))
					pEngine1->Magnetos = (pEngine1->Magnetos & 0x02) + (0x01 - (pEngine1->Magnetos & 0x01));
				if(Key_Tests.KeyPress3d(FK_MAG02))
					pEngine1->Magnetos = (pEngine1->Magnetos & 0x01) + (0x02 - (pEngine1->Magnetos & 0x02));
				break;
			}
			case MT_4POSITION:
			{
				if(Key_Tests.KeyPress3d(FK_MAGS2))
				{
					SLong tmp = pEngine1->PropSetting;
					SLong delta = _Interactive.GetDelta(INST_MAGSLIDE2, tmp);
					tmp += (delta*4)>>7;
					MODMAXMIN(tmp, 0, 3);
					pEngine1->Magnetos = tmp;
				}
				break;
			}
		}

		if((Key_Tests.KeyHeld3d(FK_PRIMER1)) && (pModel->Inst.C_PrimerPump1 & 0x01))
		{
			pModel->Inst.C_PrimerPump1 -= 5 * MODEL_DT;
			if(pModel->Inst.C_PrimerPump1 < 0)
				pModel->Inst.C_PrimerPump1 = 0;
		}
		else  if((Key_Tests.KeyHeld3d(FK_PRIMER1)) || (pModel->Inst.C_PrimerPump1 < 255))
		{
			pModel->Inst.C_PrimerPump1 += 2.5 * MODEL_DT;
			if(pModel->Inst.C_PrimerPump1 > 255)
				pModel->Inst.C_PrimerPump1 = 255;

			if((pEngine1->FuelInPipes > 0.5) && (pEngine1->Priming < 1))
				pEngine1->Priming += 0.0032 * MODEL_DT;
		}

		if(Key_Tests.KeyHeld3d(FK_ENGINESTARTER1))
			pEngine1->Starting = true;
		else
			pEngine1->Starting = false;
	}
}

void ManualPilot::ApplyDeadZone(AirStrucPtr const ControlledAC, SWord SrcVal, int& DstVal, SWord DeadZone)
{
	FP val  = SrcVal;
	FP sign = 1;
	if(SrcVal < 0) 
	{	val *= -1;	sign *= -1;	}

	FP smooth = val / DeadZone - 0.5;
	if((smooth > 0) && (smooth < 1))
	{
		smooth = smooth * smooth;
		val = 1.5 * DeadZone;
	}
	else
		smooth = 1.0;

	val = sign * (val - DeadZone) / (32768.0 - 2.0 * DeadZone) * 32767.0 * smooth;
	MODLIMIT(val, 32767);
	
	const int fDamping = 1;
	val = (DstVal * (fDamping - 1) + val) / fDamping;
	DstVal = SWord(val);
}

void ManualPilot::ApplyDeadZone2(AirStrucPtr const ControlledAC, SWord SrcVal, int& DstVal, SWord DeadZone)
{
	Float val  = SrcVal;
	Float sign = 1;
	if(SrcVal < 0)
	{	val *= -1;	sign *= -1;	}

	val = (val - DeadZone) / (32768.0 - 2.0 * DeadZone);
	MODMAXMIN(val, 0, 1);
	val = val * val * 32767.0 * sign;

	const int fDamping = 1;
	val = (DstVal * (fDamping - 1) + val) / fDamping;
	DstVal = SWord(val);
}

void ManualPilot::ApplyDeadZone3(AirStrucPtr const ControlledAC, SWord SrcVal, int& DstVal, SWord DeadZone)
{
	UWord StartCurve1 = DeadZone;
	UWord StartLinear = 5 * DeadZone;
	UWord LinearBase  = 3 * DeadZone;
	UWord StartCurve2 = 21845;
	UWord EndCurve2	  = 32767 - DeadZone; 

	int SrcSign, SrcAbs;
	if(SrcVal >= 0)	{SrcAbs =  SrcVal;	SrcSign =  1;}
	else			{SrcAbs = -SrcVal;	SrcSign = -1;}

	if(SrcAbs <= (int)StartCurve1)
	{
		DstVal = 0;
		return;
	}

	if(SrcAbs >= EndCurve2)
	{	
		DstVal = 32767 * SrcSign;
		return;
	}

	if(SrcAbs > StartLinear)
	{
		DstVal = (32767 / 2 * (SrcAbs - LinearBase)) / (EndCurve2 - LinearBase);
		if(SrcAbs <= StartCurve2)
		{
			DstVal *= SrcSign;
			return;
		}
		else
		{
			FP temp = ((FP)SrcAbs - (FP)StartCurve2) / ((FP)EndCurve2 - (FP)StartCurve2);
			temp = temp * temp;
			temp = (FP)DstVal * (1 - temp) + 32767.0 * temp;
			DstVal = temp * SrcSign;
			return;
		}
	}

	FP temp = ((FP)SrcAbs - (FP)StartCurve1) / ((FP)StartLinear - (FP)StartCurve1);
	DstVal = (32767 / 2 * (StartLinear - LinearBase)) / (EndCurve2 - LinearBase);
	DstVal = temp * temp * (FP)DstVal * (FP)SrcSign;
}

void	ManualPilot::GetRPMABKeys(AirStrucPtr const ControlledAC)

{

 	{
		if (Key_Tests.KeyPress3d (RPM_BIG_UP))
 			ControlledAC->fly.thrustpercent += BIGTHRUSTSTEP;

		if (Key_Tests.KeyPress3d (RPM_BIG_DOWN))
 			ControlledAC->fly.thrustpercent -= BIGTHRUSTSTEP;
 
 		if((Key_Tests.KeyPress3d(RPM_UP)) || ((Key_Tests.KeyHeld3d(RPM_UP)) && (!(ControlledAC->fly.pModel->FrameCount & 0x07))))
			ControlledAC->fly.thrustpercent += SMALLTHRUSTSTEP;

		if((Key_Tests.KeyPress3d(RPM_DOWN)) || ((Key_Tests.KeyHeld3d(RPM_DOWN)) && (!(ControlledAC->fly.pModel->FrameCount & 0x07))))
 			ControlledAC->fly.thrustpercent -= SMALLTHRUSTSTEP;

		MODMAXMIN(ControlledAC->fly.thrustpercent, 0, 100);

		if (!OverLay.pCurScr)
		{
			if (Key_Tests.KeyPress3d (RPM_ZERO))
 				ControlledAC->fly.thrustpercent = 0;

			if (Key_Tests.KeyPress3d (RPM_10))
 				ControlledAC->fly.thrustpercent = 10;

			if (Key_Tests.KeyPress3d (RPM_20))
	 			ControlledAC->fly.thrustpercent = 20;

			if (Key_Tests.KeyPress3d (RPM_30))
 				ControlledAC->fly.thrustpercent = 30;

			if (Key_Tests.KeyPress3d (RPM_40))
	 			ControlledAC->fly.thrustpercent = 40;

			if (Key_Tests.KeyPress3d (RPM_50))
 				ControlledAC->fly.thrustpercent = 50;
 
			if (Key_Tests.KeyPress3d (RPM_60))
 				ControlledAC->fly.thrustpercent = 60;
 
			if (Key_Tests.KeyPress3d (RPM_70))
 				ControlledAC->fly.thrustpercent = 70;
 
			if (Key_Tests.KeyPress3d (RPM_80))
 				ControlledAC->fly.thrustpercent = 80;

			if (Key_Tests.KeyPress3d (RPM_90))
 				ControlledAC->fly.thrustpercent = 90;
 
			if (Key_Tests.KeyPress3d (RPM_00))
			{
				ControlledAC->fly.thrustpercent = 100;
				ControlledAC->fly.pModel->BoostCutout = true;
			}
		}
 	}
}

void	ManualPilot::SensitivityMsg(AirStrucPtr const ControlledAC)
{
}
void	ManualPilot::GetStickKeys (AirStrucPtr const ControlledAC)

{
	{
		if (Key_Tests.KeyPress3d (CHEATLIFTKEY))
		{
#ifdef NDEBUG
 			if (!_DPlay.Implemented)
#endif
			{
				if (ControlledAC->World.Y < FT_30000)
					if (ControlledAC->fly.pModel->Controlled)
					{


						_DPlay.CheckSeen();
						_DPlay.AddDeltas(ControlledAC,FALSE,0);
						ControlledAC->fly.pModel->ResetDeltaPos (ControlledAC,0,FT_1000,0);
						_DPlay.AddDeltas(ControlledAC,TRUE,0);
						_DPlay.BackupSeen();

					}
			}
		}
	}

	PMODEL pMod = ControlledAC->fly.pModel;


	if (Key_Tests.KeyPress3d (SENS_UP))
	{
		if (Save_Data.keysensitivity < MAXSENSITIVITY)
		{
			_Miles.PlaySample (FIL_SFX_GUN_RELOADING4);
			Save_Data.keysensitivity++;
			SensitivityMsg(ControlledAC);

		}else
		{
			_Miles.PlaySample (FIL_SFX_GUN_CLICK1);

		}
		OverLay.TriggerMessage(COverlay::SENSMESS,Save_Data.keysensitivity);
	}
	if (Key_Tests.KeyPress3d (SENS_DOWN))
	{
		if (Save_Data.keysensitivity > MINSENSITIVITY)
		{
			_Miles.PlaySample (FIL_SFX_GUN_RELOADING4);
			Save_Data.keysensitivity--;
			SensitivityMsg(ControlledAC);
		}else
		{
			_Miles.PlaySample (FIL_SFX_GUN_CLICK1);

		}
		OverLay.TriggerMessage(COverlay::SENSMESS,Save_Data.keysensitivity);
	}

		FP fDelta = 32767 * Save_Data.keysensitivity / MAXSENSITIVITY * MODEL_DT / 100;
		SWord Delta1 = (int)fDelta;
		SWord Delta2 = (int)(2 * fDelta);
		UWord LimitVal = 32767 * Save_Data.keysensitivity / MAXSENSITIVITY;
		Bool KeyPressed = FALSE;

		if (Key_Tests.KeyHeld3d (ELEVATOR_BACK))
		{
			cntstick_b = 1;
			if(ControlledAC->fly.elevator > 0)
				ControlledAC->fly.elevator = 0;
			if(ControlledAC->fly.elevator > -32767 + Delta1)
				ControlledAC->fly.elevator -= Delta1;
			KeyPressed = TRUE;
		}
		else
		{
			if (Key_Tests.KeyHeld3d (ELEVATOR_FORWARD))
			{
				cntstick_f = 1;
				if(ControlledAC->fly.elevator < 0)
					ControlledAC->fly.elevator = 0;
				if(ControlledAC->fly.elevator < 32767 - Delta1)
					ControlledAC->fly.elevator += Delta1;
				KeyPressed = TRUE;
			}
			elseif( (cntstick_b != 0) || (cntstick_f != 0) )
			{
				if( (ControlledAC->fly.elevator >= -Delta1) && (ControlledAC->fly.elevator <= Delta1) )
				{
					ControlledAC->fly.elevator = 0;
					cntstick_f = 0;
					cntstick_b = 0;
				}
				elseif (ControlledAC->fly.elevator < -Delta1) 
					ControlledAC->fly.elevator += Delta1;

				elseif(ControlledAC->fly.elevator > Delta1)
					ControlledAC->fly.elevator -= Delta1; 
			}
		}
		if(KeyPressed)
			MODLIMIT(ControlledAC->fly.elevator, LimitVal);

		KeyPressed = FALSE;

		if (Key_Tests.KeyHeld3d (AILERON_LEFT))
		{
			cntstick_l = 1;
			if(ControlledAC->fly.aileron > 0)
				ControlledAC->fly.aileron = 0;
			if(ControlledAC->fly.aileron > -32767 + Delta2)
				ControlledAC->fly.aileron -= Delta2;
			KeyPressed = TRUE;
		}
		else
		{
			if (Key_Tests.KeyHeld3d (AILERON_RIGHT))
			{
				cntstick_r = 1;
				if(ControlledAC->fly.aileron < 0)
					ControlledAC->fly.aileron = 0;
				if(ControlledAC->fly.aileron < 32767 - Delta2)
					ControlledAC->fly.aileron += Delta2;
				KeyPressed = TRUE;
			}
			elseif( (cntstick_l != 0) || (cntstick_r != 0) )
			{
				if( (ControlledAC->fly.aileron >= -Delta2) && (ControlledAC->fly.aileron <= Delta2) )
				{
					ControlledAC->fly.aileron = 0;
					cntstick_l = 0;
					cntstick_r = 0;
				}
				elseif (ControlledAC->fly.aileron < -Delta2) 
					ControlledAC->fly.aileron += Delta2;

				elseif(ControlledAC->fly.aileron > Delta2)
					ControlledAC->fly.aileron -= Delta2; 
			}
		}
		if(KeyPressed)
			MODLIMIT(ControlledAC->fly.aileron, LimitVal);

		KeyPressed = FALSE;

		if (Key_Tests.KeyHeld3d (RUDDER_LEFT))
		{
			cntrudder_l = 1;
			if(ControlledAC->fly.rudder > 0)
				ControlledAC->fly.rudder = 0;
			if(ControlledAC->fly.rudder > -32767 + Delta2)
				ControlledAC->fly.rudder -= Delta2;
			KeyPressed = TRUE;
		}
		else
		{
			if (Key_Tests.KeyHeld3d (RUDDER_RIGHT))
			{
				cntrudder_r = 1;
				if(ControlledAC->fly.rudder < 0)
					ControlledAC->fly.rudder = 0;
				if(ControlledAC->fly.rudder < 32767 - Delta2)
					ControlledAC->fly.rudder += Delta2;
				KeyPressed = TRUE;
			}
			elseif( (cntrudder_l != 0) || (cntrudder_r != 0) )
			{
				if( (ControlledAC->fly.rudder >= -Delta2) && (ControlledAC->fly.rudder <= Delta2) )
				{
					ControlledAC->fly.rudder = 0;
					cntrudder_l = 0;
					cntrudder_r = 0;
				}
				elseif (ControlledAC->fly.rudder < -Delta2) 
					ControlledAC->fly.rudder += Delta2;

				elseif(ControlledAC->fly.rudder > Delta2)
					ControlledAC->fly.rudder -= Delta2; 
			}
		}
#if BOB_LINUX
		if(KeyPressed)
		{
			extern int rowan_bdg_int(const char*, int);
			static int fixkr = -1;
			if (fixkr < 0) fixkr = rowan_bdg_int("FIX_KEYBOARD_RUDDER", 0);
			MODLIMIT(ControlledAC->fly.rudder, fixkr ? (UWord)32767 : LimitVal);
			if (getenv("BOB_TRACE_KEYRUDDER")) {
				static int n = 0;
				if ((n++ % 20) == 0)
					fprintf(stderr, "[keyrudder] rudder=%d limit=%d (FIX_KEYBOARD_RUDDER=%d)\n", (int)ControlledAC->fly.rudder,
					        fixkr ? 32767 : (int)LimitVal, fixkr);
			}
		}
#else
		if(KeyPressed)
			MODLIMIT(ControlledAC->fly.rudder, LimitVal);
#endif

		keyboardcontrol = TRUE;
		_Analogue.PollPosition();
		SWord	ail  =_Analogue.ReadPosition(AU_AILERON);
		SWord	elev =_Analogue.ReadPosition(AU_ELEVATOR);
		SWord	rudd =_Analogue.ReadPosition(AU_RUDDER);
		SWord	thro =_Analogue.ReadPosition(AU_THROTTLE);
		SWord	thro2=_Analogue.ReadPosition(AU_THROTTLE2);
		SWord	prop =_Analogue.ReadPosition(AU_PROPPITCH);
		SWord	prop2=_Analogue.ReadPosition(AU_PROPPITCH2);
		UWord	xy3_pos;
		SWord	xy3_sign;
		SLong	aileron,elevator,rudder;

		flight_ctl* Fly = &ControlledAC->fly;
		SLong delta, fsmooth;

		const int dEle  = 4000;		const int sEle1	= 4;		const int sEle2	= 1;
		const int dAil  = 1;		const int sAil1 = 1;		const int sAil2	= 1;
		const int dRud  = 1;		const int sRud1	= 1;		const int sRud2	= 1;
	

		if ((ail!=-0x8000) && (cntstick_r == 0)&& (cntstick_l == 0))
		{
			keyboardcontrol = FALSE;
			aileron = MAXAILERON * ail/ 32768;
			delta = aileron - Fly->aileron;
			if((delta > -dAil) && (delta < dAil))	fsmooth = sAil1;
			else								 	fsmooth = sAil2;
			Fly->aileron = ((fsmooth - 1) * Fly->aileron + aileron) / fsmooth;
		}
		if ((elev!=-0x8000) && (cntstick_f == 0)&& (cntstick_b == 0))
		{
			keyboardcontrol = FALSE;
			elevator = - MAXELEVATOR * elev/ 32768;
			delta = elevator - Fly->elevator;
			if((delta > -dEle) && (delta < dEle))	fsmooth = sEle1;
			else								 	fsmooth = sEle2;
			Fly->elevator = ((fsmooth - 1) * Fly->elevator + elevator) / fsmooth;
		}
		if ((rudd!=-0x8000) && (cntrudder_l == 0) && (cntrudder_r == 0) )
		{
			rudder = MAXRUDDER * rudd/ 32768;
			ControlledAC->fly.rudder = (SWord) rudder;
			delta = rudder - Fly->rudder;
			if((delta > -dRud) && (delta < dRud))	fsmooth = sRud1;
			else								 	fsmooth = sRud2;
			Fly->rudder = ((fsmooth - 1) * Fly->rudder + rudder) / fsmooth;
		}

		if(thro != -0x8000)
		{
			Math_Lib.Pos (thro,xy3_pos,xy3_sign);
			SLong TempThrust = xy3_pos;

			int DeadZone = _Analogue.tune[AU_THROTTLE].deadzones;
			if(TempThrust < DeadZone) TempThrust = 0;
			else if(TempThrust >= 32768 - DeadZone) TempThrust = 100;
			else TempThrust = (100 * (TempThrust - DeadZone)) / (32768 - 2 * DeadZone);

			ControlledAC->fly.thrustpercent = TempThrust;

			if (thro2 != -0x8000)
			{
				Math_Lib.Pos(thro2,xy3_pos,xy3_sign);
				SLong TempThrust = xy3_pos;

				int DeadZone = _Analogue.tune[AU_THROTTLE2].deadzones;
				if(TempThrust < DeadZone) TempThrust = 0;
				else if(TempThrust >= 32768 - DeadZone) TempThrust = 100;
				else TempThrust = (100 * (TempThrust - DeadZone)) / (32768 - 2 * DeadZone);

				PMODEL pMod = ControlledAC->fly.pModel;
				if((pMod) && (pMod->EngineList) && (pMod->EngineList->List.pNextItem))
					pMod->EngineList->List.NextItem()->ThrottleSetting = TempThrust - 101;
			}

			if (Key_Tests.KeyPress3d (RPM_00))
				ControlledAC->fly.pModel->BoostCutout = true;
		}
		else
			GetRPMABKeys(ControlledAC);

		if(prop != -0x8000)
		{
			Math_Lib.Pos (prop,xy3_pos,xy3_sign);
			SLong TempProp = xy3_pos;

			int DeadZone = _Analogue.tune[AU_PROPPITCH].deadzones;
			if(TempProp < DeadZone) TempProp = 0;
			else if(TempProp >= 32768 - DeadZone) TempProp = 100;
			else TempProp = (100 * (TempProp - DeadZone)) / (32768 - 2 * DeadZone);

			ControlledAC->fly.propsetting = TempProp;

			if (prop2 != -0x8000)
			{
				Math_Lib.Pos(prop2,xy3_pos,xy3_sign);
				SLong TempProp = xy3_pos;

				int DeadZone = _Analogue.tune[AU_PROPPITCH2].deadzones;
				if(TempProp < DeadZone) TempProp = 0;
				else if(TempProp >= 32768 - DeadZone) TempProp = 100;
				else TempProp = (100 * (TempProp - DeadZone)) / (32768 - 2 * DeadZone);

				PMODEL pMod = ControlledAC->fly.pModel;
				if((pMod) && (pMod->EngineList) && (pMod->EngineList->List.pNextItem))
					pMod->EngineList->List.NextItem()->PropSetting = TempProp - 101;
			}
		}
		else
		{
#if BOB_LINUX
			const bool manual=Save_Data.flightdifficulty[FD_PROPPITCH]!=0;
			const bool maxp=Key_Tests.KeyPeek3d(MAXPROPPITCH), minp=Key_Tests.KeyPeek3d(MINPROPPITCH);
			const bool held=Key_Tests.KeyHeld3d(PROPPITCHDOWN)||Key_Tests.KeyHeld3d(PROPPITCHUP);
			{
				if (!manual && (maxp||minp||held) && (maxp||minp||OverLay.messageTimer<=0))
					bob_prop_auto_message();
				static int tr=-1; if (tr<0) tr=getenv("BOB_TRACE_PROP")?1:0;
				if (tr) {
					static int n=0; PMODEL pm=ControlledAC->fly.pModel;
					if (maxp||minp||(++n%50)==0)
						fprintf(stderr,"[prop] manual=%d spins=%d em=%d key=%s fly.propsetting=%d engine.PropSetting=%.3f rpm=%d throttle=%d pitch=%.1f msg='%s'\n",
							(int)manual,(int)(Save_Data.flightdifficulty[FD_SPINS]!=0),(int)(Save_Data.flightdifficulty[FD_ENGINEMANAGMENT]!=0),
							maxp?"MAXPROPPITCH":minp?"MINPROPPITCH":"-",(int)ControlledAC->fly.propsetting,
							(pm&&pm->EngineList)?(double)pm->EngineList->PropSetting:-1.0,
							(pm&&pm->EngineList)?int(pm->EngineList->Speed*954.93):-1,(pm&&pm->EngineList)?int(pm->EngineList->ThrottleSetting):-1,
							(pm&&pm->EngineList)?double(pm->EngineList->PropInc*57.3):-1.0,
							bob_overlay_message_text());
				}
			}
#endif
			if (Key_Tests.KeyPress3d (MAXPROPPITCH))
				ControlledAC->fly.propsetting = 0;

			if (Key_Tests.KeyPress3d (MINPROPPITCH))
				ControlledAC->fly.propsetting = 100;
			
			if((Key_Tests.KeyHeld3d(PROPPITCHDOWN)) && (!(ControlledAC->fly.pModel->FrameCount & 0x01)))
				ControlledAC->fly.propsetting++;
			
			if((Key_Tests.KeyHeld3d(PROPPITCHUP)) && (!(ControlledAC->fly.pModel->FrameCount & 0x01)))
				ControlledAC->fly.propsetting--;

			MODMAXMIN(ControlledAC->fly.propsetting, 0, 100);
#if BOB_LINUX
			if (manual && (maxp || minp || held))
			{
				PMODEL pm=ControlledAC->fly.pModel;
				PENGINE e=pm?pm->EngineList:NULL;
				static int lastFine=-1;
				if (e && e->PropType==PT_2PITCH)
				{
					const int fine=ControlledAC->fly.propsetting>50;
					if (maxp || minp || fine!=lastFine)
					{
						const bool stopped=e->Rpm100>0 && e->Speed*954.93<0.12*e->Rpm100;
						char t[128];
						snprintf(t,sizeof t,"Airscrew: %s%s",fine?"fine":"coarse",stopped?" (engine stopped: Ctrl+S starts it)":"");
						bob_message_line(t,3);
					}
					lastFine=fine;
				}
			}
#endif
		}

}

void ManualPilot::SecondaryControls (AirStrucPtr const ControlledAC2)
{

	PMODEL pModel = ControlledAC2->fly.pModel;
	MODEL& Mod = *ControlledAC2->fly.pModel;

	if (Key_Tests.KeyHeld3d (LEFTWHEELBRAKE))
		pModel->LeftWheelBrake = 0x4000;
	else
		pModel->LeftWheelBrake = 0x0000;

	if (Key_Tests.KeyHeld3d (RIGHTWHEELBRAKE))
		pModel->RightWheelBrake = 0x4000;
	else
		pModel->RightWheelBrake = 0x0000;

	PAERODEVICE pAeroDevice = pModel->DeviceList;
	while (pAeroDevice != NULL)
	{
		pAeroDevice->Action (ControlledAC2, AeroDevice::CT_KEYS);
		pAeroDevice = pAeroDevice->List.NextItem ();
	}
	
	if( (Key_Tests.KeyPress3d (EMERGENCYGEAR)) && (!pModel->EmergencyGearUsed) )
	{
		for(pAeroDevice = pModel->DeviceList; pAeroDevice; pAeroDevice = pAeroDevice->List.NextItem())
		{
			if(pAeroDevice->Type == AERODEVICE::DT_GEAR)
			{
				pModel->EmergencyGearUsed = TRUE;
				_Miles.PlaySample (FIL_SFX_COMPRESSED_AIR);

				AircraftAnimData*	adptr;
				adptr = (AircraftAnimData *)ControlledAC2->Anim;

				if(		(pAeroDevice->UpKey != NULLKEY) && (Math_Lib.rnd(256) > adptr->LEFTWHEEL)
					||	(pAeroDevice->UpKey == NULLKEY) && (Math_Lib.rnd(256) > adptr->RIGHTWHEEL) )
					pAeroDevice->Attractor = 0x4000;
				else
					pAeroDevice->Attractor = (pAeroDevice->Attractor + 0x4000) / 2;
				pAeroDevice->Broken = TRUE;
			}
		}
	}

#if BOB_LINUX
	static const SLong trimStep[37] = { -320, -310, -300, -280, -260, -230, -200, -160, -140, -120, -100, -80, -70, -60, -50,
	                                    -40, -35, -30, 0, 30, 35, 40, 50, 60, 70, 80, 100, 120, 140, 160, 200, 230, 260, 280,
	                                    300, 310, 320 };
	static int trimIdx = 19;
	if (!getenv("BOB_NO_BDG_TRIM"))
	{
		const bool up = Key_Tests.KeyHeld3d (ELEVTRIMUP), down = Key_Tests.KeyHeld3d (ELEVTRIMDOWN);
		if (up)			trimIdx = (trimIdx > 19) ? ((trimIdx < 36) ? trimIdx + 1 : 36) : 20;
		else if (down)	trimIdx = (trimIdx < 19) ? ((trimIdx > 0) ? trimIdx - 1 : 0) : 17;
		else			trimIdx = 19;
		if (up || down)
		{
			SLong t = SLong(pModel->ElevatorTrim) + trimStep[trimIdx];
			if (t >  SLong(pModel->MaxElevatorTrim)) t =  pModel->MaxElevatorTrim;
			if (t < -SLong(pModel->MaxElevatorTrim)) t = -pModel->MaxElevatorTrim;
			pModel->ElevatorTrim = t;
			if (getenv("BOB_TRACE_TRIM")) { static int n = 0; if ((n++ % 10) == 0)
				fprintf(stderr, "[trim] step %d -> elevator trim %d (max %d)\n", (int)trimStep[trimIdx], (int)pModel->ElevatorTrim,
				        (int)pModel->MaxElevatorTrim); }
		}
	}
	else
	{
#endif
	if (Key_Tests.KeyHeld3d (ELEVTRIMUP))
		if (pModel->ElevatorTrim < pModel->MaxElevatorTrim)
			pModel->ElevatorTrim += 16;

	if (Key_Tests.KeyHeld3d (ELEVTRIMDOWN))
		if (pModel->ElevatorTrim > -pModel->MaxElevatorTrim)
			pModel->ElevatorTrim -= 16;
#if BOB_LINUX
	}
#endif

#if BOB_LINUX
	if (!OverLay.pCurScr)
	{
#endif
	if (Key_Tests.KeyHeld3d (AILTRIMUP))
		if (pModel->AileronTrim < pModel->MaxAileronTrim)
			pModel->AileronTrim += 16;

	if (Key_Tests.KeyHeld3d (AILTRIMDOWN))
		if (pModel->AileronTrim > -pModel->MaxAileronTrim)
			pModel->AileronTrim -= 16;
#if BOB_LINUX
	}
#endif

	if (Key_Tests.KeyHeld3d (RUDTRIMUP))
		if (pModel->RudderTrim < pModel->MaxRudderTrim)
			pModel->RudderTrim += 16;

	if (Key_Tests.KeyHeld3d (RUDTRIMDOWN))
		if (pModel->RudderTrim > -pModel->MaxRudderTrim)
			pModel->RudderTrim -= 16;

	if(Key_Tests.KeyPress3d(RESETALLTRIM))
	{
		pModel->ElevatorTrim = 0;
		pModel->AileronTrim  = 0;
		pModel->RudderTrim   = 0;
	}

	if((Key_Tests.KeyPress3d(FK_ELEVATORTRIM)) && (pModel->MaxElevatorTrim > 0))
	{
		SLong temptrim = pModel->ElevatorTrim;
		SLong delta = _Interactive.GetDelta(INST_ELEVATOR, temptrim);

		temptrim += (delta * pModel->MaxElevatorTrim)>>7;
		MODLIMIT(temptrim, pModel->MaxElevatorTrim);

		pModel->ElevatorTrim = temptrim;
	}

	if((Key_Tests.KeyPress3d(FK_RUDDERTRIM)) && (pModel->MaxRudderTrim > 0))
	{
		SLong temptrim = pModel->RudderTrim;
		SLong delta = _Interactive.GetDelta(INST_RUDDER, temptrim);

		temptrim += (delta * pModel->MaxRudderTrim)>>7;
		MODLIMIT(temptrim, pModel->MaxRudderTrim);

		pModel->RudderTrim = temptrim;
	}

	if( (Key_Tests.KeyPress3d (CYCLEENGINES)) && (pModel->EngineList->List.NextItem()) )
	{
		switch(pModel->EngineSelected)
		{
			case ES_PORT:
				pModel->EngineSelected = ES_STBD; 
				_Radio.TriggerMsg(MESSAGE_STRUC(PHRASE_STARBOARD, MSG_HIPRIORITY,Manual_Pilot.ControlledAC2,NULL,NULL));
				break;
			case ES_STBD:
				pModel->EngineSelected = ES_BOTH; 
				_Radio.TriggerMsg(MESSAGE_STRUC(PHRASE_BOTH, MSG_HIPRIORITY,Manual_Pilot.ControlledAC2,NULL,NULL));
				break;
			case ES_BOTH:
				pModel->EngineSelected = ES_PORT; 
				_Radio.TriggerMsg(MESSAGE_STRUC(PHRASE_PORT, MSG_HIPRIORITY,Manual_Pilot.ControlledAC2,NULL,NULL));
				break;
		}
	}

	if(Key_Tests.KeyPress3d(FUELGUAGESELECTOR))
	{
		pModel->Inst.C_FuelGuageSelector++;
		if((pModel->Inst.C_FuelGuageSelector == 4) || (pModel->Inst.FuelGuageTank[pModel->Inst.C_FuelGuageSelector] == -1))
			pModel->Inst.C_FuelGuageSelector = 0;
	}
}

