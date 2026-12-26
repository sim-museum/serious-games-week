#ifndef	KEYTEST_Included
#define	KEYTEST_Included
#include	"DOSDEFS.H"

enum	FileNum : int;
#define	DEFAULT_KEYTEST 0

const	int	MAXqueuesize=32;
const	int	TOTALKEYBITFLAGS=768;

enum	KeyBounce {KEYHIT,KEYDBLHIT,KEYHELD,KEYREL,KEYHOT,KEYENDOFLIST};

enum	KeyValUI {KeyValUI_MAX=32767};
#ifdef __BCPLUSPLUS__
enum	KeyVal3D : int {keyVal3D_MAX=TOTALKEYBITFLAGS};
enum	KeyShift_BN : int {	KEYSH_BN_norm=0,
						KEYSH_BN_extsh=1,
						KEYSH_BN_AltL=2,		
						KEYSH_BN_CtrlL=3,		
						KEYSH_BN_ShiftL=4,
						KEYSH_BN_Msg=5,
						KEYSH_BN_ShMsg=6,
						KEYSH_BN_Overlay=7
					};
#else
enum	KeyShift_BN : int;
enum	KeyVal3D : int;
enum	FileNum : int;
#endif
struct	UIKeyNoMouse
{
UByte		keycode,
			keyshifts;
UByte		keyhit;
};

struct	UIKeyEvent:UIKeyNoMouse
{
};

struct	RawToHotMapRecord
{
	UIKeyNoMouse	keyinfo;
	UByte			thishotkey;
};

struct	CommonKeyMap
{
UByte		active;
UByte		currshifts;
UByte		keyholds[16];
};

struct	UIKeyQueue:CommonKeyMap
{
UWord		addref,
			takeref,
			queuesize;
UIKeyEvent	keyqueue[MAXqueuesize];
};


struct	KeyMap3d:CommonKeyMap
{
	enum	{MAXKEYS=512};
UWord	mappings[MAXKEYS][8];
UByte	bitflags[(TOTALKEYBITFLAGS+7)/4];
};



enum	MouseMode {	
	PANNING=0,
	INTERACTIVE,
	GUNNER
};

enum	DeviceMode {
	NORMAL=0,
	SHIFTED
};

struct KeyMapping;
class	keytests;
class	keytests
{

UWord	orig_pm_sel;
ULong	orig_pm_off;
UWord	orig_rm_seg;
UWord	orig_rm_off;
void	ClearKeyTables();
public:
	struct	DPMIMem	{void* flat;};
DPMIMem	reftable3d,hitqueueui,isr_code,isr_data;
bool	mshift;
UWord		lastkeyasciicode;
	keytests();
	~keytests();
Bool	GetUIKey(UIKeyEvent&);
void	RegUIConv(FileNum);
void	UnRegUIConv();
void	Reg3dConv(FileNum);

void	Reg3dConv(KeyMapping*,int);
bool	KeyHeld3d(KeyVal3D);
bool	KeyPress3d(KeyVal3D);
#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
bool	KeyPeek3d(KeyVal3D);
#endif
void	KeyFake3d(KeyVal3D,Bool held,Bool hit);
void	InsertUIKey(UIKeyNoMouse& keyfake);
void	(keytests::*InsertUIKeyThru) (UIKeyNoMouse& keyfake);
void	(keytests::*KeyFake3dThru) (KeyVal3D,Bool held,Bool hit);


void	SetMouseShiftMode(DeviceMode);
void	SetJoystickShiftMode(DeviceMode);

};

extern	keytests	Key_Tests;
#ifdef __WATCOMC__
extern	"C" void	__far	keytests__dosISRend();
extern	"C" void	__far	keytests__dosISRcode();
extern	"C" void	__far	keytests__dosISRstart();
#else
#ifdef __MSVC__
extern	"C" void	keytests__dosISRend();
extern	"C" void	keytests__dosISRcode();
extern	"C" void	keytests__dosISRstart();
#endif
#endif
extern	"C" void	keytests__dexISRtables();
extern	"C" void	keytests__dexISRstart();
extern	"C" void	keytests__dexISRcode();
extern	"C" void	keytests__dexISRend();

#endif
#include	"KEYMAPS.H"
