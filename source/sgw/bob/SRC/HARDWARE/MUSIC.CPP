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

#include	"DOSDEFS.H"
#include	"MUSIC.H"
#include	"DIGDRVR.H"
#include	"MILES.H"

bool Music::Init(DigitalDriver* drvr)
{
	if (this && drvr)
	{
		HRESULT res;			

		if (!drvr->lpds)
			return false;

		if (MusicAllowed)
			CleanUpMusic();

		res=CoCreateInstance(
			CLSID_DirectMusicPerformance,
			NULL,
			CLSCTX_INPROC,
			IID_IDirectMusicPerformance,
			(void**)&gpPerf
			);

		if (res!=S_OK)
		{
			gpPerf=NULL;
			return false;
		}

		res=gpPerf->Init(&gpDMusic,drvr->lpds,NULL);	

		if (res!=S_OK)
		{

			gpPerf->Release();
			gpPerf=NULL;
			return false;
		}

		if (!CreateLoader())
			return false;

		EnumPorts();

		MusicAllowed=true;
		dig = drvr;

		SetVolume(127);

		return true;
	}

	return false;
}

void Music::EnumPorts()
{
	HRESULT res;
	DWORD PortNum=0;
	DMUS_PORTCAPS caps;
	wchar_t name[DMUS_MAX_DESCRIPTION];
	bool error=false;

	DeletePortList();

	while (!error)
	{
		bool dls,soft,dsound;

		dls=false;
		soft=false;
		dsound=false;

		caps.dwSize=sizeof(DMUS_PORTCAPS);

		res=gpDMusic->EnumPort(PortNum,&caps);

		if (res!=S_OK)
			break;

		if (caps.dwClass==DMUS_PC_OUTPUTCLASS)
		{
			if (caps.dwFlags&DMUS_PC_DLS)
				dls=true;

			if (caps.dwFlags&DMUS_PC_SOFTWARESYNTH)
				soft=true;

			if (caps.dwFlags&DMUS_PC_DIRECTSOUND)
				dsound=true;

			if (true)
			{
				LPDMPORTINFO portinfo=new DMPORTINFO;

				WideCharToMultiByte(CP_ACP,
									0,
									caps.wszDescription,
									-1,
									portinfo->device,
									sizeof(portinfo->device)/sizeof(portinfo->device[0]),
									0,
									0);


				portinfo->port=caps.guidPort;
				portinfo->next=PortInfo;
				portinfo->ChannelGroups=caps.dwMaxChannelGroups;
				PortInfo=portinfo;
				portinfo=NULL;
			}
		}

		PortNum++;
	}

	AddDefaultPortToList();
}

void Music::Stop()
{
	HRESULT res;

	if (MusicAllowed && gpPerf)
	{
		if (gpSegment)
		{
			res=gpPerf->Stop(NULL,NULL,0,0);

			res=gpSegment->SetStartPoint(0);
		}
	}
}

void Music::ReleasePort()
{
	HRESULT res;

	if (gpPort)
	{
		res=gpPort->Activate(FALSE);

		res=gpPerf->RemovePort(gpPort);

		res=gpPort->Release();
		gpPort=NULL;
	}
}

bool Music::CreateAndAddPort(ULong index)
{

	if (this && MusicAllowed)
	{
		LPDMPORTINFO portinfo=PortInfo;

		while (index-- && portinfo)
			portinfo=portinfo->next;

		if (portinfo)
			return (CreateAndAddPort(portinfo->port));
	}

	return false;
}

bool Music::CreateAndAddPort(GUID portguid)
{
	HRESULT res;
	DMUS_PORTPARAMS params;

	if (this && MusicAllowed)
	{

		ReleasePort();

		ZeroMemory(&params,sizeof(DMUS_PORTPARAMS));

		params.dwSize=sizeof(DMUS_PORTPARAMS);

		params.dwChannelGroups=1;
		params.dwValidParams |= DMUS_PORTPARAMS_CHANNELGROUPS;

		res=gpDMusic->CreatePort(portguid,&params,&gpPort,NULL);

		if (res!=S_OK)
		{
			_Error.SayAndQuit("Could not create port");
			return false;
		}

		res=gpPort->Activate(TRUE);

		if (res!=S_OK)
		{
			_Error.SayAndQuit("Could not activate port");
			return false;
		}

		res=gpPerf->AddPort(gpPort);

		if (res!=S_OK)
		{
			_Error.SayAndQuit("Could not add port");
			return false;
		}

		res=gpPerf->AssignPChannelBlock(0,gpPort,1);

		if (res!=S_OK)
		{
			_Error.SayAndQuit("Could not assign channel block");
			return false;
		}

		Save_Data.MusicDevice=portguid;
	}

	return true;
}

void Music::AddDefaultPortToList()
{
	LPDMPORTINFO portinfo=new DMPORTINFO;

	GUID tempguid;
	HRESULT res;

	res=gpDMusic->GetDefaultPort(&tempguid);

	if (res==S_OK)
	{

		LPDMPORTINFO temp=PortInfo;

		portinfo->ChannelGroups=0;

		while (temp)
		{
			if (tempguid==temp->port)
			{
				portinfo->ChannelGroups=temp->ChannelGroups;
				break;
			}
			temp=temp->next;
		}

		strcpy(portinfo->device,"Default");
		portinfo->port=tempguid;
		portinfo->next=PortInfo;
		PortInfo=portinfo;
		portinfo=NULL;
	}
	else
	{
		delete portinfo;
		portinfo=NULL;
	}
}

bool Music::CreateLoader()
{
	HRESULT res;

	res=CoCreateInstance(
		CLSID_DirectMusicLoader,
		NULL,
		CLSCTX_INPROC,
		IID_IDirectMusicLoader,
		(void**)&gpLoader
		);

	if (res!=S_OK)
	{
		gpLoader=NULL;
		return false;
	}

	return true;
}

void Music::Play(void*	dataPtr, int	dataLength, bool MusicTest)
{
	HRESULT res;

	if (this && MusicAllowed)
	{
		AttemptFileOpen(dataPtr,dataLength,MusicTest);

		if (gpPort)
		{
			DMUS_PORTCAPS caps;
			caps.dwSize=sizeof(DMUS_PORTCAPS);

			gpPort->GetCaps(&caps);

			if (caps.dwFlags & DMUS_PC_DLS)
			{

				res=gpSegment->SetParam(GUID_StandardMIDIFile,0xffffffff,0,0,NULL);

				if (res!=S_OK)
				{
					_Error.SayAndQuit("SetParam on StandardMIDI File failed");
				}

				if (downloaded)
				{

					gpSegment->SetParam(GUID_Unload,0xffffffff,0,0,(void*)gpPerf);
					downloaded=false;
				}
			}
			else
			{
				AttemptFileOpen(dataPtr,dataLength,MusicTest);
			}

			if (caps.dwFlags & DMUS_PC_DLS && !downloaded)
			{
				if (FAILED(gpSegment->SetParam(GUID_Download,0xffffffff,0,0,(void*)gpPerf)))
				{
					_Error.SayAndQuit("download on segment failed");
				}
				downloaded=true;
			}

			if (FAILED(gpPerf->PlaySegment(gpSegment,DMUS_SEGF_BEAT,0,NULL)))
			{
				_Error.SayAndQuit("playsegment failed");
			}
		}
	}
}

void Music::AttemptFileOpen(void*	dataPtr, int	dataLength, bool MusicTest)
{
	HRESULT res;
    IDirectMusicObject  *pObject;
    DMUS_OBJECTDESC ObjDesc;

	if (gpSegment)
	{
		gpPerf->Stop(NULL,NULL,0,0);

		if (downloaded)
		{

			gpSegment->SetParam(GUID_Unload,0xffffffff,0,0,(void*)gpPerf);
			downloaded=false;
		}

		if (SUCCEEDED(gpSegment->QueryInterface(IID_IDirectMusicObject,(void**)&pObject)))
		{
			gpLoader->ReleaseObject(pObject);
		}

		gpSegment->Release();
		gpSegment=NULL;
	}

	if (MusicTest)
	{
		ObjDesc.dwSize=sizeof(DMUS_OBJECTDESC);
		ObjDesc.guidClass=CLSID_DirectMusicSegment;
		ObjDesc.dwValidData=
				DMUS_OBJ_CLASS
	 		  | DMUS_OBJ_FILENAME
			  | DMUS_OBJ_FULLPATH;

 		wcscpy( ObjDesc.wszFileName, L"c:\\temp\\relie2.mid");
	}
	else
	{
		ObjDesc.dwSize=sizeof(DMUS_OBJECTDESC);
		ObjDesc.guidClass=CLSID_DirectMusicSegment;
		ObjDesc.dwValidData=
				DMUS_OBJ_CLASS
				| DMUS_OBJ_MEMORY	;

		ObjDesc.pbMemData = (LPBYTE)dataPtr;
		ObjDesc.llMemLength = dataLength;
	}

	res=gpLoader->GetObject(&ObjDesc,IID_IDirectMusicSegment, (void**)&gpSegment);

	if (res!=S_OK)
	{
		_Error.SayAndQuit("GetObject failed");
	}
}

void Music::SetVolume(int vol, int fadetime)
{
	HRESULT res;

	if (gpPerf)
	{
		vol &= 0x7f;

		currentvol = vol;
		currentfadetime = fadetime;

		vol *= mastervolume;
		vol >>= 7;

		vol = DigitalDriver::GetDecibels(vol);

		res=gpPerf->SetGlobalParam(GUID_PerfMasterVolume,&vol,sizeof(vol));
	}
}

void Music::CleanUpMusic()
{
	if (gpSegment)
	{
		gpSegment->Release();
		gpSegment=NULL;
	}

	if (gpPerf)
	{
		gpPerf->CloseDown();
		gpPerf->Release();
		gpPerf=NULL;
	}

	if (gpLoader)
	{
		gpLoader->Release();
		gpLoader=NULL;
	}

	if (gpDMusic)
	{
		gpDMusic->Release();
		gpDMusic=NULL;
	}

	if (gpPort)
	{
		gpPort->Release();
		gpPort=NULL;
	}
}

void Music::Process()
{
	HRESULT res;

	if (gpPerf)
	{
		res=gpPerf->IsPlaying(gpSegment,NULL);

		if (res==S_FALSE)
		{
		}
	}
}

void Music::DeletePortList()
{
	if (this)
	{
		LPDMPORTINFO temp1,temp2;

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

bool Music::Playing()
{
	if (gpPerf)
	{
		if (gpPerf->IsPlaying(gpSegment,NULL)==S_OK)
			return true;
	}
	return false;
}

int	Music::GetVolume()
{
	return currentvol;
}

void	Music::SetMasterVolume(int	theVol)
{
	if (theVol < 0)
		theVol = 0;
	else
	{
		if (theVol > 128)
			theVol = 128;
	}

	mastervolume = theVol;
}

bool	Music::AssignDefaultMusicDevice()
{
	if (this && MusicAllowed)
	{
		HRESULT res;
		GUID tempguid;

		res=gpDMusic->GetDefaultPort(&tempguid);

		if (res==S_OK)
		{
			if (CreateAndAddPort(tempguid))
			{
				return true;
			}
		}
	}
	return false;
}

bool SaveData::InitMusicDevice()
{
	if (_Miles.mdi)
	{
		if (!_Miles.mdi->AssignDefaultMusicDevice())
			return false;

		return true;
	}
	return false;
}

bool SaveData::LoadedMusicDeviceOK()
{
	if (_Miles.mdi)
	{

		LPDMPORTINFO temp=_Miles.mdi->PortInfo;

		while (temp)
		{
			if (temp->port==MusicDevice)
			{
				if (_Miles.mdi->CreateAndAddPort(temp->port))
					return true;
			}

			temp=temp->next;
		}

	}
	return false;
}

void Music::TestMusic()
{
	if (this)
	{
		Stop();

		Play(NULL,NULL);
	}
}

bool Music::ChangeMusicDevice(ULong index)
{
	if (this)
	{
		Stop();
		ReleasePort();
		if (CreateAndAddPort(index))
		{
			return true;
		}
		else
		{
		}
	}
	return false;
}

bool	Music::MDI_valid()
{
	bool	retval = false;
	if (this && MusicAllowed)
		retval = true;

	return retval;
}

CON Music::Music()
{
	MusicAllowed=false;
	PortInfo=NULL;
	index=0;
	downloaded=false;

	gpPerf=NULL;
	gpLoader=NULL;
	gpSegment=NULL;
	gpDMusic=NULL;
	gpPort=NULL;

	dig = NULL;
	currentvol = 0;
	mastervolume = 128;
}

CON Music::~Music()
{
	if (this)
	{
		DeletePortList();
		CleanUpMusic();
	}
}


