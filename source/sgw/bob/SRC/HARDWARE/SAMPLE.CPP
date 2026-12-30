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

#include "SAMPLE.H"

bool Sample::SMP_available() 
{
	if (	!lpdsb
		&&	!isAllocated	)
	{
		isAllocated = true;
		return true;
	}
	return false;
}

bool	Sample::Init(WAVEFORMATEX* wavfileheader, int datasize)
{
	bool retval=false;
	bool	using3d = driver->Is3d();

	DSBUFFERDESC dsbdesc;

	DSoundRelease();

    ZeroMemory(&dsbdesc,sizeof(DSBUFFERDESC)); 

    dsbdesc.dwSize = sizeof(DSBUFFERDESC); 

    dsbdesc.dwFlags = 
            DSBCAPS_GETCURRENTPOSITION2
            | DSBCAPS_GLOBALFOCUS
			| DSBCAPS_STATIC
			| DSBCAPS_CTRLPOSITIONNOTIFY;

	if (using3d)
	{
		dsbdesc.dwFlags |= DSBCAPS_MUTE3DATMAXDISTANCE;
		dsbdesc.dwFlags |= DSBCAPS_CTRL3D;
		dsbdesc.dwFlags |= DSBCAPS_CTRLVOLUME;
		dsbdesc.dwFlags |= DSBCAPS_CTRLFREQUENCY;
	}
	else
	{
		dsbdesc.dwFlags |= DSBCAPS_CTRLVOLUME;
		dsbdesc.dwFlags |= DSBCAPS_CTRLFREQUENCY;
		dsbdesc.dwFlags |= DSBCAPS_CTRLPAN;
	}


    dsbdesc.dwBufferBytes = datasize;
    dsbdesc.lpwfxFormat = wavfileheader;
 
	HRESULT	res = driver->lpds->CreateSoundBuffer(&dsbdesc, &lpdsb, NULL);
	if (res==DS_OK)
    {
		if (using3d)
		{

			if (Init3d())
				retval=true;
		}
		else
		{
			retval=true;
		}
	}

	return retval;
}

bool Sample::Init3d()
{
	HRESULT res;

	res=lpdsb->QueryInterface(
		IID_IDirectSound3DBuffer,
		(LPVOID*)&lpds3db);

	if (res==S_OK)
	{

		res=lpds3db->SetMode(DS3DMODE_NORMAL,DS3D_IMMEDIATE);

		if (res==DS_OK)
		{
			return true;
		}
	}

	return false;
}

void	Sample::Release()
{
	DSoundRelease();

	driver=NULL;
	isAllocated=0;
}

void	Sample::DSoundRelease()
{
	if (lpdsb)
	{
		lpdsb->Release();
		lpdsb=NULL;
	}

	if (lpds3db)
	{
		lpds3db->Release();
		lpds3db=NULL;
	}

	loopcount = 0;
	looping=0;
	paused=0;
	loaded=0;
}

bool	Sample::LoadBuffer(PCMWAVEFORMAT& wavformat, void* dataptr, int datasize)
{
	if (this)
	{
		WAVEFORMATEX	tmpwf;

#if defined(BOB_LINUX)
		tmpwf = wavformat.wf;
#else
		*((PCMWAVEFORMAT*)&tmpwf) = wavformat;
#endif

		tmpwf.cbSize = 0;
		
		if (Init(&tmpwf,datasize))
		{
			if (WriteSampleToBuffer(dataptr,datasize))
			{
				return true;
			}
		}
	}
	return false;
}

bool	Sample::LoadBuffer(PCMDataFormat wavformat, void* dataptr, int datasize)
{

	if (this)
	{
		WAVEFORMATEX wfx;
		ZeroMemory(&wfx, sizeof(WAVEFORMATEX)); 

		wfx.wFormatTag=WAVE_FORMAT_PCM;

		if (wavformat==DIG_F_STEREO_8 || wavformat==DIG_F_STEREO_16)
		{
			wfx.nChannels=2;
		}
		else
		{
			wfx.nChannels=1;
		}

		if (wavformat==DIG_F_MONO_8 || wavformat==DIG_F_STEREO_8)
		{
			wfx.wBitsPerSample=8;
		}
		else
		{
			wfx.wBitsPerSample=16;
		}

		wfx.nSamplesPerSec=driver->SampleRate();

		wfx.nBlockAlign = wfx.wBitsPerSample / 8 * wfx.nChannels;
		wfx.nAvgBytesPerSec = wfx.nSamplesPerSec * wfx.nBlockAlign; 

		if (Init(&wfx,datasize))
		{
			if (WriteSampleToBuffer(dataptr,datasize))
			{
				return true;
			}
		}
	}

	return false;
}

HRESULT	Sample::SetVolume(int newvolume)
{
	if (lpdsb)
	{
		volume = newvolume;
		return (lpdsb->SetVolume(DigitalDriver::GetDecibels(newvolume)));
	}
	return DS_OK;
}

HRESULT	Sample::SetPan(int pan)
{
	if (lpdsb)
	{
		bool	leftspeaker = false;
		if (pan)
		{
			if (pan & 0x200)
			{
				leftspeaker = true;
				pan = -pan;
			}

			pan &= 0x1FF;
			pan = 511 - pan;
			pan = DigitalDriver::GetDecibels(pan);
			if (!leftspeaker)
				pan = -pan;
		}

		return (lpdsb->SetPan(pan));
	}
	return DS_OK;
}

HRESULT Sample::SetFrequency(int freq)
{
	if (lpdsb)
	{
		if (freq < 100)
			freq = 100;
		else
		{
			if (freq > 44100)
				freq = 44100;
		}

		return (lpdsb->SetFrequency(freq));
	}
	return DS_OK;
}

HRESULT	Sample::SetLooping(int loopnum)
{
	if (loopnum)
	{
		if (loopnum == 1)
			loopcount = 0;
		else
			loopcount=loopnum;
	}
	else
		loopcount = 1;

	return DS_OK;
}

HRESULT	Sample::Play()
{
	if (lpdsb)
	{
		if (loopcount!=0)
			return (lpdsb->Play(0,0,DSBPLAY_LOOPING));
		else
			return (lpdsb->Play(0,0,0));
	}
	return DS_OK;
}

HRESULT	Sample::Stop()
{
	if (lpdsb)
	{
		return (lpdsb->Stop());
	}
	return DS_OK;
}

HRESULT	Sample::End()
{
	HRESULT res=DS_OK;

	if (lpdsb)
	{
		res=lpdsb->Stop();

		if (res==DS_OK)
		{
			res=lpdsb->SetCurrentPosition(0);
		}
	}
	return res;
}

HRESULT	Sample::SetPosition(ULong sampleposition)
{
	if (lpdsb)
	{
		return (lpdsb->SetCurrentPosition(sampleposition));
	}
	return DS_OK;
}

HRESULT	Sample::GetPosition(ULong& sampleposition)
{
	if (lpdsb)
	{

		return (lpdsb->GetCurrentPosition(&sampleposition, NULL));
	}
	sampleposition=0;
	return DS_OK;
}

HRESULT	Sample::Set3DSource(const SubjectStruc	&theSubject)
{
	HRESULT res=DS_OK;

	if (lpds3db)
	{

		res=lpds3db->SetPosition(theSubject.x,theSubject.y,theSubject.z,DS3D_DEFERRED);

		if (res==DS_OK)
		{
			res=lpds3db->SetVelocity(theSubject.vx,theSubject.vy,theSubject.vz,DS3D_DEFERRED);
			if (res==DS_OK)
			{
				res=lpds3db->SetMinDistance(theSubject.mindistance,DS3D_DEFERRED);
				res=lpds3db->SetMaxDistance(theSubject.maxdistance,DS3D_DEFERRED);
			}
		}
	}
	return res;
}

bool Sample::WriteSampleToBuffer(void* dataptr, int datasize)
{
	HRESULT res;
	VOID            *lpvPtr1, *lpvPtr2;
	DWORD           dwBytes1, dwBytes2;
	bool	retval=false;
		
	res=lpdsb->Lock(		0,
						datasize,
						&lpvPtr1,
						&dwBytes1,
						&lpvPtr2,
						&dwBytes2,
						DSBLOCK_ENTIREBUFFER
						);

	if (res==DS_OK)
	{

		CopyMemory(lpvPtr1,dataptr,datasize);
		retval=true;
	}

	if (lpdsb->Unlock(lpvPtr1, dwBytes1, lpvPtr2, dwBytes2)!=DS_OK)
	{
		retval=false;
	}

	return retval;
}

SMPSTATUS	Sample::Status()
{
	DWORD status;
	HRESULT res;

	if (lpdsb)
	{
		res=lpdsb->GetStatus(&status);

		if (res==DS_OK)
		{
			if (status & DSBSTATUS_BUFFERLOST)
			{
				res=lpdsb->Restore();

				return SMP_LOST;
			}
			else if (status & DSBSTATUS_PLAYING)
			{
				return SMP_PLAYING;
			}
			else
				return SMP_DONE;
		}
	}
	return SMP_ERROR;
}

bool	Sample::SetMaxDistance(float distance)
{
	HRESULT res;

	if (lpds3db)
	{
		res=lpds3db->SetMaxDistance(distance,DS3D_IMMEDIATE);

		if (res==DS_OK)
			return true;
	}
	return false;
}

bool	Sample::SetMinDistance(float distance)
{
	HRESULT res;

	if (lpds3db)
	{
		res=lpds3db->SetMinDistance(distance,DS3D_IMMEDIATE);

		if (res==DS_OK)
			return true;
	}
	return false;
}
