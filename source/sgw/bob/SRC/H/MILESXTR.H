struct FMT;


struct SampleRec
{
	fileblock	*blockptr;
	SLong		size;
	ULong		priority;
	UWord		samplerate;
	SLong		samplevolume;
	FMT*		wavheader;
	ULong		datasize;
	void*		dataptr;
};

typedef struct	PlayingRec
{
	HSAMPLE			handler;
	int				playingpriority;
	SampleRec*		sampleindex;
	UWord			playingvolume;
	UWord			playingfrequency;
	ItemBasePtr		worlditem;
	COORDS3D		StaticPos;
	UByte			GameSound;
	UByte			looping;
	UByte			isRadio;
	UByte			highPriority;

public:

	PlayingRec()
	{
		BigClean();
	}

	void	BigClean()
	{
		Clean();

		handler = NULL;
		playingpriority = 0;
		sampleindex = NULL;
		playingvolume = 0;
		playingfrequency = 0;
	}

	void	Clean();

} SQueue;

	struct	SampleLibrary
	{
		fileblock	*blockptr;
		SLong		size;
	};

	typedef struct	SequenceStruct
	{
		HSEQUENCE	sequence[SoundBase::MAXSEQUENCES];
		HSEQUENCE	DLSsequence[SoundBase::MAXSEQUENCES];
		fileblock	*blockptr;
		SLong		size;
		int			nosequences;
		SoundBase::TuneType	ttype;
		void		*dlsPtr;
		void		*xmiPtr;
		SLong		dlsSize;
		SLong		xmiSize;
	}TuneStruc, *TuneStrucP;

struct	SubSound
{

};

	#define	INT_NULL			0
	#define	INT_ON				1
	#define	INT_STOPSEQUENCE	2
	#define	INT_FADER			4
	#define	INT_DIRECTION		8

	#define	MUSIC_TIMEOUT		12000

	struct	MusicRequest
	{
		ULong		activated;
		UByte		todiscard:1,
					killnow:1,
					mainstopped:1,
					wait:1,
					forcestop:1;
		HSEQUENCE	NewHandle;
		SLong		NewVolume;
		SLong		NewFade;
		TuneStrucP	alonetuneno;
 		SLong		musictimeout;
		SLong		CurrentTrack;
	};

	struct StatusRec
	{
		int		nohandlers;
		int		nosamples;
		int		notunes;
		int		errorno;
		char	errorstring[80];
	};

struct	EnginePlayInfo
{
	UByte	Dying:1,
			Playing:1,
			Dead:1,
			IsJet:1,
			InCockpit:1,
			Changed:1,
			isInitialised:1;

	SLong	RumbleVolume;
	SLong	Volume;
	SLong	SubHarmonicVolume;
	SLong	WindVolume;
	FileNum	CurrentSubFile;
	FileNum	CurrentFile;
	FileNum	OldFile;
	FileNum	StarterMotorFile;
	bool	engineStarted;
	bool	engineStarting;
	bool	JericoOn;

	SLong	Freq;
	SLong	SubHarmonicFreq;

	SLong	JericoVol;
	SLong	JericoFreq;

	PlayingRec*	ChanPtr;
	PlayingRec*	SubChanPtr;
	SLong	CockpitWind;
	SLong	VolLoaded;
};




