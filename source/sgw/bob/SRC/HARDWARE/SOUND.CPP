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

#ifndef	NDEBUG
#endif
	#define		_NO_MUSIC_

#include 	"DOSDEFS.H"

#include	<stdlib.h>
#include 	<string.h>
#include	"SAMPLE.H"
#include	"DIGDRVR.H"
#include	"MUSIC.H"
#define 	F_GRAFIX
#include	"FILES.G"
#include	"FILEMAN.H"
#include	"WORLDINC.H"
#include	"MILES.H"
#include	"RCHATXTR.H"
#include	"MILESXTR.H"
#include	"PLANETYP.H"
#include	"WORLDINC.H"
#include	"MYTIME.H"
#include	"MYMATH.H"
#include	<string.h>
#include	"HARDPASM.H"
#include	"VIEWSEL.H"
#include	"SAVEGAME.H"
#include	<stdio.h>
#include	"MONOTXT.H"
#include	"SNDFONTS.H"
#include	"FLYMODEL.H"
#include "MODVEC.H"
#include "MODEL.H"
#include	"ANALOGUE.H"
#include	"REPLAY.H"
#include "TRANSITE.H"
#include	"PERSONS2.H"
#include	"MAPSFX.H"
#include	"MISSMAN2.H"
#include	"FASTMATH.H"
#include	"MESSENGN.H"
#include	<vfw.h>

const	double	VOL_DISTUNIT = 150.;
const	double	VOL_DISTUNITSQRD = 150.*150.;
const	int		VOL_SCALE_SHIFT = 6;
const	int		VOL_SCALE_FROM_PREFS = 8-VOL_SCALE_SHIFT;
const	int		VOL_TOP_CLIP = 511;
const	int		VOL_BOT_CLIP = 0;
const	double	VOL_DISTANCESQUAREDOVERVOLSCALE = VOL_DISTUNITSQRD / 64.;

const	SLong	VOL_NOTSET = 0x80000000;
const	int	SFX_MEMORY_MIN = 64*1024*1024;
const	int	RADIO_MEMORY_MIN = 32*1024*1024;
#define		MIDI_NOTE_ON	0x90
#define		NOTE_ROOT		60

const	SLong	JERICO_VEL_MAX = 175;
const	SLong	JERICO_VEL_MIN = 75;
const	SLong	JERICO_SCALE = JERICO_VEL_MAX - JERICO_VEL_MIN;


MINMAX	(MTC,0,25) mtc=MTCMIN;
MTC	operator ++(MTC& m)
	{m=(MTC)((m+1)%MTCMAX);return(m);}
int		boffcount;
static SoundBase Blank={FALSE};
Sound _Miles;
CON Sound::Sound() {SoundBase::operator=(Blank);trySoundFonts=false;directoryOffset=0;volumeDesktop=VOL_NOTSET;usingSmacker = false;}


 		SequenceStruct	SoundBase::tune[Sound::MAXTUNES];
 		MusicRequest	SoundBase::request;
		SampleLibrary	SoundBase::wavetable;
		SampleRec*		SoundBase::thesample;
		PlayingRec*		SoundBase::soundqueue;
		StatusRec		SoundBase::status;
		SampleRequest	SoundBase::soundtoplay;
		HTIMER			SoundBase::timer;
		EnginePlayInfo	SoundBase::EngineSound;
		Bool			SoundBase::canplaynothing;
		Bool			SoundBase::critical;
		Bool			SoundBase::inprefs;
		Bool			SoundBase::onground;
		Bool			SoundBase::musicstopped;
		int				SoundBase::damagelevel;
		int				SoundBase::delindex;
		int				SoundBase::thesmackervol;
		FileNum			SoundBase::currentengine;
		int				SoundBase::bouncecount;
		SLong			SoundBase::MAXSAMPLES_LOADED;
		SampleRec*		SoundBase::themusicsample;
		SLong			SoundBase::percvolscale;
		PercRec			SoundBase::percussionLog;
		Sound::HSampRate		SoundBase::CUR_SAMP_VAL;
		float			SoundBase::sampRateScale;
		int				SoundBase::directoryOffset;



const	float	VEL_SCALE = 0.01;
const	float	MIN_DISTANCE = 100*100;
const	float	MAX_DISTANCE = 10000*100;



int	NCIndex(char*	s,char*	t)
{
	int	i, j, k;

	for(i=0;s[i]!='\0';i++)
	{
		for(j=i,k=0;t[k]!='\0' && toupper(s[j])==toupper(t[k]);j++,k++);
			if(t[k]=='\0')
				return(i);
	}
	return(-1);
}

#ifndef	NDEBUG
extern	bool	naughtynaughty;
#endif

extern	void*	ailmalloc(size_t);
extern	void	ailfree(void*);
void	Sound::StartUpSound(uintptr_t	thiswin)
{
#ifdef _NO_Sound_AUDIO_
	mdi = NULL;
	dig = NULL;
	timer = NULL;
	Save_Data.vol.sfx = Save_Data.vol.music = Save_Data.vol.uisfx = 0;
#else
	int			tuneno;
	char		found;
	int			size;
	SLong		result;
	fileblock	*theblock;
	int			sequenceno;
	MMRESULT	midiRes;
	MIDIOUTCAPS midiOutCaps;
	SLong		ndevs;
	SLong		driverid;
	LPHMIDIOUT	midiOutDev;
	ULong		bestCnt = 3;

	if (mdi || dig || timer)
		return;

	currWin = thiswin;			
	View_Point=NULL;
	midiOutDev=NULL;
	for (bestCnt=0; bestCnt < 16; bestCnt++)
		bestDrivers[bestCnt] = -1;

	bestCnt = 3;

	mdi = NULL;
 	Save_Data.vol.anim = thesmackervol = 80;
	uDriverID = MIDI_MAPPER;

	int	cmatch;
	ndevs = midiOutGetNumDevs();
	for (driverid = 0; driverid < ndevs; driverid++)
	{
		midiRes = midiOutGetDevCaps((ULong)driverid, &midiOutCaps, sizeof (MIDIOUTCAPS));
		switch (midiOutCaps.wTechnology)
		{
		case MOD_MAPPER:
			if (NCIndex(midiOutCaps.szPname,"SoundFont") != -1)
				bestDrivers[0] = driverid;
			else
				bestDrivers[bestCnt++] = driverid;
			break;
		case MOD_SYNTH:
			if (bestDrivers[1] == -1)
			{
				if (	(NCIndex(midiOutCaps.szPname,"Wave") != -1)
					||	(NCIndex(midiOutCaps.szPname,"Software") != -1)
					||	(NCIndex(midiOutCaps.szPname,"S/W") != -1)	)
 					bestDrivers[bestCnt++] = driverid;
				else
 					bestDrivers[1] = driverid;
			}
			else
 				bestDrivers[bestCnt++] = driverid;
			break;
		case MOD_FMSYNTH:
			bestDrivers[2] = driverid;
			break;
		case MOD_SQSYNTH:
			bestDrivers[bestCnt++] = driverid;
			break;
		case MOD_MIDIPORT:
			break;
		}
	}

	havePercussion = false;
#ifndef	_NO_MUSIC_
	for (driverid = 0; driverid < bestCnt; driverid++)
	{
		if (bestDrivers[driverid] > -1)
		{
			switch (driverid)
			{
			case 0:
				MusicDir = 0;
				break;
			case 1:
				MusicDir = FIL_DIR_MUSICMED-FIL_DIR_MUSIC;
				break;
			default:
				MusicDir = FIL_DIR_MUSICLOW-FIL_DIR_MUSIC;
				havePercussion = true;
				break;
			}

			break;
		}
	}
#endif

	uDriverID = (ULong) bestDrivers[driverid];

	mdi = new Music;
	pooMidiDev = (void*) midiOutDev;

	MultiMediaError(midiRes);

	wavetable.blockptr = NULL;

	for (tuneno = 0; tuneno < MAXTUNES; tuneno++)
	{
		tune[tuneno].blockptr = NULL;
		tune[tuneno].dlsPtr = NULL;
		tune[tuneno].xmiPtr = NULL;

		for (sequenceno = 0; sequenceno < MAXSEQUENCES; sequenceno++)
		{
			tune[tuneno].sequence[sequenceno] = NULL;
			tune[tuneno].DLSsequence[sequenceno] = NULL;
		}
	}

	status.nosamples = 0;

	InitUI(thiswin);

	EngineSound.ChanPtr = NULL;
	EngineSound.SubChanPtr = NULL;
#endif

	MAXSAMPLES_LOADED = 0;
	thesample = NULL;
	themusicsample = NULL;
	nomusicsamples = 0;

	status.notunes = 0;

	ResetMidiFlags();

	canplaynothing = FALSE;

	EngineSound.Volume = 30000;
	musicstopped = FALSE;

	ResetSoundFlags();
	EngineSound.VolLoaded = 0;

	GetSampleVolumes();
	for (int	count = 0; count < MAXSAMPLES_LOADED; count ++)
		thesample[count].blockptr = NULL;

 	allowedsamples = status.nohandlers / 3;

	donePreLoad = false;
	shootTimer = 0;

	donePreLoadRadio_2D = false;
	donePreLoadRadio_3D = false;
	randomFAC = randomTOWER = 0;

	percvolscale = 256;
	rchatter_allowed = true;

	theSubject = new SubjectStruc;
	theListener = new ListenerStruc;

#ifndef	BOB_DEMO_VER
	if (FILEMAN.getTotalMem() >= SFX_MEMORY_MIN)
	{
		Save_Data.hardwareconfig |= HW_SFXQUALITY;
		hiResSFXAvailable = true;
	}
	else
#endif
	{
		hiResSFXAvailable = false;
		Save_Data.hardwareconfig %= HW_SFXQUALITY;
	}

	preLoadChatStatus = false;
}

Bool	Sound::NewDigitalDriver(HSampRate	srate,int	nohandlers,Bool	usemono, bool have3d)
{
	int 		count;
	char		found;
	int			size;											
	SLong		result;			
	Bool		ok;
	WAVEFORMATEX PCM_waveformat;
	int			volBeforeCloseDown = Save_Data.vol.sfx;

	delayedsounds.isSet = FALSE;

	ok = FALSE;

	EngineSound.ChanPtr = NULL;
	EngineSound.SubChanPtr = NULL;

	_MsgBuffer.ClearRadio();

	if (dig)
	{
		ClearSoundQueue();

		CloseDownSmall();
	}

	WORD	chans;
	DWORD	rate;
	WORD	bits;

	if (usemono)
		chans = 1;
	else
		chans = 2;

	rate = (DWORD) srate;
 	bits = 16;

	PCM_waveformat.wFormatTag = WAVE_FORMAT_PCM;
	PCM_waveformat.nChannels = chans;
	PCM_waveformat.nSamplesPerSec = rate;
	PCM_waveformat.nAvgBytesPerSec = rate * (bits / 8) * chans;
	PCM_waveformat.nBlockAlign = (bits /8) * chans;
	PCM_waveformat.wBitsPerSample = bits;

	if (nohandlers < 4)	nohandlers = 4;

	int	maxhandlers = nohandlers;
	int	oldVol = VOL_NOTSET;

	dig = new DigitalDriver((HWND)currWin,&Save_Data.SFXDevice);
	if (!dig->Init(&PCM_waveformat,have3d,maxhandlers,oldVol))
	{
		CloseDownSmall();

		Save_Data.vol.rchat = 0;
	}

	if (volumeDesktop == VOL_NOTSET)
		volumeDesktop = oldVol;

#ifndef	BOB_DEMO_VER
	if (!hiResSFXAvailable)
#endif
		Save_Data.hardwareconfig %= HW_SFXQUALITY;

	if (Save_Data.hardwareconfig[HW_SFXQUALITY])
	{
		directoryOffset = FIL_DIR_SFX_HI - FIL_DIR_SFX;

		CUR_SAMP_VAL = NOM_SAMP_VAL;
	}
	else
	{
		directoryOffset = 0;

		CUR_SAMP_VAL = MIN_SAMP_VAL;
	}

	sampRateScale = CUR_SAMP_VAL / MIN_SAMP_VAL;

	if (dig)
	{
		count = 0;

		soundqueue = new PlayingRec[maxhandlers];
		if (soundqueue)
		{
			if (nohandlers >= maxhandlers)
				nohandlers = maxhandlers;

			for (count = 0; count < nohandlers; count ++)
			{
				soundqueue[count].handler = dig->AllocateSampleHandle();
				if (soundqueue[count].handler)
					soundqueue[count].Clean();
				else
					break;
			}

			EngineSound.ChanPtr = &soundqueue[0];
			EngineSound.SubChanPtr = &soundqueue[1];
		}

		status.nohandlers = count;
		if (!count)
		{
			CloseDownSmall();

			Save_Data.vol.uisfx = 0;
			Save_Data.vol.rchat = 0;
			Save_Data.vol.uiambient = 0;
		}
		else
			Save_Data.vol.sfx = volBeforeCloseDown;

		if (status.nohandlers || status.nohandlers ==nohandlers)
			ok = TRUE;
	}
	else
	{
		Save_Data.vol.sfx = 0;
		Save_Data.vol.uisfx = 0;
	}

	playerShooting = false;

#ifndef	_NO_MUSIC_
	if (!mdi->Init(dig))
#endif
		Save_Data.vol.music = 0;

	eyeVector_x = 0;
	eyeVector_y = 0;
	eyeVector_z = 1;
	eyeVelocity.X = eyeVelocity.Y = eyeVelocity.Z = 0;
	if (Manual_Pilot.ControlledAC2 && !usemono)
	{
		eyeWorld = Manual_Pilot.ControlledAC2->World;
		eyeHdg = SWord(Manual_Pilot.ControlledAC2->hdg);
		eyePitch = SWord(Manual_Pilot.ControlledAC2->pitch);
	}
	else
	{
		eyeWorld.X = eyeWorld.Y = eyeWorld.Z = 0;
		eyeHdg = eyePitch = 0;
	}

	return(ok);
}

Bool	Sound::TuneInRange(int	tuneno)
{
	if (	(tuneno < 0)
		||	(tuneno >= MAXTUNES)	)
		return(FALSE);

	return(TRUE);
}

Bool	Sound::SequenceInRange(TuneStrucP	TunePtr, int	seqno)
{
	if (	(seqno < 0)
		||	(seqno >= TunePtr->nosequences)	)
		return(FALSE);
	return(TRUE);
}

Bool	Sound::SampleInRange(int	sampleno)
{
	if (	(sampleno < 0)
		||	(sampleno >= MAXSAMPLES_LOADED)	)
		return(FALSE);

	return(TRUE);
}

Bool	Sound::HandlerInRange(int	qpos)
{
	if ((qpos > -1) && (qpos < status.nohandlers))
		return(TRUE);

	return(FALSE);
}

void	Sound::InitTune(TuneStrucP	TunePtr)
{
}

Bool	Sound::StartMain(SLong	vol)
{
 	int		sequenceno;
 	int		tuneno;
 	int		nosequences;
 	ULong	status, channelno;
 
 	if ((Save_Data.vol.music != 0) && !incombat)
 	{
		if (mdi->Playing())
			return FALSE;
 
 		TuneStrucP	TunePtr = LoadTune(FIL_MUSIC_MAIN);
 		if (TunePtr && TunePtr->blockptr && !request.activated)
 		{
 			HSEQUENCE	thishandle;
 
 			request.wait = FALSE;
 			request.todiscard = FALSE;
 			request.killnow = FALSE;
 			incombat = TRUE;
 			request.mainstopped = FALSE;
 			request.alonetuneno = NULL;
 			request.forcestop = 0;
 
 			ClipVolume(vol);
 
			mdi->SetVolume(vol);
			mdi->Play(TunePtr->dlsPtr,TunePtr->dlsSize);
 		}
 	}
 
	return TRUE;
}

void	Sound::StopMain()
{
 	int	count;
 
 	if (	(Save_Data.vol.music == 0)
 		||	(incombat == FALSE)			
 		||	(request.mainstopped == TRUE)		)
 		return;
 
 	request.activated = INT_NULL;
 
	mdi->SetVolume(0,3000);
 
 	request.activated |= INT_STOPSEQUENCE;
}

void	Sound::DiscardMusic(TuneStrucP	exception)
{
 	int			endtune = GetIndex(FIL_MUSIC_LAST_TUNE);
 	int			tuneno;
 	int			nosequences;
 	int			sequenceno;
 	Bool		specialcase = FALSE;
 	TuneStrucP	TunePtr;
 
 	if (!mdi)
 		return;
 
 	request.activated = INT_NULL;
 	incombat = FALSE;
 
 	for (tuneno = 0; tuneno < endtune; tuneno++)
 	{
 		TunePtr = &tune[tuneno];
 
 		if (TunePtr == exception)
 			specialcase = TRUE;
 		else
 			specialcase = FALSE;
 
 		if (TunePtr->blockptr)
 		{
 			nosequences = TunePtr->nosequences;

 			mdi->Stop();
 
 			if (!specialcase)
 			{
 				delete TunePtr->blockptr;
 
 				TunePtr->blockptr = NULL;
 			}
 		}
 	}
 
 	request.killnow = FALSE;
}

int	Sound::GetIndex(FileNum	thefile)
{
	return((thefile & FILENUMMASK) - 1);
}

TuneStrucP	Sound::LoadTune(FileNum	thefile)
{
	TuneStrucP	TunePtr = NULL;
	SLong		result, size;
	void		*tmpptr;
	SLong		*headptr;
	int			count;
	SLong		header;
	fileblock	*theblock;
	int			tuneno = GetIndex(thefile);
	TuneType	ttype;
	if (Save_Data.vol.music && TuneInRange(tuneno))
	{
		TunePtr = &tune[tuneno];
		if (TunePtr->blockptr == NULL)
		{
			if (tuneno < GetIndex(FIL_MUSIC_STAND_ALONE))
				ttype = T_main;
			else
			{

				if (tuneno < GetIndex(FIL_MUSIC_PRIORITY))
					ttype = T_independent;
				else
					ttype = T_independent_pri;

			}

			thefile=(FileNum)(thefile+MusicDir);
	
			theblock = new fileblock (thefile);
			if (theblock)
			{
				tmpptr = getdata(theblock);

				size = getsize(theblock);

				TunePtr->blockptr = theblock;
				TunePtr->size = size;
				TunePtr->ttype = ttype;
				status.notunes = status.notunes + 1;

				headptr = (SLong*) tmpptr;

				TunePtr->dlsPtr = tmpptr;
				TunePtr->dlsSize = size;

			}
		}
	}

	return(TunePtr);
}

void	Sound::InstallWaveTable(FileNum	thefile,Bool	useDLS)
{
}

void	Sound::ProcessSpot(ViewPoint*	viewobject)
{
#ifdef	_VOLTEST_
	EngineSound.Volume--;
	if (EngineSound.Volume < 0)	EngineSound.Volume = EngineSound.VolLoaded;
#endif
	if (viewobject && Manual_Pilot.ControlledAC2)
	{
		if (	viewobject->FrameTime()
			&&	!viewobject->Accel()
			&&	(	!viewobject->drawSpecialFlags
				||	(viewobject->drawSpecialFlags & VIEW_SPECIAL_REPLAY) )	)	
		{
			SLong	seqno;
			SLong	tuneno;
			SWord	engtype;
			SLong	engloop;
			SLong	englength;
			TuneStrucP	TunePtr;

			if (Save_Data.vol.music != 0)
			{
				HSEQUENCE	thishandle;

				if (request.activated & INT_STOPSEQUENCE)
 				{
 					bool		stopnow = true;

					if (mdi->Playing())
 					{
						if (mdi->GetVolume())
 							stopnow = false;
 					}
 
 					if (stopnow)
 					{
 						request.activated &= ~INT_STOPSEQUENCE;
 						request.mainstopped = TRUE;
 						request.killnow = TRUE;
 					}
 				}

				if (request.killnow)
				{
					if (request.forcestop)
					{
						request.forcestop = 0;
						TunePtr = NULL;
					}
					else
						TunePtr = request.alonetuneno;

					DiscardMusic(TunePtr);
					if (TunePtr)
					{
						mdi->SetVolume(request.NewVolume,request.NewFade);
						mdi->Play(TunePtr->dlsPtr,TunePtr->dlsSize);
					}
					else
						request.musictimeout = 0;
				}
				else
				{
					if (request.musictimeout)
					{
						request.musictimeout -= viewobject->FrameTime();
						if (request.musictimeout <= 0)
						{
							request.musictimeout = 0;
							SequenceMute(3000);
						}
					}
				}

				if (request.mainstopped)
				{
					request.mainstopped = FALSE;
					incombat = FALSE;
				}
			}

			allowedsamples = status.nohandlers / 3;

			if (EngineSound.Freq == 0)
				return;

			if (Save_Data.vol.sfx != 0)
			{
				if (!_Replay.replayskip)
				{
					Bool		delLooped;
					ItemBasePtr	delItem;
					FileNum		delFile;
					FileNum		delSFile;
					FileNum		delEFile;
					SLong		delVol;
					bool		isOnce;

					while (delayedsounds.Get(delFile,delItem,delVol,delLooped,delSFile,delEFile,isOnce))
					{
						if (delLooped)
							PlayLooped(delFile,delItem,delVol,0);
						else
						{
							if (isOnce)
								PlayOnce(delFile,delItem,delVol,delSFile,delEFile);
							else
								PlaySample(delFile,delItem,delVol);
						}
					}
				}
				else
					delayedsounds.isSet = FALSE;

					PlayWind();

				if (soundtoplay.thesample != FIL_NULL)
				{
					PlaySample(soundtoplay.thesample,soundtoplay.vol,soundtoplay.pan);

					soundtoplay.thesample = FIL_NULL;
					soundtoplay.vol = 64;
					soundtoplay.pan = 0;
				}

				if (EngineSound.Dying && !EngineSound.Dead)
				{
					{
						ULong	thePosition;

						engtype = Math_Lib.rnd(5 + damagelevel);
						englength = EngineSound.ChanPtr->sampleindex->size;
						engloop = englength / (2 + Math_Lib.rnd(5));
						engloop = englength - engloop;

						if (	(EngineSound.ChanPtr->handler->GetPosition(thePosition) > engloop)
							||	!canplaynothing)
						{
							if ((engtype > 0) && (engtype < 3))
							{
								engtype -= 1;
								OverrideSample(EngineSound.ChanPtr,FIL_SFX_ENGINE_SPLUTTER,EngineSound.Volume);

								canplaynothing = TRUE;
							}
							else
							{
								if (canplaynothing)
								{
									OverrideSample(EngineSound.ChanPtr,EngineSound.CurrentFile,EngineSound.WindVolume,0,CUR_SAMP_VAL);

									UpdateEngine();
									canplaynothing = FALSE;
								}
							}
						}
					}
				}
				else
				{
					if (!EngineSound.Dead)
					{
						UpdateEngine();
						OverRevCheck();
					}
				}

				Update3d();
			}
		}

		shootTimer -= viewobject->FrameTime();
		if (shootTimer <= 0)
			shootTimer = 0;
	}
}

void	Sound::KillEngine(ClassPtr	classtype, int	dlevel)
{
	if (dlevel == damagelevel)
		return;

	damagelevel = dlevel;

	if (damagelevel > 0)
	{
		if (damagelevel > 16)
			damagelevel = 16;

		EngineSound.Dying = TRUE;
	}
	else
 		EngineSound.Dying = FALSE;
}

void	Sound::StartSequence(FileNum	thefile, int	sequenceno, SLong	fadeval, SLong	vol)
{
}

Bool	Sound::StartSeqEffect(TuneStrucP	TunePtr,SLong	vol,SLong fadeval)
{
	return(FALSE);
}

Bool	Sound::StartSeqMain(TuneStrucP	TunePtr, SLong	vol,SLong fadeval)
{
	int		lasttrack = request.CurrentTrack;

	request.CurrentTrack = ((Mood+128) * 9)/255;
	if (	((request.activated & INT_STOPSEQUENCE)==0)
		&& !request.killnow)
	{
		Bool	doInt = TRUE;

		SLong	volmoodscale = Mood;
		if (volmoodscale < 0)	volmoodscale = -volmoodscale;

		volmoodscale = (128 - volmoodscale) << 4;
		volmoodscale >>= 7;
		vol -= volmoodscale;
		if (vol < 0)	vol = 0;

		request.activated = INT_NULL;
		request.NewVolume = vol;
		request.NewFade = fadeval;


		if (!incombat)										
			doInt = StartMain(request.NewVolume);
		else												
		{
			if (lasttrack == request.CurrentTrack)
				doInt = FALSE;							
		}													

		if (incombat)										
		{
			if (doInt)
				request.activated |= INT_FADER;
		}

		if (doInt)
			request.activated |= INT_ON;

		return (doInt);
	}

	return (FALSE);
}


Bool	Sound::StartSeqIndependent(TuneStrucP	TunePtr, SLong	vol,SLong fadeval)
{
	Bool	doInt = TRUE;

	request.activated = INT_NULL;
	request.NewVolume = vol;
	request.NewFade = fadeval;

 	if (mdi->Playing())
  	{
 		if (TunePtr->ttype==T_independent_pri)
 		{
 			if (!request.alonetuneno)
 			{
 				request.alonetuneno = TunePtr;
 				request.activated |= INT_STOPSEQUENCE;
 
 				FadeAll(500);
 			}
 			else
 			{
 				if (request.alonetuneno != TunePtr)
 				{
 					request.alonetuneno = TunePtr;
 					request.activated |= INT_STOPSEQUENCE;
 
 					FadeAll(500);
 				}
 				else
 					doInt = FALSE;		
 			}
 		}
 		else
 			doInt = FALSE;
  	}
  	else
  	{
 		if (request.alonetuneno != TunePtr)
 		{
 			request.alonetuneno = TunePtr;
 			request.killnow = TRUE;
 
  			FadeAll(500);
 		}
  	}

	return(doInt);
}

void	Sound::SequenceAudible(FileNum	thefile, SLong	vol, SLong	fadeval)
{
	TuneStrucP	TunePtr = LoadTune(thefile);
	if (TunePtr)
	{
		Bool	dochange = FALSE;

		ClipVolume(vol);

		ULong	oldstate = request.activated;


		switch (TunePtr->ttype)
		{
			case T_main:
				dochange = StartSeqMain(TunePtr,vol,fadeval);
				break;
			case T_independent:
			case T_independent_pri:
				dochange = StartSeqIndependent(TunePtr,vol,fadeval);
				break;
		}

		if (dochange)
		{
			request.musictimeout = MUSIC_TIMEOUT;
			request.forcestop = 0;
		}
		else
			request.activated = oldstate;
	}
}

void	Sound::SequenceAudible(MoodSetting	 setMood,SLong vol,SLong fadeval)
{
	Mood = setMood;
	SequenceAudible(FIL_MUSIC_MAIN,vol,fadeval);
}

void	Sound::SequenceAudible(MoodDelta	 deltaMood,SLong vol,SLong fadeval)
{
	Mood += deltaMood;
	SequenceAudible(FIL_MUSIC_MAIN,vol,fadeval);
}

void	Sound::StopSequence(FileNum	thefile, int	sequenceno)
{
	HSEQUENCE	seqhandle;
	int			tuneno;

	tuneno = GetIndex(thefile);

	if (Save_Data.vol.music == 0)
		return;

	if (tune[tuneno].blockptr == NULL)
		return;

	if (!SequenceInRange(&tune[tuneno],sequenceno))
		return;

	if (request.activated)
		return;

	request.activated |= INT_STOPSEQUENCE;

}

void	Sound::StopMusic()
{
	int			tuneno, seqno;

	if ((Save_Data.vol.music != 0) && (musicstopped==FALSE))
	{
 		request.activated = INT_NULL;

		if (mdi->Playing())
			mdi->Stop();
	}

	musicstopped = TRUE;
}

bool	Sound::FadeAll(SLong fadeval)
{
	bool	somethingplaying = false;
	if (Save_Data.vol.music != 0)
	{
		if (mdi->Playing())
 		{
 			somethingplaying = true;

			mdi->SetVolume(0,fadeval);
		}
	}

	return somethingplaying;
}

void	Sound::ResumeMusic()
{
}

void	Sound::SequenceMute(FileNum	thefile, int	sequenceno, SLong	fadeval)
{
	SequenceAudible(thefile,0,fadeval);
}

void	Sound::reporterror(int	eno, char	*text)
{
}

SampleRec*	Sound::LoadSample(FileNum	thefile, Bool inUI)
{
	int			spos = GetIndex(thefile);
	SampleRec*	SamplePtr = NULL;

	if ((Save_Data.vol.sfx || inUI) && SampleInRange(spos))
	{
		SamplePtr = &thesample[spos];

		if (!SamplePtr->blockptr)
		{
			{
				char		header[10];
				char		*tmpptr;
				void		*tmpaddress;
				int			size;
				int			count;
				SLong		result = 1;
				fileblock	*theblock;
				RIFF		*header1;
				FMT			*header2;
				DATA		*header3;

				theblock = new fileblock (FileNum(thefile+directoryOffset));

				tmpaddress = getdata(theblock);
				size = getsize(theblock);

				#ifdef __DOS__
				result = VMM_lock(tmpaddress, size);
				#endif

				if (!result)
					reporterror(3);
				else
				{
					SamplePtr->blockptr = theblock;
					SamplePtr->size = size;
					SamplePtr->wavheader = NULL;

					tmpptr = (char*) tmpaddress;

					for (count = 0; count < 4; count ++)
						header[count] = *tmpptr++;
	
					header[4] = 0;

					if (	(strcmp(header,"RIFF") == 0)
						||	(strcmp(header,"Crea") == 0) )
					{
						header1 = (RIFF*) tmpaddress;
						header2 = (FMT*) header1->data;
		
						count = 0;
						while (strnicmp(header2->FMT_string,"fmt ",4))
    					{
    						header2 = (FMT *) ((BYTE *) header2 +
			      					header2->chunk_size + 8 + (header2->chunk_size & 1));

							count++;
							if (count >3)
								break;
    					}

						if (count > 3)
							SamplePtr->samplerate = CUR_SAMP_VAL;
						else
						{
							SamplePtr->wavheader = header2;
							SamplePtr->samplerate = header2->data.wf.nSamplesPerSec;
						}

						header3 = (DATA*) header1->data;
						while (strnicmp(header3->DATA_string,"data",4))
	  					{
    						header3 = (DATA *) ((char *) header3 +
			      					header3->chunk_size + 8 + (header3->chunk_size & 1));
    					}

						SamplePtr->datasize = header3->chunk_size;
						SamplePtr->dataptr = (void*) header3->data;
					}
					else
						SamplePtr->samplerate = 44100;

					SamplePtr->priority = spos * PRIORITYFACTOR;

					status.nosamples++;
				}
			}
		}
	}

	return(SamplePtr);
}

SLong	Sound::SampleRate(FileNum	thefile)
{
	return(thesample[GetIndex(thefile)].samplerate);
}

SQueuePtr	Sound::FindFreeHandler(SampleRec* SamplePtr, ItemBasePtr	sampleitem, SQueuePtr	&OldChannelPtr, UByte	looplength)
{
	int			count;
	SLong		lowest = 0;
	SLong		lowpos = -1;
	SQueuePtr	ChannelPtr;
	SQueuePtr	NewChannelPtr = NULL;

	OldChannelPtr = NULL;
	ChannelPtr = &soundqueue[freechannelstart];		
	for (count = freechannelstart; count < status.nohandlers; count ++)
	{
		if (!ChannelPtr->isRadio)								
		{
			UpdatePriority(ChannelPtr,count,lowest,lowpos);

			if (ChannelPtr->sampleindex)						
			{
				if (ChannelPtr->handler->Status() == SMP_DONE)
				{
					ChannelPtr->Clean();

					if (!NewChannelPtr && !OldChannelPtr)		
						NewChannelPtr = ChannelPtr;				
				}
				else
				{
					if (	(ChannelPtr->looping)				
						&&	(ChannelPtr->worlditem == sampleitem)
						&&	(ChannelPtr->sampleindex == SamplePtr)
						&&	!OldChannelPtr		)				  
					{											  
						OldChannelPtr = ChannelPtr;				  
						NewChannelPtr = NULL;

						ChannelPtr->handler->SetLooping(looplength);
					}
				}
			}
			else
			{
				if (!NewChannelPtr && !OldChannelPtr)			
					NewChannelPtr = ChannelPtr;					
			}
		}

		ChannelPtr++;											
	}

	if (!NewChannelPtr && !OldChannelPtr)
	{
		if (SamplePtr->priority <= lowest)
		{
			NewChannelPtr = &soundqueue[lowpos];

			NewChannelPtr->Clean();

			NewChannelPtr->handler->End();				
		}
	}

	return(NewChannelPtr);										
}

SQueuePtr	Sound::FindFreeHandlerOnce(SampleRec* SamplePtr, ItemBasePtr	sampleitem, SQueuePtr	&OldChannelPtr, int	stblock, int	endblock)
{
	int		count;
	SLong	lowest = 0;
	SLong	lowpos = -1;
	SQueuePtr	ChannelPtr;
	SQueuePtr	NewChannelPtr = NULL;
	SampleRec*	StBlockPtr = &thesample[stblock];
	SampleRec*	EndBlockPtr = &thesample[endblock];

	OldChannelPtr = NULL;

	ChannelPtr = &soundqueue[freechannelstart];					
	for (count = freechannelstart; count < status.nohandlers; count ++)
	{
		if (!ChannelPtr->isRadio)							
		{
			UpdatePriority(ChannelPtr,count,lowest,lowpos);

			if (ChannelPtr->sampleindex)					
			{
				if (ChannelPtr->handler->Status() == SMP_DONE)
				{
					ChannelPtr->Clean();

					if (!NewChannelPtr && !OldChannelPtr)			
						NewChannelPtr = ChannelPtr;					
				}
				else
				{
					if (	(ChannelPtr->worlditem == sampleitem)	
						&&  (ChannelPtr->sampleindex > StBlockPtr)	
						&&	(ChannelPtr->sampleindex < EndBlockPtr)	
						&&	!OldChannelPtr	)						
					{												
						OldChannelPtr = ChannelPtr;					
					}												
				}
			}
			else
			{
				if (!NewChannelPtr && !OldChannelPtr)
					NewChannelPtr = ChannelPtr;	 
			}
		}

		ChannelPtr++;
	}

	if (!NewChannelPtr && !OldChannelPtr)				
	{
		if (SamplePtr->priority <= lowest)
		{
			NewChannelPtr = &soundqueue[lowpos];				

			NewChannelPtr->Clean();

			NewChannelPtr->handler->End();				
		}
	}

	return(NewChannelPtr);
}

SQueuePtr	Sound::FindFreeRadioHandler()
{
	SQueuePtr	NewChannelPtr = NULL;
	if (soundqueue)
	{
		int			count;
		SQueuePtr	ChannelPtr;
		SQueuePtr	OldChannelPtr = NULL;

		ChannelPtr = &soundqueue[channel_radiochatter];
		if (ChannelPtr->sampleindex)								
		{
			if (ChannelPtr->handler->Status() == SMP_DONE)
			{
				ChannelPtr->Clean();

				if (!NewChannelPtr && !OldChannelPtr)		
					NewChannelPtr = ChannelPtr;			
			}
			else
			{
				if (ChannelPtr->isRadio)
				{
					OldChannelPtr = ChannelPtr;
					NewChannelPtr = NULL;
				}
			}
		}
		else
		{
			if (!NewChannelPtr && !OldChannelPtr)
				NewChannelPtr = ChannelPtr;			
		}
	}

	return(NewChannelPtr);							
}

SQueuePtr	Sound::FindFreeHandlerUI(SampleRec* SamplePtr)
{
	int		count;
	SLong	lowest = 0;
	SLong	lowpos = -1;
	SQueuePtr	ChannelPtr;
	SQueuePtr	NewChannelPtr = NULL;
	SQueuePtr	OldChannelPtr = NULL;

	ChannelPtr = soundqueue;
	for (count = 0; count < status.nohandlers; count ++)
	{
		if (!ChannelPtr->isRadio)								
		{
			UpdatePriority(ChannelPtr,count,lowest,lowpos);

			if (ChannelPtr->sampleindex)
			{
				if (ChannelPtr->handler->Status() == SMP_DONE)
				{
					ChannelPtr->Clean();

					if (!NewChannelPtr && !OldChannelPtr)
						NewChannelPtr = ChannelPtr;
				}
				else
				{
					if (	(ChannelPtr->sampleindex == SamplePtr)
						&&	!OldChannelPtr	)						
					{												
						OldChannelPtr = ChannelPtr;
						NewChannelPtr = OldChannelPtr;

						ChannelPtr->handler->End();
						ChannelPtr->Clean();
					}												
				}
			}
			else
			{
				if (!NewChannelPtr && !OldChannelPtr)
					NewChannelPtr = ChannelPtr;
			}
		}

		ChannelPtr++;
	}

	if (!NewChannelPtr && !OldChannelPtr)						
	{
		if (SamplePtr->priority <= lowest)
		{
			NewChannelPtr = &soundqueue[lowpos];				

			NewChannelPtr->Clean();
			NewChannelPtr->handler->End();				
		}
	}

	return(NewChannelPtr);										
}

SQueuePtr	Sound::FindFreeHandlerRestart(SampleRec* SamplePtr, ItemBasePtr	sampleitem, int	stblock, int	endblock)
{
	int		count;
	SLong	lowest = 0;
	SLong	lowpos = -1;
	SQueuePtr	ChannelPtr;
	SQueuePtr	NewChannelPtr = NULL;
	SampleRec*	StBlockPtr = &thesample[stblock];
	SampleRec*	EndBlockPtr = &thesample[endblock];
	SQueuePtr	OldChannelPtr = NULL;

	ChannelPtr = &soundqueue[freechannelstart];					
	for (count = freechannelstart; count < status.nohandlers; count ++)
	{
		if (!ChannelPtr->isRadio)							
		{
			UpdatePriority(ChannelPtr,count,lowest,lowpos);

			if (ChannelPtr->sampleindex)					
			{
				if (ChannelPtr->handler->Status() == SMP_DONE)
				{
					ChannelPtr->Clean();

					if (!NewChannelPtr && !OldChannelPtr)			
						NewChannelPtr = ChannelPtr;					

					ChannelPtr->sampleindex = NULL;
				}
				else
				{
					if (	(ChannelPtr->worlditem == sampleitem)	
						&&  (ChannelPtr->sampleindex > StBlockPtr)	
						&&	(ChannelPtr->sampleindex < EndBlockPtr)	
						&&	!OldChannelPtr	)						
					{												
						OldChannelPtr = ChannelPtr;
						OldChannelPtr->Clean();
						OldChannelPtr->handler->End();
					}												
				}
			}
			else
			{
				if (!NewChannelPtr && !OldChannelPtr)
					NewChannelPtr = ChannelPtr;	 
			}
		}

		ChannelPtr++;
	}

	if (!NewChannelPtr && !OldChannelPtr)				
	{
		if (SamplePtr->priority <= lowest)
		{
			NewChannelPtr = &soundqueue[lowpos];				

			NewChannelPtr->Clean();

			NewChannelPtr->handler->End();				
		}
	}
	else
	{
		if (OldChannelPtr)
			NewChannelPtr = OldChannelPtr;
	}

	return(NewChannelPtr);
}

SLong	Sound::ClipVolume(SLong	maxvol, SLong	vol)
{
	if (vol < 0)
		vol = 0;

	if (vol > maxvol)
		vol = maxvol;

	return(vol);
}

SLong	Sound::ClipPan(SLong	pan)
{

	if (pan < -16383)
		pan = -16383;

	if (pan > 16383)
		pan = 16383;

	pan >>= 5;

	return(pan);
}

void	Sound::SoundInWorld(const COORDS3D& WPos, SLong	&vol, SLong& hdg)
{
	if (View_Point)
	{
		float	dx = Float(WPos.X - eyeWorld.X);
		float	dy = Float(WPos.Y - eyeWorld.Y);
		float	dz = Float(WPos.Z - eyeWorld.Z);
		float	cmDistanceSquared = dx*dx+dy*dy+dz*dz;
		double	mDistanceSquared = cmDistanceSquared * 0.0001;

		if (mDistanceSquared > 4.)
		{
 			SWord	boffang = Math_Lib.arctan(dx,dz);
 			boffang += eyeHdg;
 
 			hdg = boffang;
		}
		else
			hdg = 0;

		double	fvol = double(vol);

		if (mDistanceSquared > VOL_DISTUNITSQRD)
		{
			fvol *= VOL_DISTANCESQUAREDOVERVOLSCALE;
			fvol /= mDistanceSquared;

			vol = SLong(fastMath.DoubleToULong(fvol));
		}
		else
			vol >>= VOL_SCALE_SHIFT;

		RowanToPan(hdg);
	}
	else
	{
		hdg = 0;
		vol >>= VOL_SCALE_SHIFT;
	}
}

void	Sound::Update3d()
{
	int		count;
	SLong	pan;
	SLong	vol;
	SampleRec*	thissamp;										
	Bool	isused = FALSE;										
	ULong	TimeDiff;											
	SQueuePtr	ChannelPtr = soundqueue;						
	float		vx,vy,vz;
	mobileitem*	mitem;
	Coords3D*	pSoundPos;

	if (delindex < (MAXSAMPLES_LOADED-1))						
		delindex++;												
	else														
		delindex = 0;											

	for (count = 0; count < status.nohandlers; count++)			
	{
		thissamp = ChannelPtr->sampleindex;
		if (count >= freechannelstart)							
		{
			if (thissamp)
			{
				if (ChannelPtr->handler->Status() == SMP_PLAYING)
				{
					if (ChannelPtr->GameSound)
					{
						vol = ChannelPtr->playingvolume;
						if (ChannelPtr->worlditem)
							pSoundPos = &ChannelPtr->worlditem->World;
						else
							pSoundPos = &ChannelPtr->StaticPos;

						SoundInWorld(*pSoundPos,vol,pan);

						if (Save_Data.hardwareconfig[HW_3DSOUND])
						{
							if (!vol)
								ChannelPtr->playingpriority+=PRIORITYFACTOR;

							vx = vy = vz = 0.f;

							vol = ChannelPtr->playingvolume;
							if (ChannelPtr->worlditem)
							{
#ifndef	_NOVELOCITY_
								if (ChannelPtr->worlditem->Status.size >= MOBILESIZE)
								{
									mitem = MobileItemPtr(ChannelPtr->worlditem);
									vx = float(mitem->vel_x)*VEL_SCALE;
									vy = float(mitem->vel_y)*VEL_SCALE;
									vz = float(mitem->vel_z)*VEL_SCALE;
								}
#endif
							}

							ChannelPtr->handler->Set3DSource(SubjectStruc(	*pSoundPos,
																			vx, vy, vz,
																			vol >> VOL_SCALE_SHIFT,
																			MIN_DISTANCE,
																			MAX_DISTANCE	)	);
						}
						else
						{
							if (vol)				
							{
								pan = ClipPan(pan);

								ClipVolume(vol);

								ChannelPtr->handler->SetPan(pan);
				    			ChannelPtr->handler->SetVolume(vol);
							}
							else
								ChannelPtr->playingpriority+=PRIORITYFACTOR;	
						}
					}
					else
					{
						if (Save_Data.hardwareconfig[HW_3DSOUND])
						{
							vol = ChannelPtr->playingvolume;

							vx = vy = vz = 0.f;
							if (ChannelPtr->worlditem)
							{
								pSoundPos = &ChannelPtr->worlditem->World;
#ifndef	_NOVELOCITY_
								if (ChannelPtr->worlditem->Status.size >= MOBILESIZE)
								{
									mitem = MobileItemPtr(ChannelPtr->worlditem);
									vx = float(mitem->vel_x)*VEL_SCALE;
									vy = float(mitem->vel_y)*VEL_SCALE;
									vz = float(mitem->vel_z)*VEL_SCALE;
								}
#endif
							}
							else
							{
								pSoundPos = &eyeWorld;
								vx = float(eyeVelocity.X)*VEL_SCALE;
								vy = float(eyeVelocity.Y)*VEL_SCALE;
								vz = float(eyeVelocity.Z)*VEL_SCALE;
							}

							ChannelPtr->handler->Set3DSource(SubjectStruc(	*pSoundPos,
																			vx, vy, vz,
																			vol >> VOL_SCALE_SHIFT,
																			MIN_DISTANCE,
																			MAX_DISTANCE	)	);
						}
					}
				}
				else
				{
					thissamp = NULL;								
					ChannelPtr->sampleindex = NULL;					
				}
			}
		}
		else
		{
			if (ChannelPtr->handler->Status() == SMP_PLAYING)
				ChannelPtr->handler->Set3DSource(SubjectStruc(	eyeWorld,
																float(eyeVelocity.X)*VEL_SCALE,
																float(eyeVelocity.Y)*VEL_SCALE,
																float(eyeVelocity.Z)*VEL_SCALE,
																0,
																MIN_DISTANCE,
																MAX_DISTANCE	)	);
		}

		if (thissamp == &thesample[delindex])					
			isused = TRUE;										

		ChannelPtr++;											
	}

	if (!isused)												
		DeleteSample(delindex);									
}

void	Sound::HaltItemSound(ItemBasePtr	sampleitem)
{
	int	count;
	SQueuePtr	ChannelPtr;

	if ((Save_Data.vol.sfx != 0) && sampleitem)
		for (count = 1; count < status.nohandlers; count++)
		{
			ChannelPtr = &soundqueue[count];
			if ((ChannelPtr->worlditem == sampleitem) && ChannelPtr->GameSound)
			{
				ChannelPtr->StaticPos = ChannelPtr->worlditem->World;
				ChannelPtr->worlditem = NULL;
				ChannelPtr->looping = FALSE;
			}
		}
}

void	Sound::PlaySettings(SQueuePtr	ChannelPtr, SLong	vol, SLong	pan)
{
	SetPriority(ChannelPtr,vol);

	if (Save_Data.hardwareconfig[HW_3DSOUND])
	{
		ChannelPtr->handler->SetVolume(vol);
		ChannelPtr->handler->Set3DSource(*theSubject);
	}
	else
	{
		pan = ClipPan(pan);

		ChannelPtr->handler->SetPan(pan);
		ChannelPtr->handler->SetVolume(vol);
	}
}

void	Sound::SetUpSample(SQueuePtr ChannelPtr, SampleRec* SamplePtr, SLong	maxvol, SLong	vol, SLong	pan, ItemBasePtr	sampleitem, const float startscale)
{
	HSAMPLE		theHandler;
	UByte		isloop = FALSE;

	if (	(SamplePtr > &thesample[GetIndex(FIL_SFX_LOOP_FX_START)])
		&&	(SamplePtr < &thesample[GetIndex(FIL_SFX_LOOP_FX_END)])	)
		isloop = TRUE;

	theHandler = ChannelPtr->handler;

	ChannelPtr->sampleindex = SamplePtr;
	ChannelPtr->playingvolume = maxvol;							
	ChannelPtr->worlditem = sampleitem;							
	ChannelPtr->GameSound = TRUE;								
	ChannelPtr->looping = isloop;								
	ChannelPtr->highPriority = false;

	if (!sampleitem)											
 		ChannelPtr->GameSound = FALSE;

	void*	sample_ptr = SamplePtr->dataptr;
	int		sample_length;

	if (startscale > 0.f)
	{
		int	initlength = SamplePtr->datasize;
		int	onzlength = initlength >> 1;

		initlength -= (initlength - (onzlength<<1));

		sample_length = int(fastMath.DoubleToULong(double(1.f-startscale)*double(initlength)));
		
		onzlength = sample_length >> 1;
		sample_length -= (sample_length - (onzlength<<1));

		sample_ptr = (void*)(UByteP(sample_ptr) + (initlength - sample_length));
	}
	else
		sample_length = SamplePtr->datasize;
	
	if (theHandler->LoadBuffer(SamplePtr->wavheader->data,sample_ptr,sample_length))
	{
		PlaySettings(ChannelPtr,vol,pan);
																
		if ((ChannelPtr != EngineSound.ChanPtr) || EngineSound.Dying)
		{														
			if (isloop)
				theHandler->SetLooping(2);
		}														
 	}															
 	else														
 		reporterror(2);											
}

void 	Sound::PlaySample(FileNum	thefile, ItemBasePtr	sampleitem, SLong	vol)
{
#ifndef	_NOSOUNDIN3D_
	SQueuePtr	ChannelPtr;										
	SQueuePtr	OldChannelPtr;									
	SLong	thevol;												
	int		thepan;												
	SampleRec*	SamplePtr;

	if (allowedsamples)											
	{
		SamplePtr = LoadSample(thefile);
		if (SamplePtr)
		{
			thevol = (SamplePtr->samplevolume * vol) >> 7;		
			vol = thevol;										

			thepan = SoundInWorld(ItemPtr(sampleitem),thevol);

			if (thevol)
			{
				ChannelPtr = FindFreeHandler(SamplePtr,sampleitem,OldChannelPtr);
				if (ChannelPtr)											
				{
					allowedsamples--;

					SetUpSample(ChannelPtr,SamplePtr,vol,thevol,thepan,sampleitem);

					ChannelPtr->handler->Play();
				}
			}
		}
	}
#endif
}

void 	Sound::PlaySample(FileNum	thefile, SLong	vol, SLong	pan)
{
#ifndef	_NOSOUNDIN3D_
	SQueuePtr	ChannelPtr;										
	SQueuePtr	OldChannelPtr;									
	SampleRec*	SamplePtr;

	if (allowedsamples)											
	{
		SamplePtr = LoadSample(thefile);
		if (SamplePtr)
		{
			SLong	useVol = (SamplePtr->samplevolume * vol) >> 7;

			SoundInWorld(ItemPtr(NULL),useVol);

			ChannelPtr = FindFreeHandler(SamplePtr,NULL,OldChannelPtr);
			if (ChannelPtr)											   
			{
				allowedsamples--;									   
				SetUpSample(ChannelPtr,SamplePtr,vol,useVol,pan,NULL);

				ChannelPtr->handler->Play();
			}
		}
	}
#endif
}
		
void	Sound::OverrideSample(SQueuePtr ChannelPtr, FileNum	thefile, SLong	vol, SLong	pan,SLong	newfreq)
{
	SampleRec*	SamplePtr = LoadSample(thefile);

	if (SamplePtr && ChannelPtr)									
	{
		SLong	thevol = vol;
		HSAMPLE	theHandle = ChannelPtr->handler;

		if (theHandle->Status() == SMP_PLAYING)
			theHandle->Stop();

		SoundInWorld(ItemPtr(NULL),thevol);

		SetUpSample(ChannelPtr,SamplePtr,vol,thevol,pan,NULL);		
	
		if (newfreq > -1)
		{
			theHandle->SetFrequency(newfreq);
			theHandle->SetLooping(0);
		}

		theHandle->Play();
	}
}

void	Sound::StopSample(FileNum	thefile, ItemBasePtr	sampleitem)
{
	int	count;
	int	spos = GetIndex(thefile);
	int	lastpos = GetIndex(FIL_SFX_LASTSOUND);
	SQueuePtr	ChannelPtr = soundqueue;						

	if ((spos >= 0) && (spos < lastpos))						
	{
		SampleRec*	SamplePtr = &thesample[spos];
		if (sampleitem)
		{	
			for (count = 0; count < status.nohandlers; count++)	
			{													
				if (	(ChannelPtr->sampleindex == SamplePtr)	
					&&	(ChannelPtr->worlditem == sampleitem) )	
					HardStop(ChannelPtr);						
																
				ChannelPtr++;									
			}													
		}
		else
		{
			for (count = 0; count < status.nohandlers; count++)	
			{													
				if (ChannelPtr->sampleindex == SamplePtr)		
					HardStop(ChannelPtr);						
																
				ChannelPtr++;									
			}													
		}
	}
}

bool	Sound::SamplePlaying(FileNum	theFile)
{
	bool		retval = false;

	if (theFile != FIL_NULL)
	{
		SQueuePtr	ChannelPtr = soundqueue;
		SampleRec*	SamplePtr = &thesample[GetIndex(theFile)];

		for (int count = 0; count < status.nohandlers; count++)	
		{													
			if (	(ChannelPtr->sampleindex == SamplePtr)	
				&&	(ChannelPtr->handler->Status() == SMP_PLAYING)	)
			{
				retval = true;
				break;
			}
			
			ChannelPtr++;													
		}
	}

	return retval;
}

void	Sound::HardStop(SQueuePtr	ChannelPtr)
{
	if (dig)													
	{
 		if (ChannelPtr->handler->Status() == SMP_PLAYING)
			ChannelPtr->handler->End();				

		if (ChannelPtr == EngineSound.ChanPtr)					
		{
			EngineSound.Playing = FALSE;						
			if (EngineSound.SubChanPtr->handler->Status() == SMP_PLAYING)
				EngineSound.SubChanPtr->handler->End();	
		}

		ChannelPtr->Clean();
	}
}

void	Sound::UpdateEngine()
{
	if (EngineSound.isInitialised)								
	{
		if (EngineSound.CurrentFile != FIL_NULL)
		{
			SLong		NewFreq = EngineSound.Freq;						
			SLong		SubFreq = EngineSound.SubHarmonicFreq;						

			if (thesample[GetIndex(EngineSound.CurrentFile)].blockptr && !EngineSound.Changed)
			{
				SLong	thewindvol = EngineSound.WindVolume >> VOL_SCALE_SHIFT;
				SLong	themainvol = EngineSound.SubHarmonicVolume >> VOL_SCALE_SHIFT;
				SLong	therumblevol = EngineSound.RumbleVolume >> VOL_SCALE_SHIFT;

				if (EngineSound.Playing)								
				{
					if (EngineSound.IsJet)
						EngineSound.SubChanPtr->handler->SetFrequency(NewFreq);
					else
					{
						EngineSound.SubChanPtr->handler->SetFrequency(SubFreq);
						EngineSound.ChanPtr->handler->SetFrequency(NewFreq);
					}

					ClipVolume(therumblevol);
					ClipVolume(themainvol);

					EngineSound.SubChanPtr->handler->SetVolume(themainvol);
																				
					EngineSound.ChanPtr->handler->SetVolume(therumblevol);
				}
				else
				{
					ClipVolume(thewindvol);

					EngineSound.ChanPtr->handler->SetVolume(thewindvol);
				}
			}
			else
			{
				if (EngineSound.Playing)								
				{
					if (EngineSound.IsJet)
					{
						OverrideSample(	EngineSound.ChanPtr,				
										EngineSound.CurrentFile,			
										EngineSound.RumbleVolume,			
										0,									
										CUR_SAMP_VAL);

						OverrideSample(	EngineSound.SubChanPtr,
										EngineSound.CurrentSubFile,
										EngineSound.SubHarmonicVolume,
										0,
										NewFreq);
					}
					else
					{
						OverrideSample(	EngineSound.ChanPtr,				
										EngineSound.CurrentFile,	
										EngineSound.RumbleVolume,
										0,					
										NewFreq);
						
						OverrideSample(	EngineSound.SubChanPtr,
										EngineSound.CurrentSubFile,
										EngineSound.SubHarmonicVolume,
										0,
										SubFreq);
					
					}
				}
				else							
					OverrideSample(	EngineSound.ChanPtr,				
									EngineSound.CurrentFile,			
									EngineSound.WindVolume,				
									0,									
									CUR_SAMP_VAL);
			}
		}
	}
	EngineSound.Changed = FALSE;					
}

void	Sound::PlayEngine(AirStrucPtr	ac, EngineInfo&	leftengine,EngineInfo&	rightengine)
{
#ifndef	_NOSOUNDIN3D_
	if (Save_Data.vol.sfx && EngineSound.Volume)					
	{
		SLong	Maxvol = EngineSound.Volume;						
		SLong	RumbleVol;
		SLong	wvol;												
		FileNum	newSound,newSound2;
		ClassPtr	classtype = ac->classtype;
		SLong		rpm = (leftengine.rpm_engine + rightengine.rpm_engine)>>1;
		SLong		thrustp = (leftengine.power + rightengine.power)>>1;
		SLong		CockpitNobble = (leftengine.cockpitnobble + rightengine.cockpitnobble)>>1;
		SLong		rpm_max = classtype->maxrpm;
		SLong		rpm_min = classtype->minrpm;
		SLong		vel = leftengine.velocity / 10000;

		EngineSound.WindVolume = (vel * Maxvol)/400;

		EngineSound.isInitialised = TRUE;
		EngineSound.StarterMotorFile = FIL_NULL;
		EngineSound.engineStarted = true;

		if (CockpitView)
		{
			if (CockpitNobble)
			{
				SLong	wVx,wVy,wVz;
				SLong	wTotVel255units;
				float	fTotVel;
				if (MissManCampSky().GetWind(ac->World.Y,wVx,wVy,wVz))
				{
					float	fwVx = float(wVx - ac->vel_x);
					float	fwVz = float(wVz - ac->vel_z);

					fTotVel = fastMath.FastSqrt(fwVx*fwVx + fwVz*fwVz);
				}
				else
					fTotVel = ac->vel_;

				fTotVel = (fTotVel * 255.) / float(ac->classtype->maxdivevel);

				fastMath.FloatToInt(&wTotVel255units,fTotVel);

				wvol = (Maxvol * CockpitNobble * wTotVel255units)/(255*255);			
				if (wvol > Maxvol)
					wvol = Maxvol;
			}
			else
				wvol = 0;

			EngineSound.CockpitWind = wvol;
			if (CockpitNobble < 192)
				EngineSound.InCockpit = TRUE;
			else
				EngineSound.InCockpit = FALSE;
		}
		else
		{
			EngineSound.InCockpit = FALSE;
			if (EngineSound.CockpitWind)
				StopSample(FIL_SFX_WIND_COCKPIT_LOOP);

			EngineSound.CockpitWind = 0;
		}

		if (EngineSound.Dying == FALSE)
		{
			EngineSound.Playing = TRUE;							

			if (!EngineSound.InCockpit)							
			{
				newSound = FileNum(classtype->enginesnd + 1);
				newSound2 = FileNum(classtype->enginesubsnd + 1);
			}
			else												
			{
				newSound = classtype->enginesnd;
				newSound2 = classtype->enginesubsnd;				
			}

			if (leftengine.rpm_starter)
			{
				EngineSound.StarterMotorFile = FileNum(classtype->enginestartsnd + 1);
				newSound2 = EngineSound.StarterMotorFile;
			}

			if (	(newSound != EngineSound.CurrentFile)
				||	(newSound2 != EngineSound.CurrentSubFile)	)
				EngineSound.Changed = TRUE;						

			if (thrustp < 0)	thrustp = 0;					
			if (thrustp >= 255)	thrustp = 256;					

			if (EngineSound.IsJet)
			{
				rpm -= 3975;
				EngineSound.Freq = CUR_SAMP_VAL + (5000.*float(rpm)*sampRateScale/3975);

				RumbleVol = Maxvol - (Maxvol/16);
				EngineSound.SubHarmonicVolume = Maxvol / 4;				
				EngineSound.CurrentSubFile = (FileNum) (newSound + 2);	


				EngineSound.RumbleVolume = (RumbleVol * thrustp)>>8;	
			}
			else
			{
				SLong	newfreq;
				SLong	avrpm = (rpm_max+rpm_min)>>1;
				SLong	rumblevol = (Maxvol*3)>>2;
				SLong	mainvol = Maxvol>>1;
				SLong	rpm_thresh = rpm_min>>1;

				newfreq = (float(rpm-avrpm)*5000.*sampRateScale)/(rpm_max-rpm_min);
				newfreq += CUR_SAMP_VAL;

				EngineSound.SubHarmonicFreq = newfreq;
				if (rpm < rpm_min)
				{
					EngineSound.engineStarted = false;
					EngineSound.SubHarmonicVolume = (mainvol*rpm)/rpm_min;
				}
				else
					EngineSound.SubHarmonicVolume = mainvol;

				if (leftengine.rpm_starter)
				{
					SLong	theVol =  thesample[GetIndex(newSound2)].samplevolume;
					SLong	newVol = (theVol * leftengine.rpm_starter)/rpm_thresh;

					if (newVol > theVol)
						newVol = theVol;

					if (leftengine.rpm_starter > rpm_min)
						EngineSound.SubHarmonicFreq = CUR_SAMP_VAL + (3000.*sampRateScale);
					else
						EngineSound.SubHarmonicFreq = CUR_SAMP_VAL + ((float(leftengine.rpm_starter)*3000.*sampRateScale)/rpm_min);

					EngineSound.SubHarmonicVolume = newVol;
					EngineSound.RumbleVolume = 0;
				}
				else
				{
					EngineSound.Freq = newfreq;
					EngineSound.RumbleVolume = (rumblevol*thrustp)>>8;
				}

				EngineSound.CurrentSubFile = newSound2;
			}

			EngineSound.CurrentFile = newSound;							

			if (diveBrakesOn)
			{
				if (vel > JERICO_VEL_MIN)
				{
					SLong	jericoVel = vel - JERICO_VEL_MIN;

					if (jericoVel < JERICO_SCALE)
						EngineSound.JericoVol = (jericoVel * Maxvol) / JERICO_SCALE;
					else
						EngineSound.JericoVol = Maxvol;

					EngineSound.JericoFreq = CUR_SAMP_VAL + (float(jericoVel<<4)*sampRateScale);
				}
				else
					EngineSound.JericoVol = 0;
			}
			else
				EngineSound.JericoVol = 0;
		}
																
		if (!EngineSound.WindVolume)							
			EngineSound.WindVolume = 1;							
	}
#endif
}

void	Sound::OverRevCheck()
{
	if (	EngineSound.isInitialised
		&&	Manual_Pilot.ControlledAC2
		&&	(Manual_Pilot.ControlledAC2->classtype->planetext == PT_JU87)	)
	{
		if ((EngineSound.JericoVol + EngineSound.JericoOn)>0)
		{
			SQueuePtr	ChannelPtr;									
			SQueuePtr	OldChannelPtr;								
			SampleRec*	SamplePtr;									
			SLong		vol = EngineSound.JericoVol;
			SLong		thevol;												

			SamplePtr = LoadSample(FIL_SFX_OVERREVVING_LOOP1);		
			if (SamplePtr)											
			{
				thevol = vol;

				SoundInWorld(ItemPtr(NULL),thevol);

				if ((thevol + EngineSound.JericoOn)>0)
				{
					ChannelPtr = FindFreeHandler(SamplePtr,NULL,OldChannelPtr,3);
					if (ChannelPtr)
					{
						SetUpSample(ChannelPtr,SamplePtr,vol,thevol,0,NULL);

						ChannelPtr->handler->SetLooping(3);
						ChannelPtr->looping = TRUE;
						ChannelPtr->handler->Play();

						EngineSound.JericoOn = true;
					}
					else
					{
						if (OldChannelPtr) 
						{
							if (OldChannelPtr->handler->Status()==SMP_PLAYING)
							{			
								if (thevol)
								{
									ClipVolume(thevol);
									OldChannelPtr->handler->SetVolume(thevol);

									if (Save_Data.hardwareconfig[HW_3DSOUND])
										OldChannelPtr->handler->Set3DSource(*theSubject);

									OldChannelPtr->handler->SetFrequency(EngineSound.JericoFreq);

									EngineSound.JericoOn = true;
								}
								else
								{
									EngineSound.JericoOn = false;

									OldChannelPtr->handler->End();
									OldChannelPtr->Clean();
								}
							}											
						}
					}
				}
			}
		}
	}
}

void	Sound::StopEngine(int	velocity)
{
	if (Save_Data.vol.sfx > 0)								
	{												
		HardStop(EngineSound.ChanPtr);						
		StopSample(FIL_SFX_OVERREVVING_LOOP1);		
		EngineSound.Playing = TRUE;							
		EngineSound.Dead = TRUE;							
		EngineSound.Dying = TRUE;
		EngineSound.engineStarting = false;
	}
}

void	Sound::PlayLooped(FileNum	thefile, ItemBasePtr	sampleitem, SLong	vol, UByte	looplength, Bool sound3d)
{
#ifndef	_NOSOUNDIN3D_
	SQueuePtr	ChannelPtr;									
	SQueuePtr	OldChannelPtr;								
	SampleRec*	SamplePtr;									
	SLong	thevol;											
	int	thepan;		

	SamplePtr = LoadSample(thefile);
	if (SamplePtr)
	{
		bool	highPriority = false;
		if (sampleitem == Manual_Pilot.ControlledAC2)
			highPriority = true;

		if (allowedsamples || highPriority)
		{
			thevol = (SamplePtr->samplevolume * vol) >> 7;		
			vol = thevol;										

			thepan = SoundInWorld(ItemPtr(sampleitem),thevol);

			if (thevol)
			{
				ChannelPtr = FindFreeHandler(SamplePtr,sampleitem,OldChannelPtr,looplength);
				if (ChannelPtr)					
				{
					allowedsamples--;							

					SetUpSample(ChannelPtr,SamplePtr,vol,thevol,thepan,sampleitem);
					ChannelPtr->handler->SetLooping(looplength);
					ChannelPtr->looping = true;
					ChannelPtr->GameSound = sound3d;
					ChannelPtr->handler->Play();

					ChannelPtr->highPriority = highPriority;
				}
			}
		}
	}
#endif
}

void	Sound::PlayLanded(ItemBasePtr	sampleitem, SLong	velocity, Bool skid)
{
#ifndef	_NOSOUNDIN3D_
	if (sampleitem==Persons2::PlayerSeenAC)
	{
		AircraftAnimData*	adptr = (AircraftAnimData*) MobileItemPtr(sampleitem)->Anim;
		adptr->justlanded = 1;

		SQueuePtr	ChannelPtr;										
		SQueuePtr	OldChannelPtr;									
		SampleRec*	SamplePtr;										
		int	vol;
		int	freq;
		SLong	thevol;

		if (allowedsamples)
		{
			allowedsamples--;										

			SamplePtr = LoadSample(FIL_SFX_LANDING_GRASS_LOOP);		
			if (SamplePtr)											
			{
				SLong	legtally = 0;
				SLong	maxvol = SamplePtr->samplevolume;			
				SLong	thisvol = SamplePtr->samplevolume;			

				if (!adptr->acleglowerl)							
					legtally++;

				if (!adptr->acleglowerr)							
					legtally++;

				if (!adptr->acleglowerf)							
					legtally++;

				if (!adptr->acleglowerb)							
					legtally++;

				maxvol *= legtally;
				maxvol /= 3;
				if (maxvol)
				{
					maxvol *= velocity;
					maxvol /= 7500;

					bouncecount = 100;
					vol = ClipVolume(thisvol,maxvol);				

					thevol = vol;
					SoundInWorld(ItemPtr(NULL),thevol);

					if (skid)										
					{

						SLong	skidvol = (128 * vol)/thisvol;		

						PlayOnce(FIL_SFX_TYRE_SCREECH1,sampleitem,skidvol);
					}

					if (thevol)										
					{
						ChannelPtr = FindFreeHandler(SamplePtr,sampleitem,OldChannelPtr);
						freq = CUR_SAMP_VAL + (vol/3);
						onground = TRUE;

						if (ChannelPtr)
						{
							SetUpSample(ChannelPtr,SamplePtr,vol,thevol,0,sampleitem);
							ChannelPtr->handler->SetLooping(4);
							ChannelPtr->looping = TRUE;
							ChannelPtr->handler->Play();
						}
						else
						{
							if (OldChannelPtr)							
							{
								if (OldChannelPtr->handler->Status()==SMP_PLAYING)
								{
									ClipVolume(thevol);

									OldChannelPtr->handler->SetVolume(thevol);
									OldChannelPtr->handler->SetFrequency(freq);
									if (Save_Data.hardwareconfig[HW_3DSOUND])
										OldChannelPtr->handler->Set3DSource(*theSubject);
								}											
							}
						}
					}
				}
			}
		}
	}
#endif
}

void	Sound::StopLanded()
{
	onground = FALSE;

	if (bouncecount > 0)
		bouncecount--;
}

void	Sound::PlayOnce(FileNum	thefile, ItemBasePtr	sampleitem, SLong	vol, FileNum	stsam, FileNum	endsam, float startscale)
{
#ifndef	_NOSOUNDIN3D_
	SQueuePtr	ChannelPtr;										
	SampleRec*	SamplePtr;										
	int			spos;
	int	stblock = 0;
	int	endblock = 0;
	SLong	thevol;												
	int	thepan;													

	SamplePtr = LoadSample(thefile);
	if (SamplePtr)
	{
		if (allowedsamples || (sampleitem == Manual_Pilot.ControlledAC2))
		{
			thevol = (SamplePtr->samplevolume * vol) >> 7;			
			vol = thevol;											

			spos = GetIndex(thefile);
			stblock = spos - 1;										
			endblock = spos + 1;									

			if (	(stsam != FIL_NULL)
				&&	(endsam != FIL_NULL)	)
			{
				stblock = GetIndex(stsam) - 1;
				endblock = GetIndex(endsam) + 1;
			}

			thepan = SoundInWorld(ItemPtr(sampleitem),thevol);

			if (thevol)													
			{
				SQueuePtr	OldChannelPtr;

				ChannelPtr = FindFreeHandlerOnce(SamplePtr,sampleitem,OldChannelPtr,stblock,endblock);
				if (ChannelPtr)			   
				{
					allowedsamples--;	   

					if (startscale > 1.f)	startscale = 1.f;

					SetUpSample(ChannelPtr,SamplePtr,vol,thevol,thepan,sampleitem,startscale);

					ChannelPtr->handler->Play();
				}
			}
		}
	}
#endif
}

void	Sound::PlayOnce(FileNum	thefile, int	vol, SLong thepan)
{
#ifndef	_NOSOUNDIN3D_
	SQueuePtr	ChannelPtr;										
	SampleRec*	SamplePtr;										
	int	spos;													
	int	stblock = 0;
	int	endblock = 0;
	ItemBasePtr	sampleitem = NULL;
	SLong	thevol;													

	SamplePtr = LoadSample(thefile);
	if (SamplePtr)
	{
		SQueuePtr	OldChannelPtr;

		spos = GetIndex(thefile);

		thevol = (SamplePtr->samplevolume * vol) >> 7;			
		vol = thevol;											

		SoundInWorld(ItemPtr(NULL),thevol);

		stblock = spos - 1;										
		endblock = spos + 1;									

		ChannelPtr = FindFreeHandlerOnce(SamplePtr,sampleitem,OldChannelPtr,stblock,endblock);
		if (ChannelPtr && allowedsamples)							
		{
			allowedsamples--;										

			RowanToPan(thepan);

			SetUpSample(ChannelPtr,SamplePtr,vol,thevol,thepan,sampleitem);

			ChannelPtr->handler->Play();
		}
		else
		{
			if (OldChannelPtr)						
			{
				if (OldChannelPtr->handler->Status() == SMP_PLAYING)
				{
					ClipVolume(thevol);
					OldChannelPtr->handler->SetVolume(thevol);

					if (Save_Data.hardwareconfig[HW_3DSOUND])
						OldChannelPtr->handler->Set3DSource(*theSubject);
					else
					{
						RowanToPan(thepan);
						OldChannelPtr->handler->SetPan(ClipPan(thepan));
					}
				}
			}
		}
	}
#endif
}

void	Sound::StopAll()
{
	int	qpos;

	if (dig)
	{
		for (qpos = 0; qpos < status.nohandlers; qpos ++)
			HardStop(&soundqueue[qpos]);
	}

	EngineSound.Dying = FALSE;									
	EngineSound.Dead = FALSE;									
	EngineSound.Playing = FALSE;								
	EngineSound.CurrentFile = FIL_NULL;							
	EngineSound.OldFile = FIL_NULL;								
	EngineSound.Freq = 8000;									
	EngineSound.SubHarmonicFreq = 8000;							
	EngineSound.SubHarmonicVolume = 1;							
	EngineSound.WindVolume = 1;									
	EngineSound.JericoVol = 0;								
	EngineSound.JericoFreq = MIN_SAMP_VAL;
	EngineSound.CockpitWind = 0;								
	EngineSound.InCockpit = TRUE;								
	EngineSound.RumbleVolume = 1;
	EngineSound.Changed = TRUE;
	EngineSound.isInitialised = FALSE;
	EngineSound.StarterMotorFile = FIL_NULL;
	EngineSound.engineStarting = false;
	EngineSound.JericoOn = false;
}

void	Sound::DeleteSample(FileNum	thefile)
{
	DeleteSample(GetIndex(thefile));
}

void	Sound::DeleteSample(SLong	spos)
{
	if ((spos >= 0) && (spos < MAXSAMPLES_LOADED))
	{
		if (thesample[spos].blockptr)
		{
			delete thesample[spos].blockptr;
			thesample[spos].blockptr = NULL;	
		}
	}
	else
		_Error.EmitSysErr("Bullpoop sample delete %d",spos);
}

void	Sound::FreeSamples()
{
	int	count;

	donePreLoad = false;

	if (dig == NULL)
		return;

	for (count = 0; count < MAXSAMPLES_LOADED; count ++)
	{
		if (thesample[count].blockptr)
		{
			delete thesample[count].blockptr;
			
			thesample[count].blockptr = NULL;	
		}

	}

	status.nosamples = 0;
}

void	Sound::FreeTunes()
{
	int	tuneno;

	if (mdi == NULL)
		return;

	for (tuneno = 0; tuneno < MAXTUNES; tuneno++)
	{
		if (tune[tuneno].blockptr)
		{
			#ifdef	__DOS__
			VMM_unlock(getdata(tune[tuneno].blockptr),tune[tuneno].size);
			#endif
			delete tune[tuneno].blockptr;

			tune[tuneno].blockptr = NULL;
		}

	}

	status.notunes = 0;
}

void	Sound::ShutDownSound()
{
	int		tuneno;
	int		count;
	SLong	result;

	StopAll();

	_SndFonts.KillSFont();

	FreeTunes();
	FreeSamples();

	ClearSoundQueue();

	wavetable.blockptr = NULL;
	mdi->Close(&mdi);

	if (	dig
		&& (volumeDesktop != VOL_NOTSET)	)
		dig->SetVolumeDirect(volumeDesktop);

	dig->Close(&dig);
	timer = NULL;
	delete []thesample;
	thesample = NULL;
	if (themusicsample)
		delete []themusicsample;
	themusicsample=NULL;

	delete theSubject;
	delete theListener;

	theSubject = NULL;
	theListener = NULL;
}

void	Sound::GamePaused()
{
}

void	Sound::ResetSoundFlags()
{
	EngineSound.Dying = FALSE;
	EngineSound.Dead = FALSE;
	EngineSound.Playing = FALSE;
	EngineSound.IsJet = FALSE;
	EngineSound.CurrentFile = FIL_NULL;
	EngineSound.OldFile = FIL_NULL;
	EngineSound.Freq = 8000;
	EngineSound.SubHarmonicFreq = 8000;
	EngineSound.SubHarmonicVolume = 1;
	EngineSound.WindVolume = 1;
	EngineSound.JericoVol = 0;
	EngineSound.JericoFreq = MIN_SAMP_VAL;
	EngineSound.CockpitWind = 0;
	EngineSound.InCockpit = TRUE;
	EngineSound.RumbleVolume = 1;
	EngineSound.Changed = TRUE;
	EngineSound.isInitialised = FALSE;
	EngineSound.StarterMotorFile = FIL_NULL;
	EngineSound.engineStarting = false;
	EngineSound.JericoOn = false;

	canplaynothing = FALSE;

	inprefs = FALSE;

	onground = FALSE;
	bouncecount = 0;
	delindex = 0;
	allowedsamples = 1;
	boffcount = 0;
	CockpitView = TRUE;

	lastBuffetVol = 0;

	diveBrakesOn = false;

	ambientCnt = 0;
}

void	Sound::ResetMidiFlags()
{
	request.activated = INT_NULL;
	request.wait = FALSE;
	request.todiscard = FALSE;
	request.killnow = FALSE;
	request.alonetuneno = NULL;
	request.mainstopped = FALSE;
	request.musictimeout = 0;
	incombat = FALSE;
	request.CurrentTrack = 0;
	Mood = MOOD_NEUTRAL;

	request.forcestop = 0;
}

Bool	Sound::InitUI(intptr_t	wind)
{
	Bool	theresult = FALSE;
#ifndef _NO_Sound_AUDIO_
 	if (dig)
		StopAll();
	
 	if (NewDigitalDriver(NOM_SAMP_VAL,4,TRUE,false))
 	{
 		theresult = TRUE;

		SetVolumes(FALSE);
 	}
#endif

	ambientCnt = 0;

	return(theresult);
}

Bool	Sound::Init3D()
{
	Bool	theresult = FALSE;
#ifndef _NO_Sound_AUDIO_

	wasWindy = false;

	if (NewDigitalDriver(MAX_SAMP_VAL,CHANNELS_MAX,FALSE,bool(Save_Data.hardwareconfig[HW_3DSOUND])))
	{
		SetVolumes(FALSE);
		theresult = TRUE;
 	}
#endif
	playingMiller = false;

	ambientCnt = 0;

	return(theresult);
}

void	Sound::SetGlobalVolumes(int	sfxvol, int	midivol, int	engvol, int	smackervol, Bool	saveset)
{
	int	spos;
	TuneStrucP	TunePtr;

	inprefs = TRUE;

	if (dig)
	{
		if (sfxvol > -1)
		{
 			if (sfxvol)
				dig->SetMasterVolume(VOL_TOP_CLIP);

			Save_Data.vol.sfx = sfxvol;
		}

		if (engvol > -1)
			EngineSound.Volume = (EngineSound.VolLoaded * engvol) >> 7;
		else
			EngineSound.Volume = 0;

		if (smackervol > -1)
		 	thesmackervol = smackervol;
	}
	else
		Save_Data.vol.sfx = 0;

	if (mdi)
	{
		if (midivol > -1)
		{
			if (!saveset)
			{
				if (midivol == 0)
				{
					DiscardMusic();
					Save_Data.vol.music = 0;
				}
				else
				{
					Save_Data.vol.music = midivol;

					TunePtr = LoadTune(FIL_MUSIC_OBJECTIVE_FAILED);
					if (TunePtr)
					{
						if (!mdi->Playing())
							request.alonetuneno = NULL;
					}
				}
			}

			mdi->SetMasterVolume((midivol*VOL_TOP_CLIP)/125);
		}
	}
	else
		Save_Data.vol.music = 0;
}

void	Sound::GetSampleVolumes()
{
	int			novolumes=0;
	int			count;
	SLongP		volptr;
	fileblock*	theblock = new fileblock (FIL_SFX_VOLUMES);
	if (theblock)
	{
		volptr = (SLongP) getdata(theblock);
		novolumes = *volptr;
		volptr++;
		if (novolumes > MAXSAMPLES)
			novolumes = MAXSAMPLES;
		thesample = new SampleRec[novolumes];
		if (thesample)
		{
			MAXSAMPLES_LOADED = novolumes;
			count = 0;
			SLong	maxvol,boost;
			do
			{
				maxvol = *volptr++;
				boost = *volptr++;
				maxvol *= boost;
				maxvol /= 100;
				thesample[count++].samplevolume = maxvol;
			}
			while (count < novolumes);
			EngineSound.VolLoaded = 32768;
		}
		else
			Save_Data.vol.sfx = 0;
		delete theblock;
	}
	else
		Save_Data.vol.sfx = 0;
}												

void	Sound::SetDirectSoundWindow(uintptr_t	newwin)
{
	if (dig)
	{

	}
}

void	Sound::SetCompressedDLS(TuneStrucP TunePtr, void*	ptr, SLong	size)
{
}

void	Sound::SetUncompressedDLS(TuneStrucP TunePtr, void* ptr, SLong	size)
{
}

void	Sound::SetXMidi(TuneStrucP	TunePtr)
{
}

void	Sound::SetDLS(TuneStrucP	TunePtr)
{
	if (TunePtr->dlsPtr)
	{
		SLong		result, size;
		void		*tmpptr;
		SLong		*headptr;
		int			count;
		UWord		noforms = 0;
		SLong		header;
		HSEQUENCE	tmphandle = NULL;

		noforms = TunePtr->nosequences;
		if (TunePtr->ttype == T_independent)
		{
			tmphandle = tune[GetIndex(FIL_MUSIC_MAIN)].DLSsequence[0];
			if (tmphandle == NULL)
				LoadTune(FIL_MUSIC_MAIN);				
			tmphandle = tune[GetIndex(FIL_MUSIC_MAIN)].DLSsequence[0];
		}
		else
		{
		}

		for (count = 0; count < noforms; count ++)
		{
			TunePtr->DLSsequence[count] = tmphandle;		
		}
	}
}

void	Sound::SetCockpit(Bool	thecock)
{
	CockpitView = thecock;
}

void	Sound::SetVP(mobileitem *vp)
{
	View_Point = vp;
}

void	Sound::PlayWind()
{
#ifndef	_NOSOUNDIN3D_
	if (Save_Data.vol.sfx != 0)
	{
		SQueuePtr	ChannelPtr;								   
		SQueuePtr	OldChannelPtr;							   
		SampleRec*	SamplePtr;								   
		int			vol;
		SLong		thevol;											   

		SamplePtr = LoadSample(FIL_SFX_WIND_COCKPIT_LOOP);	   
		if (SamplePtr)										   
		{
			vol = EngineSound.CockpitWind;	
			
			thevol = vol;
			SoundInWorld(ItemPtr(NULL),thevol);

			if (thevol || wasWindy)
			{
				ChannelPtr = FindFreeHandler(SamplePtr,NULL,OldChannelPtr,3);
				if (ChannelPtr)
				{
					wasWindy = true;

					SetUpSample(ChannelPtr,SamplePtr,vol,thevol,0,NULL);

					ChannelPtr->handler->SetLooping(3);
					ChannelPtr->looping = TRUE;
					ChannelPtr->handler->Play();
				}
				else
				{
					if (OldChannelPtr)				
					{
						if (OldChannelPtr->handler->Status() == SMP_PLAYING)
						{
							if (Save_Data.hardwareconfig[HW_3DSOUND])
								OldChannelPtr->handler->Set3DSource(*theSubject);

							if (thevol)
							{
								wasWindy = true;

								ClipVolume(thevol);

			 					OldChannelPtr->handler->SetVolume(thevol);
							}
							else
							{
								wasWindy = false;

								OldChannelPtr->handler->End();
								OldChannelPtr->sampleindex = NULL;							
								OldChannelPtr->looping = FALSE;							
								OldChannelPtr->worlditem = NULL;							
 								OldChannelPtr->GameSound = FALSE;
							}
						}
					}
				}
			}
		}
	}
#endif
}

void	Sound::PlayFlyAway(ItemBasePtr	sampleitem)
{
	if (Save_Data.vol.sfx)
	{
		if (EngineSound.CurrentFile < FIL_SFX_LOOP_FX_START)
		{
			StopEngine();

			if (AirStrucPtr(sampleitem)->nationality == NAT_RAF)
				_Miles.PlayOnce(FIL_SFX_FLYBY_SLOW_RAF,sampleitem,GetEngineVol(),FIL_NULL,FIL_NULL,.31149);
			else
				_Miles.PlayOnce(FIL_SFX_FLYBY_SLOW_LUF,sampleitem,GetEngineVol(),FIL_NULL,FIL_NULL,.31169);
		}
	}
}

Bool	Sound::SampleFinished(UByteP	QueuePtr, bool hipriset)
{
	Bool		retval = FALSE;

	if (dig)								
	{
		SQueuePtr	ChannelPtr = (SQueuePtr) QueuePtr;
		if (ChannelPtr)
		{
			if (	(ChannelPtr->handler->Status() == SMP_DONE)
				||	hipriset											)
			{
				if (hipriset)
					ChannelPtr->handler->End();

				ChannelPtr->sampleindex = NULL;						
				ChannelPtr->playingvolume = 0;							
				ChannelPtr->worlditem = NULL;							
				ChannelPtr->GameSound = FALSE;								
				ChannelPtr->looping = FALSE;
				ChannelPtr->isRadio = FALSE;

				retval = TRUE;
			}
		}
	}

	return(retval);
}

UByteP	Sound::PlaySampleRadio(UByteP	DataPtr, int Size, SWord volscale, int Frequency, int noBits)
{
	SQueuePtr	ChannelPtr=NULL;
	if (dig)													
	{
		if (Save_Data.vol.rchat)								
		{														
			ChannelPtr = FindFreeRadioHandler();				
			if (ChannelPtr)										
			{
				SWord	theVol = (volscale * Save_Data.vol.rchat)>>(7-VOL_SCALE_FROM_PREFS);

				ChannelPtr->sampleindex = NULL;						
				ChannelPtr->playingvolume = 0;							
				ChannelPtr->worlditem = NULL;							
				ChannelPtr->GameSound = FALSE;								
				ChannelPtr->isRadio = TRUE;								
				ChannelPtr->looping = FALSE;

				if (ChannelPtr->handler->LoadBuffer(DIG_F_MONO_8,(void*)DataPtr,Size))
				{
					ChannelPtr->handler->SetFrequency(Frequency);
					ChannelPtr->handler->SetVolume(theVol);
					if (View_Point)
					{
						SLong	vx,vy,vz;
						GetEyeVelocity(vx,vy,vz);
						ChannelPtr->handler->Set3DSource(SubjectStruc(eyeWorld,float(vx)*VEL_SCALE,float(vy)*VEL_SCALE,float(vz)*VEL_SCALE,theVol,MIN_DISTANCE,MAX_DISTANCE));
					}

					ChannelPtr->handler->Play();
				}
			}
		}
	}

	return((UByteP)ChannelPtr);
}

void	Sound::DisableAll()
{
	StopAll();
	DiscardMusic();
}

void	Sound::KillAll()
{
	StopAll();
	DiscardMusic();

	FreeSamples();
	ResetSoundFlags();
	ResetMidiFlags();
}

void	Sound::SetVolumes(Bool goinginto3d)
{
	int	FreeChannelStartWithRadio = 1;
	int	FreeChannelRadio = 0;

	allowedsamples = status.nohandlers / 3;
	if (goinginto3d)
	{
		if ((Save_Data.vol.sfx >= 0) && (Save_Data.vol.sfx < 128) && IsEnabled(SOUND_DIGITAL))
		{
			dig->SetMasterVolume((Save_Data.vol.sfx*VOL_TOP_CLIP)/125);

			if (!donePreLoad)
			{
				donePreLoad = true;
				PreLoadSFX();
			}

			if (!donePreLoadRadio_3D && !_Replay.Playback)
			{
				if (!PreLoadRadioChatter())
				{
					Save_Data.vol.rchat = 0;
				}
				else
				{
					donePreLoadRadio_3D = true;
				}
			}
		}
		else
		{
			Save_Data.vol.sfx = 0;
			Save_Data.vol.rchat = 0;
		}

		FreeChannelStartWithRadio = 3;
		FreeChannelRadio = 2;
	}
	else
	{

		if (Save_Data.vol.uisfx || Save_Data.vol.rchat)
 			dig->SetMasterVolume(VOL_TOP_CLIP);

		if (	(Save_Data.vol.uisfx < 0)
			||	(Save_Data.vol.uisfx > 127)
			|| !IsEnabled(SOUND_DIGITAL)	)
			Save_Data.vol.uisfx = 0;
	}

	if ((Save_Data.vol.music >= 0) && (Save_Data.vol.music < 128) && IsEnabled(SOUND_MIDI))
	{
		mdi->SetMasterVolume((Save_Data.vol.music*VOL_TOP_CLIP)/125);

		if (havePercussion==true)
		{
			if (goinginto3d)
			{
				if (IsEnabled(SOUND_DIGITAL))
				{
					if (PreLoadMusicSamples())
					{
						if (Save_Data.vol.sfx)
						{
							percvolscale = (Save_Data.vol.music<<8)/Save_Data.vol.sfx;
							if (percvolscale > 256)
								percvolscale = 256;
						}
						else
						{
							percvolscale = 256;
							dig->SetMasterVolume((Save_Data.vol.music*VOL_TOP_CLIP)/125);
						}

						if (setPercussion)
						{
							setPercussion = FALSE;
						}
					}
				}
			}
			else
				DeleteMusicSamples();
		}
	}
	else
		Save_Data.vol.music = 0;

	if (IsEnabled(SOUND_DIGITAL))
		EngineSound.Volume = (EngineSound.VolLoaded * Save_Data.vol.engine) >> 7;
	else
		EngineSound.Volume = 0;

	if (Save_Data.vol.rchat)									
		freechannelstart = FreeChannelStartWithRadio;
	else														
		freechannelstart = FreeChannelStartWithRadio-1;									

	channel_radiochatter = FreeChannelRadio;									
	channel_percussion = FreeChannelRadio+1;										
	if (havePercussion)											
		freechannelstart++;										

	thesmackervol = Save_Data.vol.anim;
}

Bool	Sound::IsEnabled(SoundType	theSound)
{
	Bool	retval = FALSE;
	switch (theSound)
	{
	case SOUND_DIGITAL:
	{
		if (dig)	retval = TRUE;
	}
	break;
	case SOUND_MIDI:
	{
		if (mdi)	retval = TRUE;
	}
	break;
	case SOUND_RADIO:
	{
		if (rchatter_allowed)	retval = TRUE;
	}
	break;
	}

	return(retval);
}

void	Sound::SetEngine()
{
	if (Manual_Pilot.ControlledAC2)
	{
		if (Manual_Pilot.ControlledAC2->fly.pModel->EngineList->Type == ET_PISTON)
			EngineSound.IsJet = FALSE;
		else
			EngineSound.IsJet = TRUE;
	}
}

void	Sound::ProcessInterfaceSpot()
{
 	allowedsamples = status.nohandlers / 3;
}

void	Sound::InitSoundFonts()
{
}

void	Sound::PlayBuffet(SLong vol, SLong thepan)
{
#ifndef	_NOSOUNDIN3D_
	if (vol || lastBuffetVol)
	{
		SampleRec*	SamplePtr = LoadSample(FIL_SFX_SPRING1);
		if (SamplePtr)
		{
			SQueuePtr	ChannelPtr;										
			SQueuePtr	OldChannelPtr;
			SLong		thevol,audiblevol;											
			Bool		dothis = FALSE;


			thevol = (SamplePtr->samplevolume * vol) >> 7;			
			vol = thevol;
			audiblevol = vol;

			SoundInWorld(ItemPtr(NULL),audiblevol);

			if (audiblevol)
				dothis = TRUE;
			else
			{	
				if (lastBuffetVol)
					dothis = TRUE;
			}

			if (dothis)
			{
				RowanToPan(thepan);

				ChannelPtr = FindFreeHandler(SamplePtr,NULL,OldChannelPtr);
				if (ChannelPtr && allowedsamples)
				{
					allowedsamples--;

					SetUpSample(ChannelPtr,SamplePtr,vol,audiblevol,thepan,NULL);
					ChannelPtr->handler->SetLooping(2);	
					ChannelPtr->handler->Play();			
					ChannelPtr->looping = TRUE;						
				}
				else
				{
					if (OldChannelPtr)	
					{
						if (OldChannelPtr->handler->Status() == SMP_PLAYING)
						{
							ClipVolume(audiblevol);

							if (!audiblevol)
							{
								OldChannelPtr->handler->End();
								OldChannelPtr->sampleindex = NULL;
								OldChannelPtr->looping = FALSE;
								OldChannelPtr->worlditem = NULL;
 								OldChannelPtr->GameSound = FALSE;
							}
							else
							{
								OldChannelPtr->handler->SetVolume(audiblevol);

								if (Save_Data.hardwareconfig[HW_3DSOUND])
									OldChannelPtr->handler->Set3DSource(*theSubject);
								else
									OldChannelPtr->handler->SetPan(ClipPan(thepan));
							}
						}
					}
				}
			}

			lastBuffetVol = audiblevol;
		}
	}
#endif
}

void	Sound::RowanToPan(SLong	&theAngle)
{
	if (theAngle > 16384)
		theAngle = 32768 - theAngle;
	
	if (theAngle < -16384)
		theAngle = -32768 - theAngle;
}

void	Sound::RowanToPan(SWord	&theAngle)
{
	if (theAngle > 16384)
		theAngle = 32768 - theAngle;
	
	if (theAngle < -16384)
		theAngle = -32768 - theAngle;
}

void	Sound::SequenceAudible(MoraleType	 morale,SLong vol,SLong fadeval)
{
	SLong	newmood = (MOOD_TOP - MOOD_BOTTOM)*morale;
	newmood /= (MORALE_TOPMORALE-MORALE_ROCKBOTTOM);
	newmood += MOOD_BOTTOM;

	Mood = (MoodSetting) newmood;

	SequenceAudible(FIL_MUSIC_MAIN,vol,fadeval);
}

void	Sound::UIPlaySample(FileNum	thefile,SLong vol)
{
	if (Save_Data.vol.uisfx)
	{
		SQueuePtr	ChannelPtr;										
		SQueuePtr	OldChannelPtr;									
		SampleRec*	SamplePtr;

		vol *= Save_Data.vol.uisfx;
		vol >>= 7;

		if (allowedsamples)											
		{
			SamplePtr = LoadSample(thefile,TRUE);
			if (SamplePtr)
			{
				SLong	thepan = 0;
				SLong	thevol = (SamplePtr->samplevolume * vol) >> 7;
				vol = thevol;
				thevol >>= VOL_SCALE_SHIFT;

				ChannelPtr = FindFreeHandlerUI(SamplePtr);	
				if (ChannelPtr)												
				{
					allowedsamples--;										
					SetUpSample(ChannelPtr,SamplePtr,vol,thevol,thepan,NULL);	
					ChannelPtr->handler->Play();
				}
			}
		}
	}

 	allowedsamples = status.nohandlers / 3;
}

void	Sound::SequenceMute(SLong	fadeval)
{
	if ((request.activated & INT_STOPSEQUENCE)==0)
	{
		fadeval *= 10;
		if (FadeAll(fadeval))
		{
			request.activated &= ~INT_ON;
			request.activated |= INT_STOPSEQUENCE;
			request.forcestop = 1;
		}
	}
}

void	Sound::PreLoadSFX()
{
	if (Save_Data.vol.sfx)
	{

		SLong	thefile = FIL_SFX_COLLISION_BUILDING+directoryOffset;
		SLong	lastsnd = FIL_SFX_AMB_FIREENGINE+directoryOffset;
		SLong	index;

		for (index=thefile; index < lastsnd; index++)
		{
			FileNum	realname = FileNum(index-directoryOffset);

			if (	(realname != FIL_SFX_LOOP_FX_START)
				&&	(realname != FIL_SFX_LOOP_FX_END))
				PreLoadFile(index);
		}
	}

#ifndef	_NO_MUSIC_
	if (Save_Data.vol.music)
	{
		SLong	thedir = FIL_DIR_MUSIC+MusicDir;
		SLong	thefile;
		SLong	lastsnd = FIL_MUSIC_LAST_TUNE - FIL_DIR_MUSIC;
		SLong	index;

		for (index=1; index < lastsnd; index++)
		{
			thefile = FIL_DIR_MUSIC+index;
			if (	(thefile != FIL_MUSIC_STAND_ALONE)
 				&&	(thefile != FIL_MUSIC_PRIORITY)
				)
				PreLoadFile(thedir+index);
		}
	}
#endif
}

Bool	Sound::PreLoadRadioChatter()
{
	Bool	retval = FALSE;
	if (Manual_Pilot.ControlledAC2)
	{
#ifndef	NDEBUG
	SLong	memused = FILEMAN.getTotalFileMemUsed();
#endif

#ifndef	_NO_RADIOCHATTER_
		if (Save_Data.vol.rchat)
		{
			rchatter_allowed = false;

			if (FILEMAN.getTotalMem() >= RADIO_MEMORY_MIN)
			{
				AirStrucPtr	ac = Manual_Pilot.ControlledAC2;
				Bool		playerLeader;
				Bool		haveFAC;
				SLong		thefile;
				SLong		theroot = FIL_DIR_RCHAT_RAFPLAYR;

				SLong	pilots_raf[] = {	FIL_DIR_RCHAT_RAFPLAYR,
											FIL_DIR_RCHAT_PLYEXT,
											FIL_DIR_RCHAT_OTHER,
											FIL_DIR_RCHAT_OTHEXT,
											FIL_DIR_RCHAT_TOWER,
											FIL_DIR_RCHAT_GROUND,
											0	};

				SLong	pilots_luf[] = {	FIL_DIR_RCHAT_LWPLAYER,
											FIL_DIR_RCHAT_LWPLYEXT,
											FIL_DIR_RCHAT_LWOTHER,
											FIL_DIR_RCHAT_LWOTHEXT,
											FIL_DIR_RCHAT_LWTOWER,
											0	};

				SLong*	preloadptr = pilots_raf;

				bool	preLoadRAF = true;
				bool	preLoadLW = true;

				if (ac->nationality != NAT_RAF)
				{
					preloadptr = pilots_luf;
					preLoadRAF = false;
				}
				else
					preLoadLW = false;

				while (*preloadptr)
				{
					PreLoadChatChunk((*preloadptr)-theroot,preLoadRAF,preLoadLW);
					preloadptr++;
				}

				retval = TRUE;

				rchatter_allowed = true;
			}
#ifndef	NDEBUG
	memused = FILEMAN.getTotalFileMemUsed() - memused;
#endif
		}
#endif

	}

	return(retval);
}

void	Sound::PreLoadFile(SLong	thefile)
{
	fileblock (FileNum(thefile));
}

SLong	Sound::SmackerOn(int	wind)
{
	_MsgBuffer.ClearRadio();

	if (dig)
	{
		ClearSoundQueue();

		dig->Close(&dig);
	}

	status.nohandlers = 0;

	usingSmacker = true;

	return DigitalDriver::GetDecibels(Save_Data.vol.anim << VOL_SCALE_FROM_PREFS);
}

void	Sound::SmackerOff(int	wind)
{
	if (usingSmacker)
	{
		usingSmacker = false;

		InitUI(wind);
	}
}

void	Sound::StopShooting()
{
	if (playerShooting)
	{
		Trans_Obj.ClearWeaponChain(Manual_Pilot.ControlledAC2);
		if (!shootTimer)
		{
			if((_Analogue.FFdevice) && (_Analogue.FF_gun))
				_Analogue.FFshake.SetX(0,0,false);

			if (Save_Data.vol.sfx)
			{
				int	qpos;
				for (qpos = freechannelstart; qpos < status.nohandlers; qpos ++)
				{
					if (	(soundqueue[qpos].sampleindex == GunSampleIndex)
						&&	(soundqueue[qpos].worlditem == Manual_Pilot.ControlledAC2)	)
						HardStop(&soundqueue[qpos]);
				}
			}

			playerShooting = false;
		}
	}
}

Bool	Sound::StartShooting(FileNum	theSample,SLong shoottime,SLong	gunfreq)
{
	Bool	shootnow = FALSE;
	if (!playerShooting)
	{
		if((_Analogue.FFdevice) && (_Analogue.FF_gun))
		{
			int strength = (10000 * _Analogue.FF_gun) / 5;
			_Analogue.FFshake.SetX(strength, gunfreq / 4, false);
		}

		shootTimer = shoottime;
		shootnow = TRUE;
		playerShooting = true;
		GunSampleIndex = &thesample[GetIndex(theSample)];
	}
	else
	{
		if (!shootTimer)
			shootTimer = shoottime;
	}

	return(shootnow);
}

Bool	Sound::PreLoadMusicSamples()
{
	Bool	retval = TRUE;
	if (Save_Data.vol.music)
	{
#ifndef	_NO_MUSIC_
		SLong	nosamples = FIL_MUSIC_LAST_SAMPLE-FIL_MUSIC_FIRST_SAMPLE;
		if (!themusicsample)
		{
			themusicsample = new SampleRec[nosamples];
			if (themusicsample)
			{
				SLong index;
				for (index=0; index < nosamples; index++)
					themusicsample[index].blockptr = NULL;

				setPercussion = TRUE;
			}

			nomusicsamples = 0;
		}

		if (themusicsample)
		{
			SLong		thedir = FIL_DIR_MUSICLOW;
			SLong		lastsnd = FIL_MUSIC_LAST_SAMPLE - FIL_DIR_MUSIC;
			SLong		firstsnd = FIL_MUSIC_FIRST_SAMPLE - FIL_DIR_MUSIC;
			SLong		index,realindex;
			SampleRec*	SamplePtr;
			char		header[10];
			char		*tmpptr;
			void		*tmpaddress;
			int			size;
			int			count;
			SLong		result = 1;
			RIFF		*header1;
			FMT			*header2;
			DATA		*header3;

			for (index=firstsnd; index < lastsnd; index++)
			{
				FileNum	thefile = (FileNum) (index+thedir);

				realindex= index-firstsnd;
				SamplePtr = &themusicsample[realindex];

				if (SamplePtr->blockptr==NULL)
				{
					SamplePtr->blockptr = new fileblock(thefile);
					if (SamplePtr->blockptr)
					{
						nomusicsamples++;

						SamplePtr->size = getsize(SamplePtr->blockptr);

						tmpaddress = getdata(SamplePtr->blockptr);

						tmpptr = (char*) tmpaddress;

						for (count = 0; count < 4; count ++)
							header[count] = *tmpptr++;
	
						header[4] = 0;

						if (	(strcmp(header,"RIFF") == 0)
							||	(strcmp(header,"Crea") == 0) )
						{
							header1 = (RIFF*) tmpaddress;
							header2 = (FMT*) header1->data;
		
							count = 0;								
							while (strnicmp(header2->FMT_string,"fmt ",4))
    						{
    							header2 = (FMT *) ((BYTE *) header2 +
			      						header2->chunk_size + 8 + (header2->chunk_size & 1));

								count++;										
								if (count >3)									
									break;										
    						}

							if (count > 3)
								SamplePtr->samplerate = CUR_SAMP_VAL;
							else
								SamplePtr->samplerate = header2->data.wf.nSamplesPerSec;

							header3 = (DATA*) header1->data;
							while (strnicmp(header3->DATA_string,"data",4))
	  						{
    							header3 = (DATA *) ((char *) header3 +
			      						header3->chunk_size + 8 + (header3->chunk_size & 1));
    						}

							SamplePtr->datasize = header3->chunk_size;
							SamplePtr->dataptr = (void*) header3->data;
						}
						else					
							SamplePtr->samplerate = 44100;

						SamplePtr->priority = 0;
					}
					else
					{
						nomusicsamples = 0;
						retval = FALSE;
						break;
					}
				}
			}
		}
		else
			retval = FALSE;
#else
		retval = FALSE;
#endif
	}
	else
		retval = FALSE;

	return (retval);
}

void	Sound::DeleteMusicSamples()
{
	if (themusicsample)
	{
		SLong	nosamples = FIL_MUSIC_LAST_SAMPLE - FIL_MUSIC_FIRST_SAMPLE;
		SLong	index;

		for (index=0; index < nosamples; index++)
		{
			if (themusicsample[index].blockptr)
				delete themusicsample[index].blockptr;

			themusicsample[index].blockptr = NULL;
		}

		nomusicsamples = 0;
	}
}

void	Sound::SetUpRandomVoices(SLong	fac, SLong	tower, SLong v2)
{
	randomFAC = fac;
	randomTOWER = tower;
	randomV2 = v2;

	donePreLoadRadio_2D = false;
	donePreLoadRadio_3D = false;
}

void	Sound::PlayWindyMiller(AirStrucPtr	ac)
{
#ifndef	_NOSOUNDIN3D_
	bool	notplayed = true;
	Float	fvelScale = (Float(ac->vel_) * 32768.) / 1500000. ;

	ULong	velscale = fastMath.DoubleToULong(fvelScale);
	if (CockpitView && velscale && (allowedsamples || playingMiller))
	{
		AircraftAnimData*	adptr = (AircraftAnimData*) ac->Anim;
		ULong				acflaps = adptr->acflaps;
		ULong				acbreak = adptr->acbreak;
		ULong				acgear = adptr->acleglowerl;
		SLong				thevol;

		if (acbreak || acflaps || !acgear)
		{
			SampleRec*	SamplePtr = LoadSample(FIL_SFX_WIND_COCKPIT_LOOP);
			if (SamplePtr)
			{
				acgear = 255 - acgear;
				if (acgear > 128)	acgear = 128;

				acbreak += acflaps<<1;
				acbreak += acgear;		
			
				if (velscale > 32768)
					velscale = 32768;

				thevol = acbreak * velscale;
				thevol >>= VOL_SCALE_SHIFT;
				thevol *= 13000;
				thevol >>= 15;
				thevol /= 893;
				if (thevol)
				{
					SQueuePtr	OldChannelPtr;
					SQueuePtr	ChannelPtr;

					playingMiller = true;
					allowedsamples--;

					ClipVolume(thevol);

					SLong	realvol = thevol<<VOL_SCALE_SHIFT;

					thevol = realvol;
					SoundInWorld(ItemPtr(NULL),thevol);

					notplayed = false;
					ChannelPtr = FindFreeHandler(SamplePtr,ac,OldChannelPtr);
					if (ChannelPtr)
					{
						SetUpSample(ChannelPtr,SamplePtr,realvol,thevol,0,ac);

						ChannelPtr->looping = TRUE;
						ChannelPtr->GameSound = FALSE;

						ChannelPtr->handler->SetLooping(0);
						ChannelPtr->handler->Play();
					}
					else
					{
						if (OldChannelPtr)
						{
							if (OldChannelPtr->handler->Status() == SMP_PLAYING)
							{
								OldChannelPtr->handler->SetVolume(thevol);
								if (Save_Data.hardwareconfig[HW_3DSOUND])
									OldChannelPtr->handler->Set3DSource(*theSubject);
							}
						}
					}
				}
			}
		}
	}

	if (notplayed && playingMiller)
	{
		StopSample(FIL_SFX_WIND_COCKPIT_LOOP,ac);
		playingMiller = false;
	}
#endif
}

void	Sound::PlayDelayed(FileNum	thefile, ItemPtr	theitm,SLong vol,Bool looped,FileNum	stsam, FileNum	endsam)
{
#ifndef	_NOSOUNDIN3D_
	if (Save_Data.vol.sfx && thefile != FIL_NULL)
	{

		delayedsounds.Add(thefile,theitm,vol,looped,stsam,endsam,true);
	}
#endif
}

void	Sound::ProcessPercussion()
{
	if (percussionLog.sampleindex > -1)
	{
		SQueuePtr	ChannelPtr = &soundqueue[channel_percussion];
		HSAMPLE		handler = ChannelPtr->handler;
		SLong		volume = percussionLog.volume;

		if (ChannelPtr->sampleindex)
		{
			if (handler->Status()!=SMP_DONE)
				handler->End();
		}

		ChannelPtr->sampleindex = &themusicsample[percussionLog.sampleindex];

		if (handler->LoadBuffer(	ChannelPtr->sampleindex->wavheader->data,
									ChannelPtr->sampleindex->dataptr,
									ChannelPtr->sampleindex->datasize)	)
		{
			volume *= percvolscale;
			volume >>= VOL_SCALE_SHIFT;

			handler->SetVolume(volume);
			handler->Play();
		}

		percussionLog.sampleindex = -1;
	}
}

void	Sound::MultiMediaError(ULong	midiRes)
{
#ifdef	_MMREPORTERROR_
	if (midiRes != MMSYSERR_NOERROR)
	{
		switch (midiRes)
		{
		case MMSYSERR_BADDEVICEID:
			MessageBox (NULL, "The specified device identifier is out of range.", "MIDI", MB_OK);
			break;
		case MMSYSERR_INVALPARAM:
			MessageBox (NULL, "The specified pointer or structure is invalid.", "MIDI", MB_OK);
			break;
		case MMSYSERR_NODRIVER:
			MessageBox (NULL, "The driver is not installed.", "MIDI", MB_OK);
			break;
		case MMSYSERR_NOMEM:
			MessageBox (NULL, "The system is unable to load mapper string description.", "MIDI", MB_OK);
			break;
		default:
			MessageBox (NULL, "No MIDI Card?", "MIDI", MB_OK);
			break;
		}
	}
#endif
}

SLong	Sound::SoundInWorld(const ItemPtr	theItem, SLong	&vol)
{
	SLong	pan;
	SLong	vx,vy,vz;

	if (theItem)
	{
		if (Save_Data.hardwareconfig[HW_3DSOUND])
		{
#ifndef	_NOVELOCITY_
			if (theItem->Status.size >= MOBILESIZE)
			{
				mobileitem*	mitem = (mobileitem*)theItem;

				vx = mitem->vel_x;
				vy = mitem->vel_y;
				vz = mitem->vel_z;
			}
			else
#endif
			{
				vx = vy = vz = 0;
			}

			pan = 0;
			vol >>= VOL_SCALE_SHIFT;

			ClipVolume(vol);

			SetSubject(	theItem->World,
						vx,
						vy,
						vz,
						vol	);
		}
		else
			SoundInWorld(theItem->World,vol,pan);
	}
	else
	{
		GetEyeVelocity(vx,vy,vz);

		pan = 0;
		vol >>= VOL_SCALE_SHIFT;

		SetSubject(	eyeWorld,
					vx,
					vy,
					vz,
					vol	);
	}

	return pan;
}

void	Sound::SetSubject(Coords3D&	pos, SLong vx, SLong vy, SLong vz, SLong vol)
{
	theSubject->x = D3DVALUE(pos.X);
	theSubject->y = D3DVALUE(pos.Y);
	theSubject->z = D3DVALUE(pos.Z);
	theSubject->vx = float(vx) * VEL_SCALE;
	theSubject->vy = float(vy) * VEL_SCALE;
	theSubject->vz = float(vz) * VEL_SCALE;
	theSubject->volume = vol;
	theSubject->mindistance = MIN_DISTANCE;
	theSubject->maxdistance = MAX_DISTANCE;
}

void	Sound::SetListener(ViewPoint*	vp)
{
	if (vp && Manual_Pilot.ControlledAC2 && Save_Data.hardwareconfig[HW_3DSOUND])
	{
		mobileitem*	mitem;
		SLong		vx,vy,vz;
		Float		sin_ang, cos_ang;
		Float		hsin_ang, hcos_ang;
		Float		ori_y, ori_x, ori_z, ori_h;

		GetEyeVelocity(vx,vy,vz);

		theListener->x = D3DVALUE(eyeWorld.X);
		theListener->y = D3DVALUE(eyeWorld.Y);
		theListener->z = D3DVALUE(eyeWorld.Z);
		theListener->vx = float(vx) * VEL_SCALE;
		theListener->vy = float(vy) * VEL_SCALE;
		theListener->vz = float(vz) * VEL_SCALE;
		theListener->front_vecx = eyeVector_x;
		theListener->front_vecy = eyeVector_y;
		theListener->front_vecz = eyeVector_z;

		Math_Lib.high_sin_cos(Angles(eyePitch+ANGLES_90Deg),sin_ang,cos_ang);

		ori_y = sin_ang;
		ori_h = cos_ang;

		ori_x = ori_h * eyeVector_x;
		ori_z = ori_h * eyeVector_z;

		theListener->top_vecx = D3DVALUE(ori_x);
		theListener->top_vecy = D3DVALUE(ori_y);
		theListener->top_vecz = D3DVALUE(ori_z);

		dig->Set3DListener(*theListener);
	}
}

void	Sound::Commit()
{
	dig->DirectSound_Commit();
}

void	Sound::UIPlayAmbient(SLong sfxTrigger)
{
	if (Save_Data.vol.anim)
	{
		if (	(sfxTrigger != SFX_NULL)
			&&	(ambientCnt < status.nohandlers)	)
		{
			ambientList[ambientCnt] = sfxTrigger;
			ambientCnt++;
		}
	}
}

void	Sound::UIProcessAmbience()
{
	if (Save_Data.vol.anim)
	{	
		SampleRec*	SamplePtr;
		SLong		vol;
		FileNum		thefile = FIL_NULL;
		SLong		randsample;

		for (int amb=0; amb<ambientCnt; amb++)
		{
			vol = 128;
			switch (ambientList[amb])
			{
			case SFX_PhoneIn:
				thefile = FIL_SFX_OFFICE_TELEPHONE;
			break;
			case SFX_PhoneOut:
				thefile = FIL_SFX_OFFICE_PICKUPPHONE;
			break;
			case SFX_TeleType:
				thefile = FIL_SFX_OFFICE_TELETYPE;
			break;
			case SFX_AlertRaid:
				thefile = FIL_SFX_OFFICE_MUTED_SIREN;
			break;
			case SFX_AlertScramble:
				thefile = FIL_SFX_OFFICE_MUTED_SIREN;
			break;
			case SFX_OfficeAmbience:
			{
				vol = 32;

				UWord	rand = Math_Lib.rnd();
				if (rand > 11000)
				{
					if (rand > 60000)
					{
						if (rand > 64000)
						{
							rand-=64000;
							thefile = FileNum(FIL_SFX_OFFICE_DOOR_OPEN+((rand*2)/1536));
						}
						else
						{
							rand-=60000;
							thefile = FileNum(FIL_SFX_OFFICE_CHAIR1+((rand*4)/5536));
						}
					}
				}
				else
					thefile = FIL_SFX_OFFICE_TELEPHONE;
			}
			break;
			}

			if (thefile != FIL_NULL)
			{
				vol *= Save_Data.vol.anim;
				vol >>= 7;

				SamplePtr = LoadSample(thefile,TRUE);
				if (SamplePtr)
				{
					SQueuePtr	ChannelPtr;										
					SQueuePtr	OldChannelPtr;	
					SLong		spos = GetIndex(thefile);
					SLong		thepan = 0;
					SLong		thevol = (SamplePtr->samplevolume * vol) >> 7;
					int			stblock = spos - 1;										
					int			endblock = spos + 1;										

					vol = thevol;
					thevol >>= VOL_SCALE_SHIFT;

					ChannelPtr = FindFreeHandlerOnce(SamplePtr,NULL,OldChannelPtr,stblock,endblock);
					if (ChannelPtr)												
					{
						SetUpSample(ChannelPtr,SamplePtr,vol,thevol,thepan,NULL);	
						ChannelPtr->handler->Play();
					}
				}
			}
		}

		ambientCnt = 0;

		PlayLooped(FIL_SFX_OFFICE_CONVERSATION_RAF,NULL,Save_Data.vol.anim);
	}
}

void	Sound::PlayRestart(FileNum	thefile, ItemBasePtr	sampleitem, SLong	vol,FileNum	stsam, FileNum	endsam)
{
#ifndef	_NOSOUNDIN3D_

	SQueuePtr	ChannelPtr;										
	SampleRec*	SamplePtr;										
	int			spos;
	int	stblock = 0;
	int	endblock = 0;
	SLong	thevol;												
	int	thepan;													

	SamplePtr = LoadSample(thefile);
	if (SamplePtr)
	{
		if (allowedsamples || (sampleitem == Manual_Pilot.ControlledAC2))
		{
			thevol = (SamplePtr->samplevolume * vol) >> 7;			
			vol = thevol;											

			spos = GetIndex(thefile);
			stblock = spos - 1;										
			endblock = spos + 1;									

			if (	(stsam != FIL_NULL)
				&&	(endsam != FIL_NULL)	)
			{
				stblock = GetIndex(stsam) - 1;
				endblock = GetIndex(endsam) + 1;
			}

			thepan = SoundInWorld(ItemPtr(sampleitem),thevol);

			if (thevol)													
			{
				SQueuePtr	OldChannelPtr;

				ChannelPtr = FindFreeHandlerRestart(SamplePtr,sampleitem,stblock,endblock);
				if (ChannelPtr)			   
				{
					allowedsamples--;	   

					SetUpSample(ChannelPtr,SamplePtr,vol,thevol,thepan,sampleitem);

					ChannelPtr->handler->Play();
				}
			}
		}
	}
#endif
}

void	Sound::PlayRestart(FileNum	thefile, SLong	vol, SLong thepan)
{
	PlayRestart(thefile,ItemPtr(NULL),vol);
}

void	Sound::PreLoadChatChunk(SLong	diroffset, bool preLoadRAF, bool preLoadLW)
{
	if (preLoadChatStatus && !_Replay.Playback)
	{
		FileNum theDir = FileNum(FIL_DIR_RCHAT_RAFPLAYR + diroffset);
		if (	(theDir == FIL_DIR_RCHAT_VOICE2)
			||	(theDir == FIL_DIR_RCHAT_LWVOICE2)	)
			PreLoadFile(diroffset+FIL_RCHAT_VOICE2);
		else
		{

			if (preLoadLW)
			{
				PreLoadFile(diroffset+FIL_RCHAT_CALLEE_GLW);
				PreLoadFile(diroffset+FIL_RCHAT_CALLEE_LWSN);
				PreLoadFile(diroffset+FIL_RCHAT_LWPLAYER);
				PreLoadFile(diroffset+FIL_RCHAT_LWPILOT);
				PreLoadFile(diroffset+FIL_RCHAT_LWTOTALPILOT);
			}

			if (preLoadRAF)
			{
				PreLoadFile(diroffset+FIL_RCHAT_CALLEE_GWINGRAF);
				PreLoadFile(diroffset+FIL_RCHAT_CALLEE_GSQUADRAF);
				PreLoadFile(diroffset+FIL_RCHAT_CALLEE_GFIGHTERS);
				PreLoadFile(diroffset+FIL_RCHAT_CALLEE_GL_RAF);
				PreLoadFile(diroffset+FIL_RCHAT_CALLEE_GFLIGHTRAF);
				PreLoadFile(diroffset+FIL_RCHAT_CALLEE_GSECTIONRAF);
				PreLoadFile(diroffset+FIL_RCHAT_CALLEE_RAFSN);
				PreLoadFile(diroffset+FIL_RCHAT_RAFPILOT);
				PreLoadFile(diroffset+FIL_RCHAT_RAFPILOT_GROUND);
			}

			if (theDir == FIL_DIR_RCHAT_GROUND)
			{
				PreLoadFile(diroffset+FIL_RCHAT_CALLEE_GRAF);
				PreLoadFile(diroffset+FIL_RCHAT_SQUADRONNUMBER);
				PreLoadFile(diroffset+FIL_RCHAT_P_GROUND);
			}

			if (	(theDir == FIL_DIR_RCHAT_GROUND)
				||	(theDir == FIL_DIR_RCHAT_FEMALE)	)
			{
				PreLoadFile(diroffset+FIL_RCHAT_HDGCARDINAL);
				PreLoadFile(diroffset+FIL_RCHAT_CITYBAND);
				PreLoadFile(diroffset+FIL_RCHAT_TOWNBAND);
				PreLoadFile(diroffset+FIL_RCHAT_NAVIGATIONBAND);
				PreLoadFile(diroffset+FIL_RCHAT_P_GRNDSTAFF);

			}

			if (	(theDir == FIL_DIR_RCHAT_GROUND)
				||	(theDir == FIL_DIR_RCHAT_FEMALE)
				||	preLoadRAF							)
			{
				PreLoadFile(diroffset+FIL_RCHAT_RAF_FIGHTERAFBAND);
				PreLoadFile(diroffset+FIL_RCHAT_RAF_BOMBERAFBAND);
			}

			if (theDir == FIL_DIR_RCHAT_FEMALE)
			{
				PreLoadFile(diroffset+FIL_RCHAT_SECTOROPSBAND);
				PreLoadFile(diroffset+FIL_RCHAT_DOCKSBAND);
				PreLoadFile(diroffset+FIL_RCHAT_CLRADARBAND);
				PreLoadFile(diroffset+FIL_RCHAT_CHRADARBAND);
				PreLoadFile(diroffset+FIL_RCHAT_BRITBOATBAND);
				PreLoadFile(diroffset+FIL_RCHAT_INDUSTRYBAND);
				PreLoadFile(diroffset+FIL_RCHAT_AIRCRAFTFACTORYBAND);
				PreLoadFile(diroffset+FIL_RCHAT_FEMALE);
			}

			if (	(theDir == FIL_DIR_RCHAT_FEMALE)
				||	preLoadLW	)
				PreLoadFile(diroffset+FIL_RCHAT_LUF_FIGHTERLF2BAND);

			PreLoadFile(diroffset+FIL_RCHAT_PUNCTUATION);
			PreLoadFile(diroffset+FIL_RCHAT_RANGESCLOSE);
			PreLoadFile(diroffset+FIL_RCHAT_NUMBER);
			PreLoadFile(diroffset+FIL_RCHAT_FIFTIES);
			PreLoadFile(diroffset+FIL_RCHAT_HDGOCLOCK);
			PreLoadFile(diroffset+FIL_RCHAT_RELPOSITION);
			PreLoadFile(diroffset+FIL_RCHAT_GROUNDCONTROLLERLW);
			PreLoadFile(diroffset+FIL_RCHAT_GROUNDCONTROLLERRAF);
			PreLoadFile(diroffset+FIL_RCHAT_ONE_AIRCRAFT);
			PreLoadFile(diroffset+FIL_RCHAT_ONE_AIRCRAFT_EXCLAIM);
			PreLoadFile(diroffset+FIL_RCHAT_PLURAL_AIRCRAFT);
			PreLoadFile(diroffset+FIL_RCHAT_PLURAL_AIRCRAFT_EXCLAIM);
			PreLoadFile(diroffset+FIL_RCHAT_USER_DEFINED);
			PreLoadFile(diroffset+FIL_RCHAT_PLAYERNAMES);
			PreLoadFile(diroffset+FIL_RCHAT_P_TOWER);
			PreLoadFile(diroffset+FIL_RCHAT_P_GROUNDTOWER);
			PreLoadFile(diroffset+FIL_RCHAT_PLAYER);
			PreLoadFile(diroffset+FIL_RCHAT_EXCITED_PLAYER);
			PreLoadFile(diroffset+FIL_RCHAT_EXCITED_OTHER);
			PreLoadFile(diroffset+FIL_RCHAT_PILOT);
			PreLoadFile(diroffset+FIL_RCHAT_EXCITED);
			PreLoadFile(diroffset+FIL_RCHAT_TOTALPILOT);
			PreLoadFile(diroffset+FIL_RCHAT_OTHER);
			PreLoadFile(diroffset+FIL_RCHAT_ALLBUT_TVFGC);
			PreLoadFile(diroffset+FIL_RCHAT_ALLBUT_VF);
			PreLoadFile(diroffset+FIL_RCHAT_PILOT_GROUND);
		}
	}
}

void	Sound::ChatterStatus(bool	preLoadFlag)
{
	preLoadChatStatus = preLoadFlag;
}

inline void	Sound::ClipVolume(SLong& theVol)
{
	if (theVol > VOL_TOP_CLIP)
		theVol = VOL_TOP_CLIP;
	else
	{
		if (theVol < VOL_BOT_CLIP)
			theVol = VOL_BOT_CLIP;
	}
}

inline void	Sound::GetEyeVelocity(SLong& vx, SLong& vy, SLong& vz)
{
#ifndef	_NOVELOCITY_
	vx = eyeVelocity.X;
	vy = eyeVelocity.Y;
	vz = eyeVelocity.Z;
#else
	vx = vy = vz = 0;
#endif
}

void	Sound::SetUpListener(const ItemPtr	trackeditem,
							 const ULong& viewer_x, const ULong& viewer_y, const ULong& viewer_z,
							 const float& eye_x, const float& eye_y, const float& eye_z,
							 const ANGLES&	hdg,	const ANGLES& pitch)
{
	if (trackeditem && (trackeditem->Status.size >= MOBILESIZE))
	{
		eyeVelocity.X = MobileItemPtr(trackeditem)->vel_x;
		eyeVelocity.Y = MobileItemPtr(trackeditem)->vel_y;
		eyeVelocity.Z = MobileItemPtr(trackeditem)->vel_z;
	}
	else
	{
		eyeVelocity.X = eyeVelocity.Y = eyeVelocity.Z = 0;
	}

	eyeWorld.X = SLong(viewer_x);
	eyeWorld.Y = SLong(viewer_y);
	eyeWorld.Z = SLong(viewer_z);

	eyeVector_x = eye_x;
	eyeVector_y = eye_y;
	eyeVector_z = eye_z;

	eyeHdg = SWord(hdg);
	eyePitch = SWord(pitch);
}

inline	void	Sound::SetPriority(const SQueuePtr	ChannelPtr,SLong& vol)
{
	ClipVolume(vol);

	ChannelPtr->playingpriority = ChannelPtr->sampleindex->priority + ((511-vol)>>6);
}

inline	void	Sound::UpdatePriority(const SQueuePtr	ChannelPtr, const int& count, SLong& lowest, SLong& lowpos)
{
	if (!ChannelPtr->highPriority)
	{
		ChannelPtr->playingpriority++;					

		if (ChannelPtr->playingpriority > lowest)		
		{
			lowest = ChannelPtr->playingpriority;
			lowpos = count;
		}
	}
}

void	PlayingRec::Clean()
{
	sampleindex = NULL;					
	looping = false;						
	worlditem = NULL;					
	GameSound = false;					
	isRadio = false;
	highPriority = false;
}

void	Sound::ClearSoundQueue()
{
	if (soundqueue)
	{
		int	count;
		for (count=0; count < status.nohandlers; count++)
		{
			soundqueue[count].handler->Release();
			soundqueue[count].handler = NULL;
		}

		delete []soundqueue;
		soundqueue = NULL;
	}
}

int		Sound::GetEngineVol()
{
	return ((EngineSound.SubHarmonicVolume + EngineSound.RumbleVolume) >> 8);
}

void	Sound::GoingToMapScreen()
{
#ifndef	_NO_RADIOCHATTER_
	if (!donePreLoadRadio_2D)
	{
		if (Save_Data.vol.rchat)
		{
			if (FILEMAN.getTotalMem() >= (RADIO_MEMORY_MIN>>2))
			{
				donePreLoadRadio_2D = true;

#ifndef	NDEBUG
				naughtynaughty = false;
#endif
				PreLoadChatChunk(FIL_DIR_RCHAT_GROUND-FIL_DIR_RCHAT_RAFPLAYR);
				PreLoadChatChunk(FIL_DIR_RCHAT_FEMALE-FIL_DIR_RCHAT_RAFPLAYR);
			}
		}
	}
#else
	Save_Data.vol.rchat = 0;
	rchatter_allowed = false;
#endif
#ifndef	NDEBUG
	naughtynaughty = false;
#endif
}

void	Sound::StopItemSamples(ItemBasePtr	theItem)
{
	if (Save_Data.vol.sfx)
	{
		int			count;
		SQueuePtr	ChannelPtr = soundqueue;

		for (count = 0; count < status.nohandlers; count++)	
		{		
			if (	ChannelPtr->sampleindex
				&&	(ChannelPtr->worlditem == theItem)	)
				HardStop(ChannelPtr);						

			ChannelPtr++;									
		}		
	}
}

void	Sound::PlayAnyDelayed(FileNum	thefile, ItemPtr	theitm,SLong vol,Bool looped,FileNum	stsam, FileNum	endsam)
{
#ifndef	_NOSOUNDIN3D_
	if (Save_Data.vol.sfx && thefile != FIL_NULL)
		delayedsounds.Add(thefile,theitm,vol,looped,stsam,endsam);
#endif
}

void	LogSoundRec::Add(FileNum p1, ItemBasePtr	p2, SLong p3, Bool lp, FileNum p4, FileNum p5, bool p6)
{
	if (p2 && (p2->Status.size == TRANSIENTSIZE))
		isSet = FALSE;
	else
	{
		isSet = TRUE;
		thefile = p1;
		theitem = p2;
		vol = p3;
		isLooped = lp;
		sfile = p4;
		efile = p5;
		isOnce = p6;
	}
}

void	Sound::CloseDownSmall()
{
	status.nohandlers = 0;
	Save_Data.vol.sfx = 0;

	dig->Close(&dig);
}
