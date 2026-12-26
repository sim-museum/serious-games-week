#ifndef	SNDFONTS_Included
#define	SNDFONTS_Included

#define	DEFAULT_SNDFONTS 0

#include	"SFMAN.H"

#define NO_DEVID 0xFFFFFFFF
#define NO_INDEX 0xFFFF

#define MAXFILENAME         128
#define MAXNUMDEVICES		16
#define SIZEOFBIGSF			2574190

#define HWSynthSysMem		128
#define HWSynthHWMem		64				
#define SWSynthSysMem		32			 
#define HWMemBlock			524288
									
enum SFROUTERCMD {
    SFROUTER_ROUTE_ALL_CHANS_TO_DEV,
    SFROUTER_ROUTE_CHAN_TO_DEV=2,
    SFROUTER_ROUTE_BANKPRG_TO_DEV_BANKPRG=4,
    SFROUTER_RESET_ALL_ROUTINGS = 127
};

typedef struct
{
    enum SFROUTERCMD  m_RouterCommand;
    DWORD             m_Channel;
    CSFMIDILocation   m_SourceLocation;
    CSFMIDILocation   m_TargetLocation;
} CSFRouterData, *PSFROUTERDATA;

#pragma pack(push,1)
class SndFonts
{
	Bool 	bIsMIDIPlaying;
	Bool 	bIsUserBankLoaded;
	Bool 	bCalledAlready;
	char	sfCurrDevName[10];
	UWord	numSFDevs;
	UWord	wMCIDeviceID;
	ULong	dwAvailableMemBest;
	SFDEVINDEX 	BestsfIdx; 
	HANDLE 		hMainProcInst;
	HANDLE		hSFMANDLL; 
	PSFMANAGER  lpSFManager;
 	PSFMANL101API lpSFL1API;
	HMIDIOUT	hMIDIOutInteractive;
	Bool		SFontSet;
	Bool		bMMSystemOnly; 
	BOOL		bRouteDialog;
	CSFRouterData last;
	ULong		lastDev;
	UByte		theBank, thePreset;


public:
	CON		SndFonts();
	DES		~SndFonts();

	Bool	LoadSoundFont(LPHMIDIOUT,FileNum,UByte bankno=1,UByte patchno=0);
	void	KillSFont();


private:
	Bool	InitSFont(LPHMIDIOUT);
	Bool	InitSFDLL(Bool);
	void	ClearSFRoute();
	Bool	SF_SendRouterCommand(ULong,CSFRouterData*);
	Bool	ClearBank();

};
#pragma pack(pop)

extern SndFonts _SndFonts;


#endif
