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

#ifndef	NDEBUG
#define		_CHECK_SAMPLES_AT_RUNTIME_
#define		_SCAN_SCRIPT_
#endif

#include 	"DOSDEFS.H"
#include 	<string.h>
#define 	F_GRAFIX
#include	"FILES.G"
#include	"FILEMAN.H"
#include	"WORLDINC.H"
#include	"MILES.H"
#include	"MYMATH.H"
#include	"WORLD.H"
#include	"WORLDINC.H"
#include	"SAVEGAME.H"
#include	"RCHATTER.H"
#include	"../MFC/RESOURCE.H"
#include	"RADIOXTR.G"
#include	"MESSENGN.H"
#include	"FLYINIT.H"
#include	"MISSMAN2.H"
#include	"CSTRING.H"
#include	"REPLAY.H"
#include	"GRID.H"
#include	"FASTMATH.H"
#include	"UNIQUEID.H"
#include	"PACKAGE.H"
#include	"NODEBOB.H"
#include	"AI.H"
#include	"SQDDIARY.H"

RadioChatter	_Radio;

#ifdef	CHATTERTRACE
static	int	dbgCurrentPhrase = 0;
#endif


const	SLong	SQUAD_COLOUR_MAX = 13;

static	ULong	IDSFudgeTable[]=
{
	IDS_NONE,
	IDS_L_CPS_QUIT,
	IDS_QUITGAME,
	IDS_MAP_EXIT,
	IDS_CONTINUE,
	IDS_GAMECONTINUES
};





#ifndef	NDEBUG
bool	naughtynaughty = false;
#endif

RadioChatter::RadioChatter()
{
	int	count,count2;
	RadioSampleRec	*RPtr;

	for (count2 = 0; count2 < VOICE_MAX; count2++)
	{
		for (count=0; count < MaxSamples;count++)
		{
			RPtr = &radiosamples[count][count2];

			RPtr->blockptr = NULL;
			RPtr->size = 0;
			RPtr->offsetptr = NULL;
			RPtr->headerptr = NULL;
			RPtr->noFiles = 0;
		}
	}

	RootMessPtr = NULL;

	theSectors.theblock = NULL;
	theSectors.PlaceNames = NULL;
	theSectors.noelements = 0;

 	MessageCount = 0;

	timesincelast = 0;
	timesincestart = 0;

	theScripts.theblock = NULL;
	theScripts.ScriptTable = NULL;
	theScripts.voiceBlock = NULL;
	theScripts.voicePtr = NULL;

	windHeightSet = 0;
	windSpeedSet = -1;

	totmess = 0;

	View_Point= NULL;

	voicechoiceFAC = 0;
	voicechoiceTOWER = 0;
	voicechoiceV2 = 0;

	hipriSet = false;
	lockout = false;

	phrase_groundcontroller = 0;
	in3D = false;

	ThrowOutMask[VOICE_PLAYER] = (1<<VOICE_PLAYER) + (1<<VOICE_XPLAYER) + (1<<VOICE_REST) + (1<<VOICE_XREST) + (1<<VOICE_SILENT);
	ThrowOutMask[VOICE_XPLAYER] = (1<<VOICE_PLAYER) + (1<<VOICE_XPLAYER) + (1<<VOICE_REST) + (1<<VOICE_XREST) + (1<<VOICE_SILENT);
	ThrowOutMask[VOICE_LWPLAYER] = (1<<VOICE_LWPLAYER) + (1<<VOICE_LWXPLAYER) + (1<<VOICE_LWREST) + (1<<VOICE_LWXREST) + (1<<VOICE_SILENT);
	ThrowOutMask[VOICE_LWXPLAYER] = (1<<VOICE_LWPLAYER) + (1<<VOICE_LWXPLAYER) + (1<<VOICE_LWREST) + (1<<VOICE_LWXREST) + (1<<VOICE_SILENT);
	ThrowOutMask[VOICE_REST] = (1<<VOICE_PLAYER) + (1<<VOICE_XPLAYER) + (1<<VOICE_REST) + (1<<VOICE_XREST) + (1<<VOICE_SILENT);
	ThrowOutMask[VOICE_XREST] = (1<<VOICE_PLAYER) + (1<<VOICE_XPLAYER) + (1<<VOICE_REST) + (1<<VOICE_XREST) + (1<<VOICE_SILENT);
	ThrowOutMask[VOICE_LWREST] = (1<<VOICE_LWPLAYER) + (1<<VOICE_LWXPLAYER) + (1<<VOICE_LWREST) + (1<<VOICE_LWXREST) + (1<<VOICE_SILENT);
	ThrowOutMask[VOICE_LWXREST] = (1<<VOICE_LWPLAYER) + (1<<VOICE_LWXPLAYER) + (1<<VOICE_LWREST) + (1<<VOICE_LWXREST) + (1<<VOICE_SILENT);
	ThrowOutMask[VOICE_GROUND] = (1<<VOICE_GROUND) + (1<<VOICE_SILENT);
	ThrowOutMask[VOICE_FEMALE] = (1<<VOICE_FEMALE) + (1<<VOICE_SILENT);
	ThrowOutMask[VOICE_TOWER] = (1<<VOICE_TOWER) + (1<<VOICE_SILENT);
	ThrowOutMask[VOICE_LWTOWER] = (1<<VOICE_LWTOWER) + (1<<VOICE_SILENT);
	ThrowOutMask[VOICE_VOICE2] = (1<<VOICE_VOICE2) + (1<<VOICE_LWVOICE2) + (1<<VOICE_SILENT);
	ThrowOutMask[VOICE_LWVOICE2] = (1<<VOICE_VOICE2) + (1<<VOICE_LWVOICE2) + (1<<VOICE_SILENT);
	ThrowOutMask[VOICE_SILENT] = 1<<VOICE_SILENT;

#ifndef	_NO_SAMPLES_
	samplesAllowed = true;
#else
	samplesAllowed = false;
#endif
}

void	RadioChatter::SetUpRandomVoices()
{
#ifndef	NDEBUG
	naughtynaughty = true;
#endif

	int	count2,count;
	RadioSampleRec	*RPtr;
	for (count2 = 0; count2 < VOICE_MAX; count2++)
	{
		for (count=0; count < MaxSamples; count++)
		{
			RPtr = &radiosamples[count][count2];
			if (RPtr->blockptr)
				delete RPtr->blockptr;

			RPtr->blockptr = NULL;
			RPtr->size = 0;
			RPtr->offsetptr = NULL;
			RPtr->headerptr = NULL;
			RPtr->noFiles = 0;
		}
	}

	ClearOldMessage();

	if (FILEMAN.getTotalMem() <= RADIO_MEMORY_MIN)
	{
		voicechoiceFAC = 0;				
		voicechoiceTOWER = 1;
		voicechoiceV2= 0;
	}
	else
	{
		voicechoiceFAC = Math_Lib.rnd(2);
		voicechoiceTOWER = Math_Lib.rnd(3);
		voicechoiceV2 = Math_Lib.rnd(2);
	}

	_Miles.SetUpRandomVoices(voicechoiceFAC,voicechoiceTOWER,voicechoiceV2);

	for (count = 0; count < MaxPilots; count++)
		randomvoice[count] = Math_Lib.rnd(1000) - 750;
}

RadioChatter::~RadioChatter()
{
	int	count,count2;
	RadioSampleRec	*RPtr;
	RadioMessageP	TmpMessPtr;

	for (count2 = 0; count2 < VOICE_MAX; count2++)
	{
		for (count=0; count < MaxSamples; count++)
		{
			RPtr = &radiosamples[count][count2];
			if (RPtr->blockptr)
				delete RPtr->blockptr;

			RPtr->blockptr = NULL;
			RPtr->size = 0;
			RPtr->offsetptr = NULL;
			RPtr->headerptr = NULL;
			RPtr->noFiles = 0;
		}
	}

	ClearOldMessage();

	delete theSectors.theblock;
	delete theScripts.theblock;
	delete theScripts.voiceBlock;
}

void	RadioChatter::DecomposeScript(RadioMessageP	MessPtr,int Scriptno)
{
	UWordP			ScriptPtr;
	PhraseTables	ThePhrase;
	ULong	nochoices = Scriptno & 0xFFFF0000;

	if (nochoices)
	{
		Scriptno &= 0xFFFF;

		ScriptPtr = GetScript(Scriptno,MessPtr,ThePhrase);
		if (ScriptPtr)
		{
			ThePhrase = (PhraseTables) *ScriptPtr;
			while (ThePhrase != PHRASE_NULL)
			{
				ComposeSample(MessPtr,ThePhrase);
				ScriptPtr++;

				lastPhrase = ThePhrase;
				ThePhrase = (PhraseTables) *ScriptPtr;
			}
		}
		else
		{
			if ((ThePhrase&0xFF00) == PHRASE_VOICE2)
			{
				if (MessPtr->caller->nationality == NAT_RAF)
	 				MessPtr->theVoice = VOICE_VOICE2;
				else
	 				MessPtr->theVoice = VOICE_LWVOICE2;
			}

			ComposeSample(MessPtr,ThePhrase);
		}
	}
	else
	{
		if ((Scriptno&0xFF00) == PHRASE_VOICE2)
		{
			if (MessPtr->caller->nationality == NAT_RAF)
 				MessPtr->theVoice = VOICE_VOICE2;
			else
 				MessPtr->theVoice = VOICE_LWVOICE2;
		}

		ComposeSample(MessPtr,Scriptno);
	}

	if (!MessPtr->BuildMessageAsSamples())
	{
		timesincelast = 0;
		timesincestart = 0;
	}
}

RadioMessageP	RadioChatter::CreateMessage(ItemPtr	caller,
											ItemPtr	target,
											ItemPtr	callee,
											UWord	randno,
											const TargetIndexes&	tstruc,
											VoiceType		vox,
											PhraseBuffer	*fbuffp,
											SWord			vol,
											VoiceState		voxstate)
{
	RadioMessageP	NewMessagePtr = NULL;
	if (RootMessPtr == NULL)
	{
		NewMessagePtr = new RadioMessage(RootMessPtr,caller,target,callee,vol,tstruc,fbuffp,vox,in3D);
		if (NewMessagePtr)
		{
			if (voxstate == VOXSTATE_EXCITED)
				NewMessagePtr->IsExcited = 1;

			NewMessagePtr->masterrandom = randno<<16;
			NewMessagePtr->masterrandom |= randno;

			if (	(	(vox >= VOICE_REST)
 					&&	(vox < VOICE_GROUND)	)
 				&& caller
				&&	(caller->Status.size == AIRSTRUCSIZE)	)
			{
				int	callnum;
				
				if (AirStrucPtr(caller)->ai.diaryptr)
					callnum=AirStrucPtr(caller)->ai.diaryptr->squadnum;
				else
					callnum=SQ_BR_START;

				if (callnum > SQ_LW_START)
					callnum -= SQ_LW_START;
				else
					callnum -= SQ_BR_START;

				if (callnum < MaxPilots)			
 					NewMessagePtr->theFrequency += randomvoice[callnum];
			}

			MessageCount++;
		}
	}

	lastPhrase = PHRASE_NULL;
	RelativeToPilot = FALSE;
	DigRange = FALSE;

	return(NewMessagePtr);
}

RadioOnz*	RadioChatter::PhraseFactors(int	thePhrase)
{
	thePhrase &= 0xFF00;
	thePhrase >>= 8;

	return &PhraseToFile[thePhrase];
}

void	RadioChatter::ComposeSample(RadioMessageP	MessPtr,int phrase)
{

	if (phrase != PHRASE_NULL)
	{
		int			ptype = phrase & 0xFF00;
		int			pelement = phrase & 0xFF;


		if (pelement)
			SpeakPhrase(MessPtr,phrase);
		else
		{
			RadioOnz*		phraseControl = PhraseFactors(phrase);
			PhraseTables	compositePhrase;
			int				pilotno;
			int				squadron;

			switch (ptype)
			{
			case PHRASE_AIRFIELDS:
			case PHRASE_RAF_AIRFIELDS:
			case PHRASE_LUF_FIGHTERLF2BAND:
			{
				Airfields(MessPtr,MessPtr->target);
			}
			break;
			case PHRASE_ALTWINDBEARINGNO:
			{
				ALTWINDBEARINGNO(MessPtr);
			}
			break;
			case PHRASE_BANDITSEX:
			{
				BANDITSEX(MessPtr);
			}
			break;
			case PHRASE_BAREBEARINGS:
			{
				BAREBEARINGS(MessPtr);
			}
			break;
			case PHRASE_BEARINGS:
			{
				BEARINGS(MessPtr);
			}
			break;
			case PHRASE_CALLEE_GFIGHTERS:
			{
				CALLEE_GFIGHTERS(MessPtr);
			}
			break;
			case PHRASE_CALLEE_GFLIGHTRAF:
			{
				CALLEE_GFLIGHTRAF(MessPtr);
			}
			break;
			case PHRASE_CALLEE_GL_RAF:
			{
				CALLEE_GL(MessPtr);
			}
			break;
			case PHRASE_CALLEE_GSECTIONRAF:
			{
				CALLEE_GSECTIONRAF(MessPtr);
			}
			break;
			case PHRASE_CALLEE_GSN_RAF:
			{
				CALLEE_GSN(MessPtr);
			}
			break;
			case PHRASE_CALLEE_GSQUADRAF:
			{
				CALLEE_GSQUADRAF(MessPtr);
			}
			break;
			case PHRASE_CALLEE_GWINGRAF:
			{
				CALLEE_GWINGRAF(MessPtr);
			}
			break;
			case PHRASE_CALLEE_SN:
			{
				CALLEE_SN(MessPtr);
			}
			break;
			case PHRASE_CALLEE_SQUADNUMBERLONG:
			{
				CALLEE_SQUADNUMBERLONG(MessPtr);
			}
			break;
			case PHRASE_CALLEE_SQUADNUMBERSHORT:
			{
				CALLEE_SQUADNUMBERSHORT(MessPtr);
			}
			break;
			case PHRASE_CALLER_GFLIGHTRAF:
			{
				CALLER_GFLIGHTRAF(MessPtr);
			}
			break;
			case PHRASE_CALLER_GL_RAF:
			{
				CALLER_GL(MessPtr);
			}
			break;
			case PHRASE_CALLER_GSECTIONRAF:
			{
				CALLER_GSECTIONRAF(MessPtr);
			}
			break;
			case PHRASE_CALLER_GSQUADRAF:
			{
				CALLER_GSQUADRAF(MessPtr);
			}
			break;
			case PHRASE_CALLER_GWINGRAF:
			{
				CALLER_GWINGRAF(MessPtr);
			}
			break;
			case PHRASE_CALLER_HDGOCLOCK:
			{
				CALLER_HDGOCLOCK(MessPtr);
			}
			break;
			case PHRASE_CALLER_SN:
			{
				CALLER_SN(MessPtr);
			}
			break;
			case PHRASE_COMMSCALLER_SN:
			{
				COMMSCALLER_SN(MessPtr);
			}
			break;
			case PHRASE_COMMSTARGET:
			{
				COMMSTARGET(MessPtr);
			}
			break;
			case PHRASE_LWFIGHTERSABOVE:
			{
				FIGHTERSABOVE(MessPtr);
			}
			break;
			case PHRASE_FUELLEVEL:
			{
				FUELLEVEL(MessPtr);
			}
			break;
			case PHRASE_CALLEE_GROUNDCONTROLLERLW:
			{
				GROUNDCONTROLLERLW(MessPtr);
			}
			break;
			case PHRASE_CALLER_GROUNDCONTROLLERRAF:
			case PHRASE_CALLEE_GROUNDCONTROLLERRAF:
			{
				GROUNDCONTROLLERRAF(MessPtr);
			}
			break;
			case PHRASE_GUSTTYPE:
			{
				GUSTTYPE(MessPtr);
			}
			break;
			case PHRASE_TRG_ANGELS:
			{
				TRG_ANGELS(MessPtr);
			}
			break;
			case PHRASE_TRG_VECTOR:
			{
				TRG_VECTOR(MessPtr);
			}
			break;
			case PHRASE_ONE_AIRCRAFT:
			{
				ONE_AIRCRAFT(MessPtr);
			}
			break;
			case PHRASE_ONE_AIRCRAFT_EXCLAIM:
			{
				ONE_AIRCRAFT_EXCLAIM(MessPtr);
			}
			break;
			case PHRASE_PATROL_PLACE:
			{
				PATROL_PLACE(MessPtr);
			}
			break;
			case PHRASE_PLACENODIST:
			{
				PLACENAMES(MessPtr,MessPtr->target,false);
			}
			break;
			case PHRASE_PLACENAMES:
			{
				PLACENAMES(MessPtr,MessPtr->target);
			}
			break;
			case PHRASE_RAID_ID:
			{
				RAID_ID(MessPtr);
			}
			break;
			case PHRASE_SQUADNUMBERLONG:
			{
				SQUADNUMBERLONG(MessPtr);
			}
			break;
			case PHRASE_SUBJECT_SN:
			{
				SUBJECT_SN(MessPtr,*MessPtr->target);
			}
			break;
			case PHRASE_SURFACEWINDBEARINGNO:
			{
				SURFACEWINDBEARINGNO(MessPtr);
			}
			break;
			case PHRASE_TRG_AC:
			{
				TRG_AC(MessPtr);
			}
			break;
			case PHRASE_TRG_BOMBER2ACS:
			{
				TRG_BOMBER2ACS(MessPtr);
			}
			break;
			case PHRASE_TRG_BOMBERACS:
			{
				TRG_BOMBERACS(MessPtr);
			}
			break;
			case PHRASE_TRG_DESC_ESTIMATE:
			{
				TRG_DESC_ESTIMATE(MessPtr);
			}
			break;
			case PHRASE_TRG_HDGCARDINAL:
			{
				TRG_HDGCARDINAL(MessPtr);
			}
			break;
			case PHRASE_HDGOCLOCK:
			case PHRASE_TRG_HDGOCLOCK:
			{
				HdgOClock(MessPtr);
			}
			break;
			case PHRASE_TRG_HEIGHT:
			{
				TRG_HEIGHT(MessPtr);
				THOUSANDUNITS(MessPtr);
			}
			break;
			case PHRASE_GEN_HEIGHTFT:
			case PHRASE_GEN_HEIGHTM:
			{
				Height(MessPtr,phraseControl);
			}
			break;
			case PHRASE_TRG_NEAR:
			{
				TRG_NEAR(MessPtr);
			}
			break;
			case PHRASE_TRG_NUM_ESTIMATE:
			{
				TRG_NUM_ESTIMATE(MessPtr);
			}
			break;
			case PHRASE_TRG_PLACE:
			{
				TRG_PLACE(MessPtr);
			}
			break;
			case PHRASE_TRG_RANGE:
			{
				TRG_RANGE(MessPtr);
			}
			break;
			case PHRASE_RANGESKM:
			case PHRASE_RANGESIMP:
			{
				Gen_LargeRanges(MessPtr,phraseControl);
			}
			break;
			case PHRASE_SMLRANGESKM:
			case PHRASE_SMLRANGESIMP:
			{
				Gen_SmallRanges(MessPtr,phraseControl);
			}
			break;
			case PHRASE_TRG_RELHEIGHT:
			{
				TRG_RELHEIGHT(MessPtr);
			}
			break;
			case PHRASE_USER_DEFINED:
			{
				USER_DEFINED(MessPtr);
			}
			break;
			case PHRASE_WATCHFORESCORT:
			{
				WATCHFORESCORT(MessPtr);
			}
			break;
			case PHRASE_WINDSPEED:
			{
				WINDSPEED(MessPtr);
			}
			break;
			case PHRASE_CALLEE_GLW:
			{
				ComposeSample(MessPtr,ptype+SquadronName(*MessPtr->callee));
			}
			break;
			case PHRASE_CALLEE_GUNIT:
			{
				Subject_GUnit(MessPtr,MessPtr->callee);
			}
			break;
			case PHRASE_CALLER_AIRFIELD:
			{
				Airfields(MessPtr,MessPtr->caller);
			}
			break;
			case PHRASE_CALLER_GUNIT:
			{
				Subject_GUnit(MessPtr,MessPtr->caller);
			}
			break;
			case PHRASE_GESCHWADERNUMBERLONG:
			{
				SLong	squadnum = MessPtr->TargetStuff.targetname;
				if (squadnum)
				{
					SLong	tmpsnum;

					squadnum -= SQ_LW_START;

					ComposeSample(MessPtr,PHRASE_GESCHWADERTYPE+squadnum);
					ComposeSample(MessPtr,PHRASE_GESCHWADERNUMBERSHORT+squadnum);
					ComposeSample(MessPtr,PHRASE_OPENBRACKET);

					squadnum--;
					tmpsnum = squadnum / 3;
					tmpsnum *= 3;

					squadnum -= tmpsnum;
					squadnum++;

					ComposeSample(MessPtr,PHRASE_ROMANNUMBERS+squadnum);
					ComposeSample(MessPtr,PHRASE_CLOSEBRACKET);
				}
			}
			break;
			case PHRASE_NUMBEROFLOSSES:
			case PHRASE_NUMBEROFKILLS:
			{
				SLong	number = MessPtr->TargetStuff.targetheight;

				ComposeDigitNumber(MessPtr,number);
			}
			break;
			case PHRASE_ONLYRAID_ID:
			{
				ComposeSample(MessPtr,PHRASE_W_RAID);
				SayRaidID(MessPtr,MessPtr->target,MessPtr->caller);
			}
			break;
			case PHRASE_PLURAL_AIRCRAFT_EXCLAIM:
			{
				ComposeSample(MessPtr,AircraftType(MessPtr,*MessPtr->target));
			}
			break;
			case PHRASE_RELPOSITION:
			{
				if (MessPtr->InitROL())
				{
					UWord	relbearing = MessPtr->bearing;

					relbearing -= UWord(MessPtr->callee->hdg);
					relbearing += phraseControl->subFactor;
 					relbearing /= phraseControl->divFactor;
 					if (!relbearing)
 						relbearing++;
 
 					ComposeSample(MessPtr,ptype+relbearing);
				}
			}
			break;
			case PHRASE_SECTOROPSBAND:
			{
				PLACENAMES(MessPtr,MessPtr->target);
			}
			break;
			}
		}
	}
}

void	RADIOMESSAGE::AddSample(UByteP	data,int	theOffset, int theSize)
{
	if (theSize)
	{
		phraselist[nophrases].size = theSize/4;
		phraselist[nophrases++].address = data + theOffset;
		samplesize += theSize;
	}
}

void	RADIOMESSAGE::AddPhrase(int phrase)
{
	SLong	visphrase = phrase;

	if (messbuffptr)
	{
#ifdef	CHATTERTRACE
		messbuffptr->master_phrase[messbuffptr->phrase_count] = dbgCurrentPhrase;
#endif
		if (messbuffptr->phrase_count < MaxPhrases)
			messbuffptr->phrase_buffer[messbuffptr->phrase_count++] = visphrase;
	}
	else
		nophrases++;
}	

Bool	RADIOMESSAGE::BuildMessageAsSamples()
{
	if (samplesize)
	{
		ULong	longsamplesize = (samplesize+16)>>2;
		ULong	newsamplesize = longsamplesize << 2;
		sampleptr = new UByte[newsamplesize];
		if (sampleptr)
		{
			ULong	*destptr = (ULong*)sampleptr;
			ULong	*srcptr;
			int		count;
			int		sampcnt;
			int		noCrossFade = TRUE;
			ULong	*destptr2 = destptr;
			SByte	sample1,sample2;
			SLong	mixed;
			int		count2;
			SLong	depth = 448;
			SByteP	tmpdestptr;
			SByteP	tmpsrcptr;
			ULong	total;

			ULongP	tmpptr = destptr;
			for (count=0; count < longsamplesize; count++)
			{
				*tmpptr = 0x80808080;
				tmpptr++;
			}

			for (count = 0; count < nophrases; count++)
			{
				srcptr = (ULong*) phraselist[count].address;
				if (noCrossFade)
				{
					for (sampcnt = 0; sampcnt < phraselist[count].size; sampcnt++)
					{
						*destptr = *srcptr;
						destptr++;
						srcptr++;
					}
				}
				else
				{
					for (sampcnt = 0; sampcnt < phraselist[count].size; sampcnt++)
					{
						if (destptr < destptr2)
						{
							tmpdestptr = (SByteP) destptr;
							tmpsrcptr = (SByteP) srcptr;
							for (count2 = 0; count2 < 4; count2++)
							{
								sample1 = *tmpdestptr;
								sample1 -= 128;
								sample2 = *tmpsrcptr;
								sample2 -= 128;

								mixed = (sample1 * depth)/448;
								mixed += (sample2 * (448-depth))/448;

								if (mixed < -128)	mixed = -128;
								else
									if (mixed > 127)	mixed = 127;

								*tmpdestptr = SByte(mixed + 128);

								tmpdestptr++;
								tmpsrcptr++;

								depth--;
							}

							destptr++;
							srcptr++;
						}
						else
						{
							*destptr = *srcptr;
							destptr++;
							srcptr++;
						}
					}
				}

				noCrossFade = phraselist[count].noCrossFade;
				if (!noCrossFade)
				{
					destptr2 = destptr;
					depth = 448;
					destptr -= 112;
				}
			}

			*destptr = 0x80808080;
		}
#ifndef	NDEBUG
	DbgMemTest2(sampleptr);
#endif

		return TRUE;
	}

	isAudio = FALSE;
	fakeplaytime = 250;

	return FALSE;
}

Bool	RADIOMESSAGE::InitROL()
{
	Bool	retval = FALSE;
	if (target)
	{
		retval = TRUE;
		if (distance == -1)
		{
			SLong	dx, dy, dz;

			if (callee)
			{
				dx = target->World.X - callee->World.X;
				dy = target->World.Y - callee->World.Y;
				dz = target->World.Z - callee->World.Z;

				Math_Lib.Intercept(dx,dy,dz,distance,bearing,pitch);
			}
			else
			{
				retval = FALSE;
				distance = 0;
			}

			if (target->Status.size >= MOBILESIZE)
			{
				speed = target->vel_ * 10;
				heading = target->hdg;
			}
			else
			{
				speed = 0;
				heading = 0;
			}
		}
	}
	else
	{
		if (distance > -1)
			retval = TRUE;
	}

	return(retval);
}

RadioSampleRec*	RadioChatter::LoadSample(	RadioMessageP	MessPtr,
											int				thephrase,
											int 			&StartOff,
											int 			&SampleSize)
{
#ifndef	NDEBUG
	if (naughtynaughty)
		INT3;
#endif

	RadioSampleRec*	SamplePtr = NULL;

	if (samplesAllowed)
	{
		int				pfile = thephrase>>8;
		int				pelement = thephrase & 0xFF;
		SLong			fileindex = PhraseToFile[pfile].mainFileName & FILENUMMASK;
		SLong			voiceoffset = MessPtr->theVoice + MessPtr->IsExcited + MessPtr->randomvoice;
		SLong			thedir = rootChatDir + (voiceoffset<<8);
		FileNum			thefile = FileNum(thedir + fileindex);

		StartOff = SampleSize = 0;

		SamplePtr = &radiosamples[fileindex-1][voiceoffset];
		if (!SamplePtr->blockptr)
		{
#ifdef	_CHECK_SAMPLES_AT_RUNTIME_
			if (!File_Man.existnumberedfile(thefile))
				return NULL;
#endif

			fileblock	*theblock;
			SWAV		*header1;
			void		*tmpaddress;
			ULong		*longaddress;
			SLong		size;
			char		*tmpptr;
			int			count;
			char		id[5];
			int			noSamples;
			ULong		*offlist;
			ULong		ssize = sizeof(SWAV) / 4;

			theblock = new fileblock (thefile);
			if (theblock)
			{
				tmpaddress = getdata(theblock);
				size = getsize(theblock);

				longaddress = (ULong*)tmpaddress;

				noSamples = *longaddress;
				if (pelement <= noSamples)
				{
					longaddress++;

					offlist = longaddress;

					SamplePtr->blockptr = theblock;
					SamplePtr->size = size;
					SamplePtr->noFiles = noSamples;
					SamplePtr->offsetptr = (SOffsetList*) offlist;

					longaddress += (noSamples*2);

					tmpptr = (char*) longaddress;

					for (count = 0; count < 4; count ++)
						id[count] = *tmpptr++;

					id[4] = 0;

					if (stricmp(id,"SWAV") == 0)
					{
						header1 = (SWAV*) longaddress;

						longaddress += ssize;

						SamplePtr->headerptr = header1;
						SamplePtr->dataptr = (UByteP) longaddress; 
					}
					else
					{
						SamplePtr->blockptr = NULL;

						delete theblock;

						_Error.EmitSysErr("Unknown sample format");
					}
				}
				else
				{
					SamplePtr->blockptr = NULL;
					SamplePtr = NULL;
					delete theblock;


					_Error.EmitSysErr("Chatter file size wrong... %d, %d elements!",fileindex,noSamples);
				}
			}
			else
				SamplePtr = NULL;
		}

		if (pelement)
		{
			pelement--;
			if (pelement < SamplePtr->noFiles)
			{
				StartOff = SamplePtr->offsetptr[pelement].offset;
				SampleSize = SamplePtr->offsetptr[pelement].size;
			}
			else
			{
				_Error.EmitSysErr("Chatter file size wrong... phrase %x, %d elements!",thephrase,SamplePtr->noFiles);
			}

		}
	}

	return(SamplePtr);
}

void	RadioChatter::ProcessMessages(SLong frametime)
{
	if (	!lockout
		&&	Manual_Pilot.ControlledAC2
		&&	!Manual_Pilot.ControlledAC2->weap.Ejected)
	{
		if (!_Replay.Playback && frametime)
		{
			RadioMessageP	MessPtr = RootMessPtr;
			MESSAGE_STRUC*	newmess;

			if (MessPtr)
			{
				if (MessPtr->isAudio)
				{
					if (MessPtr->PlayQueue)
					{
						if (_Miles.SampleFinished(MessPtr->PlayQueue,hipriSet))
						{
							MessPtr->PlayQueue = NULL;

							RootMessPtr = NULL;

							delete[]MessPtr->sampleptr;
							delete MessPtr;
						}
						else
							timesincestart += frametime;
					}
					else
					{

						timesincelast = 0;
						timesincestart = 0;

						MessPtr->PlayQueue = _Miles.PlaySampleRadio(MessPtr->sampleptr,MessPtr->samplesize,MessPtr->VolScale,MessPtr->theFrequency,8);
					}
				}
				else
				{
					MessPtr->fakeplaytime -= frametime;
					if (MessPtr->fakeplaytime <= 0)
					{
						MessPtr->fakeplaytime = 0;

						RootMessPtr = NULL;
						if (MessPtr->sampleptr)
							delete[]MessPtr->sampleptr;
						delete MessPtr;
					}
					else
						timesincestart += frametime;
				}
			}
			else
			{
				hipriSet = false;
				newmess = _MsgBuffer.SayNextMessage(frametime);
				if (newmess)
				{
					if (!View_Point->Accel())
						PlayMessage(*newmess);

					_MsgBuffer.nothingatall = false;
					timesincelast = 0;
				}
				else
				{
					timesincelast += frametime;
					if (timesincelast > 450)
					{
						_MsgBuffer.nothingatall = true;
					}
				}
			}
		}
	}
}

UWord		RadioChatter::GetPlaceNum(Coords3D* WPtr,int noelements)
{
			UWord	location;
			SLong	xof, zof, val;
			UWord	bigx, bigz, x, z;

			val=WPtr->X>>21;

			x = (val&0x7);
			bigx = (val>>3);

			val=WPtr->Z>>21;

			z = (val&0x7);
			bigz = (val>>3);

			if (bigx > 6)
				bigx = 6;

			bigx -= 1;
			bigz -= 1;

			xof = (bigx * 8) + x;
			zof = (bigz * 8) + z;

			location = (zof * 40) + xof;
			if (location < noelements)
				return location;
			else
				return 0;
}

SectorNameP	RadioChatter::LoadSectorNames(SLong	thefile)
{
	if (theSectors.theblock == NULL)
	{
		fileblock	*theblock = new fileblock ((FileNum)thefile);
		if (theblock)
		{
			theSectors.theblock = theblock;
			theSectors.PlaceNames = (SectorNameP) getdata(theblock);
			theSectors.noelements = getsize(theblock) / sizeof(SectorName);
		}
	}

	return(theSectors.PlaceNames);
}

UWordP	RadioChatter::GetScript(SLong	scriptno,RadioMessageP MessPtr,PhraseTables& singlephrase)
{
	UWordP	ptr = NULL;

	singlephrase = PHRASE_NULL;
#ifndef	_NO_CHATTER_
	if (scriptno)
	{
		if (theScripts.theblock == NULL)
		{
			fileblock	*theblock = new fileblock (FIL_RCHAT_SCRIPT_TABLE);
			if (theblock)
			{
				theScripts.theblock = theblock;
				theScripts.ScriptTable = (ULongP) getdata(theblock);
			}
		}
	 	assert(theScripts.ScriptTable);

		ULong	scriptptr = theScripts.ScriptTable[scriptno-1];
		ULong	isscript = scriptptr & 0x80000000;

		if (isscript)
		{
			scriptptr -= 0x80000000;
			ptr = (UWordP) ((UByteP)theScripts.ScriptTable + scriptptr);

			MessPtr->MainStrip(ptr);
		}
		else
			singlephrase = (PhraseTables) scriptptr;
	}
#endif

	return(ptr);
}

void	RadioChatter::ExpandMessage(PhraseBuffer&	fbuff,
									int		Scriptno,
									UWord&	randno,
									const	TargetIndexes&	tstruc,
									ItemPtr	Caller,
									ItemPtr	Trg,
									ItemPtr	Callee	)
{
	lockout = true;
	RadioMessageP	OldRootMessPtr = RootMessPtr;
	RootMessPtr = NULL;
	RadioMessageP	MessPtr = CreateMessage((mobileitem*)Caller,
											(mobileitem*)Trg,
											(mobileitem*)Callee,
											randno,
											tstruc,
											VOICE_SILENT,
											&fbuff	);

	if (MessPtr)
		Message_DecomposeScript(MessPtr,Scriptno);

	RootMessPtr = OldRootMessPtr;
	lockout = false;
}

void	RadioChatter::ExpandCallsign(PhraseBuffer&	phbuf, ItemPtr	Caller,const VoiceType& voice)
{
	TargetIndexes	tstruc;
	int				thephrase = 0;
	UWord			tmprand = 0;
	if (Caller)
	{
		if (Caller->Status.size == AIRSTRUCSIZE)
		{
			if (_DPlay.Implemented && Caller->uniqueID.commsmove)
				thephrase = PHRASE_COMMSTARGET;
			else
				thephrase = PHRASE_CALLEE_GSN_RAF;
		}
	}
	else
	{
		switch (voice)
		{
		case VOICE_TOWER:
			thephrase=PHRASE_S_VOXTOWER;
		break;
		case VOICE_GROUND:
			thephrase=PHRASE_S_VOXGROUND;
		break;
		case VOICE_FEMALE:
			thephrase=PHRASE_S_VOXOPS;
		break;
		}
	}

	ExpandMessage(phbuf,thephrase,tmprand,tstruc,NULL,Caller,Caller);
}

void	RadioChatter::ExpandPlacename(PhraseBuffer&	phbuf, ItemPtr	Caller)
{
	if (Caller)
	{
		TargetIndexes	tstruc;
		UWord			tmprand = 0;

		ExpandMessage(phbuf,PHRASE_PLACENAMES,tmprand,tstruc,NULL,Caller,NULL);
	}
}

void	RadioChatter::ExpandPlacename(PhraseBuffer&	phbuf, UWord place)
{
	TargetIndexes	tstruc;
	tstruc.targetname=place;
	UWord	tmprand=0;
	ExpandMessage(phbuf,PHRASE_PLACENAMES,tmprand,tstruc,NULL,NULL,NULL);
}

void	RadioChatter::Message_DecomposeScript(RadioMessageP	MessPtr,int Scriptno)
{
	UWordP			ScriptPtr;
	PhraseTables	ThePhrase;
	ULong	nochoices = Scriptno & 0xFFFF0000;

	if (nochoices)
	{

		Scriptno &= 0xFFFF;
		ScriptPtr = GetScript(Scriptno,MessPtr,ThePhrase);
		if (ScriptPtr)
		{
			ThePhrase = (PhraseTables) *ScriptPtr;
			while (ThePhrase != PHRASE_NULL)
			{
#ifdef	CHATTERTRACE
				dbgCurrentPhrase = ThePhrase;
#endif
				ComposeSample(MessPtr,ThePhrase);
				ScriptPtr++;

				lastPhrase = ThePhrase;
				ThePhrase = (PhraseTables) *ScriptPtr;
			}
		}
		else
		{
#ifdef	CHATTERTRACE
			dbgCurrentPhrase = ThePhrase;
#endif
			ComposeSample(MessPtr,ThePhrase);
		}
	}
	else
	{
#ifdef	CHATTERTRACE
		dbgCurrentPhrase = Scriptno;
#endif
		ComposeSample(MessPtr,Scriptno);
	}

	delete MessPtr;
}

void	RadioChatter::PlayMessage(const	MESSAGE_STRUC&	radiomessage, SLong vol, bool isChatter)
{
#ifdef CHATTERTRACE
	if (damageMessage)
	{
		UWord cw=GETFPCW();
		::AfxTrace("Saying: %08x\n",radiomessage.messagecnt);
		SETFPCW(cw);
	}
#endif
	RadioMessageP	MessPtr = CreateMessage((mobileitem*)radiomessage.caller,
											(mobileitem*)radiomessage.target,
											(mobileitem*)radiomessage.callee,
											radiomessage.randomno,
											radiomessage.targetinfo,
											radiomessage.voiceindex,
											NULL,
											vol,
											radiomessage.voxstate);

	if (MessPtr)
	{
 		if (radiomessage.isComms)	MessPtr->isAudio = FALSE;

		DecomposeScript(MessPtr,radiomessage.GetScript());
	}

	if (!isChatter)
		_MsgBuffer.ExpandDirect(radiomessage);
}

void	RadioChatter::ExpandMessage(PhraseBuffer&	fbuff, const MESSAGE_STRUC&	radiomessage )
{
	lockout = true;
	RadioMessageP	OldRootMessPtr = RootMessPtr;
	RootMessPtr = NULL;
	RadioMessageP	MessPtr = CreateMessage((mobileitem*)radiomessage.caller,
											(mobileitem*)radiomessage.target,
											(mobileitem*)radiomessage.callee,
											radiomessage.randomno,
											radiomessage.targetinfo,
											radiomessage.voiceindex,
											&fbuff,
											128,
											radiomessage.voxstate);

	if (MessPtr)
	{
		if (radiomessage.isComms)	MessPtr->isAudio = FALSE;

		Message_DecomposeScript(MessPtr,radiomessage.GetScript());
	}

	RootMessPtr = OldRootMessPtr;
	lockout = false;
}

Bool	RadioChatter::TimeOut()
{
	if (timesincelast < TIME_TIMEOUT)
		return (FALSE);

	return(TRUE);
}

RADIOMESSAGE::RADIOMESSAGE(	RADIOMESSAGE*& 	MessPtr,
							ItemPtr 		from,
							ItemPtr			about,
							ItemPtr			to,
							SWord			vol,
							const TargetIndexes&	tstruc,
							PhraseBuffer*	fbuffp,
							VoiceType		vox,
							const bool&		in3D	)
{
	caller = (mobileitem*) from;
	target = (mobileitem*) about;
	callee = (mobileitem*) to;
	target2 = NULL;

	theFrequency = 11025;
	if (vox != VOICE_SILENT)
	{
		if (	(	(vox >= VOICE_PLAYER)
				&&	(vox < VOICE_REST)	)
			&&	Save_Data.gamedifficulty[GD_NOPLAYERVOICE]	)
			VolScale = 0;
		else
		{
			if (from)
			{
				if (	(from->Status.size == AIRSTRUCSIZE)
					&&	(in3D == true)
					&&	(!AirStrucPtr(from)->PlayerInGroup())	)
					VolScale = 96;
				else
					VolScale = vol;
			}
			else
				VolScale = 80;
		}

		if (	(vox == VOICE_TOWER)
			&&	Manual_Pilot.ControlledAC2
			&&	(Manual_Pilot.ControlledAC2->nationality != NAT_RAF)	)
			vox = VOICE_LWTOWER;


		if ((fbuffp==NULL) && (Save_Data.vol.rchat > 0))
			isAudio = TRUE;				   					   
		else		
			isAudio = FALSE;
	}
	else
	{
		VolScale = 0;
		isAudio = FALSE;
	}

	TargetStuff = tstruc;					
	messbuffptr = fbuffp;
	theVoice = vox;


	next = NULL;
	sampleptr = NULL;
	samplelength = 0;

	bearing = 0;
	distance = -1;
	nophrases = 0;
	samplesize = 0;
	isPlaying = FALSE;
	PlayQueue = NULL;
					
	MessPtr = this;

	IsExcited = 0;
	TextNum = FALSE;
	fakeplaytime = 0;

	randomvoice = 0;
	usedigits = false;
}

void	MESSAGE_STRUC::SetVoiceType()
{
	voiceindex = VOICE_PLAYER;
	if (caller)
	{
		if (caller->AcIsPlayer())
		{
			if (caller->nationality == NAT_RAF)
				voiceindex = VOICE_PLAYER;
			else
				voiceindex = VOICE_LWPLAYER;
		}
 		else
 		{
			if (caller->nationality == NAT_RAF)
				voiceindex = VOICE_REST;
			else
				voiceindex = VOICE_LWREST;
 		}
	}
}

#ifdef TriggerMsg
#undef	TriggerMsg
#endif
const MESSAGE_STRUC&	RadioChatter::TriggerMsg(const MESSAGE_STRUC&	msg)
{
#ifndef NO_CHATTER_
	
	if (!_Replay.Playback)
	{
 		ProcessVoice(msg);
	
		if (msg.GetScript())
		{
			if (!_MsgBuffer.AddToBuffer(msg))
			{
				if (!View_Point->Accel())
				{
					if (TimeOut())
					{
						if (msg.caller && Persons2::PlayerSeenAC)
						{
							float	dx = msg.caller->World.X - Persons2::PlayerSeenAC->World.X;
							float	dy = msg.caller->World.Y - Persons2::PlayerSeenAC->World.Y;
							float	dz = msg.caller->World.Z - Persons2::PlayerSeenAC->World.Z;
							float	volScale = fastMath.FastSqrt(dx*dx+dy*dy+dz*dz);

							volScale *= 105.;
							volScale /= 500*1000;

							volScale = 105. - volScale;
							if (volScale > 10.)
							{
								SLong	theVol;

								fastMath.FloatToInt(&theVol,volScale);

								PlayMessage(msg,theVol,true);
							}
						}
					}
				}
			}
			else
			{
				if (msg.priority == PRI_MAX)
				{
					hipriSet = true;
					if (	RootMessPtr
						&&	(RootMessPtr->fakeplaytime > 200))
						RootMessPtr->fakeplaytime = 200;
				}
			}
		}
	}

#endif

	return(msg);
}

void	RadioChatter::ComposeDigitNumber(RadioMessageP	MessPtr, SLong number, SWord nodigits)
{
	if (number >= 0)
	{
		SLong	tmpnumber;
		SLong	digits[32];
		SWord	digitcnt = 0;

		do
		{
			tmpnumber = number;
			number /= 10;

			digits[digitcnt++] = (tmpnumber-(number*10))+1;
		}
		while (number);

		while (digitcnt < nodigits)		digits[digitcnt++] = 1;
	
		MessPtr->TextNum = TRUE;

		digitcnt--;
		if (digitcnt > -1)
			ComposeSample(MessPtr,PHRASE_NUMBER+digits[digitcnt--]);
		else
			ComposeSample(MessPtr,PHRASE_NUM_0);

		while (digitcnt > -1)
		{
			if (MessPtr->isAudio)
 				ComposeSample(MessPtr,PHRASE_STOP);

			ComposeSample(MessPtr,PHRASE_NUMBER+digits[digitcnt]);
			digitcnt--;
		}

		MessPtr->TextNum = FALSE;
	}
}

void	MESSAGE_STRUC::ProcessUserMessage()
{
	if (messagetype & MSG_LP)
	{
		priority = PRI_LOW;
		if (messagetype & MSG_REPEAT)
			visibility = NOTVIS_2;
		else
			visibility = NOTVIS_1;
   	}
	else
	{
		priority = PRI_MED;
		if (messagetype & MSG_REPEAT)
			visibility = VIS_2;
		else
			visibility = VIS_3;
	}

	if (messagetype & MSG_DELAY)
		timeout = 50 + Math_Lib.rnd(50);
	else
		timeout = 0;

	if (messagetype & MSG_COMMS)
		isComms = TRUE;
	else
		isComms = FALSE;

	if (messagetype & MSG_HIPRIORITY_X)
		priority = PRI_MAX;
	else
	{
		if (messagetype & MSG_MEDHIPRIORITY_X)
			priority = PRI_MEDMAX;
	}

	if (	(messagetype & MSG_BLOCKCHATTER)
		||	(caller	&& (caller->ai.radiosilent == TRUE)	)	)
		blockchatter = TRUE;
	else
		blockchatter = FALSE;
}

ULong	RadioChatter::PhraseToResource(SLong	thePhrase)
{
	return (PhraseToFile[thePhrase>>8].idsresourcename+(thePhrase&0xFF));
}

ULong	RadioChatter::PanelPhraseToResource(SLong	thePhrase)
{
	if ((thePhrase&0xFF00)==PHRASE_IDSFUDGE)
		return IDSFudgeTable[thePhrase&0xFF];

	return PhraseToResource(thePhrase);
}

static int poodistance = 25000;
static UWord poobearing = 0;
static int	poogust = PHRASE_GUSTLIGHT;
static int	pootargtype = 1;
static int	pootargname = 1;
static int	pootargmove = 1;
static int	pootargweap = 1;
static UWord poobearing2 = 0;
static int  poospeed = 1500;
static int  pooheight = 1;
static int  pooaf = 1;

Bool	RADIOMESSAGE::FiddleROL()
{
	distance = poodistance;
	bearing = poobearing;
	pitch = Math_Lib.rnd(32768) - 16384;
	speed = poospeed;

	return(TRUE);
}

void	RadioChatter::ComposeFakeDigitNumber(RadioMessageP	MessPtr, SLong number, SWord nodigits)
{
}

static int poolocation;

void	RadioChatter::PlayAll()
{
}

SectorNameP	RadioChatter::GetFakePlaceName()
{
	return NULL;
}

void	MESSAGE_STRUC::ChooseScript(int	sno) const
{
	ULong	realScriptBits = sno & 0xFFFF0000;
	if (realScriptBits)
	{
		ULong	randChoices = realScriptBits>>16;
		ULong	normrand = randChoices & 0x00FF;
		ULong	scriptMask = 65536;
		sno &= 0xFFFF;
		if (sno)
		{
			if (randChoices & 0xFF00)
			{					
				ULong	excitedrand = randChoices>>8;
				ULong	excitedoffset = normrand;

				if (normrand)
				{
					if (target && callee)
					{
						float	dx,dy,dz,distance;
		
						dx = target->World.X - callee->World.X;
						dy = target->World.Y - callee->World.Y;
						dz = target->World.Z - callee->World.Z;

						distance = fastMath.FastSqrt(dx*dx+dy*dy+dz*dz);
						if (distance <= 250000.)
							voxstate = VOXSTATE_EXCITED;
						else
						{
							excitedrand = 0;
							voxstate = VOXSTATE_NORMAL;
						}
					}
					else
					{
						excitedrand = 0;
						voxstate = VOXSTATE_NORMAL;
					}
				}
				else
					voxstate = VOXSTATE_EXCITED;

				if (excitedrand)
				{
					normrand = 0;

					if (excitedoffset)
					{
						sno += excitedoffset;
						scriptMask++;
					}

					if (excitedrand > 1)
						sno += Math_Lib.rnd(excitedrand);
				}
			}
			else
				voxstate = VOXSTATE_NORMAL;
			if (normrand > 1)
			{
				sno += Math_Lib.rnd(normrand);
				scriptMask++;
			}

			sno += scriptMask;
		}
	}
	else
		voxstate = VOXSTATE_NORMAL;

	scriptno = sno;

	if (scriptno)
		_Radio.ScanScript(*this);
}

void	RADIOMESSAGE::StripIsPlayer(UWordP &ScriptPtr)
{
	thePhrase = (PhraseTables) *ScriptPtr;
	while (thePhrase != PHRASE_NULL)
	{
 		if (	((thePhrase >= PHRASE_CALLER_GL_RAF) && (thePhrase < PHRASE_CALLEE_SQUADNUMBERSHORT))
			||	((thePhrase & 0xFF00) == PHRASE_CALLEE_GL_RAF)
			||	(thePhrase == PHRASE_CALLING)	
			||	(thePhrase == PHRASE_THISIS)	)
 		{
 			ScriptPtr++;
 		}
 		else
		{
			if (((ULong)thePhrase & 0xFF00) == PHRASE_PUNCTUATION)
				ScriptPtr++;
			else
				break;
		}

		thePhrase = (PhraseTables) *ScriptPtr;
	}
}

void	RADIOMESSAGE::StripCaller(UWordP &ScriptPtr)
{
	thePhrase = (PhraseTables) *ScriptPtr;
	while (thePhrase != PHRASE_NULL)
	{
 		if (	((thePhrase >= PHRASE_CALLER_GL_RAF) && (thePhrase < PHRASE_CALLEE_SN))
			||	(thePhrase == PHRASE_CALLING)
			||	(thePhrase == PHRASE_THISIS)	)
 		{
 			ScriptPtr++;
 		}
 		else
		{
			if (((ULong)thePhrase & 0xFF00) == PHRASE_PUNCTUATION)
				ScriptPtr++;
			else
				break;
		}

		thePhrase = (PhraseTables) *ScriptPtr;
	}
}

void	RadioChatter::Enter3D(bool	inthe3D)
{
	ClearOldMessage();

	windHeightSet = 0;
	windSpeedSet = -1;

	in3D = inthe3D;

#ifndef	NDEBUG
	if (in3D)
		naughtynaughty = false;
#endif
}

void	RadioChatter::ClearOldMessage()
{
	RadioMessageP	MessPtr = RootMessPtr;
	RadioMessageP	TmpMessPtr;

	while (MessPtr)
	{
		TmpMessPtr = MessPtr->next;

		if (MessPtr->sampleptr)
			delete[]MessPtr->sampleptr;

		MessPtr->caller = NULL;
		MessPtr->callee = NULL;
		MessPtr->target = NULL;
		MessPtr->distance = -1;
		MessPtr->samplesize = 0;
		MessPtr->PlayQueue = NULL;
		MessPtr->isAudio = FALSE;

		delete MessPtr;

		MessPtr = TmpMessPtr;
	}


	RootMessPtr = NULL;

 	MessageCount = 0;

	timesincelast = 0;
	timesincestart = 0;
}

int		RADIOMESSAGE::Random(int	numbits)
{
	int	retval = masterrandom & ((1<<numbits)-1);

	masterrandom >>= numbits;

	return retval;
}

void	RADIOMESSAGE::MainStrip(UWordP&	ptr)
{
	if (	(caller == callee) 
		&&	(theVoice < VOICE_REST)	)
		StripIsPlayer(ptr);						 
	else										 
	{											 
		if (!isAudio)					 
		{
			if (theVoice < VOICE_REST)
				StripIsPlayer(ptr);
			else
				StripCaller(ptr);
		}
	}	
}

void	RADIOMESSAGE::DodgyRandomFix()
{
}

void	RadioChatter::ClearMessages(MsgType	messagetype)
{
	_MsgBuffer.ClearMessagesMsg(messagetype);
}

int		RadioChatter::MsgInQ()
{
	return _MsgBuffer.noBufferedMessages;
}

void	RadioChatter::ClearMessages(MsgPriority	priority)
{
	_MsgBuffer.ClearMessagesPri(priority);
}

void	RadioChatter::ClearMessages(MsgType	messagetype, ItemPtr	theTarget)
{
	_MsgBuffer.ClearMessagesMsg(messagetype,theTarget);
}

SLong	RadioChatter::AircraftType(RadioMessageP	MessPtr, ItemBasePtr	aci)
{
	SLong	actype = 1;
	
	if (MessPtr->TargetStuff.targettype)
		actype = MessPtr->TargetStuff.targettype;
	else
	{
		if (aci)
			actype = AirStrucPtr(*aci)->classtype->phrasename;
		else
			INT3;
	}

	actype -= PHRASE_ONE_AIRCRAFT;

	return actype;
}

SLong	RadioChatter::SquadronName(AirStrucPtr	ac)
{
	SLong	squadnum =ac->ai.squadnum();

	if (squadnum < SQ_BR_START)
		squadnum = Node_Data[SquadNum(squadnum)].squadron;

	if (squadnum > SQ_LW_START)
		squadnum -= SQ_LW_START;
	else
	{
		squadnum -= SQ_BR_START;
		if (squadnum>50)
			squadnum-=10;
	}
	return squadnum;
}

SLong	RadioChatter::SquadronNumber(RadioMessageP	MessPtr, ItemBasePtr	aci)
{
	SLong	squadnum;
	if (MessPtr->TargetStuff.targetname)
		squadnum = MessPtr->TargetStuff.targetname;
	else
	{
		squadnum = AirStrucPtr(*aci)->ai.squadnum();
		if (squadnum < SQ_BR_START)
			squadnum = Node_Data[SquadNum(squadnum)].squadron;
	}

	if (squadnum > SQ_LW_START)
	{
		squadnum -= SQ_LW_START;
		squadnum += PHRASE_GESCHWADERNUMBERSHORT;
	}
	else
	{
		squadnum -= SQ_BR_START;
		squadnum += PHRASE_SQUADRONNUMBER;
	}

	return squadnum;
}

SLong	RadioChatter::SquadronSectionColour(AirStrucPtr	ac)
{
	SLong	theColour = ac->fly.originalformpos & InFormMAX;
	if (theColour > SQUAD_COLOUR_MAX)
		theColour -= SQUAD_COLOUR_MAX;

	return theColour+1;
}

SLong	RadioChatter::SquadronSectionNumber(AirStrucPtr	ac)
{
	return (ac->fly.originalformpos & InWingMAX)+1;
}

void	RadioChatter::ONE_AIRCRAFT(RadioMessageP	MessPtr)
{
	ComposeSample(MessPtr,PHRASE_ONE_AIRCRAFT+AircraftType(MessPtr,*MessPtr->target));
}

void	RadioChatter::SUBJECT_GSQUADRAF(RadioMessageP	MessPtr, AirStrucPtr	ac)
{
	ComposeSample(MessPtr,PHRASE_CALLEE_GSQUADRAF+SquadronName(ac));
}

void	RadioChatter::SUBJECT_GWINGRAF(RadioMessageP	MessPtr, AirStrucPtr	ac)
{
	ComposeSample(MessPtr,PHRASE_CALLEE_GWINGRAF+SquadronName(ac));
}

void	RadioChatter::SUBJECT_GLW(RadioMessageP	MessPtr, AirStrucPtr	ac)
{
	ComposeSample(MessPtr,PHRASE_CALLEE_GLW+SquadronName(ac));
}

void	RadioChatter::SUBJECT_GRAF(RadioMessageP	MessPtr, AirStrucPtr	ac)
{
	ComposeSample(MessPtr,PHRASE_CALLEE_GRAF+SquadronName(ac));
}

void	RadioChatter::SUBJECT_GL(RadioMessageP	MessPtr, AirStrucPtr	ac)
{
	ComposeSample(MessPtr,PHRASE_CALLEE_GL_RAF+SquadronName(ac));
}

void	RadioChatter::CALLEE_GFLIGHTRAF(RadioMessageP	MessPtr)
{
	SUBJECT_GFLIGHTRAF(MessPtr,*MessPtr->callee);
}

void	RadioChatter::CALLER_GFLIGHTRAF(RadioMessageP	MessPtr)
{
	SUBJECT_GFLIGHTRAF(MessPtr,*MessPtr->caller);
}

void	RadioChatter::SUBJECT_GFLIGHTRAF(RadioMessageP	MessPtr, AirStrucPtr	ac)
{
	ComposeSample(MessPtr,PHRASE_CALLEE_GFLIGHTRAF+SquadronSectionColour(ac));
}

void	RadioChatter::SUBJECT_GSECTIONRAF(RadioMessageP	MessPtr, AirStrucPtr	ac)
{
	ComposeSample(MessPtr,PHRASE_CALLEE_GSECTIONRAF+SquadronSectionColour(ac));
}

void	RadioChatter::CALLEE_SN(RadioMessageP	MessPtr)
{
	SUBJECT_SN(MessPtr,*MessPtr->callee);
}

void	RadioChatter::CALLEE_S(RadioMessageP	MessPtr)
{
	SUBJECT_SN(MessPtr,*MessPtr->callee);
}

void	RadioChatter::PLURAL_AIRCRAFT(RadioMessageP	MessPtr)
{
	ComposeSample(MessPtr,PHRASE_PLURAL_AIRCRAFT+AircraftType(MessPtr,*MessPtr->target));
}

void	RadioChatter::SUBJECT_G(RadioMessageP	MessPtr, AirStrucPtr	ac)
{
	if (ac->nationality == NAT_RED)
		SUBJECT_GRAF(MessPtr,ac);
	else
		SUBJECT_GLW(MessPtr,ac);
}

void	RadioChatter::SUBJECT_GSQUADLW(RadioMessageP	MessPtr, AirStrucPtr	ac)
{
	_Error.EmitSysErr("Unused phrase!");

}

void	RadioChatter::DISTUNITS(RadioMessageP	MessPtr, bool	smallunits)
{
	if (Save_Data.gamedifficulty [GD_UNITS])
	{
		if (smallunits)
			ComposeSample(MessPtr,PHRASE_METRES);
		else
			ComposeSample(MessPtr,PHRASE_KILOMETRES);
	}
	else
	{
		if (smallunits)
			ComposeSample(MessPtr,PHRASE_YARDS);
		else
			ComposeSample(MessPtr,PHRASE_MILES);
	}
}

void	RadioChatter::FIFTIES(RadioMessageP	MessPtr, SLong	number)
{
	RadioOnz*	phraseControl = PhraseFactors(PHRASE_FIFTIES);

	number += phraseControl->subFactor;
	number /= phraseControl->divFactor;
	if (!number)	number = 1;

	ComposeSample(MessPtr,PHRASE_FIFTIES+number);
}

void	RadioChatter::NUMBER(RadioMessageP	MessPtr, int	theNumber)
{
	if (theNumber >= 0)
	{
		if (theNumber < 30)
			ComposeSample(MessPtr,PHRASE_NUM_0+theNumber);
		else
			FIFTIES(MessPtr,theNumber);
	}
}

void	RadioChatter::SQUADNUMBERSHORT(RadioMessageP	MessPtr, ItemBasePtr	ac)
{
	ComposeSample(MessPtr,SquadronNumber(MessPtr,ac));
}

void	RadioChatter::TENS(RadioMessageP	MessPtr,SLong	number)
{
	number /= 10;
	number *= 10;

	NUMBER(MessPtr,number);
}

void	RadioChatter::THOUSANDUNITS(RadioMessageP	MessPtr)
{
	if (Save_Data.gamedifficulty [GD_UNITS])
		ComposeSample(MessPtr,PHRASE_THOUSANDMETRES);
	else
		ComposeSample(MessPtr,PHRASE_THOUSANDFEET);
}

void	RadioChatter::VOLUMEUNITS(RadioMessageP	MessPtr)
{
#pragma warnmsg("Litres and gallons!!!")
}

void	RadioChatter::GROUNDCONTROLLERLW(RadioMessageP	MessPtr)
{
	ComposeSample(MessPtr,PHRASE_GROUNDCONTROLLERLW+phrase_groundcontroller);
}

void	RadioChatter::GROUNDCONTROLLERRAF(RadioMessageP	MessPtr)
{
	ComposeSample(MessPtr,PHRASE_GROUNDCONTROLLERRAF+phrase_groundcontroller);
}

void	RadioChatter::CALLEE_GFIGHTERS(RadioMessageP	MessPtr)
{
	ComposeSample(MessPtr,PHRASE_CALLEE_GFIGHTERS+SquadronName(*MessPtr->callee));
}

void	RadioChatter::ONE_AIRCRAFT_EXCLAIM(RadioMessageP	MessPtr)
{
	ComposeSample(MessPtr,PHRASE_ONE_AIRCRAFT_EXCLAIM+AircraftType(MessPtr,*MessPtr->target));
}

void	RadioChatter::PLACENAMES(RadioMessageP	MessPtr, ItemPtr	theItem, bool sayRange)
{
	SLong	uid,direction,range;
	SLong	placephrase;

	if (theItem)
	{
		uid = theItem->SGT;
		if (!uid)
			uid = theItem->uniqueID.count;
	}
	else
		uid = MessPtr->TargetStuff.targetname;

	placephrase = GetUIDPhrase(uid);
	if (placephrase)
		ComposeSample(MessPtr,placephrase);
	else
		AREANAMES(MessPtr,theItem,sayRange);
}

void	RadioChatter::AREANAMES(RadioMessageP	MessPtr, ItemPtr	theItem, bool sayRange)
{
	SLong	uid,direction,range;
	SLong	placephrase;
	bool	smallunits=true;

	if (theItem)
		GetPlaceDesc(theItem->World,uid,direction,range);
	else
	{
		uid = MessPtr->TargetStuff.targetname;
		direction = MessPtr->TargetStuff.targetdirection;
		range = MessPtr->TargetStuff.targetheight;
	}

	placephrase = GetUIDPhrase(uid);

	MessPtr->distance = range;
	MessPtr->heading = direction;
	if (sayRange)
	{
		if (MessPtr->distance >= 200000)
		{
			smallunits = false;
			LargeRanges(MessPtr);
		}
		else
			SmallRanges(MessPtr,smallunits);

		DISTUNITS(MessPtr,smallunits);
	}
	TRG_HDGCARDINAL(MessPtr);

	ComposeSample(MessPtr,placephrase);
}

void	RadioChatter::TRG_RELHEIGHT(RadioMessageP	MessPtr)
{
	if (MessPtr->target && MessPtr->callee)
	{
		SLong	rheights = MessPtr->target->World.Y - MessPtr->callee->World.Y;

		if (rheights > 0)
			ComposeSample(MessPtr,PHRASE_ABOVE);
		else
			ComposeSample(MessPtr,PHRASE_BELOW);
	}
}

void	RadioChatter::HdgOClock(RadioMessageP	MessPtr)
{
	if (MessPtr->InitROL())
	{
		RadioOnz*	phraseControl = PhraseFactors(PHRASE_HDGOCLOCK);
		UWord		relbearing = UWord(MessPtr->bearing);
		SLong		newphrase = PHRASE_HDGOCLOCK;

		relbearing -= UWord(MessPtr->callee->hdg);
		relbearing += phraseControl->subFactor;
		relbearing /= phraseControl->divFactor;

		if (!relbearing)	relbearing = 1;
	
		newphrase += relbearing;
		if (	(	(newphrase == PHRASE_HDGO_000)
				||	(newphrase == PHRASE_HDGO_360))
			&&	MessPtr->Random(1)					)
			newphrase = PHRASE_POSAHEAD;

		ComposeSample(MessPtr,newphrase);
	}
}

void	RadioChatter::TRG_DESC_ESTIMATE(RadioMessageP	MessPtr)
{
	SLong	forcesize = GetForceSize(MessPtr);

	if (forcesize > 1)
	{
		SLong	thePhrase;
	
		if (forcesize < 20)
			thePhrase = PHRASE_GAGGLEOF;
		else
			thePhrase = PHRASE_HELLUVAALOT;

		ComposeSample(MessPtr,thePhrase);
	}
}

void	RadioChatter::USER_DEFINED(RadioMessageP	MessPtr)
{
	ULong	messno = 8 * _DPlay.GetPlayerNumber(MessPtr->caller->uniqueID.count);

	messno += MessPtr->TargetStuff.usermessage;
	messno++;

	ComposeSample(MessPtr,PHRASE_USER_DEFINED+messno);
}

void	RadioChatter::FIGHTERSABOVE(RadioMessageP	MessPtr)
{
	UWord	rand = MessPtr->Random(3);
	SLong	phrase = PHRASE_NULL;

	switch (rand)
	{
	case 7:
	case 0:
		phrase = PHRASE_MANYSNAPPERSABOVE;
	break;
	case 1:
		phrase = PHRASE_WATCHSNAPPERSABOVE;
	break;
	case 5:
	case 2:
		phrase = PHRASE_WATCHTOP;
	break;
	case 3:
		phrase = PHRASE_BF109ABOVE;
	break;
	case 6:
	case 4:
		phrase = PHRASE_FIGHTERESCORTABOVE;
	break;
	}

	ComposeSample(MessPtr,phrase);
}

void	RadioChatter::WATCHFORESCORT(RadioMessageP	MessPtr)
{
	UWord	rand = MessPtr->Random(2);
	SLong	phrase = PHRASE_NULL;

	switch (rand)
	{
	case 0:
		phrase = PHRASE_WATCHFORSNAPPERS;
	break;
	case 1:
		phrase = PHRASE_WATCHFORESCORT0;
	break;
	case 2:
		phrase = PHRASE_WATCHFORESCORT1;
	break;
	case 3:
		phrase = PHRASE_WATCHFORESCORT2;
	break;
	}

	ComposeSample(MessPtr,phrase);
}

void	RadioChatter::GUSTTYPE(RadioMessageP	MessPtr)
{
	SLong magnitude = MissManCampSky().MaxMagnitude;

	magnitude = (2 * magnitude)/6;
				
	ComposeSample(MessPtr,PHRASE_GUSTLIGHT+magnitude);
}

void	RadioChatter::BANDITSEX(RadioMessageP	MessPtr)
{
	UWord	rand = MessPtr->Random(2);

	switch (rand)
	{
	case 0:
		ComposeSample(MessPtr,PHRASE_FIGHTERS);
	break;
	case 1:
		ComposeSample(MessPtr,PHRASE_BANDITSEXCLAIM);
	break;
	case 2:
		ComposeSample(MessPtr,PHRASE_ENEMYBANDITS);
	break;
	case 3:
		ComposeSample(MessPtr,PHRASE_ENEMYFIGHTERSEX);
	break;
	}
}

void	RadioChatter::CALLER_GSECTIONRAF(RadioMessageP	MessPtr)
{
	SUBJECT_GSECTIONRAF(MessPtr,*MessPtr->caller);
}

void	RadioChatter::BEARINGS(RadioMessageP	MessPtr)
{
	ComposeSample(MessPtr,PHRASE_W_BEARING);
	BAREBEARINGS(MessPtr);
}

void	RadioChatter::BAREBEARINGS(RadioMessageP	MessPtr)
{
	if (MessPtr->InitROL())
	{
		UWord	relbearing = UWord(MessPtr->bearing);
		SLong	therel = (relbearing * 360)>>16;

		ComposeDigitNumber(MessPtr,therel,3);
	}
}

void	RadioChatter::Height(RadioMessageP	MessPtr, RadioOnz*	phraseControl)
{
	SLong	height = MessPtr->realheight;

	height += phraseControl->subFactor;
	height /= phraseControl->divFactor;

	if (MessPtr->usedigits)
	{
		if (height < 1)
			height = 1;

		ComposeDigitNumber(MessPtr,height,2);
	}
	else
	{
		ComposeSample(MessPtr,PHRASE_SPACE);

		height += PHRASE_NUM_0;
		if (height < PHRASE_NUM_1)
			height = PHRASE_NUM_1;

		if (height > PHRASE_NUM_29)
			height = PHRASE_NUM_29;

		ComposeSample(MessPtr,height);
	}
}

void	RadioChatter::TRG_HEIGHT(RadioMessageP	MessPtr)
{
	if (MessPtr->target)
	{
			MessPtr->realheight = MessPtr->target->World.Y;

		if (Save_Data.gamedifficulty [GD_UNITS])
			ComposeSample(MessPtr,PHRASE_GEN_HEIGHTM);
		else
			ComposeSample(MessPtr,PHRASE_GEN_HEIGHTFT);
	}
}

void	RadioChatter::FUELLEVEL(RadioMessageP	MessPtr)
{
	if (MessPtr->caller)
	{
 		AirStrucPtr	ac = (AirStrucPtr) MessPtr->caller;
 		ULong		fueltot = 0;
 		Float		fuel;
 
 		for(SWord i = 0; i < 4; i++)					
 			fueltot += ac->fly.fuel_content[i];
 
 		fuel = Float(fueltot);
		if (ac->nationality == NAT_RAF)
 			fuel *= 0.000002935;
		else
		{
 			fuel /= ac->classtype->fuelaboff;
			fuel /= 6000;
		}
 
		ComposeSample(MessPtr,PHRASE_SPACE);

 		ComposeDigitNumber(MessPtr,SLong(fuel));

		ComposeSample(MessPtr,PHRASE_MINUTES);
	}
}

void	RadioChatter::TRG_RANGE(RadioMessageP	MessPtr)
{
	if (MessPtr->InitROL())
	{
		bool	saidrange = false;
		bool	smallunits = true;

		if (!MessPtr->IsExcited)
		{
			ComposeSample(MessPtr,PHRASE_W_RANGE);
			saidrange = true;
		}

		if (!saidrange)
			ComposeSample(MessPtr,PHRASE_SPACE);

		if (MessPtr->distance >= 200000)
		{
			smallunits = false;
			LargeRanges(MessPtr);
		}
		else
			SmallRanges(MessPtr,smallunits);

		DISTUNITS(MessPtr,smallunits);
	}	
}

void	RadioChatter::LargeRanges(RadioMessageP	MessPtr)
{
	if (Save_Data.gamedifficulty [GD_UNITS])
		ComposeSample(MessPtr,PHRASE_RANGESKM);
	else
	{
		if (MessPtr->distance < 321860)
			MessPtr->distance = 321860;

		ComposeSample(MessPtr,PHRASE_RANGESIMP);
	}
}

void	RadioChatter::SmallRanges(RadioMessageP	MessPtr, bool& smallunits)
{
	if (MessPtr->theVoice < VOICE_GROUND)
	{
		if (Save_Data.gamedifficulty [GD_UNITS])
			ComposeSample(MessPtr,PHRASE_SMLRANGESKM);
		else
			ComposeSample(MessPtr,PHRASE_SMLRANGESIMP);
	}
	else
	{
		MessPtr->distance = 200000;
		smallunits = false;

		LargeRanges(MessPtr);
	}
}

void	RadioChatter::Gen_LargeRanges(RadioMessageP	MessPtr, RadioOnz*	phraseControl)
{
	SLong	dist = MessPtr->distance;

	dist += phraseControl->subFactor;
	dist /= phraseControl->divFactor;

	dist += PHRASE_NUM_0;				
	if (dist > PHRASE_NUM_29)
	{
		dist -= PHRASE_NUM_0;

		FIFTIES(MessPtr,dist);
	}
	else
		ComposeSample(MessPtr,dist);
}

void	RadioChatter::Gen_SmallRanges(RadioMessageP	MessPtr, RadioOnz*	phraseControl)
{
	SLong	dist = MessPtr->distance;

	dist += phraseControl->subFactor;
	dist /= phraseControl->divFactor;
	if (!dist)	dist = 1;

	ComposeSample(MessPtr,PHRASE_RANGESCLOSE+dist);
}

void	RadioChatter::Num_Vector(RadioMessageP	MessPtr, ItemPtr	theItem)
{
	ComposeSample(MessPtr,PHRASE_W_VECTOR);

	if (MessPtr->InitROL())
	{
		UWord	relbearing = UWord(MessPtr->bearing);

		relbearing -= UWord(MessPtr->callee->hdg);

		SLong	therel = (relbearing * 360)>>16;

		ComposeDigitNumber(MessPtr,therel,3);
	}
}

void	RadioChatter::Airfields(RadioMessageP	MessPtr, ItemPtr airfielditem)
{
	if (airfielditem)
	{	
		SLong			uid = airfielditem->uniqueID.count;
		PhraseTables	newphrase = PhraseTables(GetUIDPhrase(uid));

		ComposeSample(MessPtr,newphrase);
	}
}

void	RadioChatter::TRG_HDGCARDINAL(RadioMessageP	MessPtr)
{
	RadioOnz*	phraseControl = PhraseFactors(PHRASE_HDGCARDINAL);
	{
		if (MessPtr->InitROL())
		{
			UWord	relbearing = UWord(MessPtr->heading);

			relbearing += phraseControl->subFactor;
			relbearing /= phraseControl->divFactor;

			if (!relbearing)	relbearing = 1;
	
			ComposeSample(MessPtr,PHRASE_HDGCARDINAL+relbearing);
		}
	}
}

void	RadioChatter::CALLER_HDGOCLOCK(RadioMessageP	MessPtr)
{
	mobileitem*	oldtarget = MessPtr->target;

	MessPtr->target = MessPtr->caller;

	HdgOClock(MessPtr);

	MessPtr->target = oldtarget;
}

void	RadioChatter::TRG_NUM_ESTIMATE(RadioMessageP	MessPtr)
{
	SLong	forcesize = GetForceSize(MessPtr);

	ComposeSample(MessPtr,PHRASE_SPACE);
	ForceSize(MessPtr,forcesize);
}

void	RadioChatter::ForceSize(RadioMessageP	MessPtr, SLong	amount)
{
	if (amount < 5)
		NUMBER(MessPtr,amount);
	else
	{
		if (amount < 10)
			amount = 5;
		else
		{
			if (amount < 60)
				amount = 10;
			else
			{
				if (amount < 100)
				{
					amount /= 20;
					amount *= 20;
				}
			}
		}

		NUMBER(MessPtr,amount);
		ComposeSample(MessPtr,PHRASE_W_PLUS);
	}
}

void	RadioChatter::RAID_ID(RadioMessageP	MessPtr)
{
	if (Todays_Packages.localplayer != NAT_RAF)					
		ComposeSample(MessPtr,PHRASE_W_RAID);
	else
		ComposeSample(MessPtr,PHRASE_W_HOSTILE);

	SayRaidID(MessPtr,MessPtr->target,MessPtr->caller);
}

void	RadioChatter::CALLEE_GSN(RadioMessageP	MessPtr)
{
	SUBJECT_GSN(MessPtr,*MessPtr->callee);
}

void	RadioChatter::USER_NAMES(RadioMessageP	MessPtr, ItemPtr	thePlayer)
{
	SLong	commsname = thePlayer->uniqueID.count;

	ComposeSample(MessPtr,PHRASE_PLAYERNAME1+_DPlay.GetPlayerNumber(commsname));
}

void	RadioChatter::CALLEE_GSQUAD(RadioMessageP	MessPtr)
{
	SUBJECT_GSQUAD(MessPtr,*MessPtr->callee);
}

void	RadioChatter::SUBJECT_GSQUAD(RadioMessageP	MessPtr, AirStrucPtr	ac)
{
	if (ac->nationality == NAT_RED)
		SUBJECT_GSQUADRAF(MessPtr,ac);
	else
		SUBJECT_GSQUADLW(MessPtr,ac);
}

void	RadioChatter::CALLER_GL(RadioMessageP	MessPtr)
{
	SUBJECT_GL(MessPtr,*MessPtr->caller);
}

void	RadioChatter::CALLER_GSQUAD(RadioMessageP	MessPtr)
{
	SUBJECT_GSQUAD(MessPtr,*MessPtr->caller);
}

void	RadioChatter::CALLER_GSQUADRAF(RadioMessageP	MessPtr)
{
	SUBJECT_GSQUADRAF(MessPtr,*MessPtr->caller);
}

void	RadioChatter::CALLER_GWINGRAF(RadioMessageP	MessPtr)
{
	SUBJECT_GWINGRAF(MessPtr,*MessPtr->caller);
}

void	RadioChatter::CALLER_GSN(RadioMessageP	MessPtr)
{
	SUBJECT_GSN(MessPtr,*MessPtr->caller);
}

void	RadioChatter::SUBJECT_GSN(RadioMessageP	MessPtr, AirStrucPtr	ac)
{
	SUBJECT_G(MessPtr,ac);
	SUBJECT_SN(MessPtr,ac);
}

void	RadioChatter::CALLER_SN(RadioMessageP	MessPtr)
{
	SUBJECT_SN(MessPtr,*MessPtr->caller);
}

void	RadioChatter::COMMSCALLER_SN(RadioMessageP	MessPtr)
{
	int	commsname = MessPtr->caller->uniqueID.count;

	ComposeSample(MessPtr,PHRASE_PLAYERNAME1+_DPlay.GetPlayerNumber(commsname));
}

void	RadioChatter::TRG_GSN(RadioMessageP	MessPtr)
{
	SUBJECT_GSN(MessPtr,*MessPtr->target);
}

void	RadioChatter::SUBJECT_SN(RadioMessageP	MessPtr, AirStrucPtr	ac)
{
	SLong		colour = SquadronSectionColour(ac)-1;
	SLong		number = SquadronSectionNumber(ac);
	SLong		position = (colour*5)+number;
	PhraseTables	phraseBase;

	if (ac->nationality == NAT_RAF)
		phraseBase = PHRASE_CALLEE_RAFSN;
	else
		phraseBase = PHRASE_CALLEE_LWSN;

	phraseBase = PhraseTables(phraseBase + position);

	ComposeSample(MessPtr,phraseBase);
}

void	RadioChatter::CALLEE_SQUADNUMBERSHORT(RadioMessageP	MessPtr)
{
	ComposeSample(MessPtr,SquadronNumber(MessPtr,*MessPtr->callee));
}

void	RadioChatter::CALLEE_SQUADNUMBERLONG(RadioMessageP	MessPtr)
{
	CALLEE_SQUADNUMBERSHORT(MessPtr);
	ComposeSample(MessPtr,PHRASE_W_SQUADRON);
}

void	RadioChatter::SQUADNUMBERLONG(RadioMessageP	MessPtr)
{
	SQUADNUMBERSHORT(MessPtr,MessPtr->target);
	ComposeSample(MessPtr,PHRASE_W_SQUADRON);
}

void	RadioChatter::PATROL_PLACE(RadioMessageP	MessPtr)
{
	AREANAMES(MessPtr,MessPtr->target);
}

void	RadioChatter::TRG_PLACE(RadioMessageP	MessPtr)
{
	PLACENAMES(MessPtr,MessPtr->target);
}

void	RadioChatter::COMMSTARGET(RadioMessageP	MessPtr)
{
	SLong	commsname = MessPtr->target->uniqueID.count;

	ComposeSample(MessPtr,PHRASE_PLAYERNAME1+_DPlay.GetPlayerNumber(commsname));
}

void	RadioChatter::COMMS(RadioMessageP	MessPtr)
{
	COMMSCALLER_SN(MessPtr);
}

void	RadioChatter::CALLER_PLACE(RadioMessageP	MessPtr)
{
	PLACENAMES(MessPtr,MessPtr->caller);
}

void	RadioChatter::TRG_NEAR(RadioMessageP	MessPtr)
{
	UWord	rand = MessPtr->Random(2);
	SLong	composePhrase = PHRASE_OVER;

	switch (rand)
	{
	case 0:
		composePhrase = PHRASE_APPROACHING;
		break;
	case 1:
		composePhrase = PHRASE_HEADINGFOR;
		break;
	case 2:
		composePhrase = PHRASE_COMINGINOVER;
		break;
	case 3:
		composePhrase = PHRASE_OVER;
		break;
	}

	ComposeSample(MessPtr,composePhrase);
	PLACENAMES(MessPtr,MessPtr->target);
}

void	RadioChatter::TRG_AC(RadioMessageP	MessPtr)
{
	SLong forcesize = Art_Int.CountSquadronSize(*MessPtr->target);

	if (forcesize> 1)
		PLURAL_AIRCRAFT(MessPtr);	
	else
		ONE_AIRCRAFT(MessPtr);	
}

void	RadioChatter::TRG_1AC(RadioMessageP	MessPtr)
{
	ONE_AIRCRAFT(MessPtr);
}

void	RadioChatter::TRG_BOMBERACS(RadioMessageP	MessPtr)
{
	SLong forcesize = Art_Int.CountSquadronSize(*MessPtr->target);

	if (forcesize> 1)
		PLURAL_AIRCRAFT(MessPtr);	
	else
		ONE_AIRCRAFT(MessPtr);	
}

void	RadioChatter::TRG_BOMBER2ACS(RadioMessageP	MessPtr)
{
	SLong forcesize = Art_Int.CountSquadronSize(*MessPtr->target);

	if (forcesize> 1)
		PLURAL_AIRCRAFT(MessPtr);	
	else
		ONE_AIRCRAFT(MessPtr);	
}

void	RadioChatter::TRG_BOMBERAC(RadioMessageP	MessPtr)
{
	SLong forcesize = Art_Int.CountSquadronSize(*MessPtr->target);

	if (forcesize> 1)
		PLURAL_AIRCRAFT(MessPtr);	
	else
		ONE_AIRCRAFT(MessPtr);	
}

void	RadioChatter::SURFACEWINDBEARINGNO(RadioMessageP	MessPtr)
{
	ComposeSample(MessPtr,PHRASE_W_BEARING);
	WindBearingNo(MessPtr,false);
}

void	RadioChatter::ALTWINDBEARINGNO(RadioMessageP	MessPtr)
{
	ComposeSample(MessPtr,PHRASE_W_BEARING);
	WindBearingNo(MessPtr,true);
}

void	RadioChatter::WindBearingNo(RadioMessageP	MessPtr, bool	altitude)
{
	ULong	theBearing;

	if (altitude)
	{
		useAltitude = true;
		theBearing = UWord(MissManCampSky().diralt);
	}
	else
		theBearing = UWord(MissManCampSky().dir0);

	ComposeDigitNumber(MessPtr,SLong(theBearing),3);
}

void	RadioChatter::WINDSPEED(RadioMessageP	MessPtr)
{
	SLong	windSpeed;

	if (useAltitude)
		windSpeed = UWord(MissManCampSky().windalt);
	else
		windSpeed = UWord(MissManCampSky().wind0);

	ComposeDigitNumber(MessPtr,windSpeed,3);
}

void	RadioChatter::FIGHTERSCLOSE(RadioMessageP	MessPtr)
{
}

void	RadioChatter::HEIGHTUNITS(RadioMessageP	MessPtr)
{
}

void	RadioChatter::TRG_ANGELS(RadioMessageP	MessPtr)
{
	MessPtr->usedigits = true;

	ComposeSample(MessPtr,PHRASE_W_ANGELS);
	TRG_HEIGHT(MessPtr);

	MessPtr->usedigits = false;
}

void	RadioChatter::MY_HDGCARDINAL(RadioMessageP	MessPtr)
{
	_Error.EmitSysErr("Unused phrase!");

}

void	RadioChatter::TRG_RELCARDINAL(RadioMessageP	MessPtr)
{
	_Error.EmitSysErr("Unused phrase!");

}

void	RadioChatter::MY_RELCARDINAL(RadioMessageP	MessPtr)
{
	_Error.EmitSysErr("Unused phrase!");

}

void	RadioChatter::NUM_HDGOCLOCK(RadioMessageP	MessPtr)
{
	_Error.EmitSysErr("Unused phrase!");
}

void	RadioChatter::CALLEE_GS(RadioMessageP	MessPtr)
{
	SUBJECT_G(MessPtr,*MessPtr->callee);
	CALLEE_S(MessPtr);
}

void	RadioChatter::TRG_GL(RadioMessageP	MessPtr)
{
	_Error.EmitSysErr("Unused phrase!");
}

void	RadioChatter::CALLER_NEAR(RadioMessageP	MessPtr)
{
	UWord	rand = MessPtr->Random(2);
	SLong	composePhrase = PHRASE_OVER;

	switch (rand)
	{
	case 0:
		composePhrase = PHRASE_APPROACHING;
		break;
	case 1:
		composePhrase = PHRASE_HEADINGFOR;
		break;
	case 2:
		composePhrase = PHRASE_COMINGINOVER;
		break;
	case 3:
		composePhrase = PHRASE_OVER;
		break;
	}

	ComposeSample(MessPtr,composePhrase);
	PLACENAMES(MessPtr,MessPtr->caller);
}

void	RadioChatter::TRG_MANYAC(RadioMessageP	MessPtr)
{
	PLURAL_AIRCRAFT(MessPtr);
}

void	RadioChatter::TRG_BOMBER2AC(RadioMessageP	MessPtr)
{
	SLong forcesize = Art_Int.CountSquadronSize(*MessPtr->target);

	if (forcesize> 1)
		PLURAL_AIRCRAFT(MessPtr);	
	else
		ONE_AIRCRAFT(MessPtr);	
}

void	RadioChatter::FIGHTERESCORT(RadioMessageP	MessPtr)
{

		ComposeSample(MessPtr,PHRASE_LWFIGHTERSABOVE);
}

void	RadioChatter::TRG_SPEED(RadioMessageP	MessPtr)
{
	_Error.EmitSysErr("Unused phrase!");
}

void	RadioChatter::TRG_VECTOR(RadioMessageP	MessPtr)
{
	Num_Vector(MessPtr,MessPtr->target);
}

void	RadioChatter::CALLEE_GWINGRAF(RadioMessageP	MessPtr)
{
	SUBJECT_GWINGRAF(MessPtr,*MessPtr->callee);
}

void	RadioChatter::CALLEE_GSQUADRAF(RadioMessageP	MessPtr)
{
	SUBJECT_GSQUADRAF(MessPtr,*MessPtr->callee);
}

void	RadioChatter::CALLEE_GSECTIONRAF(RadioMessageP	MessPtr)
{
	SUBJECT_GSECTIONRAF(MessPtr,*MessPtr->callee);
}

void	RadioChatter::CALLEE_GL(RadioMessageP	MessPtr)
{
	SUBJECT_GL(MessPtr,*MessPtr->callee);
}

void	RadioChatter::GetPlaceDesc(Coords3D& pos, SLong& uid, SLong& dir, SLong& range)
{
	ItemPtr	theTarget;
	dir = range = 0;

	uid = SLong(GetPlaceUID(pos));

	theTarget = Persons2::ConvertPtrUID(UniqueID(uid));
	if (theTarget)
	{
		SLong	dx = pos.X-theTarget->World.X;
		SLong	dy = pos.Y-theTarget->World.Y;
		SLong	dz = pos.Z-theTarget->World.Z;
		Float	fdx = Float(dx);
		Float	fdy = Float(dy);
		Float	fdz = Float(dz);

		fastMath.FloatToInt(&range,fastMath.FastSqrt(float((fdx*fdx)+(fdy*fdy)+(fdz*fdz))));

		dir = Math_Lib.arctan(dx,dz);
	}
}

UWord	RadioChatter::GetPlaceUID(Coords3D& pos)
{
	fileblock fb( FIL_CLOSEST_UID, Grid_Base::makeGridAt );
	Grid_Word* uidgrid = (Grid_Word*) fb.getdata();

	if (	pos.X < 0 ||
			pos.Z < 0 || 
			pos.X > LandScape::_blockWidth*(639-64)	||
			pos.Z > LandScape::_blockWidth*(639-64)	)
	{
		return UID_EnglishChannel;
	} else
	{
		return uidgrid->getWorld(pos.X,pos.Z);
	}
}

SLong	RadioChatter::GetPlaceBase(SLong	uidbase)
{
	SLong	phrase=0;

	switch (uidbase)
	{
	case CityBAND:
		phrase = PHRASE_CITYBAND;
	break;
	case TownBAND:
		phrase = PHRASE_TOWNBAND;
	break;
	case NavigationBAND:
		phrase = PHRASE_NAVIGATIONBAND;
	break;
	case SectorOpsBAND:
		phrase = PHRASE_SECTOROPSBAND;
	break;
	case LUF_FighterLF2BAND:
		phrase = PHRASE_LUF_FIGHTERLF2BAND;
	break;
	case RAF_FighterAFBAND:
		phrase = PHRASE_RAF_FIGHTERAFBAND;
	break;
	case RAF_BomberAFBAND:
		phrase = PHRASE_RAF_BOMBERAFBAND;
	break;
	case DocksBAND:
		phrase = PHRASE_DOCKSBAND;
	break;
	case CLRadarBAND:
		phrase = PHRASE_CLRADARBAND;
	break;
	case CHRadarBAND:
		phrase = PHRASE_CHRADARBAND;
	break;
	case BritBoatBAND:
		phrase = PHRASE_BRITBOATBAND;
	break;
	case PowerStationBAND:
		phrase = PHRASE_POWERSTATIONBAND;
	break;
	case IndustryBAND:
		phrase = PHRASE_INDUSTRYBAND;
	break;
	case AircraftFactoryBAND:
		phrase = PHRASE_AIRCRAFTFACTORYBAND;
	break;
	}

	return phrase;
}

SLong	RadioChatter::GetUIDPhrase(SLong uid)
{
	SLong		placephrase;
	SLong		uidband = Persons2::getbandfromUID(UniqueID(uid));
	RadioOnz*	phraseControl;

	placephrase = GetPlaceBase(uidband);
	if (placephrase)
	{
		phraseControl = PhraseFactors(placephrase);
		if (phraseControl->subFactor)
			placephrase += uid - phraseControl->subFactor;
		else
			placephrase = 0;
	}
	return placephrase;
}

void	RadioChatter::Subject_GUnit(RadioMessageP	MessPtr, ItemPtr theItem)
{
	AirStrucPtr	ac = *theItem;
	SLong		phraseBase = 0;
	SLong		index = SquadronName(ac);

	if (ac->nationality == NAT_RED)
	{
		phraseBase = PHRASE_CALLEE_GSQUADRAF;
	}
	else
 		phraseBase = PHRASE_CALLEE_GLW;
 
	ComposeSample(MessPtr,phraseBase+index);
}

SLong	RadioChatter::GetForceSize(RadioMessageP	MessPtr)
{
	SLong	forcesize = 0;
	if (MessPtr->TargetStuff.targetheight)
		forcesize = MessPtr->TargetStuff.targetheight;
	else
	{
		if (MessPtr->target->Status.size == AIRSTRUCSIZE)
		{
			AirStrucPtr	ac = (AirStrucPtr)MessPtr->target;

			forcesize = Art_Int.CountFormationSize(ac);
		}
	}


	return forcesize;
}

void	RadioChatter::SayRaidID(RadioMessageP	MessPtr, ItemPtr	theItem,ItemPtr	theOtherItem)
{
	SLong	raidid = 0;
	int		p,s;
	if (theItem==NULL || theItem->uniqueID.count<SagBAND || theItem->uniqueID.count>=RealAcBAND)
		theItem=theOtherItem;

	Todays_Packages.GetACSquadEntry(theItem->uniqueID.count,p,s);
 	raidid = Todays_Packages[p].GetRaidIndFromSquadEntry(s);

	ComposeDigitNumber(MessPtr,Todays_Packages[p].raidnumentries[raidid].raidnum,3);
}

void	RadioChatter::ExpandLocation(PhraseBuffer&	phbuf, ULong locdesc)
{
	TargetIndexes	tstruc;
	ULong	uid = (locdesc&INT_UID_MASK)>>INT_UID_SHIFT;
	ULong	dir = (locdesc&INT_DIR_MASK)>>INT_DIR_SHIFT;
	ULong	rng = (locdesc&INT_RANGE_MASK)>>INT_RANGE_SHIFT;

	dir <<= 12;
	rng *= 100000;

	tstruc.targetname = uid;
	tstruc.targetheight = rng;
	tstruc.targetdirection = dir;

	UWord	tmprand=0;
	ExpandMessage(phbuf,PHRASE_PATROL_PLACE,tmprand,tstruc,NULL,NULL,NULL);
}

void	RadioChatter::GetLocationString(CString&	placestring, ULong	locdesc)
{
	PhraseBuffer	phbuf;
	
	placestring = "";

	ExpandLocation(phbuf,locdesc);

	_MsgBuffer.PhraseToString(placestring,phbuf);
}

bool	RadioChatter::MessageFinished()
{
	bool	noMessage = true;
	RadioMessageP	MessPtr = RootMessPtr;
	if (MessPtr)
	{
		if (MessPtr->isAudio)
		{
			if (MessPtr->PlayQueue)
			{
				if (_Miles.SampleFinished(MessPtr->PlayQueue,false))
				{
					MessPtr->PlayQueue = NULL;

					delete[]MessPtr->sampleptr;
					delete MessPtr;

					MessPtr = RootMessPtr = NULL;
				}
				else
					noMessage = false;
			}
			else
			{
				if (MessPtr->sampleptr)
					delete[]MessPtr->sampleptr;

				delete MessPtr;
				MessPtr = RootMessPtr = NULL;
			}
		}
		else
		{
			MessPtr->fakeplaytime -= 100;
			if (MessPtr->fakeplaytime <= 0)
			{
				MessPtr->fakeplaytime = 0;

				RootMessPtr = NULL;
				if (MessPtr->sampleptr)
					delete[]MessPtr->sampleptr;
				delete MessPtr;
			}
			else
				noMessage = false;
		}
	}

	return noMessage;
}

void	RadioChatter::PlayMessage(UWord*	phrase_buffer, VoiceType	theVoice)
{
	TargetIndexes	dummyTarget;

	RadioMessageP	MessPtr = CreateMessage(NULL,
											NULL,
											NULL,
											0,
											dummyTarget,
											theVoice,
											NULL,
											127,
											VOXSTATE_NORMAL);

	if (MessPtr)
	{
		int	thePhrase = *phrase_buffer++;

		lastPhrase = PHRASE_NULL;
		while (thePhrase)
		{
			SpeakPhrase(MessPtr,thePhrase);

			lastPhrase = PhraseTables(thePhrase);
			thePhrase = *phrase_buffer++;
		}

		if (!MessPtr->BuildMessageAsSamples())
		{
			timesincelast = 0;
			timesincestart = 0;
		}
		else
		{
			if (!MessPtr->PlayQueue)
				MessPtr->PlayQueue = _Miles.PlaySampleRadio(MessPtr->sampleptr,MessPtr->samplesize,MessPtr->VolScale,MessPtr->theFrequency,8);
		}
	}
}

void	RadioChatter::SpeakPhrase(RadioMessageP	MessPtr,int	phrase)
{
	if (MessPtr->isAudio)
	{
		RadioSampleRec*	RSamplePtr;
		int				ptype = phrase & 0xFF00;
		int				StartOffset;
		int				SampleSize;

		RSamplePtr = LoadSample(MessPtr,phrase,StartOffset,SampleSize);
		if (RSamplePtr)
		{
			if (	(ptype == PHRASE_PUNCTUATION)
				|| ((lastPhrase & 0xFF00) == PHRASE_PUNCTUATION)
				||	(MessPtr->theVoice == VOICE_FEMALE)	)
				MessPtr->phraselist[MessPtr->nophrases].noCrossFade = 1;
			else
				MessPtr->phraselist[MessPtr->nophrases].noCrossFade = 0;

			MessPtr->AddSample(RSamplePtr->dataptr,StartOffset,SampleSize);
		}
	}
	else
		MessPtr->AddPhrase(phrase);
}

void	RadioChatter::ProcessVoice(const MESSAGE_STRUC&	msg)
{
	if (!theScripts.voiceBlock)
	{
		fileblock	*theblock = new fileblock (FIL_RCHAT_SCRIPT_VOICES);
		if (theblock)
		{
			theScripts.voiceBlock = theblock;
			theScripts.voicePtr = ULongP(getdata(theblock));
		}
	}
	
	if (msg.GetScript() && (msg.GetScript() & 0xFFFF0000))
	{
		ULong	voxMask = theScripts.voicePtr[(msg.GetScript() & 0xFFFF)-1];
		if ((voxMask & (1<<VOICE_VOICE2))!=0)
		{
			msg.voiceindex = VOICE_VOICE2;
			if (msg.caller && (msg.caller->nationality != NAT_RAF))
				msg.voiceindex = VOICE_LWVOICE2;
			msg.voxstate = VOXSTATE_NORMAL;
		}
		else
		{
			if ((voxMask & (1<<(msg.voiceindex+msg.voxstate))) == 0)
			{
				VoiceType	realVoice = VoiceType((voxMask>>27)&0xFF);
				if (in3D)
				{
#ifdef	_VOICE_DEBUG_
					INT3;
#endif
					if ((ThrowOutMask[msg.voiceindex+msg.voxstate] & (1<<realVoice)) == 0)
						msg.SetScript(0);
				}

				msg.voxstate = VOXSTATE_NORMAL;
				msg.voiceindex = realVoice;
			}
		}
	}
}

VoiceType	RadioChatter::GetVoice(const ScriptTables&	theScript, const VoiceType& theVoice)
{
	VoiceType	newVoice = theVoice;

	if (newVoice != VOICE_SILENT)
	{
		if (!theScripts.voiceBlock)
		{
			fileblock	*theblock = new fileblock (FIL_RCHAT_SCRIPT_VOICES);
			if (theblock)
			{
				theScripts.voiceBlock = theblock;
				theScripts.voicePtr = ULongP(getdata(theblock));
			}
		}

		if (theScript && (theScript & 0xFFFF0000))
		{
			ULong	voxMask = theScripts.voicePtr[(theScript & 0xFFFF)-1];
			if ((voxMask & (1<<theVoice)) == 0)
				newVoice = VoiceType((voxMask>>27)&0xFF);
		}
	}

	return newVoice;
}

void	RadioChatter::Init()
{
	if (!File_Man.existnumberedfile(FIL_RCHAT_PUNCTUATION))
		samplesAllowed = false;

	_Miles.ChatterStatus(samplesAllowed);
}

void	RadioChatter::ScanScript(const MESSAGE_STRUC&	radiomessage)
{
	int				Scriptno = radiomessage.GetScript();

	lockout = true;					
	RadioMessageP	OldRootMessPtr = RootMessPtr;
	RootMessPtr = NULL;
	RadioMessageP	MessPtr = CreateMessage((mobileitem*)radiomessage.caller,
											(mobileitem*)radiomessage.target,
											(mobileitem*)radiomessage.callee,
											radiomessage.randomno,
											radiomessage.targetinfo,
											radiomessage.voiceindex,
											NULL,
											128,
											radiomessage.voxstate);

	if (MessPtr)
	{
		UWordP			ScriptPtr;
		PhraseTables	ThePhrase;
		ULong			nochoices = Scriptno & 0xFFFF0000;

		if (nochoices)
		{
			MessPtr->isAudio = TRUE;

			Scriptno &= 0xFFFF;
			ScriptPtr = GetScript(Scriptno,MessPtr,ThePhrase);
			if (ScriptPtr)
			{
				ThePhrase = (PhraseTables) *ScriptPtr;
				while (ThePhrase != PHRASE_NULL)
				{
					ComposeFakeSample(MessPtr,ThePhrase);
					if (ThePhrase)
					{
						ScriptPtr++;

						lastPhrase = ThePhrase;
						ThePhrase = PhraseTables(*ScriptPtr);
					}
					else
						radiomessage.SetScript(0);
				}
			}
			else
			{
				ComposeFakeSample(MessPtr,ThePhrase);
				if (!ThePhrase)
					radiomessage.SetScript(0);
			}
		}
		else
		{
			lastPhrase = PhraseTables(Scriptno);
			ComposeFakeSample(MessPtr,lastPhrase);
			if (!lastPhrase)
				radiomessage.SetScript(0);
		}

		delete MessPtr;
	}

	RootMessPtr = OldRootMessPtr;
	lockout = false;			
}

void	RadioChatter::ComposeFakeSample(RadioMessageP	MessPtr, PhraseTables& phrase)
{
	if (phrase != PHRASE_NULL)
	{
		int			ptype = int(phrase) & 0xFF00;
		int			pelement = int(phrase) & 0xFF;

		if (!pelement)
		{
			switch (ptype)
			{
			case PHRASE_CALLEE_GFIGHTERS:
			case PHRASE_CALLEE_GFLIGHTRAF:
			case PHRASE_CALLEE_GL_RAF:
			case PHRASE_CALLEE_GSECTIONRAF:
			case PHRASE_CALLEE_GSN_RAF:
			case PHRASE_CALLEE_GSQUADRAF:
			case PHRASE_CALLEE_GWINGRAF:
			case PHRASE_CALLEE_SN:
			case PHRASE_CALLEE_SQUADNUMBERLONG:
			case PHRASE_CALLEE_SQUADNUMBERSHORT:
			case PHRASE_CALLEE_GLW:
			case PHRASE_CALLEE_GUNIT:
			{
				if (!MessPtr->callee)
				{
#ifdef	_SCAN_SCRIPT_
					INT3;
#endif
					phrase = PHRASE_NULL;
				}
			}
			break;
			case PHRASE_CALLER_GFLIGHTRAF:
			case PHRASE_CALLER_GL_RAF:
			case PHRASE_CALLER_GSECTIONRAF:
			case PHRASE_CALLER_GSQUADRAF:
			case PHRASE_CALLER_GWINGRAF:
			case PHRASE_CALLER_HDGOCLOCK:
			case PHRASE_CALLER_SN:
			case PHRASE_CALLER_AIRFIELD:
			case PHRASE_CALLER_GUNIT:
			case PHRASE_ONLYRAID_ID:
			{
				if (!MessPtr->caller)
				{
#ifdef	_SCAN_SCRIPT_
					INT3;
#endif
					phrase = PHRASE_NULL;
				}
			}
			break;
			case PHRASE_AIRFIELDS:
			case PHRASE_RAF_AIRFIELDS:
			case PHRASE_LUF_FIGHTERLF2BAND:
			case PHRASE_PLURAL_AIRCRAFT_EXCLAIM:
			case PHRASE_SECTOROPSBAND:
			case PHRASE_TRG_ANGELS:
			case PHRASE_TRG_VECTOR:
			case PHRASE_ONE_AIRCRAFT:
			case PHRASE_ONE_AIRCRAFT_EXCLAIM:
			case PHRASE_PATROL_PLACE:
			case PHRASE_PLACENODIST:
			case PHRASE_PLACENAMES:
			case PHRASE_SQUADNUMBERLONG:
			case PHRASE_SUBJECT_SN:
			case PHRASE_TRG_AC:
			case PHRASE_TRG_BOMBERACS:
			case PHRASE_TRG_DESC_ESTIMATE:
			case PHRASE_TRG_HDGCARDINAL:
			case PHRASE_HDGOCLOCK:
			case PHRASE_TRG_HDGOCLOCK:
			case PHRASE_TRG_HEIGHT:
			case PHRASE_TRG_NEAR:
			case PHRASE_TRG_PLACE:
			{
				if (!MessPtr->target)
				{
#ifdef	_SCAN_SCRIPT_
					INT3;
#endif
					phrase = PHRASE_NULL;
				}
			}
			break;
			case PHRASE_TRG_BOMBER2ACS:
			{
				if (!MessPtr->target2)
				{
#ifdef	_SCAN_SCRIPT_
					INT3;
#endif
					phrase = PHRASE_NULL;
				}
			}
			break;
			}
		}
	}
}

void	MESSAGE_STRUC::ProcessScript(int	scriptno)
{
#ifndef	NDEBUG
	_Radio.totmess++;
	messagecnt = _Radio.totmess;
#endif

	randomno = Math_Lib.rnd();

	ChooseScript(scriptno);
}
