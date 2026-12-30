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

#include	"SAMPLE.H"
#include	"DIGDRVR.H"
#include	"VOLSCALE.H"
#include	"WINMOVE.H"
#include	"MILES.H"
#include	"cguid.h"

BOOL CALLBACK DSEnumProc(LPGUID lpGUID, LPCTSTR lpszDesc, LPCTSTR lpszDrvName, LPVOID lpContext);

void	DigitalDriver::Lock()
{
	if (!isLocked)
	{
		isLocked = true;
		oldValid = valid;
		valid = false;
	}
}

void	DigitalDriver::Unlock()
{
	if (isLocked)
	{
		isLocked = false;
		valid = oldValid;
	}
}

bool	DigitalDriver::DIG_valid()	
{
	bool	retval = false;
	if (this && valid)
		retval = true;

	return retval;
}

int	DigitalDriver::SampleRate()
{
	if (this && valid)
		return samplerate;

	return 0;
}

bool	DigitalDriver::Init(WAVEFORMATEX* wavformat,bool have3dsound, int& maxchannels, int& oldVol)
{
	if (this)
	{

		Release();

 		samplerate=wavformat->nSamplesPerSec;
		nochannelsused=0;
		using3d=have3dsound;

		if (!InitDSound())
		{
			Release();
			return false;
		}

		if (!InitPrimaryBuffer(wavformat,oldVol))
		{
			Release();
			return false;
		}

		if (using3d)
		{
			if (!Create3DListener())
			{
				Release();
				return false;
			}

			if (maxchannels >= max3DSoundBuffers)
				maxchannels = max3DSoundBuffers;
		}
		else
		{
			if (maxchannels >= maxSoundBuffers)
				maxchannels = maxSoundBuffers;
		}

		if (maxchannels <= 2)
			maxchannels = CHANNELS_MIN;

		ULong n;

		for (n=0;n<maxchannels;n++)
		{
			channeltable[n]=new Sample(this);

			if (!channeltable[n])
			{
				Release();
				return false;
			}
		}

		nochannels=maxchannels;

		isLocked=false;
		valid=true;
		return true;
	}

	return false;
}

Sample*	DigitalDriver::AllocateSampleHandle()
{
	if (DIG_valid())
	{
		if (nochannelsused < nochannels)
		{
			ULong n;

			for (n=0;n<nochannels;n++)
			{
				if (channeltable[n]->SMP_available())
				{
					nochannelsused++;
					return channeltable[n];
				}
			}
		}
	}
	return NULL;
}

HRESULT	DigitalDriver::SetMasterVolume(int volume)
{
	HRESULT res=DSERR_INVALIDPARAM;

	if (DIG_valid())
	{
		if (lpdsbPrimary)
		{
			res=lpdsbPrimary->SetVolume(GetDecibels(volume));
		}
	}
	return res;
}

void	DigitalDriver::Release()
{
	if (this)
	{
		valid=false;

		ULong n;

		for (n=0;n<nochannels;n++)
		{
			if (channeltable[n])
			{
				channeltable[n]->Release();
				delete channeltable[n];
				channeltable[n]=NULL;
			}
		}

		if (lpdsbPrimary)
		{
			lpdsbPrimary->Release();
			lpdsbPrimary=NULL;
		}

		if (lpds3dListener)
		{
			lpds3dListener->Release();
			lpds3dListener=NULL;
		}

		if (lpds)
		{
			lpds->Release();
			lpds=NULL;
		}
	}
}

HRESULT	DigitalDriver::Set3DListener(const ListenerStruc	&viewpoint)
{
	HRESULT res=DSERR_INVALIDPARAM;

	if (DIG_valid())
	{
		if (lpds3dListener)
		{
			lpds3dListener->SetDopplerFactor(0.4,DS3D_DEFERRED);

			res=lpds3dListener->SetPosition(viewpoint.x,viewpoint.y,viewpoint.z,DS3D_DEFERRED);

			if (res==DS_OK)
			{
				res=lpds3dListener->SetVelocity(viewpoint.vx,viewpoint.vy,viewpoint.vz,DS3D_DEFERRED);
				if (res==DS_OK)
				{
					res=lpds3dListener->SetOrientation(	viewpoint.front_vecx,
														viewpoint.front_vecy,
														viewpoint.front_vecz,
														viewpoint.top_vecx,
														viewpoint.top_vecy,
														viewpoint.top_vecz,
														DS3D_DEFERRED		);
				}
			}
		}
	}
	return res;
}

void	DigitalDriver::DirectSound_Commit()
{
	if (DIG_valid())
	{
		if (lpds3dListener)
		{
			HRESULT res=lpds3dListener->CommitDeferredSettings();

			if (res!=DS_OK)
			{
				switch (res)
				{
				case DSERR_INVALIDPARAM:
					break;
				default:
					break;
				}
			}
		}
	}
}

bool	DigitalDriver::InitDSound()
{
	EnumerateDSoundDevices();

	if (DirectSoundCreate(pguid,&lpds,NULL)!=DS_OK)
		return false;

	DSCAPS	theCaps;
	theCaps.dwSize = sizeof(DSCAPS);
	if (lpds->GetCaps(&theCaps)==DS_OK)
	{
		maxSoundBuffers = theCaps.dwFreeHwMixingAllBuffers;
		max3DSoundBuffers = theCaps.dwFreeHw3DAllBuffers;
	}

	if (IDirectSound_SetCooperativeLevel(lpds,hwnd,DSSCL_PRIORITY)!=DS_OK)
		return false;

	return true;
}

void DigitalDriver::EnumerateDSoundDevices()
{

	DeletePortList();

	DirectSoundEnumerate((LPDSENUMCALLBACK)DSEnumProc,this);

	AddDefaultDeviceToList();

	LPDSPORTINFO temp=PortInfo;

	while (temp)
	{

		temp=temp->next;
	}

}

bool	DigitalDriver::InitPrimaryBuffer(WAVEFORMATEX*	wfx, int& oldVol)
{
	HRESULT res;

	ZeroMemory(&dsbdesc, sizeof(DSBUFFERDESC));

	dsbdesc.dwSize = sizeof(DSBUFFERDESC);
	dsbdesc.dwFlags = DSBCAPS_PRIMARYBUFFER;

	if (using3d)
	{
		dsbdesc.dwFlags|=DSBCAPS_CTRL3D;
		dsbdesc.dwFlags|=DSBCAPS_CTRLVOLUME;
	}
	else
		dsbdesc.dwFlags|=DSBCAPS_CTRLVOLUME;

	if (lpds->CreateSoundBuffer(&dsbdesc, &lpdsbPrimary, NULL)!=DS_OK)
        return false;

	res = lpdsbPrimary->SetFormat(wfx); 

	if (res!=DS_OK)
		return false;

	LONG	theOldVol;
	lpdsbPrimary->GetVolume(&theOldVol);

	oldVol = theOldVol;

	return true;
}

bool DigitalDriver::Create3DListener()
{
	HRESULT res;

    if FAILED(lpdsbPrimary->QueryInterface(IID_IDirectSound3DListener,(LPVOID *)&lpds3dListener))
    {    
		return false;
    }

	res=lpds3dListener->SetDistanceFactor(0.01,DS3D_IMMEDIATE);

	if (res!=DS_OK)
	{
		return false;
	}

	return true;
}

BOOL CALLBACK DSEnumProc(LPGUID lpGUID, LPCTSTR lpszDesc, LPCTSTR lpszDrvName, LPVOID lpContext)
{
	LPDSPORTINFO portinfo=new DSPORTINFO;
	ZeroMemory(portinfo,sizeof(LPDSPORTINFO));

	if (lpGUID)
		portinfo->port=*lpGUID;
	else
		portinfo->port=GUID_NULL;

	strcpy(portinfo->device,lpszDesc);

	portinfo->next=((DigitalDriver*)lpContext)->PortInfo;
	((DigitalDriver*)lpContext)->PortInfo=portinfo;

	portinfo=NULL;

	return TRUE;
}

void DigitalDriver::DeletePortList()
{
	if (this)
	{
		LPDSPORTINFO temp1,temp2;

		temp1=PortInfo;

		while (temp1)
		{
			temp2=temp1->next;
			delete temp1;
			temp1=temp2;
		}
		PortInfo=NULL;
	}
}

void DigitalDriver::Test3DSound()
{
	static SByte tog=50;
	static SByte pos=1;

	if (using3d)
	{
		ULong n;
		SubjectStruc s;

		ZeroMemory(&s,sizeof(SubjectStruc));

		if (!tog--)
		{
			tog=50;
			pos=-pos;
		}

		s.x=pos;
		s.z=pos;

		for (n=0;n<nochannelsused;n++)
		{
			if (channeltable[n]->Status()==DSBSTATUS_PLAYING)
				channeltable[n]->Set3DSource(s);
		}
	}
}

int	DigitalDriver::GetDecibels(int	theVol)
{
	return Vol_Table[theVol & 0x1FF];
}

void DigitalDriver::AddDefaultDeviceToList()
{
	LPDSPORTINFO portinfo=new DSPORTINFO;

	strcpy(portinfo->device,"Default");
	portinfo->port=GUID_NULL;
	portinfo->next=PortInfo;
	PortInfo=portinfo;
	portinfo=NULL;
}

bool SaveData::InitSoundDevice(int wh)
{
	if (_Miles.dig && _Miles.dig->DIG_valid())
	{
		if (_Miles.InitUI(wh))
			return true;
	}
	return false;
}

bool SaveData::LoadedSFXDeviceOK()
{
	if (_Miles.dig && _Miles.dig->DIG_valid())
	{
		LPDSPORTINFO temp=_Miles.dig->PortInfo;

		while (temp)
		{
			if (temp->port==SFXDevice)
			{
				return true;
			}

			temp=temp->next;
		}
	}
	return false;
}

HRESULT	DigitalDriver::SetVolumeDirect(int volume)
{
	HRESULT res=DSERR_INVALIDPARAM;

	if (DIG_valid() && lpdsbPrimary)
		res=lpdsbPrimary->SetVolume(LONG(volume));

	return res;
}
