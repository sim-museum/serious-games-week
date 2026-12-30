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
	#define F_SOUNDS
	#define F_BATTLE
#include	"DOSDEFS.H"
#define	SPECIAL_KEYMAPS	0
#include	"ANALOGUE.H"
#include	"DISPLAY.H"
#include	"FILES.G"
#include	"dinput.h"
#include	"STUB3D.H"
#include	"SCONTROL.H"
#include	"MYERROR.H"
#include "MONOTXT.H"
#include "CSTRING.H"

#include	"SW_FORCE.H"
#if BOB_LINUX
extern "C" int bob_mouse_shifted(void);
#endif

Analogue	_Analogue;
BITABLE(Bool);
#undef LoadLibrary


HRESULT SWFF_CreateAxisCenter(
	IN LPDIRECTINPUTDEVICE2 pDIDevice, 
	IN OUT LPDIRECTINPUTEFFECT * ppDIEffect,
	IN LONG lMagnitude,
	IN LONG lCentre,
	IN DWORD dwAxis);

HRESULT SWFF_ChangeAxisCenter(
	IN LPDIRECTINPUTEFFECT pDIEffect,
	IN LONG lMagnitude,
	IN LONG lCentre);
HRESULT SWFF_ChangeRawAxisForceEffect(
	IN LPDIRECTINPUTEFFECT ppDIEffect,
	IN LONG lMagnitude);
HRESULT SWFF_CreateAxisDamping(
	IN LPDIRECTINPUTDEVICE2 pDIDevice, 
	IN OUT LPDIRECTINPUTEFFECT * ppDIEffect,
	IN LONG lMagnitude,
	IN DWORD dwAxis);
HRESULT SWFF_ChangeAxisDamping(
	IN LPDIRECTINPUTEFFECT pDIEffect,
	IN LONG lMagnitude
	);

CON		Analogue::Analogue()
{

	for (int i=0;i<AU_MAX;i++)
	{
		tune[i].deadzones=
			tune[i].mode=
				axisscales[i]=
					axisdeltas[i]=
						axisbases[i]=
							0;
		tune[i].aliased=0;
	}

	FF_gun         = 0;
	FF_buffet      = 0;
	FF_aerodynamic = 0;
	FF_airframe    = 0;

	FFdevice=NULL;
	lastFFeffect=0;

	
	readytopoll=false;

	usingMouseToPan = false;
	mouseusesabsolute = false;
	noGunner = true;
}
DES		Analogue::~Analogue()
{
	CloseDown();
}

enum	{AX_FLAG_HATASAXIS=0x200,AX_FLAG_AXIS=0x300,AX_FLAG_RELAXIS=0x380,AX_TABLE_SIZE=0x400,AX_FLAG_AXIS_IGNORE=0x4ff};
static int axiscount,hatcount,buttoncount,buttonbase;
static int objectcount;
static int	hatkeyplace;
static bool	makerelative;
DIOBJECTDATAFORMAT	dataobjects[100];

int	Analogue::TransAxis(int startaxis)
{
	if (tune[startaxis].aliased[currUIaliasingmode])
	{
		AliassingOption* ao;
		for (ao=Aliassing_List;ao->aliasedtask!=AU_ILLEGAL;ao++)
			if(ao->gamereason && ao->aliasedtask==startaxis && ao->gamereason==currUIaliasingmode)
				return ao->aliassertask;
	}
	if (tune[startaxis].aliased[curraliasingmode])
	{
		AliassingOption* ao;
		for (ao=Aliassing_List;ao->aliasedtask!=AU_ILLEGAL;ao++)
			if(ao->gamereason && ao->aliasedtask==startaxis && ao->gamereason==curraliasingmode)
				return ao->aliassertask;
	}
	return	startaxis;

}

static	BOOL CALLBACK DIEnumDeviceObjectsProc(LPCDIDEVICEOBJECTINSTANCE ddoi,LPVOID pvRef)
{
	RunTimeDevDesc*	dev=(RunTimeDevDesc*)pvRef;
	if (ddoi->guidType==GUID_Button || ddoi->guidType==GUID_Key)
	{
		dataobjects[objectcount].pguid=0;
		dataobjects[objectcount].dwOfs=buttonbase+buttoncount;
		dataobjects[objectcount].dwType=ddoi->dwType;
		dataobjects[objectcount].dwFlags=0;
		buttoncount++;
		objectcount++;
	}
	else
	if (ddoi->guidType==GUID_POV)
	{
		dataobjects[objectcount].pguid=0;
		if (dev->hatmaps[hatcount]==AU_UNUSED)
		{
			hatkeyplace-=8;
			dataobjects[objectcount].dwOfs=hatkeyplace;
		}
		else
		{	
			int transaxis=_Analogue.TransAxis(dev->hatmaps[hatcount]);
			dataobjects[objectcount].dwOfs=AX_FLAG_HATASAXIS+transaxis*4;
			float modifyscaling=1.0;
			if (_Analogue.tune[transaxis].mode==AM_LOW)
				modifyscaling=0.6;
			elseif (_Analogue.tune[transaxis].mode==AM_HIGH)
				modifyscaling=1.5;
			if (transaxis==AU_UI_X)
			{
				_Analogue.axisscales[transaxis]=50*modifyscaling;
				_Analogue.axisscales[transaxis+1]=-50*modifyscaling;
			}
			else
			{
				_Analogue.axisscales[transaxis]=800*modifyscaling;
				_Analogue.axisscales[transaxis+1]=800*modifyscaling;
			}
			_Analogue.tune[transaxis].allowmouseresetF5=true;
		}
		dataobjects[objectcount].dwType=ddoi->dwType;
		dataobjects[objectcount].dwFlags=0;
		hatcount++;
		objectcount++;
	}
	else
	{
		int transaxis=_Analogue.TransAxis(dev->axismaps[axiscount]);
		if (transaxis!=AU_UNUSED)
		{
			dataobjects[objectcount].pguid=0;
			dataobjects[objectcount].dwType=ddoi->dwType;
			dataobjects[objectcount].dwFlags=0;
			if (DIDFT_GETTYPE(ddoi->dwType)==DIDFT_RELAXIS)
			{
				if (_Analogue.mouseusesabsolute)
					dataobjects[objectcount].dwOfs=AX_FLAG_AXIS+(transaxis<<2);
				else
				{	
					makerelative=true;
					dataobjects[objectcount].dwOfs=AX_FLAG_RELAXIS+(transaxis<<2);
					if (	transaxis==AU_THROTTLE	|| 	transaxis==AU_THROTTLE2
						||	transaxis==AU_PROPPITCH	||	transaxis==AU_PROPPITCH2
						)
						_Analogue.tune[transaxis].discardnegative=true;
					else
						_Analogue.tune[transaxis].allowmouseresetF5=true;
				}
				_Analogue.axisbases[transaxis]=0x80000000;
				float modifyscaling=1.0;
				if (_Analogue.tune[transaxis].mode==AM_LOW)
					modifyscaling=0.6;
				elseif (_Analogue.tune[transaxis].mode==AM_HIGH)
					modifyscaling=1.5;
				_Analogue.tune[transaxis].deadzones=0;
				if (axiscount<2)
				{
					_Analogue.axisscales[transaxis]=256*70*modifyscaling;
					_Analogue.axisvalues[transaxis]=0;
				}
				else
					_Analogue.axisscales[transaxis]=256*3*modifyscaling;
			}
			else
			{
				dataobjects[objectcount].dwOfs=AX_FLAG_AXIS+(transaxis<<2);
				if (	transaxis==AU_THROTTLE	|| 	transaxis==AU_THROTTLE2
					||	transaxis==AU_PROPPITCH	||	transaxis==AU_PROPPITCH2
					)
				{
					_Analogue.axisbases[transaxis]=-32767;
					_Analogue.axisscales[transaxis]=-128;
				}
				else
					if (	_Analogue.tune[transaxis].mode>=AM_LOW 
						&&	_Analogue.tune[transaxis].mode<=AM_HIGH)
					{
						if (_Analogue.tune[transaxis].deadzones==0)
							_Analogue.tune[transaxis].deadzones=DZ_SMALL;
						float modifyscaling=10.0;
						if (_Analogue.tune[transaxis].mode==AM_LOW)
							modifyscaling=7.0;
						elseif (_Analogue.tune[transaxis].mode==AM_HIGH)
							modifyscaling=15.0;
						_Analogue.axisvalues[transaxis]=0;
						_Analogue.axisbases[transaxis]=128*modifyscaling;
						_Analogue.axisscales[transaxis]=modifyscaling;
					}
					else
					{
						_Analogue.axisbases[transaxis]=0x80000000;
						_Analogue.axisscales[transaxis]=0;
					}
			}
			objectcount++;
		}
		axiscount++;
		if (dev->useff)
		{
			if (ddoi->dwFlags&DIDOI_FFACTUATOR)
				for (int i=0;i<MAXFORCEAXES;i++)
					if (!_Analogue.ForceAxes[i])
					{
						_Analogue.ForceAxes[i]=ddoi->dwType;
						break;
					}
		}
	}
	return DIENUM_CONTINUE;
}
BOOL CALLBACK DIEnumEffectsProc(LPCDIEFFECTINFO pdei,LPVOID pvRef)
{
	return	DIENUM_CONTINUE;
}

void	Analogue::ResetF5()
{
	for (int i=0;i<AU_MAX;i++)
		if (tune[i].allowmouseresetF5)
		{
			axisbases[i]=0x80000000;
			axisvalues[i]=0;
		}
}

#if BOB_LINUX
extern "C" int bob_joystick_present(void);
extern "C" int bob_ffb_available(void);
extern "C" int bob_ffb_game_level(void);
extern "C" int bob_joystick_pad_axes(int* rx, int* ry);
extern "C" int bob_ctl_active(void);
extern "C" int bob_ctl_axes(void);
extern "C" int bob_ctl_axismap(int slot);
#endif
Bool	Analogue::Initialise(intptr_t HWNDw,intptr_t HINSTANCEi,AllowAliasing mousemode,AllowAliasing aliasingmode, bool reinit)
{
	CloseDown();
	forcedevicerestart=false;
	curraliasingmode=aliasingmode;
	currUIaliasingmode=mousemode;
	{for (int i=0;i<MAXFORCEAXES;i++)	   ForceAxes[i]=NULL;}
	{for (int i=0;i<AU_MAX;i++)	   {axisdeltas[i]=0;tune[i].allowmouseresetF5=tune[i].discardnegative=false;}}

	HWND w=(HWND)HWNDw;
	DIdev=Master_3d.g_lpDI;
	if (runtimedevices[0].devid.Data1==0)
	{
		SController::BuildEnumerationTables();
		SController::GetAxisConfig(true);
		SController::SetAxisConfig(false,false);
	}
#if BOB_LINUX
	{
		if (!getenv("BOB_NOJOYDEFAULT") && bob_joystick_present()) {
			int rd; bool have=false;
			for (rd=0; rd<MAXDEVICES && runtimedevices[rd].devid.Data1; rd++)
				if (runtimedevices[rd].devid==GUID_Joystick) have=true;
			if (have && bob_ctl_active()) {
				for (rd=0; rd<MAXDEVICES && runtimedevices[rd].devid.Data1; rd++)
					if (runtimedevices[rd].devid==GUID_Joystick) break;
				have=false;
			}
			if (!have && rd<MAXDEVICES-1 && bob_ctl_active()) {
				bool last=!runtimedevices[rd].devid.Data1;
				runtimedevices[rd].devid=GUID_Joystick;
				runtimedevices[rd].ismouse=false; runtimedevices[rd].useff=bob_ffb_available()!=0;
				runtimedevices[rd].usedelta=false; runtimedevices[rd].bigdead=false;
				runtimedevices[rd].dev=NULL; runtimedevices[rd].dev2=NULL;
				memset(runtimedevices[rd].axismaps,   AU_UNUSED, RunTimeDevDesc::MAXMAPS);
				memset(runtimedevices[rd].sh_axismaps,AU_UNUSED, RunTimeDevDesc::MAXMAPS);
				memset(runtimedevices[rd].hatmaps,    AU_UNUSED, RunTimeDevDesc::MAXMAPS);
				for (int i=0; i<bob_ctl_axes() && i<RunTimeDevDesc::MAXMAPS; i++) {
					int au=bob_ctl_axismap(i);
					if (au>=0) runtimedevices[rd].axismaps[i]=(char)au;
				}
				fprintf(stderr,"[joy] the assigned controls' axes at runtimedevices[%d]: roll %d pitch %d rudder %d throttle %d throttle2 %d prop %d\n",
					rd, bob_ctl_axismap(0), bob_ctl_axismap(1), bob_ctl_axismap(2), bob_ctl_axismap(3), bob_ctl_axismap(4), bob_ctl_axismap(5));
				if (last && rd+1<MAXDEVICES) runtimedevices[rd+1].devid.Data1=0;
			} else
			if (!have && rd<MAXDEVICES-1) {
				runtimedevices[rd].devid=GUID_Joystick;
				runtimedevices[rd].ismouse=false; runtimedevices[rd].useff=bob_ffb_available()!=0;
				runtimedevices[rd].usedelta=false; runtimedevices[rd].bigdead=false;
				runtimedevices[rd].dev=NULL; runtimedevices[rd].dev2=NULL;
				memset(runtimedevices[rd].axismaps,   AU_UNUSED, RunTimeDevDesc::MAXMAPS);
				memset(runtimedevices[rd].sh_axismaps,AU_UNUSED, RunTimeDevDesc::MAXMAPS);
				memset(runtimedevices[rd].hatmaps,    AU_UNUSED, RunTimeDevDesc::MAXMAPS);
				runtimedevices[rd].axismaps[0]=AU_AILERON;
				runtimedevices[rd].axismaps[1]=AU_ELEVATOR;
				int rx=-1, ry=-1;
				if (bob_joystick_pad_axes(&rx,&ry)) {
					if (rx>=0) runtimedevices[rd].axismaps[rx]=AU_RUDDER;
					if (ry>=0) runtimedevices[rd].axismaps[ry]=AU_THROTTLE;
					fprintf(stderr,"[joy] default gamepad mapping installed at runtimedevices[%d] "
						"(0=aileron 1=elevator %d=rudder %d=throttle)\n", rd, rx, ry);
				} else {
				runtimedevices[rd].axismaps[2]=AU_RUDDER;
				runtimedevices[rd].axismaps[3]=AU_THROTTLE;
				fprintf(stderr,"[joy] default flight mapping installed at runtimedevices[%d] "
					"(0=aileron 1=elevator 2=rudder 3=throttle)\n", rd);
				}
				if (rd+1<MAXDEVICES) runtimedevices[rd+1].devid.Data1=0;
			}
		}
	}
	{
		extern const GUID GUID_SysMouse;
		if (!getenv("BOB_NOMOUSEDEFAULT") && !getenv("BOB_NOMOUSE")) {
			int rd; bool have=false;
			for (rd=0; rd<MAXDEVICES && runtimedevices[rd].devid.Data1; rd++)
				if (runtimedevices[rd].devid==GUID_SysMouse) have=true;
			if (!have && rd<MAXDEVICES-1) {
				runtimedevices[rd].devid=GUID_SysMouse;
				runtimedevices[rd].ismouse=true;  runtimedevices[rd].useff=false;
				runtimedevices[rd].usedelta=false; runtimedevices[rd].bigdead=false;
				runtimedevices[rd].dev=NULL; runtimedevices[rd].dev2=NULL;
				memset(runtimedevices[rd].axismaps,   AU_UNUSED, RunTimeDevDesc::MAXMAPS);
				memset(runtimedevices[rd].sh_axismaps,AU_UNUSED, RunTimeDevDesc::MAXMAPS);
				memset(runtimedevices[rd].hatmaps,    AU_UNUSED, RunTimeDevDesc::MAXMAPS);
				runtimedevices[rd].axismaps[0]=AU_UI_X;
				runtimedevices[rd].axismaps[1]=AU_UI_Y;
				if (rd+1<MAXDEVICES) runtimedevices[rd+1].devid.Data1=0;
				fprintf(stderr,"[mouse] default cursor mapping installed at runtimedevices[%d] "
					"(0=UI_X 1=UI_Y)\n", rd);
			}
		}
	}
#endif
	FFdevice=NULL;
	int gotprimdevs=0;
	int secdevscount=2;
	hatkeyplace=AX_FLAG_HATASAXIS;
	DIPROPDWORD	buffprop={{sizeof(DIPROPDWORD),sizeof(DIPROPHEADER),0,DIPH_DEVICE},250};
	for (int devnum=0;runtimedevices[devnum].devid.Data1;devnum++)
	{
		GUID	devid=runtimedevices[devnum].devid;
		if (devid.Data1==1)
			GetFirstJoystick(devid);
		else
		if (devid.Data1==2)
			GetFirstMouse(devid);
		if (devid.Data1>2)
		{
			DIdev->CreateDevice(devid,&runtimedevices[devnum].dev,NULL);
			int hres = runtimedevices[devnum].dev->QueryInterface(IID_IDirectInputDevice2,(LPVOID *)&runtimedevices[devnum].dev2); 
			axiscount=0;hatcount=0;
			buttoncount=0;
			if (runtimedevices[devnum].ismouse)
				if (gotprimdevs&1)
					buttonbase=Raw_A1_Fire+KEYS_PER_STICK*secdevscount++;
				else
				{
					buttonbase=Raw_A2_Fire;
					gotprimdevs|=1;
				}
			else
				if (gotprimdevs&2)
					buttonbase=Raw_A1_Fire+KEYS_PER_STICK*secdevscount++;
				else
				{
					buttonbase=Raw_A1_Fire;
					gotprimdevs|=2;
				}
			objectcount=0;makerelative=false;
			if (!SUCCEEDED(hres))
			{
				runtimedevices[devnum].dev->EnumObjects(DIEnumDeviceObjectsProc,runtimedevices+devnum,DIDFT_BUTTON+DIDFT_AXIS+DIDFT_POV);
				runtimedevices[devnum].dev->SetProperty(DIPROP_BUFFERSIZE,&buffprop.diph);

				DIDATAFORMAT dataform={sizeof(DIDATAFORMAT),sizeof(DIOBJECTDATAFORMAT),makerelative?DIDF_RELAXIS:DIDF_ABSAXIS ,AX_TABLE_SIZE,objectcount,dataobjects};
				runtimedevices[devnum].dev->SetDataFormat(&dataform);
				runtimedevices[devnum].dev2=NULL;
				Mono_Text.Print((UByte*)"1:First attempt");
#ifdef	NDEBUG
				runtimedevices[devnum].dev->SetCooperativeLevel(w,DISCL_FOREGROUND+DISCL_EXCLUSIVE);
#else
				runtimedevices[devnum].dev->SetCooperativeLevel(w,DISCL_BACKGROUND+DISCL_NONEXCLUSIVE);
#endif
				int rv=runtimedevices[devnum].dev->Acquire();
				if (rv!=DI_OK)
				{
					Mono_Text.Print((UByte*)"1:Second attempt");
					runtimedevices[devnum].dev->SetCooperativeLevel(w,DISCL_BACKGROUND+DISCL_NONEXCLUSIVE);
					rv=runtimedevices[devnum].dev->Acquire();
				}
				if (rv!=DI_OK)
					_Error.ReallyEmitSysErr("Could not aquire analogue device %i",devnum);
				char buffer[AX_TABLE_SIZE];
				runtimedevices[devnum].dev2->GetDeviceState(AX_TABLE_SIZE,buffer);
			}
			else
			{
				runtimedevices[devnum].dev->Release();
				runtimedevices[devnum].dev=NULL;
				runtimedevices[devnum].dev2->EnumObjects(DIEnumDeviceObjectsProc,runtimedevices+devnum,DIDFT_BUTTON+DIDFT_AXIS+DIDFT_POV);
				runtimedevices[devnum].dev2->SetProperty(DIPROP_BUFFERSIZE,&buffprop.diph);

				DIDATAFORMAT dataform={sizeof(DIDATAFORMAT),sizeof(DIOBJECTDATAFORMAT),makerelative?DIDF_RELAXIS:DIDF_ABSAXIS ,AX_TABLE_SIZE,objectcount,dataobjects};
				DIPROPDWORD  axismode={{sizeof(DIPROPHEADER) ,sizeof(DIPROPHEADER) , 0,DIPH_DEVICE},makerelative?DIPROPAXISMODE_REL:DIPROPAXISMODE_ABS};
				int rv=runtimedevices[devnum].dev2->SetDataFormat(&dataform);		
				if (rv!=DI_OK)
					_Error.ReallyEmitSysErr("Could not setup data format for analogue device %i",devnum);
				rv=runtimedevices[devnum].dev2->SetProperty(DIPROP_AXISMODE ,& axismode.diph);
				if (!ForceAxes[1])
					runtimedevices[devnum].useff=false;
				Mono_Text.Print((UByte*)"2:First attempt");
				if (runtimedevices[devnum].useff)
				{
 
					FFdevice=runtimedevices[devnum].dev2;
					DIPROPDWORD	centreprop={{sizeof(DIPROPDWORD),sizeof(DIPROPHEADER),0,DIPH_DEVICE},};
					FFdevice->SetProperty(DIPROP_AUTOCENTER,&centreprop.diph);
#ifdef	NDEBUG
					runtimedevices[devnum].dev2->SetCooperativeLevel(w,DISCL_FOREGROUND+DISCL_EXCLUSIVE);
#else
					runtimedevices[devnum].dev2->SetCooperativeLevel(w,DISCL_BACKGROUND+DISCL_EXCLUSIVE);
#endif
				}
				else
#ifdef	NDEBUG
					runtimedevices[devnum].dev2->SetCooperativeLevel(w,DISCL_FOREGROUND+DISCL_EXCLUSIVE);
#else
					runtimedevices[devnum].dev2->SetCooperativeLevel(w,DISCL_BACKGROUND+DISCL_NONEXCLUSIVE);
#endif
				rv=runtimedevices[devnum].dev2->Acquire();
				if (rv!=DI_OK)
				{
				Mono_Text.Print((UByte*)"2:Second attempt");
					runtimedevices[devnum].dev2->SetCooperativeLevel(w,DISCL_BACKGROUND+DISCL_EXCLUSIVE);
					rv=runtimedevices[devnum].dev2->Acquire();
				}
				if (rv!=DI_OK)
				{
				Mono_Text.Print((UByte*)"2:Third attempt");
					runtimedevices[devnum].dev2->SetCooperativeLevel(w,DISCL_BACKGROUND+DISCL_NONEXCLUSIVE);
					rv=runtimedevices[devnum].dev2->Acquire();
				}
				if (rv!=DI_OK)
					_Error.ReallyEmitSysErr("Could not aquire analogue device %i",devnum);
				runtimedevices[devnum].dev2->Poll();
				char buffer[AX_TABLE_SIZE];
				runtimedevices[devnum].dev2->GetDeviceState(AX_TABLE_SIZE,buffer);

			}
		}
	}
	for (int a=0;a<AU_MAX;a++)
		axisvalues[a]=0x8000;
	if (FFdevice)
	{
		FF_gun = FF_buffet = FF_aerodynamic = FF_airframe = (UByte)bob_ffb_game_level();
		fprintf(stderr, "[ff] the game's force levels (aerodynamic, buffet, airframe, guns): %d of 5\n", (int)FF_aerodynamic);
		DWORD result;
		FFdevice-> GetForceFeedbackState(&result);
		SWFF_DestroyAllEffects(FFdevice);
		FFshake.Init(FFdevice);
		FFstiff.Init(FFdevice);
		FFpush.Init(FFdevice);
		FFdamp.Init(FFdevice); 
		ZeroForces();
	}
	readytopoll=true;

	SetDeviceAxisFlags();

	return TRUE;
}
inline	CString	LoadResString(int resnum)
{
	CString s;
	s.LoadString(resnum);
	return s;
};
void	Analogue::ZeroForces()
{
	FFpush.Set(0,0,0);
	FFstiff.Set(0,0,0,0);
	FFshake.Set(0,0,0,0,false);
	FFdamp.Set(0,0);
	FFshake.Poll();
	FFshake.Poll();
	FFstiff.Poll();
	FFstiff.Poll();
	FFpush.Poll();
	FFpush.Poll();
	FFdamp.Poll();
	FFdamp.Poll();
}
#include	"../MFC/RESOURCE.H"
Bool	Analogue::LoadGame()
{
	for (int devnum=0;runtimedevices[devnum].devid.Data1;devnum++)
		if (runtimedevices[devnum].devid.Data1>2)
			if ((Master_3d.g_lpDI->GetDeviceStatus(runtimedevices[devnum].devid))!=DI_OK)
				if ((Master_3d.g_lpDI->GetDeviceStatus(runtimedevices[devnum].devid))!=DI_NOTATTACHED)
					MessageBox(NULL,LoadResString(IDS_REINSTALLORPREFS),LoadResString(IDS_JOYSTICKNOTDETECTED),MB_OK);
				else
					MessageBox(NULL,LoadResString(IDS_RECONNECTORPREFS),LoadResString(IDS_JOYSTICKNOTDETECTED),MB_OK);
	return(TRUE);
}
Bool	Analogue::CloseDown()
{
	readytopoll=false;
	for (int devnum=0;runtimedevices[devnum].devid.Data1;devnum++)
	{
		if (runtimedevices[devnum].dev2)
		{
			runtimedevices[devnum].dev2->Unacquire();
			runtimedevices[devnum].dev2->Release();
			runtimedevices[devnum].dev2=NULL;
			runtimedevices[devnum].dev=NULL;
		}
		else
		if (runtimedevices[devnum].dev)
		{
			runtimedevices[devnum].dev->Unacquire();
			runtimedevices[devnum].dev->Release();
			runtimedevices[devnum].dev=NULL;
		}
	}
	FFdevice=NULL;
	FFshake.Init(FFdevice);
	FFstiff.Init(FFdevice);
	FFpush.Init(FFdevice);
	FFdamp.Init(FFdevice);
	return TRUE;
}

void	Analogue::PollForces()
{
	if (!readytopoll)	
		return;
	if (!FFdevice)
		return;
	FFpush.Tick();
	FFstiff.Tick();
	FFshake.Tick();
	FFdamp.Tick();
	switch	(lastFFeffect)
	{
	case 0:		if (FFpush.Poll())	{	lastFFeffect=1;	return;		}
	case 1:		if (FFstiff.Poll())	{	lastFFeffect=2;	return;		}
	case 2:		if (FFshake.Poll())	{	lastFFeffect=3;	return;		}
	case 3:		if (FFdamp.Poll())	{	lastFFeffect=0;	return;		}

	case 4:
				if (FFpush.Poll())	{	lastFFeffect=1;	return;		}
	case 5:
				if (FFstiff.Poll())	{	lastFFeffect=2;	return;		}

	case 6:		if (FFshake.Poll())	{	lastFFeffect=3;	return;		}
	}
	
}
void	Analogue::PollPosition()
{
	if (!readytopoll)	
		return;
	enum	{NUMREADINGS=100};
	DIDEVICEOBJECTDATA	readings[NUMREADINGS];
	for (int devnum=0;runtimedevices[devnum].devid.Data1;devnum++)
	if (runtimedevices[devnum].dev || runtimedevices[devnum].dev2)
	{
		int rv=DI_OK;
		if (runtimedevices[devnum].dev2)
		{
			rv=runtimedevices[devnum].dev2->Poll();
			if (rv==DIERR_INPUTLOST)
			{
				runtimedevices[devnum].dev2->Acquire();
				rv=runtimedevices[devnum].dev2->Poll();
			}
		}
		if (rv!=DI_OK && rv!=DI_NOEFFECT)
			Mono_Text.PrintHexAt(60,devnum,rv,8);
		if (rv==DI_OK || rv==DI_NOEFFECT)
		for (int foreverlimit=15;--foreverlimit;)
		{
			ULong numelts=NUMREADINGS;
			if (runtimedevices[devnum].dev2)
			{
				rv=runtimedevices[devnum].dev2->GetDeviceData(sizeof(DIDEVICEOBJECTDATA),readings,&numelts,0);
				if (rv==DIERR_INPUTLOST)
				{
					runtimedevices[devnum].dev2->Acquire();
					rv=runtimedevices[devnum].dev2->GetDeviceData(sizeof(DIDEVICEOBJECTDATA),readings,&numelts,0);
				}
			}
			else
			{
				rv=runtimedevices[devnum].dev->GetDeviceData(sizeof(DIDEVICEOBJECTDATA),readings,&numelts,0);
				if (rv==DIERR_INPUTLOST)
				{
					runtimedevices[devnum].dev->Acquire();
					rv=runtimedevices[devnum].dev->GetDeviceData(sizeof(DIDEVICEOBJECTDATA),readings,&numelts,0);
				}
			}
		if (rv!=DI_OK)
			Mono_Text.PrintHexAt(70,devnum,rv,8);
		if (rv!=DI_OK && rv!=DI_BUFFEROVERFLOW)
		{
			break;
		}
		breakif (!numelts);
			for (DIDEVICEOBJECTDATA* datum=readings;numelts;datum++,numelts--)
			{
				if (datum->dwOfs>=AX_FLAG_RELAXIS)
				{
					int theaxis=(datum->dwOfs-AX_FLAG_RELAXIS)>>2;
#if BOB_LINUX
					{	static int off=-1; if (off<0) off=getenv("BOB_NO_MOUSEMODE_FIX")?1:0;
						if (!off && (theaxis==AU_VIEWH || theaxis==AU_VIEWP) && bob_mouse_shifted()) continue;
					}
#endif
					if (theaxis<32)
						if (axisscales[theaxis])
						{
							if (axisbases[theaxis]==0x80000000)	
							{
								axisbases[theaxis]=0;
								axisvalues[theaxis]=0;
							}
							else
							{
								if (SLong(datum->dwData)>>16!=SLong(datum->dwData)>>24)
								{
									mouseusesabsolute=true;
									forcedevicerestart=true;
								}
								axisbases[theaxis]+=(SWord)datum->dwData;
								int newval=MULSHSIN(axisbases[theaxis],axisscales[theaxis],8);
								if (tune[theaxis].discardnegative && newval<0)
								{
									newval=0;
									axisbases[theaxis]=0;
								}
								else
								if (newval<-0x7fff)
								{
									newval=-0x7fff;
									axisbases[theaxis]=SHDIVSIN(newval,8,axisscales[theaxis]);	
								}
								else
								if (newval>0x7fff)
								{
									newval=0x7fff;
									axisbases[theaxis]=SHDIVSIN(newval,8,axisscales[theaxis]);	
								}
								axisvalues[theaxis]=newval;
							}
						}
						else
						{
							int newval=axisvalues[theaxis]+(SWord)datum->dwData;
							if (newval<-0x7fff)
								newval=-0x7fff;
							if (newval>0x7fff)
								newval=0x7fff;
							axisvalues[theaxis]=newval;
						}

				}
				else
				if (datum->dwOfs>=AX_FLAG_AXIS)
				{
					int theaxis=(datum->dwOfs-AX_FLAG_AXIS)>>2;
					if (theaxis<32)
						if (axisscales[theaxis])
						{
							if (axisbases[theaxis]==0x80000000)
							{
								axisbases[theaxis]=MULSHSIN(datum->dwData,axisscales[theaxis],8);
								axisvalues[theaxis]=0;
							}
							int newval=(MULSHSIN(datum->dwData,axisscales[theaxis],8)-axisbases[theaxis]);
							if (newval<-0x7fff)
								newval=0-0x7fff;
							if (newval>0x7fff)
								newval=0X7FFF;
							if (tune[theaxis].deadzones && tune[theaxis].mode>=AM_LOW && tune[theaxis].mode<=AM_HIGH)
							{
								int dzv=tune[theaxis].deadzones>>7;
								if (newval>0)
								{
									if (newval>dzv)
										axisdeltas[theaxis]=newval-dzv;
									else	
										axisdeltas[theaxis]=0;
								}
								else
								{
									if (newval<-dzv)
										axisdeltas[theaxis]=newval+dzv;
									else	
										axisdeltas[theaxis]=0;
								}
							}
							else
							{
								axisvalues[theaxis]=newval;
							}
						}
						else
						{
							if (datum->dwData==0)
								axisvalues[theaxis]=-0x7fff;
							else
								axisvalues[theaxis]=datum->dwData-0x8000;
						}
				}
				else
				if (datum->dwOfs>=AX_FLAG_HATASAXIS)
				{
					int dx=0,dy=0;
					if ((datum->dwData&0xffff)!=0xffff)
					switch(datum->dwData/1125)
					{
					case 32: case 33: case 34:
					case 0:	case 1: case 30: case 31:	dx=0;dy=1;				break;
					case 2: case 3: case 4: case 5:		dx=1;dy=1;				break;
					case 6: case 7:	case 8: case 9:		dx=1;dy=0;				break;
					case 10: case 11: case 12: case 13:	dx=1,dy=-1;				break;
					case 14: case 15: case 16: case 17:	dx=0;dy=-1;				break;
					case 18: case 19: case 20: case 21:	dx=-1;dy=-1;			break;
					case 22: case 23: case 24: case 25:	dx=-1;dy=0;				break;
					case 26: case 27: case 28: case 29:	dx=-1;dy=1;				break;
					}
					int axis=(datum->dwOfs-AX_FLAG_HATASAXIS)>>2;
					dx*=axisscales[axis];dy*=axisscales[axis+1];
					axisdeltas[axis]=dx;
					axisdeltas[axis+1]=dy;
				}
				else
				if (datum->dwOfs>=hatkeyplace)
				{
					int pressing;
					int base=datum->dwOfs;
					if ((datum->dwData&0xffff)==0xffff)
						pressing=8;
					else
						pressing=(((datum->dwData/2250)+1)&0x0e)>>1;

					for (int i=0;i<8;i++)
						if (i!=pressing)
							Inst3d::OnKeyUp(base+i);
						else
							Inst3d::OnKeyDown(base+i);
						
				}
				else
				{
					if (datum->dwData&0x80)
						Inst3d::OnKeyDown(datum->dwOfs);
					else
						Inst3d::OnKeyUp(datum->dwOfs);

				}
			}
		};
	}
	for (int i=0,j;i<AU_MAX;i++)
		if ((j=(SWord)axisdeltas[i])!=0)
		{
			j+=(SWord)axisvalues[i];
			if (j>32767)
				axisvalues[i]=32767;
			else
			if (j<-32767)
				axisvalues[i]=-32767;
			else
			{
				axisvalues[i]=j;
			}

		}
	PollForces();
}
SWord	Analogue::ReadPosition(AxisUses a)
{
  return axisvalues[a];
}

struct	Inf	{_GUID* g;int buts,hats,axes;bool foundone;};
static BOOL CALLBACK DIEnumDevicesProc(const DIDEVICEINSTANCE *ddi,LPVOID pvRef)
{
	Inf* inf=(Inf*) pvRef;
	inf->g[0]=ddi->guidInstance;
	inf->foundone=true;
	return	DIENUM_STOP;
}
bool	Analogue::GetFirstMouse(struct _GUID &uid,int *numbuts,int *numhats)
{
	Inf inf={&uid};
	DIdev->EnumDevices(DIDEVTYPE_MOUSE,DIEnumDevicesProc,&inf,DIEDFL_ATTACHEDONLY);
	return	inf.foundone;
}
bool	Analogue::GetFirstJoystick(struct _GUID &uid,int * axes,int *numbuts,int *numhats)
{
	Inf inf={&uid};
	DIdev->EnumDevices(DIDEVTYPE_JOYSTICK,DIEnumDevicesProc,&inf,DIEDFL_ATTACHEDONLY);
	return	inf.foundone;
}

void	FF_Push::Init(IDirectInputDevice2A* d)	
{
	triggerX=triggerZ=false;MX=MZ=0x8000;durationX=durationZ=0;
	dev=d;
	if (pForceX)  pForceX->Release();	pForceX=NULL;
	if (pForceY)  pForceY->Release();	pForceY=NULL;
	if (dev)
	{
		SWFF_CreateRawAxisForceEffect(dev,&pForceX,0,X_AXIS);
		SWFF_CreateRawAxisForceEffect(dev,&pForceY,0,Y_AXIS);
		pForceX->Start(1,0);
		pForceY->Start(1,0);
	}

}

bool	FF_Push::Set(SWord x,SWord z,int dur)
{
	if (x==MX && z==MZ && (ULong)(durationX-dur-5)<10 && (ULong)(durationZ-dur-5)<10)
		return false;
	MX=x;MZ=z;
	durationX=durationZ=dur;
	triggerX=triggerZ=true;
	return true;
}

bool	FF_Push::SetX(SWord x,int dur)
{
	if (x==MX && (ULong)(durationX-dur-5)<10)
		return false;
	MX=x;
	durationX=dur;
	triggerX=true;
	return true;
}

bool	FF_Push::SetZ(SWord z,int dur)
{
	if (z==MZ && (ULong)(durationZ-dur-5)<10)
		return false;
	MZ=z;
	durationZ=dur;
	triggerZ=true;
	return true;
}


bool	FF_Push::Poll()
{
	if (!(triggerX||triggerZ))	return false;
	if (durationX<0)
		MX=0;
	if (durationZ<0)
		MZ=0;
	if (triggerX)
	{
		if (pForceX)		SWFF_ChangeRawAxisForceEffect(pForceX, MX);
		if (pForceX)		pForceX->Start(1,0);

		triggerX=false;
		return true;
	}
		if (pForceY)		SWFF_ChangeRawAxisForceEffect(pForceY, MZ);
		if (pForceY)		pForceY->Start(1,0);
		triggerZ=false;
		return true;
}
bool	FF_Push::Tick()
{
	if (durationX==0)
		triggerX=true;
	if (durationZ==0)
		triggerZ=true;
	durationX--;
	durationZ--;
	return false;
}
bool	FF_Stiff::Set(SWord cx,SWord cz,SWord sx,SWord sz)
{
	if (cx==CX && cz==CZ && sx==SX && sz==SZ)
		return false;
	CX=cx;CZ=cz;
	SX=sx;SZ=sz;
	trigger=true;
	return true;
}

bool	FF_Stiff::SetX(SWord cx,SWord sx)
{
	if (cx==CX && sx==SX)
		return false;
	CX=cx;
	SX=sx;
	trigger=true;
	return true;
}

bool	FF_Stiff::SetZ(SWord cz,SWord sz)
{
	if (cz==CZ && sz==SZ)
		return false;
	CZ=cz;
	SZ=sz;
	trigger=true;
	return true;
}

void	FF_Stiff::Init(IDirectInputDevice2A* d)	
{
	trigger=false;
	CX=CZ=SX=SZ=0x0000;
	dev=d;
	if (pStiffX)	pStiffX->Release();
	if (pStiffY)	pStiffY->Release();
	pStiffX=pStiffY=NULL;
	if (d)
	{
		SWFF_CreateAxisCenter(dev,&pStiffX,0,0,X_AXIS);
		SWFF_CreateAxisCenter(dev,&pStiffY,0,0,Y_AXIS);
		if (pStiffX)
		{
			pStiffX->Start(1,0);
			pStiffY->Start(1,0);
		}
	}
}
bool	FF_Stiff::Poll()
{
	if (!trigger)	return false;
	if (pStiffX)		SWFF_ChangeAxisCenter(pStiffX, SX, CX/3);
	if (pStiffX)		pStiffX->Start(1,0);
	if (pStiffY)		SWFF_ChangeAxisCenter(pStiffY, SZ, CZ/3);
	if (pStiffY)		pStiffY->Start(1,0);
	trigger=false;
	return true;
}

bool	FF_Damp::Set(SWord mx,SWord mz)
{
	if (mx!=MX || mz!=MZ)
	{
		trigger=true;
		MX=mx;
		MZ=mz;
		return true;
	}
	else
		return	false;

}
bool	FF_Damp::SetX(SWord mx)
{
	if (mx!=MX)
	{
		trigger=true;
		MX=mx;
		return true;
	}
	else
		return	false;
}
bool	FF_Damp::SetZ(SWord mz)
{
	if (mz!=MZ)
	{
		trigger=true;
		MZ=mz;
		return true;
	}
	else
		return	false;
}
void	FF_Damp::Init(IDirectInputDevice2A* d)	
{
	trigger=false;
	MX=MZ=3000;
	dev=d;
	if (pDampX)	pDampX->Release();
	if (pDampY)	pDampY->Release();
	pDampX=pDampY=NULL;
	if (d)
	{
		SWFF_CreateAxisDamping(dev,&pDampX,1000,X_AXIS);
		SWFF_CreateAxisDamping(dev,&pDampY,1000,Y_AXIS);
		if (pDampX)
		{
			pDampX->Start(1,0);
			pDampY->Start(1,0);
		}
	}
}
bool	FF_Damp::Poll()
{
	if (!trigger)	return false;
	if (pDampX)		SWFF_ChangeAxisDamping(pDampX, MX);
	if (pDampX)		pDampX->Start(1,0);
	if (pDampY)		SWFF_ChangeAxisDamping(pDampY, MZ);
	if (pDampY)		pDampY->Start(1,0);
	trigger=false;
	return true;
}

bool	FF_Shake::Set(SWord mx,SWord mz,SWord fx,SWord fz,bool rnd)
{
	if (MX==mx && MZ==mz && FX==fx && FZ==fz && randomX==rnd && randomZ==rnd)
		return false;
	if (rnd && pRandX==NULL)
		return false;
	MX=mx;MZ=mz;
	FX=fx;FZ=fz;
	randomX=randomZ=rnd;
	triggerX=triggerZ=true;
	return true;
}

bool	FF_Shake::SetX(SWord mx,SWord fx,bool rnd)
{
	if (MX==mx && FX==fx && randomX==rnd)
		return false;
	if (rnd && pRandX==NULL)
		return false;
	MX=mx;
	FX=fx;
	randomX=rnd;
	triggerX=true;
	return true;
}

bool	FF_Shake::SetZ(SWord mz,SWord fz,bool rnd)
{
	if (MZ==mz && FZ==fz && randomZ==rnd)
		return false;
	if (rnd && pRandY==NULL)
		return false;
	MZ=mz;
	FZ=fz;
	randomZ=rnd;
	triggerZ=true;
	return true;
}

void	FF_Shake::Init(IDirectInputDevice2A* d)	
{
	triggerX=triggerZ=randomX=randomZ=false;MX=MZ=FX=FZ=0x8000;dev=d;
	if (pShakeX)	pShakeX->Release();	pShakeX=NULL;
	if (pShakeY)	pShakeY->Release();	pShakeY=NULL;
	if (pRandX)		pRandX->Release();	pRandX=NULL;
	if (pRandY)		pRandY->Release();	pRandY=NULL;
	if (d)
	{
		SWFF_CreateROMEffect(dev,&pRandX,GUID_RandomNoise,INFINITE,0,0,-1);
		SWFF_CreateROMEffect(dev,&pRandY,GUID_RandomNoise,INFINITE,0,9000,-1);
		SWFF_CreatePeriodicEffect(dev,&pShakeX,SQUARE_HIGH,INFINITE,0,0,0,0,0,0,0,0,-1);
		SWFF_CreatePeriodicEffect(dev,&pShakeY,SQUARE_HIGH,INFINITE,0,0,0,0,0,0,0,0,-1);
		if (pRandX)
		{
			pRandX->Start(1,0);
			pRandY->Start(1,0);
		}
		pShakeX->Start(1,0);
		pShakeY->Start(1,0);
	}

}
bool	FF_Shake::Poll()
{
	if (!(triggerX || triggerZ))
		return false;
	if (triggerX)
	{
		if (randomX!=lastrandomX)
			if (lastrandomX)
			{
				if (pRandX)		SWFF_SetGain(pRandX,0);
				if (pRandX)		pRandX->Start(1,0);
			}
			else
			{
				if (pShakeX)		SWFF_SetPeriodic(pShakeX,0,0,0,0);
				if (pShakeX)		pShakeX->Start(1,0);
			}
		if (randomX)
		{
			if (pRandX)		SWFF_SetGain(pRandX, MX);
			if (pRandX)		pRandX->Start(1,0);
		}
		else
		{
			if (pShakeX)		SWFF_SetPeriodic(pShakeX, MX, 0, 0, HZ_TO_uS(FX));
		 	if (pShakeX)		pShakeX->Start(1,0);
		}
		triggerX=false;
		lastrandomX=randomX;
		return true;
	}
	{
		if (randomZ!=lastrandomZ)
			if (lastrandomZ)
			{
				if (pRandY)		SWFF_SetGain(pRandY,0);
				if (pRandY)		pRandY->Start(1,0);
			}
			else
			{
				if (pShakeY)		SWFF_SetPeriodic(pShakeY,0,0,0,0);
			 	if (pShakeY)		pShakeY->Start(1,0);
			}
		if (randomZ)
		{
			if (pRandY)		SWFF_SetGain(pRandY, MZ);
			if (pRandY)		pRandY->Start(1,0);
		}
		else
		{
			if (pShakeY)		SWFF_SetPeriodic(pShakeY, MZ, 0, 0, HZ_TO_uS(FZ));
		 	if (pShakeY)		pShakeY->Start(1,0);
		}
		triggerZ=false;
		lastrandomZ=randomZ;
		return true;
	}
}

HRESULT SWFF_SetSpringConstants(
	IN LPDIRECTINPUTEFFECT pDIEffect,
	IN DWORD lXCoefficient,
	IN DWORD lXOffset,
	IN DWORD lYCoefficient,
	IN DWORD lYOffset)
{

	DIEFFECT thisEffect = { sizeof(DIEFFECT) };
	DICONDITION DIConditionStruct[2];
	DIConditionStruct[0].lOffset				= lXOffset;
	DIConditionStruct[0].lPositiveCoefficient	= lXCoefficient;
	DIConditionStruct[0].lNegativeCoefficient	= lXCoefficient;
	DIConditionStruct[0].dwPositiveSaturation	= 10000;
	DIConditionStruct[0].dwNegativeSaturation	= 10000;
	DIConditionStruct[0].lDeadBand				= 0;
	DIConditionStruct[1].lOffset				= lYOffset;
	DIConditionStruct[1].lPositiveCoefficient	= lYCoefficient;
	DIConditionStruct[1].lNegativeCoefficient	= lYCoefficient;
	DIConditionStruct[1].dwPositiveSaturation	= 10000;
	DIConditionStruct[1].dwNegativeSaturation	= 10000;
	DIConditionStruct[1].lDeadBand				= 0;

	DWORD cbTypeSpecificParams;
	PVOID pvTypeSpecificParams;
		cbTypeSpecificParams = sizeof(DICONDITION[2]);
		pvTypeSpecificParams = &DIConditionStruct[0];
	thisEffect.cbTypeSpecificParams		= cbTypeSpecificParams;
	thisEffect.lpvTypeSpecificParams	= pvTypeSpecificParams;

	return pDIEffect->SetParameters(&thisEffect, DIEP_TYPESPECIFICPARAMS);
}
	
HRESULT SWFF_SetGain(
	IN LPDIRECTINPUTEFFECT pDIEffect,
	IN DWORD dwGain)
{
	if(pDIEffect == NULL)
		return SFERR_INVALID_PARAM;

	DIEFFECT thisEffect = { sizeof(DIEFFECT) };
	thisEffect.dwGain = dwGain;
	return pDIEffect->SetParameters(&thisEffect, DIEP_GAIN);
}
HRESULT SWFF_CreateAxisCenter(
	IN LPDIRECTINPUTDEVICE2 pDIDevice, 
	IN OUT LPDIRECTINPUTEFFECT * ppDIEffect,
	IN LONG lMagnitude,
	IN LONG lCentre,
	IN DWORD dwAxis)
{
	if(pDIDevice == NULL || ppDIEffect == NULL)
		return SFERR_INVALID_PARAM;

	if(!(dwAxis == X_AXIS || dwAxis == Y_AXIS))
		return SFERR_INVALID_PARAM;

	*ppDIEffect = NULL;

	GUID guid=GUID_Spring;

	LPDIRECTINPUTEFFECT  pRawForce;

	DICONSTANTFORCE DIConstantForceStruct;
	DIConstantForceStruct.lMagnitude = lMagnitude;

	DICONDITION DIConditionStruct;
	DIConditionStruct.lOffset				= lCentre;
	DIConditionStruct.lPositiveCoefficient	= lMagnitude;
	DIConditionStruct.lNegativeCoefficient	= lMagnitude;
	DIConditionStruct.dwPositiveSaturation	= 10000;
	DIConditionStruct.dwNegativeSaturation	= 10000;
	DIConditionStruct.lDeadBand				= 100;

	DWORD rgdwAxes[1];
	if(dwAxis == X_AXIS)
		rgdwAxes[0] = _Analogue.ForceAxes[0];
	else
		rgdwAxes[0] = _Analogue.ForceAxes[1];

	LONG rglDirection[1];
	rglDirection[0] = 0;

	DIEFFECT DIEffect;
	DIEffect.dwSize					= sizeof(DIEFFECT);
	DIEffect.dwFlags				= DIEFF_OBJECTIDS | DIEFF_CARTESIAN;
	DIEffect.dwDuration				= INFINITE;
	DIEffect.dwSamplePeriod			= HZ_TO_uS(100);
	DIEffect.dwGain					= 10000;
	DIEffect.dwTriggerButton		= DIEB_NOTRIGGER;
	DIEffect.dwTriggerRepeatInterval= 0;
	DIEffect.cAxes					= 1;
	DIEffect.rgdwAxes				= rgdwAxes;
	DIEffect.rglDirection			= rglDirection;
	DIEffect.lpEnvelope				= NULL;
	DIEffect.cbTypeSpecificParams	= sizeof(DICONDITION);
	DIEffect.lpvTypeSpecificParams	= &DIConditionStruct;

	HRESULT hRet;
	hRet = pDIDevice->CreateEffect(GUID_Spring, &DIEffect, &pRawForce, NULL);
	if(FAILED(hRet)) return hRet;

	*ppDIEffect = pRawForce;
	return SUCCESS;
}
HRESULT SWFF_ChangeAxisCenter(
	IN LPDIRECTINPUTEFFECT pDIEffect,
	IN LONG lMagnitude,
	IN LONG lCentre)
{
	if(pDIEffect == NULL)
		return SFERR_INVALID_PARAM;

	DICONDITION DIConditionStruct;
	DIConditionStruct.lOffset				= lCentre;
	DIConditionStruct.lPositiveCoefficient	= lMagnitude;
	DIConditionStruct.lNegativeCoefficient	= lMagnitude;
	DIConditionStruct.dwPositiveSaturation	= 10000;
	DIConditionStruct.dwNegativeSaturation	= 10000;
	DIConditionStruct.lDeadBand				= 100;

	DIEFFECT DIEffect;
	DIEffect.dwSize					= sizeof(DIEFFECT);
	DIEffect.dwFlags				= DIEFF_OBJECTIDS | DIEFF_CARTESIAN;
	DIEffect.dwDuration				= INFINITE;
	DIEffect.dwSamplePeriod			= HZ_TO_uS(100);
	DIEffect.dwGain					= 10000;
	DIEffect.dwTriggerButton		= DIEB_NOTRIGGER;
	DIEffect.dwTriggerRepeatInterval= 0;
	DIEffect.cAxes					= 1;
	DIEffect.rgdwAxes				= NULL;
	DIEffect.rglDirection			= NULL;
	DIEffect.lpEnvelope				= NULL;
	DIEffect.cbTypeSpecificParams	= sizeof(DICONDITION);
	DIEffect.lpvTypeSpecificParams	= &DIConditionStruct;

	return pDIEffect->SetParameters(&DIEffect, DIEP_TYPESPECIFICPARAMS);
}
HRESULT SWFF_CreateAxisDamping(
	IN LPDIRECTINPUTDEVICE2 pDIDevice, 
	IN OUT LPDIRECTINPUTEFFECT * ppDIEffect,
	IN LONG lMagnitude,
	IN DWORD dwAxis)
{
	if(pDIDevice == NULL || ppDIEffect == NULL)
		return SFERR_INVALID_PARAM;

	if(!(dwAxis == X_AXIS || dwAxis == Y_AXIS))
		return SFERR_INVALID_PARAM;

	*ppDIEffect = NULL;

	LPDIRECTINPUTEFFECT  pRawForce;

	DICONSTANTFORCE DIConstantForceStruct;
	DIConstantForceStruct.lMagnitude = lMagnitude;

	DICONDITION DIConditionStruct;
	DIConditionStruct.lOffset				= 0;
	DIConditionStruct.lPositiveCoefficient	= lMagnitude;
	DIConditionStruct.lNegativeCoefficient	= lMagnitude;
	DIConditionStruct.dwPositiveSaturation	= 10000;
	DIConditionStruct.dwNegativeSaturation	= 10000;
	DIConditionStruct.lDeadBand				= 0;

	DWORD rgdwAxes[1];
	if(dwAxis == X_AXIS)
		rgdwAxes[0] = _Analogue.ForceAxes[0];
	else
		rgdwAxes[0] = _Analogue.ForceAxes[1];

	LONG rglDirection[1];
	rglDirection[0] = 0;

	DIEFFECT DIEffect;
	DIEffect.dwSize					= sizeof(DIEFFECT);
	DIEffect.dwFlags				= DIEFF_OBJECTIDS | DIEFF_CARTESIAN;
	DIEffect.dwDuration				= INFINITE;
	DIEffect.dwSamplePeriod			= HZ_TO_uS(100);
	DIEffect.dwGain					= 10000;
	DIEffect.dwTriggerButton		= DIEB_NOTRIGGER;
	DIEffect.dwTriggerRepeatInterval= 0;
	DIEffect.cAxes					= 1;
	DIEffect.rgdwAxes				= rgdwAxes;
	DIEffect.rglDirection			= rglDirection;
	DIEffect.lpEnvelope				= NULL;
	DIEffect.cbTypeSpecificParams	= sizeof(DICONDITION);
	DIEffect.lpvTypeSpecificParams	= &DIConditionStruct;

	HRESULT hRet;
	hRet = pDIDevice->CreateEffect(GUID_Damper, &DIEffect, &pRawForce, NULL);
	if(FAILED(hRet)) return hRet;

	*ppDIEffect = pRawForce;
	return SUCCESS;
}

HRESULT SWFF_ChangeAxisDamping(
	IN LPDIRECTINPUTEFFECT pDIEffect,
	IN LONG lMagnitude
	)
{
	if(pDIEffect == NULL)
		return SFERR_INVALID_PARAM;

	DICONDITION DIConditionStruct;
	DIConditionStruct.lOffset				= 0;
	DIConditionStruct.lPositiveCoefficient	= lMagnitude;
	DIConditionStruct.lNegativeCoefficient	= lMagnitude;
	DIConditionStruct.dwPositiveSaturation	= 10000;
	DIConditionStruct.dwNegativeSaturation	= 10000;
	DIConditionStruct.lDeadBand				= 0;

	DIEFFECT DIEffect;
	DIEffect.dwSize					= sizeof(DIEFFECT);
	DIEffect.dwFlags				= DIEFF_OBJECTIDS | DIEFF_CARTESIAN;
	DIEffect.dwDuration				= INFINITE;
	DIEffect.dwSamplePeriod			= HZ_TO_uS(100);
	DIEffect.dwGain					= 10000;
	DIEffect.dwTriggerButton		= DIEB_NOTRIGGER;
	DIEffect.dwTriggerRepeatInterval= 0;
	DIEffect.cAxes					= 1;
	DIEffect.rgdwAxes				= NULL;
	DIEffect.rglDirection			= NULL;
	DIEffect.lpEnvelope				= NULL;
	DIEffect.cbTypeSpecificParams	= sizeof(DICONDITION);
	DIEffect.lpvTypeSpecificParams	= &DIConditionStruct;

	return pDIEffect->SetParameters(&DIEffect, DIEP_TYPESPECIFICPARAMS);
}

HRESULT SWFF_ChangeRawAxisForceEffect(
	IN LPDIRECTINPUTEFFECT pDIEffect,
	IN LONG lMagnitude)
{
	if(pDIEffect == NULL)
		return SFERR_INVALID_PARAM;


	GUID guid=GUID_Spring;

	DICONSTANTFORCE DIConstantForceStruct;
	DIConstantForceStruct.lMagnitude = lMagnitude;

	DIEFFECT DIEffect;
	DIEffect.dwSize					= sizeof(DIEFFECT);
	DIEffect.dwFlags				= DIEFF_OBJECTIDS | DIEFF_CARTESIAN;
	DIEffect.dwDuration				= INFINITE;
	DIEffect.dwSamplePeriod			= HZ_TO_uS(100);
	DIEffect.dwGain					= 10000;
	DIEffect.dwTriggerButton		= DIEB_NOTRIGGER;
	DIEffect.dwTriggerRepeatInterval= 0;
	DIEffect.cAxes					= 1;
	DIEffect.rgdwAxes				= NULL;
	DIEffect.rglDirection			= NULL;
	DIEffect.lpEnvelope				= NULL;
	DIEffect.cbTypeSpecificParams	= sizeof(DICONSTANTFORCE);
	DIEffect.lpvTypeSpecificParams	= &DIConstantForceStruct;

	return pDIEffect->SetParameters(&DIEffect, DIEP_TYPESPECIFICPARAMS);
}

HRESULT SWFF_CreateRawAxisForceEffect(
	IN LPDIRECTINPUTDEVICE2 pDIDevice, 
	IN OUT LPDIRECTINPUTEFFECT * ppDIEffect,
	IN LONG lMagnitude,
	IN DWORD dwAxis)
{
	if(pDIDevice == NULL || ppDIEffect == NULL)
		return SFERR_INVALID_PARAM;

	if(!(dwAxis == X_AXIS || dwAxis == Y_AXIS))
		return SFERR_INVALID_PARAM;

	*ppDIEffect = NULL;

	LPDIRECTINPUTEFFECT  pRawForce;

	DICONSTANTFORCE DIConstantForceStruct;
	DIConstantForceStruct.lMagnitude = lMagnitude;

	DWORD rgdwAxes[1];
	if(dwAxis == X_AXIS)
		rgdwAxes[0] = _Analogue.ForceAxes[0];
	else
		rgdwAxes[0] = _Analogue.ForceAxes[1];

	LONG rglDirection[1];
	rglDirection[0] = 0;

	DIEFFECT DIEffect;
	DIEffect.dwSize					= sizeof(DIEFFECT);
	DIEffect.dwFlags				= DIEFF_OBJECTIDS | DIEFF_CARTESIAN;
	DIEffect.dwDuration				= INFINITE;
	DIEffect.dwSamplePeriod			= HZ_TO_uS(100);
	DIEffect.dwGain					= 10000;
	DIEffect.dwTriggerButton		= DIEB_NOTRIGGER;
	DIEffect.dwTriggerRepeatInterval= 0;
	DIEffect.cAxes					= 1;
	DIEffect.rgdwAxes				= rgdwAxes;
	DIEffect.rglDirection			= rglDirection;
	DIEffect.lpEnvelope				= NULL;
	DIEffect.cbTypeSpecificParams	= sizeof(DICONSTANTFORCE);
	DIEffect.lpvTypeSpecificParams	= &DIConstantForceStruct;

	HRESULT hRet;
	hRet = pDIDevice->CreateEffect(GUID_ConstantForce, &DIEffect, &pRawForce, NULL);
	if(FAILED(hRet)) return hRet;

	*ppDIEffect = pRawForce;
	return SUCCESS;
}

HRESULT SWFF_CreateROMEffect(
	IN LPDIRECTINPUTDEVICE2 pDIDevice, 
	IN OUT LPDIRECTINPUTEFFECT * ppDIEffect,
	IN REFGUID refGUID,
	IN DWORD dwDuration,		
	IN DWORD dwGain,
	IN DWORD dwDirection,		
	IN LONG lButton)			
{
	if(pDIDevice == NULL || ppDIEffect == NULL)
		return SFERR_INVALID_PARAM;
	*ppDIEffect = NULL;

	LPDIRECTINPUTEFFECT  pROMEffect = NULL;

	DIENVELOPE DIEnvelopeStruct;				
	DIEnvelopeStruct.dwSize = sizeof(DIENVELOPE);
	DIEnvelopeStruct.dwAttackTime = 0;
	DIEnvelopeStruct.dwAttackLevel = 10000;
	DIEnvelopeStruct.dwFadeTime = 0;
	DIEnvelopeStruct.dwFadeLevel = 10000;

	DWORD rgdwAxes[2];
	rgdwAxes[0] = _Analogue.ForceAxes[0];
	rgdwAxes[1] = _Analogue.ForceAxes[1];

	LONG rglDirection[2];
	rglDirection[0] = dwDirection;
	rglDirection[1] = 0;

	DIEFFECT DIEffect;
	DIEffect.dwSize					= sizeof(DIEFFECT);
	DIEffect.dwFlags				= DIEFF_OBJECTIDS | DIEFF_POLAR;
	DIEffect.dwDuration				= dwDuration;
	DIEffect.dwSamplePeriod			= DEFAULT_ROM_EFFECT_OUTPUTRATE;
	DIEffect.dwGain					= dwGain;
	DIEffect.dwTriggerButton		= lButton == -1 ? DIEB_NOTRIGGER : FIELD_OFFSET(DIJOYSTATE, rgbButtons) + lButton;
	DIEffect.dwTriggerRepeatInterval= 0;
	DIEffect.cAxes					= 2;
	DIEffect.rgdwAxes				= rgdwAxes;
	DIEffect.rglDirection			= rglDirection;
	DIEffect.lpEnvelope				= &DIEnvelopeStruct;
	DIEffect.cbTypeSpecificParams	= 0;
	DIEffect.lpvTypeSpecificParams	= NULL;

	HRESULT hRet = pDIDevice->CreateEffect(refGUID, &DIEffect, &pROMEffect, NULL);
	if(FAILED(hRet)) return hRet;

	*ppDIEffect = pROMEffect;
	return SUCCESS;
}

HRESULT SWFF_CreatePeriodicEffect(	IN LPDIRECTINPUTDEVICE2 pDIDevice,
								IN OUT LPDIRECTINPUTEFFECT* ppDIEffect,
								IN DWORD dwType,
								IN DWORD dwDuration,		
								IN DWORD dwPeriod,			
								IN DWORD dwDirection,		
								IN DWORD dwMagnitude,		
								IN LONG lOffset,			
								IN DWORD dwAttackTime,		
								IN DWORD dwAttackLevel,		
								IN DWORD dwFadeTime,		
								IN DWORD dwFadeLevel,		
								IN LONG lButton)			
{
	if(pDIDevice == NULL || ppDIEffect == NULL)
		return SFERR_INVALID_PARAM;
	*ppDIEffect = NULL;

	DWORD dwPhase = 0;
	GUID guid;
	switch(dwType)
	{
		case SINE:
			guid = GUID_Sine;
			break;
		case COSINE:
			guid = GUID_Sine;
			dwPhase = 9000;
			break;
		case SQUARE_HIGH:
			guid = GUID_Square;
			break;
		case SQUARE_LOW:
			guid = GUID_Square;
			dwPhase = 18000;
			break;
		case TRIANGLE_UP:
			guid = GUID_Triangle;
			break;
		case TRIANGLE_DOWN:
			guid = GUID_Triangle;
			dwPhase = 18000;
			break;
		case SAWTOOTH_UP:
			guid = GUID_SawtoothUp;
			break;
		case SAWTOOTH_DOWN:
			guid = GUID_SawtoothDown;
			break;
		default:
			break;
	}

	DIPERIODIC DIPeriodicStruct;
	DIPeriodicStruct.dwMagnitude = dwMagnitude;
	DIPeriodicStruct.lOffset = lOffset;
	DIPeriodicStruct.dwPhase = dwPhase;
	DIPeriodicStruct.dwPeriod = dwPeriod;

	DIENVELOPE DIEnvelopeStruct;
	DIEnvelopeStruct.dwSize = sizeof(DIENVELOPE);
	DIEnvelopeStruct.dwAttackTime = dwAttackTime;
	DIEnvelopeStruct.dwAttackLevel = dwAttackLevel;
	DIEnvelopeStruct.dwFadeTime = dwFadeTime;
	DIEnvelopeStruct.dwFadeLevel = dwFadeLevel;

	DWORD rgdwAxes[2];
	rgdwAxes[0] = _Analogue.ForceAxes[0];
	rgdwAxes[1] = _Analogue.ForceAxes[1];

	LONG rglDirection[2];
	rglDirection[0] = dwDirection;
	rglDirection[1] = 0;

	DIEFFECT DIEffectStruct;
	DIEffectStruct.dwSize					= sizeof(DIEFFECT);
	DIEffectStruct.dwFlags					= DIEFF_OBJECTIDS | DIEFF_POLAR;
	DIEffectStruct.dwDuration				= dwDuration;
	DIEffectStruct.dwSamplePeriod			= HZ_TO_uS(100);
	DIEffectStruct.dwGain					= 10000;
	DIEffectStruct.dwTriggerButton			= lButton == -1 ? DIEB_NOTRIGGER : FIELD_OFFSET(DIJOYSTATE, rgbButtons) + lButton;
	DIEffectStruct.dwTriggerRepeatInterval	= 0;
	DIEffectStruct.cAxes					= 2;
	DIEffectStruct.rgdwAxes					= rgdwAxes;
	DIEffectStruct.rglDirection				= rglDirection;
	DIEffectStruct.lpEnvelope				= &DIEnvelopeStruct;
	DIEffectStruct.cbTypeSpecificParams		= sizeof(DIPeriodicStruct);
	DIEffectStruct.lpvTypeSpecificParams	= &DIPeriodicStruct;

	HRESULT hResult;
	hResult = pDIDevice->CreateEffect(guid, &DIEffectStruct, ppDIEffect, NULL);

	return hResult;
}

HRESULT SWFF_SetPeriodic(
	IN LPDIRECTINPUTEFFECT pDIEffect,
	IN DWORD dwMagnitude,
	IN DWORD lOffset,
	IN DWORD dwPhase,
	IN DWORD dwPeriod)
{
	if(pDIEffect == NULL)
		return SFERR_INVALID_PARAM;

	DIEFFECT thisEffect = { sizeof(DIEFFECT) };
	DIPERIODIC DIPeriodicStruct;
	DIPeriodicStruct.dwMagnitude=dwMagnitude;
	DIPeriodicStruct.lOffset=lOffset;
	DIPeriodicStruct.dwPhase=dwPhase;
	DIPeriodicStruct.dwPeriod=dwPeriod;

	thisEffect.cbTypeSpecificParams		= sizeof(DIPeriodicStruct);
	thisEffect.lpvTypeSpecificParams	= &DIPeriodicStruct;

	return pDIEffect->SetParameters(&thisEffect, DIEP_TYPESPECIFICPARAMS);
}

HRESULT SWFF_CreateConditionEffect(	
	IN LPDIRECTINPUTDEVICE2 pDIDevice,
	IN OUT LPDIRECTINPUTEFFECT* ppDIEffect,
	IN DWORD dwType,
	IN DWORD dwDuration,
	IN LONG lXCoefficient,
	IN LONG lXOffset,
	IN LONG lYCoefficient,
	IN LONG lYOffset,
	IN LONG lButton)
{
	if(pDIDevice == NULL || ppDIEffect == NULL)
		return SFERR_INVALID_PARAM;

	*ppDIEffect = NULL;

	GUID guid;
	switch(dwType)
	{
		case SPRING:
			guid = GUID_Spring;
			break;
		case INERTIA:
			guid = GUID_Inertia;
			break;
		case DAMPER:
			guid = GUID_Damper;
			break;
		case FRICTION:
			guid = GUID_Friction;
			break;
		default:
			break;
	}

	DICONDITION DIConditionStruct[2];
	DIConditionStruct[0].lOffset				= lXOffset;
	DIConditionStruct[0].lPositiveCoefficient	= lXCoefficient;
	DIConditionStruct[0].lNegativeCoefficient	= lXCoefficient;
	DIConditionStruct[0].dwPositiveSaturation	= 10000;
	DIConditionStruct[0].dwNegativeSaturation	= 10000;
	DIConditionStruct[0].lDeadBand				= 0;
	DIConditionStruct[1].lOffset				= lYOffset;
	DIConditionStruct[1].lPositiveCoefficient	= lYCoefficient;
	DIConditionStruct[1].lNegativeCoefficient	= lYCoefficient;
	DIConditionStruct[1].dwPositiveSaturation	= 10000;
	DIConditionStruct[1].dwNegativeSaturation	= 10000;
	DIConditionStruct[1].lDeadBand				= 0;

	DWORD rgdwAxes[2];
	int nAxisCount = 0;
	if(lXCoefficient != 0 && lYCoefficient==0)
	{
		rgdwAxes[nAxisCount] = _Analogue.ForceAxes[0];
		nAxisCount++;
	}
	else
	if(lYCoefficient != 0 && lXCoefficient == 0)
	{
		rgdwAxes[nAxisCount] = _Analogue.ForceAxes[1];
		nAxisCount++;
	}
	else
	{
		nAxisCount = 2;
		rgdwAxes[0] = _Analogue.ForceAxes[0];
		rgdwAxes[1] = _Analogue.ForceAxes[1];
	}
	DWORD cbTypeSpecificParams;
	PVOID pvTypeSpecificParams;
	if(nAxisCount == 1)
	{
		cbTypeSpecificParams = sizeof(DICONDITION[1]);
		if(lXCoefficient != 0)
			pvTypeSpecificParams = &DIConditionStruct[0];
		else
			pvTypeSpecificParams = &DIConditionStruct[1];
	}
	else
	{
		cbTypeSpecificParams = sizeof(DICONDITION[2]);
		pvTypeSpecificParams = &DIConditionStruct[0];
	}

	LONG rglDirection[2];
	rglDirection[0] = 1;
	rglDirection[1] = 0;

	DIEFFECT DIEffectStruct;
	DIEffectStruct.dwSize					= sizeof(DIEFFECT);
	DIEffectStruct.dwFlags					= DIEFF_OBJECTIDS | DIEFF_CARTESIAN;
	DIEffectStruct.dwDuration				= dwDuration;
	DIEffectStruct.dwSamplePeriod			= HZ_TO_uS(100);
	DIEffectStruct.dwGain					= 10000;
	DIEffectStruct.dwTriggerButton			= lButton == -1 ? DIEB_NOTRIGGER : FIELD_OFFSET(DIJOYSTATE, rgbButtons) + lButton;
	DIEffectStruct.dwTriggerRepeatInterval	= 0;
	DIEffectStruct.cAxes					= nAxisCount;
	DIEffectStruct.rgdwAxes					= rgdwAxes;
	DIEffectStruct.rglDirection				= rglDirection;
	DIEffectStruct.lpEnvelope				= NULL;
	DIEffectStruct.cbTypeSpecificParams		= cbTypeSpecificParams;
	DIEffectStruct.lpvTypeSpecificParams	= pvTypeSpecificParams;

	HRESULT hResult;
	hResult = pDIDevice->CreateEffect(guid, &DIEffectStruct, ppDIEffect, NULL);

	return hResult;
}

BOOL CALLBACK DIEnumAndDestroyCreatedEffectsProc(LPDIRECTINPUTEFFECT pDIEffect, LPVOID lpvRef)
{
	pDIEffect->Release();

	return DIENUM_CONTINUE;
}
HRESULT SWFF_DestroyAllEffects(
	IN LPDIRECTINPUTDEVICE2 pDIDevice)
{
	HRESULT hResult;

	if(pDIDevice == NULL)
		return SFERR_INVALID_PARAM;

	hResult = pDIDevice->EnumCreatedEffectObjects(DIEnumAndDestroyCreatedEffectsProc, NULL, 0);

	return hResult;
}

void Analogue::BackupAxes(int devnum)
{
	for (int i=0;i<RunTimeDevDesc::MAXMAPS;i++)
	{
		runtimedevices[devnum].backupaxismaps[i]=runtimedevices[devnum].axismaps[i];
	}
}

void Analogue::SetAxesFromBackup(int devnum)
{
	for (int i=0;i<RunTimeDevDesc::MAXMAPS;i++)
	{
		runtimedevices[devnum].axismaps[i]=runtimedevices[devnum].backupaxismaps[i];
	}
}

void Analogue::BackupAllDeviceAxes()
{
	for (int devnum=0;runtimedevices[devnum].devid.Data1;devnum++)
	{
		BackupAxes(devnum);
	}
}

void Analogue::SetAllAxesFromBackup()
{
	for (int devnum=0;runtimedevices[devnum].devid.Data1;devnum++)
	{
		SetAxesFromBackup(devnum);
	}
}

void Analogue::SetDeviceAxisFlags()
{
	int devnum;
	int axisnum;

	usingMouseToPan=false;
	AxisDeviceFlags=0;

	bool	setMouse;
	if (!noGunner)
		setMouse = true;
	else
		setMouse = false;

	for (devnum=0;runtimedevices[devnum].devid.Data1;devnum++)
	{
		for (axisnum=0;axisnum<RunTimeDevDesc::MAXMAPS;axisnum++)
		{

			if (runtimedevices[devnum].sh_axismaps[axisnum]==AU_VIEWP && runtimedevices[devnum].ismouse)
			{
				AxisDeviceFlags|=PAN_ON_SH_MOUSE;
			}

			if (runtimedevices[devnum].sh_axismaps[axisnum]==AU_VIEWP && !runtimedevices[devnum].ismouse)
			{
				AxisDeviceFlags|=PAN_ON_SH_JOYSTICK;
			}

			if (runtimedevices[devnum].sh_axismaps[axisnum]==AU_GUNP && runtimedevices[devnum].ismouse)
			{
				AxisDeviceFlags|=GUN_ON_SH_MOUSE;
			}

			if (runtimedevices[devnum].sh_axismaps[axisnum]==AU_GUNP && !runtimedevices[devnum].ismouse)
			{
				AxisDeviceFlags|=GUN_ON_SH_JOYSTICK;
			}

			if (runtimedevices[devnum].axismaps[axisnum]==AU_VIEWP && runtimedevices[devnum].ismouse)
			{
				AxisDeviceFlags|=PAN_ON_MOUSE;
			}

			if (runtimedevices[devnum].axismaps[axisnum]==AU_VIEWP && !runtimedevices[devnum].ismouse)
			{
				AxisDeviceFlags|=PAN_ON_JOYSTICK;
			}

			if (runtimedevices[devnum].axismaps[axisnum]==AU_GUNP && runtimedevices[devnum].ismouse)
			{
				AxisDeviceFlags|=GUN_ON_MOUSE;
			}

			if (runtimedevices[devnum].axismaps[axisnum]==AU_GUNP && !runtimedevices[devnum].ismouse)
			{
				AxisDeviceFlags|=GUN_ON_JOYSTICK;
			}

		}
	}
}
