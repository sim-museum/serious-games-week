#ifndef	Sound_Included
#define	Sound_Included

#define	DEFAULT_Sound 0

typedef struct SmackTag Smack;
struct	EnginePlayInfo;
struct	SequenceStruct;
typedef SequenceStruct *TuneStrucP;
struct	MusicRequest;
struct	SampleLibrary;
struct	SampleRec;
struct	PlayingRec;		
struct	StatusRec;											
struct	SampleRequest;
typedef PlayingRec *SQueuePtr;
typedef SLong     HTIMER;
#include	"FILEMAN.H"
class	ItemBase;
typedef ItemBase		*ItemBasePtr;
class	rotitem;
typedef rotitem			*RotItemPtr;
struct	PlaneType;
typedef	PlaneType	*ClassPtr;
#include	"FLYINIT.H"
	struct	SampleRequest
	{
		FileNum	thesample;
		SLong	vol;
		SLong	pan;
	};

	enum	SpotEffects {
		SPOT_FRIENDLY_KILLED	=	0,
		SPOT_PLAYER_IN_DANGER	=	1,
		SPOT_PLAYER_GETS_HIT	=	2,
		SPOT_PLAYER_MAKES_HIT	=	3,
		SPOT_PLAYER_MAKES_KILL	=	4
	};

enum	MoodSetting
{
	MOOD_TOP	= 127,
	MOOD_HERO	= MOOD_TOP,
	MOOD_CONFIDENT = 84,
	MOOD_HOPEFUL = 42,
	MOOD_NEUTRAL = 0,
	MOOD_TENSE = -26,
	MOOD_ANGRY = -52,
	MOOD_TROUBLED =	-78,
	MOOD_DESPERATE = -104,
	MOOD_DOOMED	= -128,
	MOOD_BOTTOM = MOOD_DOOMED
};

enum	MoodDelta
{
	MOOD_DOWN = -2,
	MOOD_NOCHANGE = 0,
	MOOD_UP = 2
};

enum	SoundType
{
	SOUND_DIGITAL = 0,
	SOUND_MIDI,
	SOUND_RADIO
};

struct	EngineInfo
{
	UByte	power;
	UByte	rattle;
	SWord	rpm_engine;
	SWord	rpm_starter;
	SWord	xoffset;
	SLong	velocity;
	SWord	cockpitnobble;
};

struct	PercRec
{
	SLong	sampleindex;
	SLong	volume;

public:
	PercRec()	{Reset();}

	void	Reset()
	{
		sampleindex = -1;
		volume = 0;
	}
};

class	Music;
class	DigitalDriver;

class SoundBase
{
public:
	Bool	incombat;
	int		allowedsamples;
	int	MusicDir;
	SByte	Mood;
	SLong	noTracks;
	char*	digerror;
 	Music*			mdi;
	DigitalDriver*	dig;
	uintptr_t	currWin;

	enum
	{
		MAXTUNES 		= 35,
		MAXSEQUENCES 	= 16,
		MAXHANDLERS 	= 16,
		MAXSAMPLES 		= 256,
		PRIORITYFACTOR	= 8
	};

	enum	HSampRate {
		MIN_SAMP_VAL	= 11025,
		NOM_SAMP_VAL	= 22050,
		MAX_SAMP_VAL	= 44100
	};

	enum	TuneType {
		T_main			=	0,
		T_spoteffects,
		T_seqeffects,
		T_independent,
		T_independent_pri
	};

	enum	CBTCodes {
		CODE_JUMP1		=	1,
		CODE_JUMP2,
		CODE_JUMP3,
		CODE_STANDALONE,
		CODE_SFX,
		CODE_SPECIAL	=	12,
		CODE_HIPRIORITY	=	125,
		CODE_LOPRIORITY	=	126,
		CODE_STOP		=	127
	};

	enum	CBTCodesLo {
		CODE_SFX_VOL = 0,
		CODE_SFX_PAN,
		CODE_SFX_BAR
	};

	static	SequenceStruct	tune[MAXTUNES];
	static	MusicRequest	request;
	static	SampleLibrary	wavetable;
	static	SampleRec		*thesample;
	static	PlayingRec*		soundqueue;
	static	StatusRec		status;
	static	HTIMER			timer;
	static	SampleRequest	soundtoplay;
	static	EnginePlayInfo	EngineSound;

	static  Bool			canplaynothing;
	static  Bool			critical;
	static  Bool			inprefs;
	static  Bool			onground;
	static  Bool			musicstopped;
	static 	int				damagelevel;
	static 	int				delindex;
	static	int				thesmackervol;
	static	FileNum			currentengine;
	static	int				bouncecount;
	static	SLong			MAXSAMPLES_LOADED;
	static	SampleRec		*themusicsample;
	static	SLong			percvolscale;
	static	PercRec			percussionLog;

	static	HSampRate		CUR_SAMP_VAL;
	static	float			sampRateScale;
	static	int				directoryOffset;
};

struct	LogSoundRec
{
	ItemBasePtr	theitem;
	FileNum		thefile;
	Bool		isLooped;
	Bool		isSet;
	SLong		vol;
	FileNum		sfile;
	FileNum		efile;
	bool		isOnce;

public:
	LogSoundRec()
	{
		isSet = FALSE;
	}

	void	Add(FileNum p1, ItemBasePtr	p2, SLong p3, Bool lp, FileNum p4, FileNum p5, bool p6=false);

	Bool	Get(FileNum& p1, ItemBasePtr&	p2, SLong& p3, Bool& lp, FileNum& p4, FileNum& p5, bool& p6)
	{
		if (isSet)
		{
			isSet = FALSE;

			p1 = thefile;
			p2 = theitem;
			p3 = vol;
			p4 = sfile;
			p5 = efile;
			lp = isLooped;
			p6 = isOnce;

			return TRUE;
		}
		return FALSE;
	}
};

struct	SubjectStruc;
struct	ListenerStruc;
class	ViewPoint;
class	fileblock;
class	mobileitem;
class	item			;
class	AirStruc		;
typedef item			Item,*ItemPtr,*itemptr;
typedef	AirStruc		*AirStrucPtr;

class Sound:public SoundBase
{
	void*		pooMidiDev;
	SLong		bestDrivers[16];
	ULong		uDriverID;
	bool		trySoundFonts;

	SLong		freechannelstart;
	SLong		lastBuffetVol;
	bool		donePreLoad;
	bool		playerShooting;
	SampleRec*	GunSampleIndex;
	SLong		shootTimer;

	bool		havePercussion;
	bool		setPercussion;
	SLong		nomusicsamples;
	SLong		channel_percussion;
	SLong		channel_radiochatter;

	void		PreLoadSFX();
	Bool		PreLoadRadioChatter();
	Bool		PreLoadMusicSamples();
	void		DeleteMusicSamples();

	UByte		randomFAC;
	UByte		randomTOWER;
	bool		donePreLoadRadio_2D;
	bool		donePreLoadRadio_3D;

	bool		playingMiller;
	UByte		randomV2;
	bool		rchatter_allowed;

	SubjectStruc	*theSubject;
	ListenerStruc	*theListener;

	SWord		ambientList[MAXHANDLERS];
	SWord		ambientCnt;

	bool		wasWindy;
	bool		hiResSFXAvailable;

	bool		preLoadChatStatus;

	float		eyeVector_x;
	float		eyeVector_y;
	float		eyeVector_z;

	Coords3D	eyeWorld;
	Coords3D	eyeVelocity;

	SWord		eyeHdg;
	SWord		eyePitch;

	SLong		volumeDesktop;
	bool		usingSmacker;


public:
	mobileitem* View_Point;
	Bool		CockpitView;
	LogSoundRec		delayedsounds;

	bool			diveBrakesOn;

CON     Sound();
void	Init(uintptr_t newwin)		{StartUpSound(newwin);}
void	StartUpSound(uintptr_t);
void	SetVP(mobileitem*);
void	ShutDownSound();

~Sound()	{ShutDownSound();}

private:
Bool		TuneInRange(int	tuneno);
Bool		SequenceInRange(TuneStrucP, int	seqno);
Bool		SampleInRange(int	sampleno);
Bool		HandlerInRange(int	qpos);
void		InitTune(TuneStrucP);
int			GetIndex(FileNum	thefile);
Bool		StartMain(SLong	vol=127);
TuneStrucP	LoadTune(FileNum	thefile);
void		InstallWaveTable(FileNum,Bool useDLS=FALSE);
void		StartSequence(FileNum	thefile, int	sequenceno=0, SLong	fadeval=500, SLong	vol=127);
void		StopSequence(FileNum	thefile, int	sequenceno=0);
void		SequenceMute(FileNum	thefile, int	sequenceno=0, SLong	fadeval=0);
void		reporterror(int	eno, char	*text=NULL);
SampleRec*	LoadSample(FileNum	thefile,Bool inUI=FALSE);
SLong		ClipVolume(SLong	maxvol, SLong	vol);								
inline void	ClipVolume(SLong& theVol);
SLong		ClipPan(SLong	pan);
void		FreeSamples();
void		FreeTunes();
SLong		SampleRate(FileNum	thefile);
void		Update3d();
void		KillEngine(ClassPtr	classtype, int	dlevel = 5);
void		HardStop(SQueuePtr);
void		DeleteSample(FileNum	thefile);
void		StopLanded();
void		GamePaused();
void		StopMusic();
void		ResumeMusic();
void		ResetMidiFlags();
void		DiscardMusic(TuneStrucP exception=NULL);
bool		FadeAll(SLong);
void		OverRevCheck();
void		StopMain();
void		UpdateEngine();
void		PlaySampleEcho(FileNum, ItemBasePtr, SLong	vol = 128);
void		ProcessInterfaceSpot();
void		SequenceAudible(MoraleType, SLong	vol=127, SLong	fadeval=500);

private:

void		DeleteSample(SLong );
Bool		NewDigitalDriver(HSampRate	srate, int	nohandlers, Bool	usemono=FALSE, bool have3d=false);
SQueuePtr	FindFreeHandlerOnce(SampleRec*, ItemBasePtr	sampleitem, SQueuePtr&,int	stblock, int	endblock);
void		PlaySettings(SQueuePtr, SLong	vol, SLong	pan);
void		SetUpSample(SQueuePtr, SampleRec*, SLong	maxvol, SLong	vol, SLong	pan, ItemBasePtr	sampleitem,const float startscale=0);
void		SoundInWorld(const COORDS3D&, SLong&, SLong&);
void		GetSampleVolumes();
SQueuePtr	FindFreeHandler(SampleRec*, ItemBasePtr	sampleitem, SQueuePtr &oldqueue, UByte	looplength=2);
void		OverrideSample(SQueuePtr, FileNum	thefile, SLong	vol=32767, SLong	pan=0, SLong	newfreq=-1);
Bool		StartSeqEffect(TuneStrucP,SLong,SLong);
Bool		StartSeqMain(TuneStrucP,SLong,SLong);
Bool		StartSeqIndependent(TuneStrucP,SLong,SLong);
void		SetCompressedDLS(TuneStrucP,void*,SLong);
void		SetUncompressedDLS(TuneStrucP,void*,SLong);
void		SetXMidi(TuneStrucP);
void		SetDLS(TuneStrucP);
void		PlayWind();
SQueuePtr	FindFreeRadioHandler();
void		RowanToPan(SLong&);
void		RowanToPan(SWord&);
SQueuePtr	FindFreeHandlerUI(SampleRec*);
void		PreLoadFile(SLong);
void		MultiMediaError(ULong);
SLong		SoundInWorld(const ItemPtr,SLong&);
void		SetSubject(Coords3D&,SLong,SLong,SLong,SLong);
SQueuePtr	FindFreeHandlerRestart(SampleRec*, ItemBasePtr	sampleitem, int	stblock, int	endblock);

void		PreLoadChatChunk(SLong,bool preLoadRAF=false,bool preLoadLW=false);
inline void	GetEyeVelocity(SLong&, SLong&, SLong&);
inline void	SetPriority(const SQueuePtr,SLong&);
inline void	UpdatePriority(const SQueuePtr, const int&, SLong&, SLong&);

void		ClearSoundQueue();
void		CloseDownSmall();




public:
Bool		IsEnabled(SoundType);
void		StopAll();
void		SetVolumes(Bool);
Bool		InitUI(intptr_t);
Bool		Init3D();
void		SetDirectSoundWindow(uintptr_t);
void		KillAll();
void		DisableAll();
void		UIPlaySample(FileNum,SLong vol=128);
void		InitSoundFonts();
void		UIPlayAmbient(SLong);
void		UIProcessAmbience();

void		ChatterStatus(bool);

void		ResetSoundFlags();
void		PlayEngine(AirStrucPtr,EngineInfo&,EngineInfo&);
void		PlayLanded(ItemBasePtr	sampleitem, SLong	velocity,Bool skid);
void		PlayBuffet(SLong vol, SLong pan=0);
void		ProcessPercussion();
void		SetListener(ViewPoint*);
void		Commit();
void		PlayWindyMiller(AirStrucPtr);
void		SetEngine();
void		SequenceMute(SLong	fadeval=500);
void		ProcessSpot(ViewPoint*);
void		PlayOnce(FileNum	thefile, ItemBasePtr	sampleitem, SLong	vol=128,FileNum	stsam=FIL_NULL, FileNum	endsam=FIL_NULL,float startscale=0);
void		PlayOnce(FileNum	thefile, int	vol=128,SLong thepan=0);
SLong		SmackerOn(int);
void		SmackerOff(int	wind=0);
void		SetCockpit(Bool);
void		PlayDelayed(FileNum,ItemPtr,SLong vol=128,Bool islooped=FALSE,FileNum	stsam=FIL_NULL, FileNum	endsam=FIL_NULL);
void		SequenceAudible(FileNum	thefile, SLong	vol=127, SLong	fadeval=500);
void		HaltItemSound(ItemBasePtr	sampleitem);
Bool		StartShooting(FileNum,SLong,SLong);
void		PlayLooped(FileNum	thefile, ItemBasePtr	sampleitem, SLong	vol=128, UByte	looplength=2, Bool sound3d=TRUE);
void 		PlaySample(FileNum	thefile, ItemBasePtr	sampleitem, SLong	vol = 128);
void 		PlaySample(FileNum	thefile, SLong	vol=128, SLong	pan=0);
void		StopShooting();
void		StopEngine(int	velocity=-1);
void		PlayFlyAway(ItemBasePtr);
void		StopSample(FileNum	thefile, ItemBasePtr	sampleitem = NULL);
void		SequenceAudible(MoodSetting, SLong	vol=127, SLong	fadeval=500);
void		SequenceAudible(MoodDelta, SLong	vol=127, SLong	fadeval=500);
void		SetUpRandomVoices(SLong,SLong,SLong);
Bool		SampleFinished(UByteP,bool);
UByteP		PlaySampleRadio(UByteP, int, SWord,int, int);
void		SetGlobalVolumes(int	sfxvol=127, int	midivol=-1, int	engvol=-1,int smackervol=-1, Bool	saveset=FALSE);
bool		SamplePlaying(FileNum);
void		PlayRestart(FileNum	thefile, ItemBasePtr	sampleitem, SLong	vol=128,FileNum	stsam=FIL_NULL, FileNum	endsam=FIL_NULL);
void		PlayRestart(FileNum	thefile, SLong	vol=128, SLong thepan=0);
bool		HiResSFX(){return hiResSFXAvailable;}
void		SetUpListener(const ItemPtr,const ULong&, const ULong&, const ULong&,const float&,const float&, const float&,const ANGLES&,const ANGLES&);
int			GetEngineVol();
void		GoingToMapScreen();
void		StopItemSamples(ItemBasePtr);
void		PlayAnyDelayed(FileNum,ItemPtr,SLong vol=128,Bool islooped=FALSE,FileNum	stsam=FIL_NULL, FileNum	endsam=FIL_NULL);


};
extern Sound _Miles;

#endif
