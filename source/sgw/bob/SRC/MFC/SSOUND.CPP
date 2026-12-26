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

#include "STDAFX.H"
#include "MUSIC.H"
#include "MIG.H"
#include "SSOUND.H"
#include "RCOMBO.H"
#include "MILES.H"
#include "WINMOVE.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

CSSound::CSSound(CWnd* pParent )
	: RowanDialog(CSSound::IDD, pParent)
{
}
#define OPTIONS	\
	SETFIELD(CHAR(vol.sfx,0,25),				IDC_CBO_SFX,RESCOMBO(OBLMHT_OFF,6),						NOLEVEL)	\
	SETFIELD(CHAR(vol.uisfx,0,25),				IDC_CBO_SFX2,RESCOMBO(OBLMHT_OFF,6),						NOLEVEL)	\
	SETFIELD(CHAR(vol.anim,0,25),				IDC_CBO_SFX3,RESCOMBO(OBLMHT_OFF,6),						NOLEVEL)	\
 	SETFIELD(CHAR(vol.rchat,0,25),				IDC_CBO_RADIOCHATTER,RESCOMBO(OBLMHT_OFF,6),			NOLEVEL)	\
 	SETFIELD(CHAR(vol.engine,0,25),				IDC_CBO_ENGINESOUND,RESCOMBO(OBLMHT_OFF,6),				NOLEVEL)	 \
	SETFIELD(BIT(hardwareconfig,HW_3DSOUND),		IDC_CBO_SFXPROCESSING,RESCOMBO(STEREO,2),		NOLEVEL)	\
	SETFIELD(BIT(hardwareconfig,HW_SFXQUALITY),		IDC_CBO_RADIOQUALITY,RESCOMBO(LOWQUAL,2),		NOLEVEL)	\

void CSSound::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX,IDC_SDETAIL1,m_IDC_SDETAIL1);
	DDX_Control(pDX,IDC_RSTATICCTRL2,m_IDC_RSTATICCTRL2);
	DDX_Control(pDX,IDC_RSTATICCTRL3,m_IDC_RSTATICCTRL3);
	DDX_Control(pDX,IDC_RSTATICCTRL4,m_IDC_RSTATICCTRL4);
	DDX_Control(pDX,IDC_CBO_MUSIC,m_IDC_CBO_MUSIC);
	DDX_Control(pDX,IDC_CBO_SFX,m_IDC_CBO_SFX);
	DDX_Control(pDX,IDC_CBO_SFX2,m_IDC_CBO_SFX2);
	DDX_Control(pDX,IDC_CBO_SFX3,m_IDC_CBO_SFX3);
	DDX_Control(pDX,IDC_CBO_RADIOCHATTER,m_IDC_CBO_RADIOCHATTER);
	DDX_Control(pDX,IDC_CBO_ENGINESOUND,m_IDC_CBO_ENGINESOUND);
	DDX_Control(pDX,IDC_CBO_AUTOVECTORING,m_IDC_CBO_AUTOVECTORING);
	DDX_Control(pDX, IDC_CBO_RAFVOICE, m_IDC_CBO_RAFVOICE);
	DDX_Control(pDX, IDC_CBO_RADIOQUALITY, m_IDC_CBO_RADIOQUALITY);
	DDX_Control(pDX, IDC_CBO_LWVOICE, m_IDC_CBO_LWVOICE);
	DDX_Control(pDX, IDC_CBO_SOUNDDRIVER, m_IDC_CBO_SOUNDDRIVER);
	DDX_Control(pDX, IDC_CBO_MUSICDRIVER, m_IDC_CBO_MUSICDRIVER);
	DDX_Control(pDX, IDC_CBO_SFXPROCESSING, m_IDC_CBO_SFXPROCESSING);
#define	SG2C_DISPLAY setlevel
#include "SG2COMBO.H"
	OPTIONS	

		if (!_Miles.IsEnabled(SOUND_DIGITAL))
		{
			GETDLGITEM(IDC_CBO_SFX)->Clear();
			GETDLGITEM(IDC_CBO_SFX)->AddString(RESSTRING(NOTAVAILABLE));
			GETDLGITEM(IDC_CBO_SFX)->SetIndex(0);
			GETDLGITEM(IDC_CBO_SFX)->Clear();
			if (	_Miles.digerror
				&&	ULongP(_Miles.digerror)[0]==*(int*)"Dire"
				&&	ULongP(_Miles.digerror)[1]==*(int*)"ctSo"
				)
				GETDLGITEM(IDC_CBO_SFX)->AddString(CString("DS:")+(_Miles.digerror+11));
			else
				GETDLGITEM(IDC_CBO_SFX)->AddString(_Miles.digerror);
		}
		if (!_Miles.IsEnabled(SOUND_MIDI))
		{
			GETDLGITEM(IDC_CBO_MUSIC)->Clear();
			GETDLGITEM(IDC_CBO_MUSIC)->AddString(RESSTRING(NOTAVAILABLE));
			GETDLGITEM(IDC_CBO_MUSIC)->SetIndex(0);
		}
		if (!_Miles.IsEnabled(SOUND_RADIO))
		{
			GETDLGITEM(IDC_CBO_RADIOCHATTER)->Clear();
			GETDLGITEM(IDC_CBO_RADIOCHATTER)->AddString(RESSTRING(NOTAVAILABLE));
			GETDLGITEM(IDC_CBO_RADIOCHATTER)->SetIndex(0);
		}

}



BEGIN_MESSAGE_MAP(CSSound, CDialog)
	ON_WM_DESTROY()
	ON_WM_TIMER()
END_MESSAGE_MAP()

void CSSound::OnDestroy() 
{
	KillTimer(OthersPref_Timer);

	CDialog::OnDestroy();
	
}
void CSSound::PreDestroyPanel()
{
#define	SG2C_WRITEBACK setlevel
#include "SG2COMBO.H"

	OPTIONS

	_Miles.SetVolumes(FALSE);

	{
		if (_Miles.dig && _Miles.dig->DIG_valid())
		{
			HWND oldwin=_Miles.dig->GetWindow();
			_Miles.InitUI((intptr_t)oldwin);
		}
	}

}
#define SG2C_CLEANUP
#include "SG2COMBO.H"

BEGIN_EVENTSINK_MAP(CSSound, CDialog)
	ON_EVENT(CSSound, IDC_RBUTTONMUSICTEST, 1 , OnClickedRbuttonmusictest, VTS_NONE)
	ON_EVENT(CSSound, IDC_CBO_SOUNDDRIVER, 1 , OnTextChangedCboSounddriver, VTS_BSTR VTS_I2)
	ON_EVENT(CSSound, IDC_CBO_MUSICDRIVER, 1 , OnTextChangedCboMusicdriver, VTS_BSTR VTS_I2)
END_EVENTSINK_MAP()


BOOL CSSound::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
	if (_DPlay.PlayerCreated)
	{
		_DPlay.SendStatusChange(DPlay::CPS_PREFS);
	}

	OthersPref_Timer=SetTimer(DPlay::TIMER_PREFSOTHERS,0,NULL);

	CRCombo* combo;
	combo=GETDLGITEM(IDC_CBO_SOUNDDRIVER);
	combo->Clear();

	LPDSPORTINFO dstemp=NULL;
	ULong index=0;

	if (_Miles.dig && _Miles.dig->DIG_valid())
	{
		dstemp=_Miles.dig->PortInfo;
	}

	if (!dstemp)
	{
		combo->AddString(RESSTRING(NOTAVAILABLE));
	}
	else
	{
		ULong n=0;

		while (dstemp)
		{
			combo->AddString(dstemp->device);
			if (dstemp->port==Save_Data.SFXDevice)
				index=n;

			n++;
			dstemp=dstemp->next;
		}
	}

	combo->SetIndex(index);

	return TRUE;
}

void CSSound::OnTimer(UINT nIDEvent) 
{
	if (nIDEvent==OthersPref_Timer && _DPlay.PlayerCreated)
	{
		_DPlay.UIUpdateMainSheet();
	}
	
	CDialog::OnTimer(nIDEvent);
}

void CSSound::OnClickedRbuttonmusictest() 
{
}

void CSSound::OnTextChangedCboSounddriver(LPCTSTR Caption, short index) 
{
	
	{
		CRCombo* combo;
		combo=GETDLGITEM(IDC_CBO_RADIOCHATTER);

		LPDSPORTINFO temp=NULL;
		
		if (_Miles.dig && _Miles.dig->DIG_valid())
		{
			temp=_Miles.dig->PortInfo;

			while (temp && index--)
			{
				temp=temp->next;
			}
			if (temp)
			{
				Save_Data.SFXDevice=temp->port;
			}
		}
	}
}

void CSSound::OnTextChangedCboMusicdriver(LPCTSTR Caption, short index) 
{
	
}
