#ifndef	DIGDRVR_Included
#define	DIGDRVR_Included

#define	DEFAULT_DIGDRVR 0

#include <dsound.h>

class Sample;
struct	ListenerStruc;

typedef struct _dsportinfo DSPORTINFO;
typedef struct _dsportinfo* LPDSPORTINFO;

const	int	CHANNELS_MAX = 32;
const	int	CHANNELS_MIN = 16;

struct _dsportinfo
{
	LPDSPORTINFO next;
	char device[512];
	GUID port;
};

class	DigitalDriver
{
	friend class Sample;
	friend class Music;
private:

	LPDIRECTSOUND		lpds;
	DSBUFFERDESC		dsbdesc;
	LPDIRECTSOUNDBUFFER	lpdsbPrimary;
	LPDIRECTSOUND3DLISTENER	lpds3dListener;
	HWND 				hwnd;
	GUID 				*pguid;
	Sample*				channeltable[CHANNELS_MAX];
	int					nochannels;
	int					nochannelsused;
	bool				valid;
	int					samplerate;
	bool				using3d;
	bool				isLocked;
	bool				oldValid;
	int					maxSoundBuffers;
	int					max3DSoundBuffers;

	bool	InitDSound();
	void	EnumerateDSoundDevices();
	bool	InitPrimaryBuffer(WAVEFORMATEX*,int&);
	bool	Create3DListener();
	void	DeletePortList();
	void	AddDefaultDeviceToList();

public:

	LPDSPORTINFO PortInfo;

	HWND	GetWindow() {return hwnd;};
	void	Lock();
	void	Unlock();
	bool	DIG_valid();
	int		SampleRate();
	bool	Is3d() {return using3d;};

	bool	Init(WAVEFORMATEX* wavformat,bool have3dsound, int&, int&);
	Sample*	AllocateSampleHandle();
	HRESULT	SetMasterVolume(int volume);
	HRESULT	SetVolumeDirect(int);
	void	Release();
	HRESULT	Set3DListener(const ListenerStruc	&viewpoint);
	void	DirectSound_Commit();
	static  int		GetDecibels(int);
	void	Close(DigitalDriver**	memloc)
	{
		DeletePortList();
		*memloc = NULL;
		delete this;
	}

	DigitalDriver(HWND win=NULL,GUID *gui=NULL)
	{
		lpds = NULL;
		lpdsbPrimary = NULL;
		lpds3dListener = NULL;
		hwnd = win;
		pguid = gui;
		valid = false;
		nochannels = 0;
		nochannelsused = 0;
		using3d = false;
		PortInfo=NULL;

		maxSoundBuffers = 16;
		max3DSoundBuffers = 16;
	}

	~DigitalDriver()
	{
		if (this)
			Release();
	}

	void Test3DSound();
};

#endif
#include "SOUND.H"
