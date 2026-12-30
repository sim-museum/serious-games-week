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
#include	"WORLDINC.H"
#include	"RCHATTER.H"
#include	"MESSENGN.H"
#include	"CSTRING.H"
#include	"OVERLAY.H"

#ifndef	NDEBUG
#endif

MessageBuffer	_MsgBuffer;

const MESSAGE_STRUC& MESSAGE_STRUC::SetVoice(const VoiceType& voice) const
{
	if (	(voice == VOICE_TOWER)
		&&	(callee && (callee->nationality == NAT_LUF))	)
		voiceindex = VOICE_LWTOWER;
	else
		voiceindex = voice;

	return (*this);
}

const MESSAGE_STRUC& MESSAGE_STRUC::SetDecision(DecisionAI*	d) const
{
	decisionhandler = d;

	return (*this);
}

const	MESSAGE_STRUC&	MESSAGE_STRUC::SetScript(int	newscript) const
{
	ChooseScript(newscript);

	return (*this);
}
	
const MESSAGE_STRUC& MESSAGE_STRUC::SetCaller(MobileItemPtr	newitem) const
{
	caller = AirStrucPtr(newitem);

	return (*this);
}

const int&	MESSAGE_STRUC::GetScript() const
{
	return scriptno;
}

const MESSAGE_STRUC& MESSAGE_STRUC::SetPriority(MsgPriority	pri) const
{
	priority = pri;

	return (*this);
}

#ifdef	_PRINTSTRING_
	FILE*	debfp;
#endif


MessageBuffer::MessageBuffer()
{
	oldbuffer = NULL;
	newbuffer = NULL;

	lateststring = new CString;

	BufferInit();

#ifdef	_PRINTSTRING_
	debfp = fopen("radtest.txt","wt");
#endif
}

void	MessageBuffer::BufferInit()
{
	if (oldbuffer)
		delete []oldbuffer;

	oldbuffer = new MESSAGE_STRUC[OLDBUFFERSIZE];

	if (newbuffer)
		delete []newbuffer;

	newbuffer = new MESSAGE_STRUC[NEWBUFFERSIZE];

	oldbuffertop = OLDBUFFERSIZE-1;
	oldbufferbot = OLDBUFFERSIZE-1;

	newbuffertop = NEWBUFFERSIZE-1;
	newbufferbot = NEWBUFFERSIZE-1;

	thePlayer = 
		theOtherOne=NULL;

	thereIsANewMessage=false;
	nothingatall = false;
	noBufferedMessages = 0;

	*lateststring = "";

#ifndef	NDEBUG
	_Radio.damageMessage = false;
#endif
}

MessageBuffer::~MessageBuffer()
{
	delete []oldbuffer;
	delete []newbuffer;

	oldbuffer = NULL;
	newbuffer = NULL;

	oldbuffertop = 0;
	oldbufferbot = 0;

	newbuffertop = 0;
	newbufferbot = 0;

	delete lateststring;

#ifdef	_PRINTSTRING_
	fclose(debfp);
#endif
}

Bool	MessageBuffer::AddToBuffer(const MESSAGE_STRUC&	msg)
{
	Bool 	retval;
	SLong	index,index2;
	Bool	throwAway;

	if(!ShouldHearMsg(msg,throwAway))
		return throwAway;

	if(!msg.decisionhandler)
	{
		for (index = 0; index < OLDBUFFERSIZE; index++)
		{
			if (	(oldbuffer[index].messagetype == msg.messagetype)
				&&	(oldbuffer[index].target == msg.target)				)
			{
				if (	(oldbuffer[index].visibility == VIS_3)
					||	(oldbuffer[index].visibility == NOTVIS_1)
					||	(oldbuffer[index].visibility == VIS_1))
				{
						return (TRUE);
				}
			}
		}

		for (index = 0; index < NEWBUFFERSIZE; index++)
		{
			if (	(newbuffer[index].messagetype == msg.messagetype)
				&&	(newbuffer[index].target == msg.target)				)
			{
				if (	(newbuffer[index].visibility == VIS_3)
					||	(newbuffer[index].visibility == NOTVIS_1)	)
				{
						return (TRUE);
				}
			}
		}
	}
	else
		msg.priority = PRI_MAX;

#ifdef CHATTERTRACE
	if (_Radio.damageMessage)
	{
		UWord cw=GETFPCW();
		::AfxTrace("BUFFERING: %08x\n",msg.messagecnt);
		SETFPCW(cw);
	}
#endif

	noBufferedMessages++;

	if (msg.priority >= PRI_MEDMAX)
	{
		newbufferbot--;
		if (newbufferbot < 0)
			newbufferbot = NEWBUFFERSIZE-1;

		newbuffer[newbufferbot] = msg;
	}
	else
	{
		if (	(newbufferbot == newbuffertop)
			&&	(newbuffer[newbufferbot].priority != GAP)	)
		{
			SLong	nogaps;

			if (msg.priority != PRI_LOW)
			{
				nogaps = RemoveGaps(newbuffer,newbuffertop,NEWBUFFERSIZE);
				if (nogaps == 0)
				{
					SLong	thisone = -1;

					for (index = newbuffertop; index < NEWBUFFERSIZE; index++)
					{
						if (newbuffer[index].priority == PRI_LOW)
						{
							thisone = index;
							break;
						}
					}

					if (thisone < 0)
					{
						for (index = 0; index < newbuffertop; index++)
						{
							if (newbuffer[index].priority == PRI_LOW)
							{
								thisone = index;
								break;
							}
						}
					}

					if (thisone > 0)
					{

						newbuffer[thisone].priority = GAP;

						RemoveGaps(newbuffer,newbuffertop,NEWBUFFERSIZE);
					}
				}
			}
		}

		if (	(newbufferbot == newbuffertop)
			&&	(newbuffer[newbufferbot].priority != GAP)	)
			return(FALSE);

		newbuffer[newbuffertop] = msg;

		newbuffertop++;
		if (newbuffertop >= NEWBUFFERSIZE)
			newbuffertop = 0;
	}

	return (TRUE);
}

MESSAGE_STRUC*	MessageBuffer::CurrMessage()
{
	return &oldbuffer[oldbuffertop];
}

MESSAGE_STRUC*	MessageBuffer::SayNextMessage(SLong&	frametime)
{
	MESSAGE_STRUC*	retptr = NULL;

	if ((newbuffertop == newbufferbot) && (newbuffer[newbufferbot].priority == GAP))
		return NULL;

	if (newbuffer[newbufferbot].timeout)
	{
		SLong	timeout = newbuffer[newbufferbot].timeout;
		timeout -= frametime;
		if ((timeout > 0) && !_Radio.View_Point->Accel())
		{
			newbuffer[newbufferbot].timeout = timeout;
			return NULL;
		}
		else
			newbuffer[newbufferbot].timeout = 0;
	}

	if (newbuffer[newbufferbot].priority > PRI_LOW)
		retptr = &newbuffer[newbufferbot];
	else
	{
		SLong	index;
		for (index=newbufferbot; index < NEWBUFFERSIZE; index++)
		{
			if (newbuffer[index].priority > PRI_LOW)
			{
				retptr = &newbuffer[index];
				break;
			}
		}

		if (!retptr)
		{
			for (index = 0; index < newbuffertop; index++)
			{
				if (newbuffer[index].priority > PRI_LOW)
				{
					retptr = &newbuffer[index];
					break;
				}
			}
		}

		if (!retptr)
		{
			if (newbuffer[newbufferbot].priority != GAP)
				retptr = &newbuffer[newbufferbot];
			else
				return NULL;
		}
	}

	if (oldbuffer[oldbuffertop].visibility < NOTVIS_1)
	{
		oldbuffertop++;
		if (oldbuffertop >= OLDBUFFERSIZE)
			oldbuffertop = 0;
	}

	oldbuffer[oldbuffertop] = *retptr;
	if (oldbufferbot == oldbuffertop)
	{
		oldbufferbot++;
		if (oldbufferbot >= OLDBUFFERSIZE)
			oldbufferbot = 0;
	}

	retptr->priority = GAP;
	if (retptr == &newbuffer[newbufferbot])
	{
		do
		{
			newbufferbot++;
			if (newbufferbot == NEWBUFFERSIZE)
				newbufferbot = 0;
			if (newbuffer[newbufferbot].priority != GAP)
				break;
			if (newbufferbot == newbuffertop)
				break;
		}
		while (true);
	}

	if (retptr)
	{
		noBufferedMessages--;
		if (retptr->caller && !retptr->caller->AcIsPlayer())
		{
			if (!retptr->isComms)
			{
				MinAnimData*	mad = (MinAnimData*) retptr->caller->Anim;
				if (mad->itemstate == DEAD)
					return NULL;
			}
		}

		thereIsANewMessage=true;
		OverLay.ActionMessage(retptr);
	}

	return(retptr);
}

SLong	MessageBuffer::RemoveGaps(MESSAGE_STRUC*	buffer, SLong &topindex, SLong size)
{
	SLong	index,index2,gapcnt,lastgap;
	Bool	doneone;


	lastgap = -1;
	gapcnt = 0;

	for (index = topindex; index < size; index++)
	{
		if (buffer[index].priority == GAP)
		{
			doneone = FALSE;
			lastgap = index;
			for (index2 = (index+1); index2 < size; index2++)
			{
				if (buffer[index2].priority != GAP)
				{
					doneone = TRUE;
					gapcnt++;
					buffer[index] = buffer[index2];
					buffer[index2].priority = GAP;
					break;
				}
			}

			if (!doneone)
				break;
		}
	}

	if (lastgap > -1)
	{
		for (index = lastgap; index < size; index++)
		{
			if (buffer[index].priority == GAP)
			{
				doneone = FALSE;
				for (index2 = 0; index2 < topindex; index2++)
				{
					if (buffer[index2].priority != GAP)
					{
						doneone = TRUE;
						gapcnt++;
						buffer[index] = buffer[index2];
						buffer[index2].priority = GAP;
						break;
					}
				}

				if (!doneone)
					break;
			}
		}
	}

	for (index = 0; index < topindex; index++)
	{
		if (buffer[index].priority == GAP)
		{
			doneone = FALSE;
			for (index2 = (index+1); index2 < (topindex-1); index2++)
			{
				if (buffer[index2].priority != GAP)
				{
					doneone = TRUE;
					gapcnt++;
					buffer[index] = buffer[index2];
					buffer[index2].priority = GAP;
					break;
				}
			}

			if (!doneone)
				break;
		}
	}

	topindex -= gapcnt;
	if (topindex < 0)
		topindex += NEWBUFFERSIZE;

	return(gapcnt);
}

void	MessageBuffer::InitMessageWindow()
{
	displayedmsgindex = oldbuffertop;
	prevdisplayedmsgindex = oldbuffertop - 1;
	if (prevdisplayedmsgindex < 0)
		prevdisplayedmsgindex = OLDBUFFERSIZE-1;

	if (prevdisplayedmsgindex == oldbufferbot)
		prevdisplayedmsgindex = INVALIDMSG;

	nextdisplayedmsgindex = newbufferbot | INNEWBUFFERFLAG;
	if (newbuffer[newbufferbot].priority == GAP)
		nextdisplayedmsgindex = INVALIDMSG;
}

Bool	MessageBuffer::IncMessageWindow()
{
	if (nextdisplayedmsgindex == INVALIDMSG)
		return (FALSE);

	prevdisplayedmsgindex = displayedmsgindex;
	displayedmsgindex = nextdisplayedmsgindex;

	if (nextdisplayedmsgindex == oldbuffertop)
		nextdisplayedmsgindex = newbufferbot | INNEWBUFFERFLAG;
	else
	{
		if ((nextdisplayedmsgindex & INNEWBUFFERFLAG)==0)
		{
			nextdisplayedmsgindex++;
			if (nextdisplayedmsgindex >= OLDBUFFERSIZE)
				nextdisplayedmsgindex = 0;
		}
		else
		{
			SLong	tmpnext = nextdisplayedmsgindex - INNEWBUFFERFLAG;
			while (		(tmpnext != newbuffertop)
					&&	(newbuffer[tmpnext].visibility < NOTVIS_1)	)
			{
				tmpnext++;
				if (tmpnext >= NEWBUFFERSIZE)
					tmpnext = 0;
			}

			nextdisplayedmsgindex = tmpnext | INNEWBUFFERFLAG;
			if (tmpnext == newbuffertop)
				nextdisplayedmsgindex = INVALIDMSG;
		}
	}

	return (TRUE);
}

Bool	MessageBuffer::DecMessageWindow()
{
	if (prevdisplayedmsgindex == INVALIDMSG)
		return (FALSE);

	nextdisplayedmsgindex = displayedmsgindex;
	displayedmsgindex = prevdisplayedmsgindex;

	if (prevdisplayedmsgindex == (newbufferbot | INNEWBUFFERFLAG))
		prevdisplayedmsgindex = oldbuffertop;
	else
	{
		if ((prevdisplayedmsgindex & INNEWBUFFERFLAG) == 0)
		{
			prevdisplayedmsgindex--;
			if (prevdisplayedmsgindex < 0)
				prevdisplayedmsgindex = OLDBUFFERSIZE - 1;

			if (prevdisplayedmsgindex == oldbufferbot)
				prevdisplayedmsgindex = INVALIDMSG;
		}
		else
		{
			SLong	tmpindex = prevdisplayedmsgindex - INNEWBUFFERFLAG;

			tmpindex--;
			if (tmpindex < 0)
				tmpindex = NEWBUFFERSIZE-1;

			prevdisplayedmsgindex = tmpindex | INNEWBUFFERFLAG;
		}
	}

	return(TRUE);
}

CString	MessageBuffer::Callsign(SLong	line)
{
	PhraseBuffer	phrasebuff;
	CString			thestring = "";

	switch (line)
	{
	case 0:
		line = prevdisplayedmsgindex;
		break;
	case 1:
		line = displayedmsgindex;
		break;
	case 2:
		line = nextdisplayedmsgindex;
		break;
	}

	if (line != INVALIDMSG)
	{
		SLong			realindex = line;
		MESSAGE_STRUC*	thebuffer;

		if ((realindex & INNEWBUFFERFLAG) == 0)
			thebuffer = oldbuffer;
		else
		{
			realindex -= INNEWBUFFERFLAG;
			thebuffer = newbuffer;
		}

		if (thebuffer[realindex].priority != GAP)
		{
			if (thebuffer[realindex].caller != thebuffer[realindex].callee)
			{
				if (thebuffer[realindex].caller == thePlayer ||
					thebuffer[realindex].caller == theOtherOne)
				{
					if (thebuffer[realindex].callee)
					{
						thestring.LoadString(IDS_TO);
						_Radio.ExpandCallsign(phrasebuff,thebuffer[realindex].callee,thebuffer[realindex].voiceindex);
					}
				}
				else
					_Radio.ExpandCallsign(phrasebuff,thebuffer[realindex].caller,thebuffer[realindex].voiceindex);

				if (phrasebuff.phrase_count)
					phrasebuff.phrase_buffer[phrasebuff.phrase_count++] = PHRASE_COLON;

				PhraseToString(thestring,phrasebuff);
			}
		}

	}

	return (thestring);
}

CString	MessageBuffer::MessageBody(SLong	line)
{
	PhraseBuffer	phrasebuff;
	CString			thestring = "";

	switch (line)
	{
	case 0:
		line = prevdisplayedmsgindex;
		break;
	case 1:
		line = displayedmsgindex;
		break;
	case 2:
		line = nextdisplayedmsgindex;
		break;
	}

	if (line != INVALIDMSG)
	{
		SLong			realindex = line;
		MESSAGE_STRUC*	thebuffer;

		if ((realindex & INNEWBUFFERFLAG) == 0)
			thebuffer = oldbuffer;
		else
		{
			realindex -= INNEWBUFFERFLAG;
			thebuffer = newbuffer;
		}

		if (thebuffer[realindex].priority != GAP)
			_Radio.ExpandMessage(phrasebuff,thebuffer[realindex]);

		PhraseToString(thestring,phrasebuff);
	}

	return (thestring);
}

void MessageBuffer::MessageParticipants(SLong line,AirStrucPtr& mcaller,AirStrucPtr& mcallee,itemptr& mtarget)
{
	mcaller=NULL;
	mcallee=NULL;
	mtarget=NULL;

	switch (line)
	{
	case 0:	line=prevdisplayedmsgindex; break;
	case 1: line=displayedmsgindex;		break;
	case 2: line=nextdisplayedmsgindex; break;
	}

	if (line != INVALIDMSG)
	{
		SLong			realindex = line;
		MESSAGE_STRUC*	thebuffer;

		if ((realindex & INNEWBUFFERFLAG) == 0)
			thebuffer = oldbuffer;
		else
		{
			realindex -= INNEWBUFFERFLAG;
			thebuffer = newbuffer;
		}
#if BOB_LINUX
		static int fix=-1;
		if (fix<0) fix=getenv("BOB_NO_ACCEL_FIX")?0:1;
		if (fix) thebuffer+=realindex;
#endif
		mcaller=thebuffer->caller;
		mcallee=thebuffer->callee;
		mtarget=(itemptr)thebuffer->target;
	}
}

void	MessageBuffer::ReSpeakDispMsg()
{
	SLong	line = displayedmsgindex;

	if (line != INVALIDMSG)
	{
		SLong			realindex = line;
		MESSAGE_STRUC*	thebuffer;

		if ((realindex & INNEWBUFFERFLAG) == 0)
			thebuffer = oldbuffer;
		else
		{
			realindex -= INNEWBUFFERFLAG;
			thebuffer = newbuffer;
		}

		_Radio.PlayMessage(thebuffer[realindex],96);
	}
}

void	MessageBuffer::SetPlayer(AirStrucPtr	ac1,AirStrucPtr	ac2)
{
	BufferInit();

	thePlayer = ac1;
	theOtherOne = ac2;

}

void	MessageBuffer::PhraseToString(CString &thestring, PhraseBuffer&	thebuff)
{
	PhraseTables	thePhrase;
	ULong			count = 0;
	CString			tmpstring;

	while (count < thebuff.phrase_count)
	{
		thePhrase = PhraseTables(thebuff.phrase_buffer[count]);

		if ((thePhrase & 0xff00) == PHRASE_USER_DEFINED)
			tmpstring = CString(_DPlay.GetPlayerMessage(thePhrase-PHRASE_USER11));
		else
		{
			if ((thePhrase & 0xff00) == PHRASE_PLAYERNAMES)
				tmpstring = CString(_DPlay.GetPlayerName(thePhrase-PHRASE_PLAYERNAME1));
			else
				tmpstring.LoadString(_Radio.PhraseToResource(thePhrase));
		}

#ifdef	CHATTERTRACE
		if (tmpstring.CompareNoCase("not defined")==0)
		{
			UWord cw=GETFPCW();
			PhraseTables	tl, lp;

			tl = PhraseTables(thebuff.master_phrase[count]);
			if (count > 0)
				lp = PhraseTables(thebuff.phrase_buffer[count-1]);

			::AfxTrace("MISSING:\t%08x\t%08x\t%08x\n",tl,thePhrase,lp);
			SETFPCW(cw);
		}
#endif

		count++;

		thestring += tmpstring;
	}

#ifdef	_PRINTSTRING_
	fprintf(debfp,"%s\n",(const char*)thestring);
#endif
}

CString	MessageBuffer::GetPlaceName(Coords3D&	wpos)
{
	PhraseBuffer	phrasebuff;
	CString			thestring = "";
	item*			tmpitem = new item;

	if (tmpitem)
	{
		tmpitem->World = wpos;

		_Radio.ExpandPlacename(phrasebuff,tmpitem);

		PhraseToString(thestring,phrasebuff);

		delete tmpitem;
	}

	return(thestring);
}

CString	MessageBuffer::GetPlaceName(UWord	wpos)
{
	PhraseBuffer	phrasebuff;
	CString			thestring = "";

	_Radio.ExpandPlacename(phrasebuff,wpos);

	PhraseToString(thestring,phrasebuff);


	return(thestring);
}

void	MessageBuffer::FakePhraseToString(CString &thestring, PhraseBuffer&	thebuff)
{
	PhraseTables	thePhrase;
	ULong			count = 0;
	CString			tmpstring;
	ULong			poonum;

	thestring = "";
	while (count < thebuff.phrase_count)
	{
		thePhrase = (PhraseTables)thebuff.phrase_buffer[count++];

		poonum = _Radio.PhraseToResource(thePhrase);

		tmpstring.LoadString(poonum);

		poonum -= _Radio.PhraseToResource(0);

		if (_Radio.phraseused[poonum])
			thestring += tmpstring;
		else
		{
			thestring += "[";
			thestring += tmpstring;
			thestring += "]";

			_Radio.phraseused[poonum] = 1;
		}
	}
}

void	MessageBuffer::ClearMessagesMsg(SLong	messagetype)
{
	SLong	index;
	for (index = 0; index < NEWBUFFERSIZE; index++)
	{
		if (	(newbuffer[index].priority != GAP)
			&&	(newbuffer[index].messagetype == messagetype)	)
		{
			newbuffer[index].priority = GAP;
			noBufferedMessages--;
		}
	}

	RemoveGaps(newbuffer,newbuffertop,NEWBUFFERSIZE);
}

void	MessageBuffer::ClearMessagesPri(SLong	priority)
{
	if (priority != GAP)
	{
		SLong	index;
		for (index = 0; index < NEWBUFFERSIZE; index++)
		{
			if (newbuffer[index].priority == priority)
			{
				newbuffer[index].priority = GAP;
				noBufferedMessages--;
			}
		}

		RemoveGaps(newbuffer,newbuffertop,NEWBUFFERSIZE);
	}
}

void	MessageBuffer::ExpandDirect(const MESSAGE_STRUC&	msg)
{
	PhraseBuffer	phrasebuff;

	*lateststring = "";
	
	_Radio.ExpandMessage(phrasebuff,msg);

	PhraseToString(*lateststring,phrasebuff);

	if (_Radio.View_Point)
		_Radio.View_Point->itemTalkedAbout = msg.target;
}

void	MessageBuffer::ClearMessagesMsg(SLong	messagetype, ItemPtr	theTarget)
{
	SLong	index;
	for (index = 0; index < NEWBUFFERSIZE; index++)
	{
		if (	(newbuffer[index].priority != GAP)
			&&	(newbuffer[index].messagetype == messagetype)
			&&	(newbuffer[index].target == theTarget)			)
		{
			newbuffer[index].priority = GAP;
			noBufferedMessages--;
		}
	}

	RemoveGaps(newbuffer,newbuffertop,NEWBUFFERSIZE);
}

bool MessageBuffer::ShouldHearMsg(const MESSAGE_STRUC& msg, Bool& throwAway)
{
	bool retval = false;

	throwAway	= TRUE;

	if (!_Replay.Playback && thePlayer)
	{
		if (msg.blockchatter)
			return false;

		if(	(	((msg.caller) && ((msg.caller->nationality != thePlayer->nationality) || (msg.caller->Status.deadtime)))
			||	((msg.callee) && ((msg.callee->nationality != thePlayer->nationality) || (msg.callee->Status.deadtime)))	)
			&& !(_DPlay.Implemented && _DPlay.GameType<DPlay::COMMSQUICKMISSION))
			return false;

		if ((msg.caller == thePlayer) || (msg.caller == theOtherOne))
			return true;

		if (	msg.caller && msg.callee && (msg.callee->nationality == NAT_LUF)
			&&	(msg.callee->Distance3DSquared(&msg.caller->World) > (6400000.0 * 6400000.0))	)
				return false;

		if ((msg.callee == thePlayer) || (msg.callee == theOtherOne))
			return true;

		throwAway	= FALSE;
		if (noBufferedMessages <= 8)
		{
			if(		((msg.caller) && (msg.caller->PlayerInGroup()) && (!msg.caller->leader))
				||	((msg.callee) && (msg.callee->PlayerInGroup()) && (!msg.callee->leader))	)
				retval = true;
		}
	}

	return retval;
}

MESSAGE_STRUC::MESSAGE_STRUC(int scrpt,MsgType mtype,MobileItemPtr from,ItemBasePtr about,AirStrucPtr to)
{
	messagetype = mtype;
	caller = *from;
	target = about;
	callee = to;

	decisionhandler = NULL;

	SetVoiceType();
	ProcessScript(scrpt);
	ProcessUserMessage();
}

MESSAGE_STRUC::MESSAGE_STRUC(int scrpt,MsgType mtype,VoiceType vox,ItemBasePtr about,AirStrucPtr to)
{
	messagetype = mtype;
	caller = NULL;
	target = about;
	callee = to;

	voiceindex = vox;
	decisionhandler = NULL;

	ProcessScript(scrpt);
	ProcessUserMessage();
}

MESSAGE_STRUC::MESSAGE_STRUC(int scrpt,MsgType mtype,MobileItemPtr from,ItemBasePtr about,AirStrucPtr to,const TARGET_INDEXES& tindex)
{
	messagetype = mtype;
	caller = *from;
	target = about;
	callee = to;
	targetinfo = tindex;

	decisionhandler = NULL;

	SetVoiceType();
	ProcessScript(scrpt);
	ProcessUserMessage();
}

void	MessageBuffer::ClearRadio()
{
	_Radio.ClearOldMessage();
}
