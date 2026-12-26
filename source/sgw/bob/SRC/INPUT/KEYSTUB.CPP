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

#include	<dos.h>
#include	"DOSDEFS.H"

#include	"FILES.G"
#include	"FILEMAN.H"

#include	"HARDPASM.H"
#pragma message ("Keystub")

#define	SPECIAL_KEYMAPS	1
#include	"KEYTEST.H"
KeyMapping	*Debug3dMapTable=ThisKeyMapping;


keytests	Key_Tests;

extern	void	DLWRITE(void*,ULong);
#ifdef __WATCOMC__
#pragma	aux		DLWRITE			=	\
		"mov	ds:[esi],eax"		\
		parm	[esi] [eax]			
#elif defined(BOB_LINUX)
inline	void	DLWRITE(void* num1,ULong num2)	{ *(ULong*)num1 = num2; }
#else
#ifdef __MSVC__
inline	void	DLWRITE(void* num1,ULong num2)
{
    __asm
    {
		mov esi,num1;
		mov eax,num2;
		mov ds:[esi],eax;
    }
}

#endif
#endif

	keytests::keytests()
{	
int	i;
	hitqueueui.flat=new UIKeyQueue;
	reftable3d.flat=new KeyMap3d;
	ClearKeyTables();

	KeyFake3dThru=&keytests::KeyFake3d;
}	

	keytests::~keytests()
{

	delete	(UIKeyQueue*)	hitqueueui.flat;
	delete	(KeyMap3d*)		reftable3d.flat;
	
}

void	keytests::ClearKeyTables()
{
	Mono_Text.Print((UByte*)"Clearing Tables");
int	i,j;
UIKeyQueue*
	keyqueue=(UIKeyQueue*)	hitqueueui.flat;
	keyqueue->active=FALSE;
KeyMap3d*
	keymap=(KeyMap3d*) reftable3d.flat;
	keymap->active=FALSE;

	keyqueue->currshifts=0;
	keyqueue->addref=0;
	keyqueue->takeref=0;
	keyqueue->queuesize=MAXqueuesize;
	for (i=16;i--;)
		keyqueue->keyholds[i]=0;

	keymap->currshifts=0;
	for (i=16;i--;)
		keymap->keyholds[i]=0;
	for	(i=KeyMap3d::MAXKEYS;i--;)
		for (j=8;j--;)
			keymap->mappings[i][j]=0;
	for (i=(TOTALKEYBITFLAGS+7)/4;i--;)
		keymap->bitflags[i]=0;
}

void	keytests::Reg3dConv(KeyMapping* mapreq,int	i)
{
	ClearKeyTables();
KeyMap3d*
	keymap=(KeyMap3d*) reftable3d.flat;
	while (i--)
	{
		if (mapreq->scancode < KeyMap3d::MAXKEYS && mapreq->shiftstate < 8)
			keymap->mappings[mapreq->scancode][mapreq->shiftstate]=mapreq->bitflag;
		mapreq++;
		breakif(i==0 || mapreq->bitflag==0);
	}
	((KeyMap3d*) reftable3d.flat)->active=TRUE;

}
void keytests::Reg3dConv(FileNum f)
{
	fileblock b=f;
	Reg3dConv((KeyMapping*)b.getdata(),b.getsize()/sizeof(KeyMapping));


}
void	keytests::RegUIConv(FileNum )
{
}

void	keytests::UnRegUIConv()
{

}
Bool	keytests::GetUIKey(UIKeyEvent& returnedevent)
{
	return	(TRUE);
}

void	keytests::InsertUIKey(UIKeyNoMouse& keyfake)
{
} 

bool	keytests::KeyHeld3d(KeyVal3D keyval)
{
KeyMap3d*
		keymap=(KeyMap3d*) reftable3d.flat;
		if (BITRESET((keymap->bitflags),keyval+1))
			return(TRUE);
		return	(BITTEST((keymap->bitflags),keyval));
}

bool	keytests::KeyPress3d(KeyVal3D keyval)
{
KeyMap3d*
		keymap=(KeyMap3d*) reftable3d.flat;
		return(BITRESET((keymap->bitflags),keyval+1));
}
#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
bool	keytests::KeyPeek3d(KeyVal3D keyval)
{
KeyMap3d*
		keymap=(KeyMap3d*) reftable3d.flat;
		return(BITTEST((keymap->bitflags),keyval+1));
}
#endif

void	keytests::KeyFake3d(	KeyVal3D keyval,
								Bool	held,
								Bool	hit)
{
KeyMap3d*
		keymap=(KeyMap3d*) reftable3d.flat;
		if (held)
			BITSET((keymap->bitflags),keyval);
		else
			BITRESET((keymap->bitflags),keyval);
		if (hit)
			BITSET((keymap->bitflags),keyval+1);
		else
			BITRESET((keymap->bitflags),keyval+1);

}

void	keytests::SetMouseShiftMode(DeviceMode mode)
{
	if (mode==SHIFTED)
		mshift=true;
	else
		mshift=false;
}

#if BOB_LINUX
extern "C" void bob_fake_shoot(int down)
{
	Key_Tests.KeyFake3d(SHOOT, down ? TRUE : FALSE, down ? TRUE : FALSE);
}
#endif
