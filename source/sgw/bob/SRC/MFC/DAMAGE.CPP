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
#include "MIG.H"
#include "DAMAGE.H"
#include "SAVEGAME.H"
#include "ANIMDATA.H"
#include	"WORLDINC.H"
#include	"BFNUMBER.H"
#include "PERSONS2.H"

#include	"BSTREAM.H"
#include	"SAVEGAME.H"
#include	"GROUPITT.H"
#include	"SHPINSTR.H"
#include	"3DCOM.H"
#include	"SHAPES.H"
#include	"REPLAY.H"
#include "RCHATTER.H"
#include "GLOBREFS.H"
#include "AI.H"
#include "PLANETYP.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

CDamage::CDamage(int sgt,int uid,CWnd* pParent )
	: RowanDialog(CDamage::IDD, pParent)
{
		specificelt=UniqueID(uid);
	SetProjSpecific(-1,sgt,uid);  
	Node_Data.CheckTargetLoaded(UniqueID(sgt));
	damagedelements=new DamageDef[100];
	numdamagedelts=Dead_Stream.DecodeDamage(UniqueID(sgt),damagedelements);
}

CDamage::~CDamage()
{
	delete [] damagedelements;
}

template<class C> int CDamage::BobFillCombo(C* combo)
{
	char*	fractionformat=":    %i/%i";
	int	line=0;
	int	selline=-1;
	internalUIDmax=0;
	CString	displayline;
	{
		info_itemS* p = *Persons2::SlowConvertPtrUID(UniqueID(wavenum));
		if (p->Status.size>=MOBILESIZE)
		{
			CString  str = GetShapeName(ShapeNum(p->shape.Evaluate()));
			if (str.IsEmpty() || str[0]=='_')
				str=GetTargName(UniqueID(wavenum));
			if (str.IsEmpty() || str[0]==0)
				str=RESSTRING(ASSET);
			displayline=str;
			int damagelevel=Node_Data[UniqueID(wavenum)].truestatus;
			int	members=(info_grndgrpPtr(*p)->inform);
			if (damagelevel>100)
				damagelevel=100;
			damagelevel=damagelevel*(members+6)*(members+6)/100;
			int deadmembers=6;
			for (;deadmembers*deadmembers<damagelevel;deadmembers++)
			{}
			displayline=RESSTRING(DAMAGED)+CSprintf(fractionformat,deadmembers-6,members);
		}
		else
		{
			{
			CString  str = GetShapeName(ShapeNum(p->shape.Evaluate()));
			if (str.IsEmpty() || str[0]=='_')
				str=GetTargName(UniqueID(wavenum));
			displayline=str;
			}
			if (damagedelements[0].loadedid==wavenum)
			{
				DeadStream::DeadBlockItterator itt(Dead_Stream.firstblock,UID_NULL);
				itt.SkipToItem(UniqueID(wavenum));
				int damagedeltc=0,totaleltc=0,damagedpoints=0;
				for (GroupItterator si(damagedelements[0].shape,&itt);si;si++)
					if (si.AnimDataMAD().itemstate>0)
					{
						if (si.DamageWeight()>IGNOREDAMAGEBELOWTHIS)
						{
							damagedeltc++;
							totaleltc++;
						}
						damagedpoints+=si.AnimDataMAD().itemstate*si.DamageWeight();
					}
					else
						if (si.DamageWeight()>IGNOREDAMAGEBELOWTHIS)
							totaleltc++;
				displayline+=CSprintf(fractionformat,damagedeltc,totaleltc);
			}
			else
			{
				int totaleltc=0;

				info_itemS* p = *Persons2::SlowConvertPtrUID(UniqueID(wavenum));
				if (p)
					for (GroupItterator si(ShapeNum(p->shape.Evaluate()));si;si++)
						if (si.DamageWeight()>IGNOREDAMAGEBELOWTHIS)
							totaleltc++;
				displayline+=CSprintf(fractionformat,0,totaleltc);

			}
		}
	}
	internalUIDList[internalUIDmax++]=UniqueID(wavenum);
	combo->AddString(displayline);
	if (groupnum==UID_NULL || groupnum==wavenum)
		selline=line;
	line++;
	info_itemS*	p;
	UniqueIDBand band;
	for (int i=CivilianBAND;i<WorldStuff::PITEMTABLESIZE;i++)
		if (	((p=Persons2::ConvertPtrUID(UniqueID(i)))!=NULL)
			&&	(p->SGT==wavenum && p->shape.Evaluate()!=EMPTY && p->shape.Evaluate()!=EMPTY2 &&p->Status.size<MOBILESIZE)
			&&	(band=Persons2::getbandfromUID(UniqueID(i)))!=0
			&&	band!=LandscapeBAND
			)
		{
			displayline=GetShapeName(ShapeNum(p->shape.Evaluate()))+" "+GetRelativeName(p->SGT,&p->World);
			int de=numdamagedelts;
			while(de-->0)
				breakif (damagedelements[de].loadedid==i);
			if (de>=0)
			{
				UniqueID startpoint=UID_NULL;
				UniqueID findpoint=(UniqueID)wavenum;
				{
					if (!DeadStream::MainWorldBand(UniqueID(i)))
						startpoint=findpoint;
					findpoint=damagedelements[de].memberid;
				}
				DeadStream::DeadBlockItterator itt(Dead_Stream.firstblock,startpoint);
				itt.SkipToItem(findpoint);

				int damagedeltc=0,totaleltc=0,damagedpoints=0;
				for (GroupItterator si(damagedelements[de].shape,&itt);si;si++)
					if (si.AnimDataMAD().itemstate>0)
					{
						if (si.DamageWeight()>IGNOREDAMAGEBELOWTHIS)
						{
							damagedeltc++;
							totaleltc++;
						}
						damagedpoints+=si.AnimDataMAD().itemstate*si.DamageWeight();
					}
					else
						if (si.DamageWeight()>IGNOREDAMAGEBELOWTHIS)
							totaleltc++;
				displayline+=CSprintf(fractionformat,damagedeltc,totaleltc);
			}
			else
			{
				int	totaleltc=0;
				info_itemS* p = *Persons2::SlowConvertPtrUID(UniqueID(i));
				if (p)
					for (GroupItterator si(ShapeNum(p->shape.Evaluate()));si;si++)
						if (si.DamageWeight()>IGNOREDAMAGEBELOWTHIS)
							totaleltc++;
				displayline+=CSprintf(fractionformat,0,totaleltc);


			}
			internalUIDList[internalUIDmax++]=UniqueID(i);
			combo->AddString(displayline);
			if (groupnum==i)
				selline=line;
			line++;
		}
	return selline;
}
#if defined(BOB_LINUX)
template<class L> void CDamage::BobFillList(L* l) { BobFillListT(l); }
#endif

void CDamage::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX,IDC_LIST_ELEMENTS,m_IDC_LIST_ELEMENTS);
	DDX_Control(pDX,IDC_COMBO_ELEMENTS,m_IDC_COMBO_ELEMENTS);
 	GETDLGITEM(IDC_COMBO_ELEMENTS)->SetIndex(BobFillCombo(GETDLGITEM(IDC_COMBO_ELEMENTS)));
	FillList();

}





void	CDamage::FillList()
{
	BobFillListT(GETDLGITEM(IDC_LIST_ELEMENTS));
}
template<class L> void CDamage::BobFillListT(L* l)
{
	l->Clear();
	int de=numdamagedelts;
	while(de-->0)
		breakif (damagedelements[de].loadedid==groupnum);

	if (de>=0)
	{
		int specificeltdamage=de;
		UniqueID startpoint=UID_NULL;
		UniqueID findpoint=(UniqueID)wavenum;
		if (wavenum!=groupnum)
		{
			if (!DeadStream::MainWorldBand(UniqueID(groupnum)))
				startpoint=findpoint;
			findpoint=damagedelements[specificeltdamage].memberid;
		}
		DeadStream::DeadBlockItterator itt(Dead_Stream.firstblock,startpoint);
		itt.SkipToItem(findpoint);
		l->AddColumn(TARGETFIELDWIDTH+50);
		l->AddColumn(50);
		for (GroupItterator si(damagedelements[specificeltdamage].shape,&itt);si;si++)
		{
			if (si.DamageWeight()>IGNOREDAMAGEBELOWTHIS && si.shape!=CTRPTC && si.shape!=CRKPTC)
			{
				l->AddString(GetShapeName(si.shape)+" "+GetEltDeltaName(si.delta),0);
				l->AddString(RESLIST(DAMAGESTAT_ALIVE,((MinAnimData&)si.AnimDataByte()).itemstate),1);
			}
		}
	}
	else
	{
		l->AddColumn(TARGETFIELDWIDTH+100);
		info_itemS* p = *Persons2::SlowConvertPtrUID(UniqueID(groupnum));
		if (p)
			if (p->Status.size>=MOBILESIZE)
			{
				EventVal& type=p->shape;
				int max=(info_grndgrpPtr(*p)->inform);
				for (int i=0;i<max;i++)
					l->AddString(GetShapeName(ShapeNum(type.Evaluate(i))),0);
			}
			else
				for (GroupItterator si(ShapeNum(p->shape.Evaluate()));si;si++)
				{
					if (si.DamageWeight()>IGNOREDAMAGEBELOWTHIS && si.shape!=CTRPTC && si.shape!=CRKPTC)
					{
						l->AddString(GetShapeName(si.shape)+" "+GetEltDeltaName(si.delta),0);
					}
				}

	}
}


BEGIN_MESSAGE_MAP(CDamage, CDialog)
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(CDamage, CDialog)
	ON_EVENT(CDamage, IDC_COMBO_ELEMENTS, 1 , OnTextChangedComboElements, VTS_BSTR VTS_I2)
END_EVENTSINK_MAP()

void CDamage::OnTextChangedComboElements(LPCTSTR text, short index) 
{
  	CRCombo* combo;
	combo=GETDLGITEM(IDC_COMBO_ELEMENTS);
	int comboindex = combo->GetIndex();	
		groupnum=internalUIDList[comboindex];
	m_pView->m_mapdlg.ResetIcon(UniqueID(groupnum));
	FillList();
}

void CDamage::OnSelectListElements(long row, long column) 
{
}

bool	FormationItem::EnoughDamage3D(ItemPtr currtarget)
{
	if (!currtarget)
		return	true;
	else
	if (currtarget->Status.size>=FORMATIONSIZE)
	{
		FormationItemPtr curr=*currtarget;
		if (curr->Status.deadtime && !curr->leader)
			return false;
		else
			return true;
	}
	else
	{
		UniqueID SGT=currtarget->SGT;
		if (SGT==UID_NULL)
			SGT=currtarget->uniqueID.count;
		ItemPtr	test=*Persons2::ConvertPtrUID(SGT);
		int	scan=-1;
		int	totaltokens=0,deadtokens=0;
		int	totalpoints=0,deadpoints=0;
		if (!test)
			return	false;
		else
		{
			do{
				totalpoints+=500;
				for (GroupItterator gi(test->shape,test->Anim);gi;gi++)
				{
					if (gi.AnimDataMAD().itemstate)
					{
						deadpoints+=gi.DamageWeight()*gi.AnimDataMAD().itemstate;
						if (gi.IsStoresToken())
							deadtokens++;
					}
					if (gi.IsStoresToken())
						totaltokens++;
				}
				while (++scan<IllegalSepID)
				{
					if (scan<WayPointBAND || scan>=WayPointBANDEND) 
						if ((test=*Persons2::ConvertPtrUID(UniqueID(scan)))!=NULL)
							if (test->SGT==SGT && test->shape!=EMPTY)
								if (Persons2::getbandfromUID(UniqueID(scan))!=BritAAASiteBAND)
									break;
				}
			}while (scan<IllegalSepID);
			if (totaltokens)
				if (totaltokens*2<deadtokens*3)
					return true;
				else
					return false;
			else
				if (totalpoints<deadpoints)
					return true;
				else
					return false;

		}


	}
}
ItemPtr	FormationItem::SelectTarget(ItemPtr currtarget,int* selectedelt,int counter )
{
	ItemPtr rv=NULL;
	if (currtarget)
		if (currtarget->Status.size>=FORMATIONSIZE)
		{
			FormationItemPtr curr=*currtarget;
			while (curr->leader)
				curr=curr->Leader();
			rv=curr;
			if (rv && selectedelt)
				*selectedelt=counter;
		}
		else
		{
			UniqueID SGT=currtarget->SGT;
			if (SGT==UID_NULL)
				SGT=currtarget->uniqueID.count;
			
			int damage=0,livetokens=0;
			if (currtarget->shape==EMPTY)
				damage=1000;
			else
				for (GroupItterator gi(currtarget->shape,currtarget->Anim);gi;gi++)
					if (gi.AnimDataMAD().itemstate)
						damage+=gi.DamageWeight()*gi.AnimDataMAD().itemstate;
					else
						if (gi.IsStoresToken())
							livetokens++;
			if (damage-livetokens*100<700)
				rv=currtarget;
			else
			{
				ItemPtr	test=*Persons2::ConvertPtrUID(SGT);
				int	lowestdamage=900;
				int	scan=-1;
				if (test)
					do{
						damage=0;livetokens=0;

						if (currtarget->shape==EMPTY)
							damage=1000;
						else
							for (GroupItterator gi(test->shape,test->Anim);gi;gi++)
							{
								if (gi.AnimDataMAD().itemstate)
									damage+=gi.DamageWeight()*gi.AnimDataMAD().itemstate;
								else
									if (gi.IsStoresToken())
										livetokens++;
							}
						if (damage-livetokens*200<lowestdamage)
						{
							rv=test;
							lowestdamage=damage-livetokens*200;
						}
						while (++scan<IllegalSepID)
						{
							if (scan<WayPointBAND || scan>=WayPointBANDEND)
								if ((test=*Persons2::ConvertPtrUID(UniqueID(scan)))!=NULL)
									if (test->SGT==SGT && test->shape!=EMPTY)
										break;
						}
					}while (scan<IllegalSepID);
			}
			if (rv && selectedelt)
				*selectedelt=SelectElement(rv,counter);
		}
	if(!rv)
		return currtarget;
	return	rv;
}

bool	FormationItem::SelectedElement(ItemPtr currtarget,int counter ,Coords3D* coords )
{
	if (currtarget->shape==EMPTY)
		return false;
	else
	if (currtarget->Status.size>=FORMATIONSIZE)
	{
		FormationItemPtr curr=*currtarget;
		int count=counter;
		if (count)
		{
			if (curr->Leader())
			{
				count--;
				curr=curr->Leader();
			}
			while (count)
			{
				if (curr->follower)
					curr=curr->Follower();
				else
					if (curr->Leader())
						curr=curr->Leader();
				count--;
			}
		}
		*coords=curr->World;
		return (curr->Status.deadtime==0);
	}
	else
	{
		GroupItterator gi(currtarget->shape,currtarget->Anim);
		for (;counter;gi++,counter--)
		{}	
		*coords=gi.delta;
		*coords+=currtarget->World;
		return gi.AnimDataMAD().itemstate!=DEAD;
	}
}

int		FormationItem::SelectElement(ItemPtr currtarget,int counter )
{
	const int maxscores=40;
	UByte scores[maxscores];
	int	slot=0;
	if (currtarget)
	{
		if (currtarget->Status.size>=FORMATIONSIZE)
			return counter;
		for (GroupItterator gi(currtarget->shape,currtarget->Anim);gi&&slot<maxscores;gi++,slot++)
		{
			if (gi.AnimDataMAD().itemstate!=ALIVE)
				if (gi.AnimDataMAD().itemstate!=DEAD)
					scores[slot]=2+gi.DamageWeight()/(gi.AnimDataMAD().itemstate+1);
				else
					scores[slot]=2;
			else
				if (gi.IsStoresToken())
					scores[slot]=255;
				else
					scores[slot]=2+gi.DamageWeight();
		}
		int	bestslot=0;
		counter++;
		while (--counter>-1)
		{
			int	bestscore=0;

			for (int sl=0;sl<slot;sl++)
				if (scores[sl]>bestscore)
				{
					bestslot=sl;
					bestscore=scores[sl];
				}
			if (bestscore==1)
				scores[bestslot]=0;
			else
				scores[bestslot]=1;
		}
		return bestslot;
	}
	else
		return	-1;

}

void	GroupItterator::InitGroupFields()
{
	ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(group);

	baseanimdata = animdata;
	noelements = 0;
	totalpoints = 0;
	hitlimit = false;
	status = 0;


	if (SHAPESTUFF.GetShapeScale(sdptr)==SHP_GRP)
	{
		UByteP			instr_ptr;
		DOGROUP_PTR		ptr;
		SWord			instruction;


		instr_ptr = (UByteP)sdptr + sdptr->liveshpref;

		forever
		{
			instruction = *instr_ptr;
			instr_ptr++;

			if (instruction == dogroupno)
			{
				ptr = (DOGROUP_PTR) instr_ptr;

				if (!noelements)
				{
					shape = (ShapeNum) ptr->shapenum;

					delta.X = ptr->xoffset;
					delta.Y = ptr->yoffset;
					delta.Z = ptr->zoffset;

					grpindexer = basegrpindexer = (char*)instr_ptr;
					
					if (animdata != NULL)
					{
						MinAnimData*	mad = (MinAnimData*) animdata;
						status = mad->itemstate;
						deadittfirstbyteptr=&animdata[0];
					}
					percentdamage=ptr->element_number;
				}

				totalpoints += ptr->element_number;
				noelements++;

				instr_ptr += sizeof(DOGROUP);
			}
			else
				break;
		}
		if (noelements<2)
			hitlimit=true;
	}
	else
	{
		delta.X=delta.Y=delta.Z=0;
		shape=group;
		noelements=1;
		totalpoints=100;
		if (animdata != NULL)
		{
			MinAnimData*	mad = (MinAnimData*) animdata;
			status = mad->itemstate;

			deadittfirstbyteptr=&animdata[0];
		}
		percentdamage=300;

	}
}

int	GroupItterator::NumElts()
{
	return(noelements);
}

int	GroupItterator::EltAnimDataSize()
{
	return(SHAPE.GetAnimDataSize(shape));

	return(0);
}

bool	GroupItterator::NextElement()
{
	if (!hitlimit)
	{
		DOGROUP_PTR		ptr;
		UByteP			instr_ptr;
		SWord			instruction;

		instr_ptr = (UByteP)grpindexer;
		instr_ptr += sizeof(DOGROUP);

		instruction = *instr_ptr;
		if (instruction == dogroupno)
		{
			ShapeNum	newshp;

			instr_ptr++;

			ptr = (DOGROUP_PTR) instr_ptr;

			newshp = (ShapeNum) ptr->shapenum;

			if (animdata != NULL)
			{
				animdata += SHAPE.GetElementAnimOffset(shape);
			 
				status = ((MinAnimData*)animdata)->itemstate;
				deadittfirstbyteptr=&animdata[0];
			}

			shape = newshp;

			delta.X = ptr->xoffset;
			delta.Y = ptr->yoffset;
			delta.Z = ptr->zoffset;

			percentdamage = ptr->element_number;

			grpindexer = (char*)instr_ptr;

			return(true);
		}
		else
			hitlimit = true;
	}

	return(false);
}

bool	GroupItterator::IsStoresToken()
{
	if (shape==group) return false;	
	return (((DOGROUP_PTR)grpindexer)->tokenflag >= GRP_TKN_INVIS_DEP);
}

int		GroupItterator::DamageWeight()
{
	return(percentdamage);
}

int		GroupItterator::MaxDamagePoints()
{
	return(totalpoints);
}

UByte&	GroupItterator::AnimDataByte()
{
	if (deadittfirstbyteptr)
		return	*deadittfirstbyteptr;
	else
		_Error.EmitSysErr(__FILE__": deadittfirstbyteptr is bollocks!");

static	UByte	retval = 0;

	return retval;
}
MinAnimData&	GroupItterator::AnimDataMAD()	
{return	(MinAnimData&) AnimDataByte();}

int		GroupItterator::EltLauncherDataSize(animptr&	adptr)
{
	if (adptr != NULL)
	{
		MinAnimData*	mad = (MinAnimData*) adptr;

		return(mad->nolaunchers * sizeof(DOLAUNCHER)+sizeof(MinAnimData));
	}

	return(0);
}

int		GroupItterator::PostLauncherDataSize()
{
	return(EltAnimDataSize()-EltLauncherDataSize(animdata));
}

char*	GroupItterator::PostLauncherDataLoc()
{
	if (animdata != NULL)
	{
		animptr	newanimdata = animdata;

		newanimdata += EltLauncherDataSize(newanimdata);

		return((char*)&newanimdata);
	}

	return(0);
}

void	GroupItterator::ResetLaunchers()
{
	if (animdata != NULL)
	{
		MinAnimData*	madold = (MinAnimData*) animdata;

		UByte	oldinvisible = madold->IsInvisible;

		SHAPE.InitGlobalItem();
		SHAPE.InitItemAnim(animdata,shape);

		madold->IsInvisible = oldinvisible;
	}
}
