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
#include	<stdio.h>
#include	<stdlib.h>
#define F_GRAFIX
#define F_SOUNDS
#define F_BATTLE
	#include	"MYERROR.H"

	#include	"FILEMAN.H"
	#include	"MYANGLES.H"
	#include	"WORLDINC.H"
	#include	"ANIMDATA.H"

	#include	"SHPINSTR.H"
	#include	"IMAGEMAP.H"
	#include	"SHAPES.H"

	#include	"SHAPENUM.G"
	#include	"HARDPASM.H"
	#include	"BITFIELD.H"

	shapestuff	SHAPESTUFF;

#ifndef	NDEBUG
#endif


#if	DEBUGGING

	const char *inststr[dosetglassrangeno+1] =
				{
				{"garbage"},
				{"dopointno"},
				{"dopolygonno"},
				{"dosetlcno"},
				{"dosetcolourno"},
				{"dolineno"},
				{"doretno"},
				{"doifcrossno"},
				{"dogosubno"},
				{"doifeqno"},
				{"doifneno"},
				{"donopno"},
				{"dogroupno"},
				{"dogotono"},
				{"doendno"},
				{"dowindowdialno"},
				{"doattitudeno"},
				{"dodotno"},
				{"doscalesizeno"},
				{"dogunsightno"},
				{"dowheelsprayno"},
				{"doifbrightno"},
				{"doquikpolyno"},
				{"dofadeenvelopeno"},
				{"dowhiteoutno"},
				{"donpointsno"},
				{"don4cmpntsno"},
				{"do4cmpntno"},
				{"dondupvecno"},
				{"dondeltapointsno"},
				{"dodrawsunno"},
				{"dosetcolour256no"},
				{"doswitchno"},
				{"dosetcolourallno"},
				{"dopoint2xno"},
				{"do4cmpt2xno"},
				{"doifcaseno"},
				{"donincpntsno"},
				{"dotransparentonno"},
				{"dotransparentoffno"},
				{"dosphereno"},
				{"dosmokedonno"},
				{"dosmokedoffno"},
				{"donormalno"},
				{"dosmoothpolyno"},
				{"dovectorno"},
				{"dotransformlightno"},
				{"dolshadeonno"},
				{"dorelpolyno"},
				{"donspheresno"},
				{"donspheresimapdno"},
				{"doweaponoffno"},
				{"dodrawreflectpolyno"},
				{"doresetanimno"},
				{"docaptureno"},
				{"dosetcolourhno"},
				{"doquiksmoothpolyno"},
				{"doreposno"},
				{"dodepthcolourno"},
				{"dodepthpolyno"},
				{"doimagemapno"},
				{"docreateipolyno"},
				{"docreateivertno"},
				{"dodrawipolyno"},
				{"docopyivertno"},
				{"dosmthrelpolyno"},
				{"doquikrelpolyno"},
				{"donsubsno"},
				{"dobitsofffxno"},
				{"doondamagedno"},
				{"dosetmipmapno"},
				{"donvecno"},
				{"donextvecno"},
				{"donpoint2xno"},
				{"dummyentry"},
				{"docallshapeno"},
				{"dosmokepntno"},
				{"dobitsoffno"},
				{"doplumepntno"},
				{"doisphereno"},
				{"dosetaniipolyno"},
				{"dodrawipolysno"},
				{"domappolyno"},
				{"dosetmapmapno"},
				{"do3dbreakno"},
				{"docylinderno"},
				{"dontpointsno"},
				{"dosetmapoffno"},
				{"dosetmappingplanerno"},
				{"dosetmappingtanno"},
				{"dosmktrailno"},
				{"dooffsetpntno"},
				{"doicylinderno"},
				{"drawbetween"},
				{"docreatebumppolyno"},
				{"docopybvertno"},
				{"dodrawbpolyno"},
				{"dodrawrpoly"},
				{"dodrawopoly"},
				{"dorealisphereno"},
				{"dolauncherno"},
				{"dodialno"},
				{"docompassno"},
				{"doiswitchno"},
				{"doinclnno"},
				{"doanimationno"},
				{"docollisionno"},
				{"doeffectno"},
				{"dodamageno"},
				{"dodrawstationno"},
				{"docaserangeno"},
				{"doifpilotedno"},
				{"donivertsno"},
				{"dotrifanno"},
				{"dotrizagno"},
				{"dotrifanflatno"},
				{"dotrizagflatno"},
				{"dostretchpointno"},
				{"dostretchmapno"},
				{"doflipvectorno"},
				{"doflipnvecno"},
				{"domorphpointno"},
				{"domorphnpointsno"},
				{"douserealtimeno"},
				{"dotimerphaseno"},
				{"dobloblineno"},
				{"dowheeldamageno"},
				{"dolightno"},
				{"lightdatano"},
				{"dolighttimerno"},
				{"dodigitdialno"},
				{"donianimvertsno"},
				{"dosetluminosityno"},
				{"dobitsoffcockno"},
				{"domorphsphereno"},
				{"domorphsphereimapdno"},
				{"doheathazeno"},
				{"doifhard3dno"},
				{"domorphnsphrsno"},
				{"domorphnsphrsimapdno"},
				{"dosetglassrangeno"}
				};
#endif

#ifdef	_SHAPEBUG_
static	FILE*	fpdeb = NULL;
#endif

shapestuff::shapestuff()
{
	settable();

	shapetable = new fileblockptr[list_size = ShapeNumMAX];
	gsnf=0;
	glob_list = &gsnf;

	for (list_index=ShapeNumMIN;list_index<ShapeNumMAX;list_index++)
	{
		shapetable[list_index]=NULL;
		*glob_list %= (ShapeNum)list_index;
	}

	list_index = 0;

#ifdef	_SHAPEBUG_
	fpdeb = fopen("shpbug.txt","wt");
#endif
}

shapestuff::~shapestuff()
{
	UWord	index;

	delete fixuptable;

	for(index=0;index<list_size;index++)
		if(shapetable[index]!=NULL)
		{
#ifdef	_SHAPEBUG_
			fprintf(fpdeb,"DEL: %d\n",index+DIR_SHAPES);
#endif
			delete shapetable[index];
			shapetable[index]=NULL;
		}
			
	delete shapetable;

#ifdef	_SHAPEBUG_
	fclose(fpdeb);
#endif
}

void shapestuff::AddShapesToGlobList(ShapeNumField* reqdshps)
{
	UWord		new_shps;

	for(new_shps=0;new_shps<reqdshps->MAX;new_shps++)
	{
		if ((*reqdshps)[(ShapeNum)new_shps])
			*glob_list|=(ShapeNum)new_shps;
	}
}

void shapestuff::LoadRequiredShapes()
{
	int		index_list;
	Bool	loadedthistime;

	do
	{
		loadedthistime = FALSE;

		for(index_list=ShapeNumMIN;index_list<ShapeNumMAX;index_list++)
		{
			if ((*glob_list)[(ShapeNum)index_list])
				if(LoadShape((ShapeNum)index_list))
					loadedthistime = TRUE;
		}
	}
	while(loadedthistime);
}

Bool shapestuff::LoadShape(ShapeNumber shape_number)
{
	Bool ret_val = FALSE;

	if (!shape_number)
	{
		shape_number=EMPTY;
		INT3;
	}

	if(shapetable[shape_number]==NULL)
	{
		FileNum	shapefile = FileNum(shape_number + DIR_SHAPES);

#ifdef	_SHAPEBUG_
		fprintf(fpdeb,"GET: %d\n",shape_number+DIR_SHAPES);
#endif
		ShapeFixing = (ShapeNum)shape_number;
		shapetable[shape_number] = new fileblock(shapefile,&shapestuff::FixupShapeFile);
		ret_val = TRUE;
	}
	return(ret_val);
}

void shapestuff::UnLoadRequiredShapes()
{
	int	index_list;

	for(index_list=ShapeNumMIN;index_list<ShapeNumMAX;index_list++)
	{
		if ((*glob_list)[(ShapeNum)index_list])
		{
			UnLoadShape((ShapeNum)index_list);
			*glob_list %= (ShapeNum)index_list;
		}
	}
}

void shapestuff::UnLoadShape(ShapeNumber shape_number)
{
	if (	shape_number
		&&	(shapetable[shape_number]!=NULL)	)
	{
#ifdef	_SHAPEBUG_
		fprintf(fpdeb,"DEL: %d\n",shape_number+DIR_SHAPES);
#endif
		delete shapetable[shape_number];
		shapetable[shape_number]=NULL;
	}
}

ShapeDescPtr shapestuff::GetShapePtr(ShapeNumber shape_number)
{
	UByte	*tmp;

	if (!shape_number)
	{
		shape_number=EMPTY;
		INT3;
	}

	if(shapetable[shape_number]==NULL)
	{
		*glob_list |= (ShapeNum)shape_number;
		(void )LoadShape(shape_number);
	}

	tmp = (UByte *)getdata(shapetable[shape_number]);

	tmp +=2;

	return((ShapeDescPtr )tmp);
}

ULong	shapestuff::GetShapeStrength(ShapeNumber shape_number)
{
	ShapeDescPtr	header_ptr;

	header_ptr = GetShapePtr(shape_number);

 	return(header_ptr->RealVulnerability);
}

ULong	shapestuff::GetShapeDamageType(ShapeNumber shape_number)
{
	ShapeDescPtr	header_ptr;

	header_ptr = GetShapePtr(shape_number);

 	return(header_ptr->RealDamageType);			
}

ULong	shapestuff::GetShapeDamageStrength(ShapeNumber shape_number)
{
	ShapeDescPtr	header_ptr;

	header_ptr = GetShapePtr(shape_number);

 	return(header_ptr->RealDamageStrength);
}

void shapestuff::FixupShape(UByte *shapeptr)
{
	ShapeDescPtr	header_ptr;
	ULong	datalength;

	datalength = (*(UWord *)shapeptr)-2;

	shapeptr += 2;
	header_ptr = (ShapeDescPtr) shapeptr;

	shapeptr+=sizeof(ShapeDesc );

	datalength-=sizeof(ShapeDesc );

	FixInstrData(shapeptr,datalength);
}

void	shapestuff::FixupShapeFile(void*	&dataarea,ULong&	datalengthin)
{
	SHAPESTUFF.shp_base_ptr = (UByte *)dataarea;
	SHAPESTUFF.FixupShape((UByte*) dataarea);
}

void shapestuff::FixHeaderData(ShapeDescPtr shapeptr)
{
}

static	int	lastinstr=0;
static	int	instrcnt = 0;
static	int	debugcnt = 0;				

void shapestuff::FixInstrData(UByte *& ptr, ULong& datalen)
{
	UWord 	instr,
			size;

	instr = 0;
	lastinstr = 0;
	instrcnt = 0;

	while(datalen)
	{

		if(((instr = (UWord )*ptr)>dosetglassrangeno)||(instr==0))
		{
			_Error.EmitSysErr(__FILE__":Bad instruction in shape(%d), line: %d, last: %s\n",ShapeFixing,instrcnt,inststr[lastinstr]);
		}
		else
		{
			instrcnt++;
			lastinstr = instr;
		}

		ptr++;
		forwardref = FALSE;

		(this->*(fixuptable[instr].fixrtn)) (ptr,datalen);

		if (getenv("BOB_OPCENSUS")) {
			static unsigned mirr=0, refl=0, shapes=0, total=0;
			total++;
			if (instr==(UWord)docreatemirrorno) { mirr++;
				fprintf(stderr,"[opcensus] docreatemirror IN SHAPE %d (instr #%d)\n",
				        (int)ShapeFixing, instrcnt); fflush(stderr); }
			if (instr==(UWord)dodrawreflectpolyno) { refl++;
				fprintf(stderr,"[opcensus] dodrawreflectpoly IN SHAPE %d (instr #%d)\n",
				        (int)ShapeFixing, instrcnt); fflush(stderr); }
			if (total==1 || (total % 50000)==0)
				fprintf(stderr,"[opcensus] %u instructions walked (shape %d): docreatemirror=%u dodrawreflectpoly=%u\n",
				        total, (int)ShapeFixing, mirr, refl), fflush(stderr);
			(void)shapes;
		}
		ptr += (size = fixuptable[instr].skipsize);

		datalen -= (size+1);
	}
}

void shapestuff::FixupStubb(UByte *&dataptr,ULong &datalen)
{

}

void shapestuff::FixupPolygon(UByte *&dataptr,ULong &datalen)
{
	ULong size;

	DOPOLYGON_PTR ptr = (DOPOLYGON_PTR)dataptr;

	size = ((UWord )ptr->edges)*sizeof(UWord);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupSmoothPoly(UByte *&dataptr,ULong &datalen)
{
	ULong size;

	DOSMOOTHPOLY_PTR ptr = (DOSMOOTHPOLY_PTR)dataptr;

	size = ((UWord )ptr->edges)*sizeof(UWord);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupCreateIPoly(UByte *&dataptr,ULong &)
{
	DOCREATEIPOLY_PTR	ptr = (DOCREATEIPOLY_PTR )dataptr;

	Image_Map.AddImageMapToGlbList((UWord)ptr->image_no);
}

void shapestuff::FixupCreateBPoly(UByte *&dataptr,ULong &)
{
	DOCREATEBUMPPOLY_PTR	ptr =
		(DOCREATEBUMPPOLY_PTR )dataptr;

	Image_Map.AddImageMapToGlbList((UWord)ptr->image_no);
	Image_Map.AddImageMapToGlbList((UWord)ptr->bump_no);
}

void shapestuff::FixupDrawCloud(UByteP& dataptr,ULong& )
{

}

void shapestuff::FixupDoGroup(UByte *&dataptr,ULong &)
{
	DOGROUP_PTR	ptr = (DOGROUP_PTR )dataptr;

	*glob_list|=(ShapeNum)ptr->shapenum;
}

void shapestuff::FixupDoNPoints(UByte *&dataptr,ULong &datalen)
{
	ULong	size;

	DONPOINTS_PTR ptr = (DONPOINTS_PTR )dataptr;

	size = sizeof(NNEXT)*(ptr->vertex_count);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoNTPoints(UByte *&dataptr,ULong &datalen)
{
	ULong	size;

	DONTPOINTS_PTR ptr = (DONTPOINTS_PTR )dataptr;

	size = sizeof(NEXTT)*(ptr->count);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupGoto(UByte *&dataptr, ULong &)
{
	SLong	new_off;
	UWord	old_off;

	UByte	*temp;

	DOGOTO_PTR	ptr = (DOGOTO_PTR)dataptr;

	old_off = ptr->offset;

	temp = shp_base_ptr + old_off;

	new_off = temp - dataptr;

	if (forwardref)
	{
		if (	(new_off > 65536)
			||	(new_off < 2)	)
			_Error.EmitSysErr(__FILE__":Bollocks offset!! (%d), shape %d,(%d --> %s)[%d]",new_off,ShapeFixing,instrcnt,inststr[lastinstr],debugcnt);
	}
	else
	{
		if (	(new_off > 32767)
			||	(new_off < -32768)	)
			_Error.EmitSysErr(__FILE__":Bollocks offset!! (%d), shape %d,(%d --> %s)[%d]",new_off,ShapeFixing,instrcnt,inststr[lastinstr],debugcnt);
	}


	ptr->offset = new_off;
}

void shapestuff::FixupBitsOff(UByte *&dataptr, ULong&)
{
	SWord	new_off,
			old_off;

	UByte	*temp;

	DOBITSOFF_PTR ptr = (DOBITSOFF_PTR)dataptr;

	old_off = ptr->dam1offset;

	if (old_off)
	{
		temp = shp_base_ptr + old_off;

		new_off = temp - dataptr;

		ptr->dam1offset = new_off - sizeof(DOBITSOFF);
	}

	old_off = ptr->dam2offset;

	if (old_off)
	{
		temp = shp_base_ptr + old_off;

		new_off = temp - dataptr;

		ptr->dam2offset = new_off - sizeof(DOBITSOFF);
	}

	old_off = ptr->deadoffset;
	if (old_off > 0)
	{
		temp = shp_base_ptr + old_off;

		new_off = temp - dataptr;

		ptr->deadoffset = new_off - sizeof(DOBITSOFF);
	}
}

void shapestuff::FixupBitsOffCock(UByte *&dataptr, ULong&)
{
	SWord	new_off,
			old_off;

	UByte	*temp;

	DOBITSOFFCOCK_PTR ptr = (DOBITSOFFCOCK_PTR)dataptr;

	old_off = ptr->offset;

	if (old_off)
	{
		temp = shp_base_ptr + old_off;

		new_off = temp - dataptr;

		ptr->offset = new_off;
	}
}

void shapestuff::FixupDrawBetween(UByte *&dataptr, ULong &)
{
	SLong	new_off;
	UWord	old_off;

	UByte	*temp;

	DRAWBETWEEN_PTR	ptr = (DRAWBETWEEN_PTR)dataptr;

	old_off = ptr->offset;

	temp = shp_base_ptr + old_off;

	new_off = temp - dataptr;
	if (new_off < 0)
		_Error.EmitSysErr(__FILE__":Draw-Between offset is negative!!");

	ptr->offset = new_off;
}

void shapestuff::FixupIfCross(UByte *&dataptr, ULong &)
{
	SWord	new_off,
			old_off;

	UByte	*temp;

	DOIFCROSS_PTR ptr = (DOIFCROSS_PTR)dataptr;

	old_off = ptr->offset;

	temp = shp_base_ptr + old_off;

	new_off = temp - dataptr;

	ptr->offset = new_off;
}

void shapestuff::FixupDoNSubs(UByte *&dataptr, ULong &datalen)
{
	UWord	counter;

	DONSUBS_PTR ptr = (DONSUBS_PTR)dataptr;

	datalen-=sizeof(DONSUBS);

	dataptr+=sizeof(DONSUBS);

	forwardref = TRUE;

	for(counter=0;counter<ptr->count;counter++)
	{
		debugcnt = counter;
		FixupGoto(dataptr,datalen);

		dataptr += sizeof(DOGOTO);
		datalen -= sizeof(DOGOTO);
	}
}

void shapestuff::FixupNPoint2X(UByte *&dataptr, ULong &datalen)
{
	ULong	size;

	DONPOINT2X_PTR ptr = (DONPOINT2X_PTR)dataptr;

	size = ptr->count * sizeof(NNEXT2X);

	dataptr+=size;

	datalen-=size;
}

void shapestuff::FixupNVec(UByte *&dataptr, ULong &datalen)
{
	ULong size;

	DONVEC_PTR ptr = (DONVEC_PTR)dataptr;

	size = ptr->count * sizeof(NEXTVEC);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupNAnimVec(UByte *&dataptr, ULong &datalen)
{
	ULong size;

	DONANIMVEC_PTR ptr = (DONANIMVEC_PTR)dataptr;

	size = ptr->count * sizeof(NEXTVEC);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoRelpoly(UByte *&dataptr, ULong &datalen)
{
	ULong size;

	UWord counter;

	DORELPOLY_PTR ptr = (DORELPOLY_PTR)dataptr;

	counter = ((UWord )ptr->edges)-1;

	size = counter * sizeof(SWord);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupIfCase(UByte *&dataptr, ULong &datalen)
{
	UWord	counter;

	DOIFCASE_PTR ptr = (DOIFCASE_PTR)dataptr;

	datalen-=sizeof(DOIFCASE);

	dataptr+=sizeof(DOIFCASE);

	for(counter=0;counter<(UWord )ptr->count;counter++)
	{
		FixupGoto(dataptr,datalen);

		dataptr += sizeof(DOGOTO);
		datalen -= sizeof(DOGOTO);
	}
}

void shapestuff::FixupDoCollision(UByte *&dataptr, ULong &datalen)
{
	UWord	counter;
	SWord	oldoff,
			newoff;
	UByteP	temp;


	DOCOLLISION_PTR ptr = (DOCOLLISION_PTR)dataptr;

	oldoff = ptr->fail;

	if (oldoff)
	{
		temp = shp_base_ptr + oldoff;
		newoff = temp - dataptr;

		ptr->fail = newoff;
	}
}

void shapestuff::FixupDoCaseRange(UByte *&dataptr, ULong &datalen)
{
	UWord	counter;
	SLong	oldoff,
			newoff;
	UByteP	temp;
	UByteP	temp2;
	int		temp3;
	SLong	sizepoo;

	DOCASERANGE_PTR ptr = (DOCASERANGE_PTR)dataptr;

	sizepoo = sizeof(DOCASERANGE);
	sizepoo += ptr->nofields*2*sizeof(UWord);

	temp = (UByteP)ptr + sizeof(DOCASERANGE);
	oldoff = ptr->failjump;
	temp2 = shp_base_ptr + oldoff;
	newoff = temp2 - dataptr;
	ptr->failjump = newoff;

	for(counter=0; counter < ptr->nofields;counter++)
	{
		temp += sizeof(UWord);

		oldoff = *((UWord*)temp);	
		temp2 = shp_base_ptr + oldoff;
		newoff = temp2 - dataptr;

		*((SWord*)temp) = newoff;
		temp += sizeof(UWord);
	}

	dataptr += sizepoo;
	datalen -= sizepoo;

}

void shapestuff::FixupDoIfPiloted(UByte *&dataptr, ULong &datalen)
{
	SWord	oldoff,
			newoff;
	UByteP	temp;


	DOIFPILOTED_PTR ptr = (DOIFPILOTED_PTR)dataptr;

	oldoff = ptr->offset;

	temp = shp_base_ptr + oldoff;
	newoff = temp - dataptr;

	ptr->offset = newoff;
}

void shapestuff::FixupDoDrawIPoly(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	UWord counter;

	DODRAWIPOLY_PTR ptr = (DODRAWIPOLY_PTR)dataptr;

	counter = ptr->nopoints;

	size = counter * sizeof(SWord);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoNIVerts(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	UWord counter;

	DONIVERTS_PTR ptr = (DONIVERTS_PTR)dataptr;

	counter = ptr->count;

	size = counter * sizeof(NEXTMAP);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoTriFan(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	UWord counter;

	DOTRIFAN_PTR ptr = (DOTRIFAN_PTR)dataptr;

	counter = ptr->edges;

	size = counter * sizeof(UByte);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoTriZag(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	UWord counter;

	DOTRIZAG_PTR ptr = (DOTRIZAG_PTR)dataptr;

	counter = ptr->edges;

	size = counter * sizeof(UByte);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoTriFanFlat(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	UWord counter;

	DOTRIFANFLAT_PTR ptr = (DOTRIFANFLAT_PTR)dataptr;

	counter = ptr->edges;

	size = counter * sizeof(UByte);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoTriZagFlat(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	UWord counter;

	DOTRIZAGFLAT_PTR ptr = (DOTRIZAGFLAT_PTR)dataptr;

	counter = ptr->edges;

	size = counter * sizeof(UByte);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoTimerPhase(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	DOTIMERPHASE_PTR ptr = (DOTIMERPHASE_PTR)dataptr;
	TPHASESTEP_PTR ptr2;
	UWord	oldoff,
			newoff;
	UByteP	temp;
	UByteP	temp2;
	int		temp3;
	int		counter;

	size = sizeof(DOTIMERPHASE);
	temp = dataptr;
	temp += size;

	ptr2 = (TPHASESTEP_PTR) temp;

	for(counter=0; counter < ptr->nophases; counter++)
	{
		oldoff = ptr2->objjump;

		temp2 = shp_base_ptr + oldoff;
		newoff = temp2 - dataptr;

		ptr2->objjump = newoff;
		ptr2++;
	}

	size += (ptr->nophases * sizeof(TPHASESTEP));

	dataptr += size;
	datalen -= size;
}

void shapestuff::FixupDoAbsTimerPhase(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	DOABSOLUTETIMERPHASE_PTR ptr = (DOABSOLUTETIMERPHASE_PTR)dataptr;
	TPHASESTEP_PTR ptr2;
	UWord	oldoff,						
			newoff;
	UByteP	temp;
	UByteP	temp2;
	int		temp3;
	int		counter;

	size = sizeof(DOABSOLUTETIMERPHASE);
	temp = dataptr;
	temp += size;

	ptr2 = (TPHASESTEP_PTR) temp;

	for(counter=0; counter < ptr->nophases; counter++)
	{
		oldoff = ptr2->objjump;

		temp2 = shp_base_ptr + oldoff;
		newoff = temp2 - dataptr;

		ptr2->objjump = newoff;
		ptr2++;
	}

	size += (ptr->nophases * sizeof(TPHASESTEP));

	dataptr += size;
	datalen -= size;
}

void shapestuff::FixupDoMorphNPoints(UByte *&dataptr, ULong &datalen)
{
	ULong size;

	DOMORPHNPOINTS_PTR ptr = (DOMORPHNPOINTS_PTR)dataptr;

	size = sizeof(DOMORPHNPOINTS) + (ptr->nopoints * sizeof(MORPHNNEXT));

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoNiAnimVerts(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	UWord counter;

	DONIANIMVERTS_PTR ptr = (DONIANIMVERTS_PTR)dataptr;

	counter = ptr->count;

	size = counter * sizeof(NEXTMAP);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoIfHard3d(UByte *&dataptr, ULong &datalen)
{
	SWord	oldoff,
			newoff;
	UByteP	temp;

	DOIFHARD3D_PTR ptr = (DOIFHARD3D_PTR)dataptr;

	oldoff = ptr->offset;

	temp = shp_base_ptr + oldoff;
	newoff = temp - dataptr;

	ptr->offset = newoff;
}

void shapestuff::FixupDoMorphNSphrs(UByte *&dataptr, ULong &datalen)
{
	ULong size;

	DOMORPHNSPHRS_PTR ptr = (DOMORPHNSPHRS_PTR)dataptr;

	size = sizeof(DOMORPHNSPHRS) + (ptr->count * sizeof(MORPHSPHNEXT));

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoMorphNSphrsImapd(UByte *&dataptr, ULong &datalen)
{
	ULong size;

	DOMORPHNSPHRSIMAPD_PTR ptr = (DOMORPHNSPHRSIMAPD_PTR)dataptr;

	Image_Map.AddImageMapToGlbList((UWord)ptr->imagemap);

	size = sizeof(DOMORPHNSPHRSIMAPD) + (ptr->count * sizeof(MORPHSPHNEXT));

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoGunSight(UByte *&dataptr, ULong &datalen)
{
	ULong size;

	DOGUNSIGHT_PTR ptr = (DOGUNSIGHT_PTR)dataptr;

	size = ptr->nopoints * sizeof(UByte);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoIfBright(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	SWord	oldoff,
			newoff;
	UByteP	temp;

	DOIFBRIGHT_PTR ptr = (DOIFBRIGHT_PTR)dataptr;

	oldoff = ptr->offset;
	temp = shp_base_ptr + oldoff - sizeof(DOIFBRIGHT);
	newoff = temp - dataptr;

	ptr->offset = newoff;

	size = (ptr->nopoints * sizeof(UWord));

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoNDeltaPoints(UByte *&dataptr,ULong &datalen)
{
	DONDELTAPOINTS_PTR ptr = (DONDELTAPOINTS_PTR )dataptr;
	ULong	size;
	SLong	new_off,
			old_off;
	UByte	*temp;
	UWord	mask = ptr->mask;
	UWord	nobitsset = ((mask&4)>>2)+((mask&2)>>1)+(mask&1);

	old_off = ptr->offset;
	if (old_off)
	{
		temp = shp_base_ptr + old_off;
		ptr->offset = (temp - dataptr) + sizeof(DONPOINTS) + 1;
	}

	if (nobitsset)
	{
		size = sizeof(NDNEXT1) * ptr->count * nobitsset;
	
		dataptr += size;
		datalen -= size;
	}
}

void shapestuff::FixupDoNSpheres(UByte *&dataptr, ULong &datalen)
{
	ULong size;

	DONSPHERES_PTR ptr = (DONSPHERES_PTR)dataptr;

	size = sizeof(DONSPHERES) + (ptr->count * sizeof(SPHERENEXT));

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoNSpheresImapd(UByte *&dataptr, ULong &datalen)
{
	ULong size;

	DONSPHERESIMAPD_PTR ptr = (DONSPHERESIMAPD_PTR)dataptr;

	Image_Map.AddImageMapToGlbList((UWord)ptr->imagemap);

	size = sizeof(DONSPHERESIMAPD) + (ptr->count * sizeof(SPHERENEXT));

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoDrawReflectPoly(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	UWord counter;

	DODRAWREFLECTPOLY_PTR ptr = (DODRAWREFLECTPOLY_PTR)dataptr;

	counter = ptr->nopoints;

	size = counter * sizeof(SWord);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoISphere(UByte *&dataptr, ULong &datalen)
{
	DOISPHERE_PTR ptr = (DOISPHERE_PTR)dataptr;

	Image_Map.AddImageMapToGlbList((UWord)ptr->image);
}

void shapestuff::FixupDoICylinder(UByte *&dataptr, ULong &datalen)
{
	DOICYLINDER_PTR ptr = (DOICYLINDER_PTR)dataptr;

	Image_Map.AddImageMapToGlbList((UWord)ptr->image);
}

void shapestuff::FixupDoIncln(UByte *&dataptr, ULong &datalen)
{
	DOINCLN_PTR	ptr = (DOINCLN_PTR)dataptr;
	if (ptr->imagamap)
		Image_Map.AddImageMapToGlbList((UWord)ptr->imagamap);
}

void shapestuff::FixupDoNTriangles(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	UWord counter;

	DONTRIANGLES_PTR ptr = (DONTRIANGLES_PTR)dataptr;

	counter = ptr->count;

	size = counter * sizeof(TRINEXT);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoNMaxPoints(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	UWord counter;

	DONMAXPOINTS_PTR ptr = (DONMAXPOINTS_PTR)dataptr;

	counter = ptr->count;

	size = counter * sizeof(NMAXNEXT);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoAnimTransform(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	UWord counter;

	DOANIMTRANSFORM_PTR ptr = (DOANIMTRANSFORM_PTR)dataptr;

	counter = ptr->count;

	size = counter * sizeof(ANIMPOINT);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoTMorphNPoints(UByte *&dataptr, ULong &datalen)
{
	ULong size;

	DOTMORPHNPOINTS_PTR ptr = (DOTMORPHNPOINTS_PTR)dataptr;

	size = sizeof(DOTMORPHNPOINTS) + (ptr->nopoints * sizeof(TMORPHNNEXT));

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupDoAnimTransformHP(UByte *&dataptr, ULong &datalen)
{
	ULong size;
	UWord counter;

	DOANIMTRANSFORMHP_PTR ptr = (DOANIMTRANSFORMHP_PTR)dataptr;

	counter = ptr->count;

	size = counter * sizeof(ANIMPOINT);

	dataptr += size;

	datalen -= size;
}

void shapestuff::FixupBitsOffCockUnSet(UByte *&dataptr, ULong&)
{
	SWord	new_off,
			old_off;

	UByte	*temp;

	DOBITSOFFCOCKUNSET_PTR ptr = (DOBITSOFFCOCKUNSET_PTR)dataptr;

	old_off = ptr->offset;
	if (old_off)
	{
		temp = shp_base_ptr + old_off;

		new_off = temp - dataptr;

		ptr->offset = new_off;
	}
}

void shapestuff::FixupCollisionGoto(UByte *&dataptr, ULong &)
{
	SLong	new_off;
	UWord	old_off;

	UByte	*temp;

	DOCOLLISIONGOTO_PTR	ptr = (DOCOLLISIONGOTO_PTR)dataptr;

	old_off = ptr->offset;

	temp = shp_base_ptr + old_off;

	new_off = temp - dataptr;

	if (forwardref)
	{
		if (	(new_off > 65536)
			||	(new_off < 2)	)
			_Error.EmitSysErr(__FILE__":Bollocks offset!! (%d), shape %d,(%d --> %s)[%d]",new_off,ShapeFixing,instrcnt,inststr[lastinstr],debugcnt);
	}
	else
	{
		if (	(new_off > 32767)
			||	(new_off < -32768)	)
			_Error.EmitSysErr(__FILE__":Bollocks offset!! (%d), shape %d,(%d --> %s)[%d]",new_off,ShapeFixing,instrcnt,inststr[lastinstr],debugcnt);
	}


	ptr->offset = new_off;
}

void shapestuff::FixupDoNormal(UByte *&dataptr, ULong &datalen)
{
	DONORMAL_PTR 	ptr = (DONORMAL_PTR)dataptr;
	ULong			size;

	size = ptr->nopoints * sizeof(UWord);

	dataptr += size;

	datalen -= size;
}

void shapestuff::settable()
{
	fixuptable = (shpinstfixptr) new shpinstfix[dosetglassrangeno+1];

	if (fixuptable)
	{
		fixuptable[dopointno].skipsize = sizeof(DOPOINT);
		fixuptable[dopolygonno].skipsize = sizeof(DOPOLYGON);
		fixuptable[dosetlcno].skipsize = sizeof(DOSETLC);
		fixuptable[dosetcolourno].skipsize = sizeof(DOSETCOLOUR);
		fixuptable[dolineno].skipsize = sizeof(DOLINE);
		fixuptable[doretno].skipsize = NULL;
		fixuptable[doifcrossno].skipsize = sizeof(DOIFCROSS);
		fixuptable[dogosubno].skipsize = sizeof(DOGOSUB);
		fixuptable[doifeqno].skipsize = sizeof(DOIFEQ);
		fixuptable[doifneno].skipsize = sizeof(DOIFNE);
		fixuptable[donopno].skipsize = sizeof(DONOP);
		fixuptable[dogroupno].skipsize = sizeof(DOGROUP);
		fixuptable[dogotono].skipsize = sizeof(DOGOTO);
		fixuptable[doendno].skipsize = NULL;
		fixuptable[dowindowdialno].skipsize = sizeof(DOWINDOWDIAL);
		fixuptable[doattitudeno].skipsize = sizeof(DOATTITUDE);
		fixuptable[dodotno].skipsize = sizeof(DODOT);
		fixuptable[doscalesizeno].skipsize = sizeof(DOSCALESIZE);
		fixuptable[dogunsightno].skipsize = sizeof(DOGUNSIGHT);
		fixuptable[dowheelsprayno].skipsize = sizeof(DOWHEELSPRAY);
		fixuptable[doifbrightno].skipsize = sizeof(DOIFBRIGHT);
		fixuptable[doquikpolyno].skipsize = sizeof(DOQUIKPOLY);
		fixuptable[dofadeenvelopeno].skipsize = sizeof(DOFADEENVELOPE);
		fixuptable[dowhiteoutno].skipsize = sizeof(DOWHITEOUT);
		fixuptable[donpointsno].skipsize = sizeof(DONPOINTS);
		fixuptable[don4cmpntsno].skipsize = sizeof(DON4CMPNTS);
		fixuptable[do4cmpntno].skipsize = sizeof(DO4CMPNT);
		fixuptable[dondupvecno].skipsize = sizeof(DONDUPVEC);
		fixuptable[dondeltapointsno].skipsize = sizeof(DONDELTAPOINTS);
		fixuptable[dodrawsunno].skipsize = sizeof(DODRAWSUN);
		fixuptable[dosetcolour256no].skipsize = sizeof(DOSETCOLOUR256);
		fixuptable[doswitchno].skipsize = sizeof(DOSWITCH);
		fixuptable[dosetcolourallno].skipsize = sizeof(DOSETCOLOURALL);
		fixuptable[dopoint2xno].skipsize = sizeof(DOPOINT2X);
		fixuptable[do4cmpt2xno].skipsize = sizeof(DO4CMPT2X);
		fixuptable[doifcaseno].skipsize = NULL;
		fixuptable[donincpntsno].skipsize = sizeof(DONINCPNTS);
		fixuptable[dotransparentonno].skipsize = sizeof(DOTRANSPARENTON);
		fixuptable[dotransparentoffno].skipsize = NULL;
		fixuptable[dosphereno].skipsize = sizeof(DOSPHERE);
		fixuptable[dosmokedonno].skipsize = NULL;
		fixuptable[dosmokedoffno].skipsize = NULL;
		fixuptable[donormalno].skipsize = sizeof(DONORMAL);
		fixuptable[dosmoothpolyno].skipsize = sizeof(DOSMOOTHPOLY);
		fixuptable[dovectorno].skipsize = sizeof(DOVECTOR);
		fixuptable[dotransformlightno].skipsize = sizeof(DOTRANSFORMLIGHT);
		fixuptable[dolshadeonno].skipsize = sizeof(DOLSHADEON);
		fixuptable[dorelpolyno].skipsize = sizeof(DORELPOLY);
		fixuptable[donspheresno].skipsize = NULL;
		fixuptable[donspheresimapdno].skipsize = NULL;
		fixuptable[doweaponoffno].skipsize = sizeof(DOWEAPONOFF);
		fixuptable[dodrawreflectpolyno].skipsize = sizeof(DODRAWREFLECTPOLY);
		fixuptable[doresetanimno].skipsize = NULL;
		fixuptable[dospinno].skipsize = sizeof(DOSPIN);
		fixuptable[dosetcolourhno].skipsize = sizeof(DOSETCOLOURH);
		fixuptable[doquiksmoothpolyno].skipsize = sizeof(DOQUIKSMOOTHPOLY);
		fixuptable[doreposno].skipsize = NULL;
		fixuptable[dodepthcolourno].skipsize = NULL;
		fixuptable[dodepthpolyno].skipsize = NULL;
		fixuptable[doimagemapno].skipsize = NULL;
		fixuptable[docreateipolyno].skipsize = sizeof(DOCREATEIPOLY);
		fixuptable[docreateivertno].skipsize = sizeof(DOCREATEIVERT);
		fixuptable[dodrawipolyno].skipsize = sizeof(DODRAWIPOLY);
		fixuptable[docopyivertno].skipsize = sizeof(DOCOPYIVERT);
		fixuptable[dosmthrelpolyno].skipsize = sizeof(DORELPOLY);
		fixuptable[doquikrelpolyno].skipsize = sizeof(DORELPOLY);
		fixuptable[donsubsno].skipsize = NULL;
		fixuptable[dobitsofffxno].skipsize = sizeof(DOBITSOFFFX);
		fixuptable[doondamagedno].skipsize = sizeof(DOONDAMAGED);
		fixuptable[dosetmipmapno].skipsize = sizeof(DOSETMIPMAP);
		fixuptable[donvecno].skipsize = sizeof(DONVEC);
		fixuptable[donextvecno].skipsize = sizeof(NEXTVEC);
		fixuptable[donpoint2xno].skipsize = sizeof(DONPOINT2X);
		fixuptable[docallshapeno].skipsize = sizeof(DOCALLSHAPE);
		fixuptable[dosmokepntno].skipsize = sizeof(DOSMOKEPNT);
		fixuptable[dobitsoffno].skipsize = sizeof(DOBITSOFF);
		fixuptable[doplumepntno].skipsize = sizeof(DOPLUMEPNT);
		fixuptable[doisphereno].skipsize = sizeof(DOISPHERE);
		fixuptable[docreaterpolyno].skipsize = sizeof(DOCREATERPOLY);
		fixuptable[dodrawipolysno].skipsize = sizeof(DODRAWIPOLYS);
		fixuptable[domappolyno].skipsize = NULL;
		fixuptable[dosetmapmapno].skipsize = NULL;
		fixuptable[do3dbreakno].skipsize = NULL;
		fixuptable[docylinderno].skipsize = sizeof(DOCYLINDER);
		fixuptable[dontpointsno].skipsize = sizeof(DONTPOINTS);
		fixuptable[dosetmapoffno].skipsize = NULL;
		fixuptable[dosetmappingplanerno].skipsize = sizeof(DOSETMAPPINGPLANER);
		fixuptable[dosetmappingtanno].skipsize = sizeof(DOSETMAPPINGTAN);
		fixuptable[dosmktrailno].skipsize = sizeof(DOSMKTRAIL);
		fixuptable[dooffsetpntno].skipsize = sizeof(DOOFFSETPNT);
		fixuptable[doicylinderno].skipsize = sizeof(DOICYLINDER);
		fixuptable[dodrawbetweenno].skipsize = sizeof(DRAWBETWEEN);
		fixuptable[docreatebumppolyno].skipsize = sizeof(DOCREATEBUMPPOLY);
		fixuptable[docopybvertno].skipsize = sizeof(DOCOPYBVERT);
		fixuptable[dodrawbpolyno].skipsize = NULL;
		fixuptable[dodrawrpolyno].skipsize = sizeof(DODRAWRPOLY);
		fixuptable[dodrawopolyno].skipsize = NULL;
		fixuptable[dorealisphereno].skipsize = sizeof(DOREALISPHERE);
		fixuptable[dolauncherno].skipsize = sizeof(DOLAUNCHER);
		fixuptable[dodialno].skipsize = sizeof(DODIAL);
		fixuptable[docompassno].skipsize = sizeof(DOCOMPASS);
		fixuptable[doiswitchno].skipsize = sizeof(DOISWITCH);
		fixuptable[doinclnno].skipsize = sizeof(DOINCLN);

		fixuptable[docollisionno].skipsize = sizeof(DOCOLLISION);
		fixuptable[doanimationno].skipsize = sizeof(DOANIMATION);
		fixuptable[dodamageno].skipsize = sizeof(DODAMAGE);
		fixuptable[doeffectno].skipsize = sizeof(DOEFFECT);
		fixuptable[dodrawstationno].skipsize = sizeof(DODRAWSTATION);
		fixuptable[docaserangeno].skipsize = NULL;
		fixuptable[doifpilotedno].skipsize = sizeof(DOIFPILOTED);
		fixuptable[donivertsno].skipsize = sizeof(DONIVERTS);

		fixuptable[dotrifanno].skipsize = sizeof(DOTRIFAN);
		fixuptable[dotrizagno].skipsize = sizeof(DOTRIZAG);

		fixuptable[dotrifanflatno].skipsize = sizeof(DOTRIFANFLAT);
		fixuptable[dotrizagflatno].skipsize = sizeof(DOTRIZAGFLAT);

		fixuptable[dostretchpointno].skipsize = sizeof(DOSTRETCHPOINT);
		fixuptable[dostretchmapno].skipsize = sizeof(DOSTRETCHMAP);

		fixuptable[doflipvectorno].skipsize = sizeof(DOFLIPVECTOR);
		fixuptable[doflipnvecno].skipsize = sizeof(DOFLIPNVEC);

		fixuptable[domorphpointno].skipsize = sizeof(DOMORPHPOINT);
		fixuptable[domorphnpointsno].skipsize = NULL;
		fixuptable[douserealtimeno].skipsize = sizeof(DOUSEREALTIME);
		fixuptable[dotimerphaseno].skipsize = NULL;
		fixuptable[dobloblineno].skipsize = sizeof(DOBLOBLINE);
		fixuptable[dowheeldamageno].skipsize = sizeof(DOWHEELDAMAGE);
		fixuptable[dolightno].skipsize = sizeof(DOLIGHT);
		fixuptable[lightdatano].skipsize = sizeof(LIGHTDATA);
		fixuptable[dolighttimerno].skipsize = sizeof(DOLIGHTTIMER);
		fixuptable[dodigitdialno].skipsize = sizeof(DODIGITDIAL);
		fixuptable[donianimvertsno].skipsize = sizeof(DONIANIMVERTS);
		fixuptable[dosetluminosityno].skipsize = sizeof(DOSETLUMINOSITY);
		fixuptable[dobitsoffcockno].skipsize = sizeof(DOBITSOFFCOCK);
		fixuptable[domorphsphereno].skipsize = sizeof(DOMORPHSPHERE);
		fixuptable[domorphcylinderimapdno].skipsize = sizeof(DOMORPHCYLINDERIMAPD);
		fixuptable[doheathazeno].skipsize = sizeof(DOHEATHAZE);

		fixuptable[doifhard3dno].skipsize = sizeof(DOIFHARD3D);
		fixuptable[domorphnsphrsno].skipsize = NULL;
		fixuptable[domorphnsphrsimapdno].skipsize = NULL;

		fixuptable[dosetposeno].skipsize = sizeof(DOSETPOSE);
		fixuptable[doenvanimno].skipsize = sizeof(DOENVANIM);
		fixuptable[dontrianglesno].skipsize = sizeof(DONTRIANGLES);
		fixuptable[donmaxpointsno].skipsize = sizeof(DONMAXPOINTS);
		fixuptable[doanimmatrixno].skipsize = sizeof(DOANIMMATRIX);

		fixuptable[dobitsoffblokeno].skipsize = sizeof(DOBITSOFFBLOKE);
		fixuptable[dosetmaterialtypeno].skipsize = sizeof(DOSETMATERIALTYPE);
		fixuptable[doanimtransformno].skipsize = sizeof(DOANIMTRANSFORM);
		fixuptable[docreatemirrorno].skipsize = sizeof(DOCREATEMIRROR);
		fixuptable[dointeractivehitboxno].skipsize = sizeof(DOINTERACTIVEHITBOX);
		fixuptable[dotmorphnpointsno].skipsize = NULL;
		fixuptable[doabsolutetimerphaseno].skipsize = NULL;
		fixuptable[doanimtransformhpno].skipsize = sizeof(DOANIMTRANSFORMHP);
		fixuptable[doontimerno].skipsize = sizeof(DOONTIMER);
		fixuptable[dofingerno].skipsize = sizeof(DOFINGER);
		fixuptable[donanimvecno].skipsize = sizeof(DONANIMVEC);
		fixuptable[doambientonno].skipsize = sizeof(DOAMBIENTON);
		fixuptable[doambientoffno].skipsize = sizeof(DOAMBIENTOFF);
		fixuptable[domovegunno].skipsize = sizeof(DOMOVEGUN);
		fixuptable[dobitsoffcockunsetno].skipsize = sizeof(DOBITSOFFCOCKUNSET);
		fixuptable[doneedleno].skipsize = sizeof(DONEEDLE);
		fixuptable[dosetblendtypeno].skipsize = sizeof(DOSETBLENDTYPE);
		fixuptable[dousefadeenvelopeno].skipsize = sizeof(DOUSEFADEENVELOPE);
		fixuptable[dorestorealphano].skipsize = sizeof(DORESTOREALPHA);
		fixuptable[docollisiongotono].skipsize = sizeof(DOCOLLISIONGOTO);
		fixuptable[dosetzbiasno].skipsize = sizeof(DOSETZBIAS);

		fixuptable[dosetglassrangeno].skipsize = sizeof(DOSETGLASSRANGE);
						
		fixuptable[dopointno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dopolygonno].fixrtn = &shapestuff::FixupPolygon;
		fixuptable[dosetlcno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosetcolourno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dolineno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doretno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doifcrossno].fixrtn = &shapestuff::FixupIfCross;
		fixuptable[dogosubno].fixrtn = &shapestuff::FixupGoto;
		fixuptable[doifeqno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doifneno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[donopno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dogroupno].fixrtn = &shapestuff::FixupDoGroup;
		fixuptable[dogotono].fixrtn = &shapestuff::FixupGoto;
		fixuptable[doendno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dowindowdialno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doattitudeno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dodotno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doscalesizeno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dogunsightno].fixrtn = &shapestuff::FixupDoGunSight;
		fixuptable[dowheelsprayno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doifbrightno].fixrtn = &shapestuff::FixupDoIfBright;
		fixuptable[doquikpolyno].fixrtn = &shapestuff::FixupPolygon;
		fixuptable[dofadeenvelopeno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dowhiteoutno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[donpointsno].fixrtn = &shapestuff::FixupDoNPoints;
		fixuptable[don4cmpntsno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[do4cmpntno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dondupvecno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dondeltapointsno].fixrtn = &shapestuff::FixupDoNDeltaPoints;
		fixuptable[dodrawsunno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosetcolour256no].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doswitchno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosetcolourallno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dopoint2xno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[do4cmpt2xno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doifcaseno].fixrtn = &shapestuff::FixupIfCase;
		fixuptable[donincpntsno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dotransparentonno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dotransparentoffno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosphereno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosmokedonno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosmokedoffno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[donormalno].fixrtn = &shapestuff::FixupDoNormal;
		fixuptable[dosmoothpolyno].fixrtn = &shapestuff::FixupSmoothPoly;
		fixuptable[dovectorno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dotransformlightno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dolshadeonno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dorelpolyno].fixrtn = &shapestuff::FixupDoRelpoly;
		fixuptable[donspheresno].fixrtn = &shapestuff::FixupDoNSpheres;
		fixuptable[donspheresimapdno].fixrtn = &shapestuff::FixupDoNSpheresImapd;
		fixuptable[doweaponoffno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dodrawreflectpolyno].fixrtn = &shapestuff::FixupDoDrawReflectPoly;
		fixuptable[doresetanimno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dospinno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosetcolourhno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doquiksmoothpolyno].fixrtn = &shapestuff::FixupSmoothPoly;
		fixuptable[doreposno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dodepthcolourno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dodepthpolyno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doimagemapno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[docreateipolyno].fixrtn = &shapestuff::FixupCreateIPoly;
		fixuptable[docreateivertno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dodrawipolyno].fixrtn = &shapestuff::FixupDoDrawIPoly;
		fixuptable[docopyivertno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosmthrelpolyno].fixrtn = &shapestuff::FixupDoRelpoly;
		fixuptable[doquikrelpolyno].fixrtn = &shapestuff::FixupDoRelpoly;
		fixuptable[donsubsno].fixrtn = &shapestuff::FixupDoNSubs;
		fixuptable[dobitsofffxno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doondamagedno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosetmipmapno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[donvecno].fixrtn = &shapestuff::FixupNVec;
		fixuptable[donextvecno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[donpoint2xno].fixrtn = &shapestuff::FixupNPoint2X;
		fixuptable[docallshapeno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosmokepntno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dobitsoffno].fixrtn = &shapestuff::FixupBitsOff;
		fixuptable[doplumepntno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doisphereno].fixrtn = &shapestuff::FixupDoISphere;
		fixuptable[docreaterpolyno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dodrawipolysno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[domappolyno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosetmapmapno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[do3dbreakno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[docylinderno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dontpointsno].fixrtn = &shapestuff::FixupDoNTPoints;
		fixuptable[dosetmapoffno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosetmappingplanerno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosetmappingtanno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosmktrailno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dooffsetpntno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doicylinderno].fixrtn = &shapestuff::FixupDoICylinder;
		fixuptable[dodrawbetweenno].fixrtn = &shapestuff::FixupDrawBetween;
		fixuptable[docreatebumppolyno].fixrtn = &shapestuff::FixupCreateBPoly;
		fixuptable[docopybvertno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dodrawbpolyno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dodrawrpolyno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dodrawopolyno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dorealisphereno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dolauncherno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dodialno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[docompassno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doiswitchno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doinclnno].fixrtn = &shapestuff::FixupDoIncln;

		fixuptable[docollisionno].fixrtn = &shapestuff::FixupDoCollision;
		fixuptable[doanimationno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dodamageno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doeffectno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dodrawstationno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[docaserangeno].fixrtn = &shapestuff::FixupDoCaseRange;
		fixuptable[doifpilotedno].fixrtn = &shapestuff::FixupDoIfPiloted;
		fixuptable[donivertsno].fixrtn = &shapestuff::FixupDoNIVerts;
	
		fixuptable[dotrifanno].fixrtn = &shapestuff::FixupDoTriFan;
		fixuptable[dotrizagno].fixrtn = &shapestuff::FixupDoTriZag;

		fixuptable[dotrifanflatno].fixrtn = &shapestuff::FixupDoTriFanFlat;
		fixuptable[dotrizagflatno].fixrtn = &shapestuff::FixupDoTriZagFlat;

		fixuptable[dostretchpointno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dostretchmapno].fixrtn = &shapestuff::FixupStubb;

		fixuptable[doflipvectorno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doflipnvecno].fixrtn = &shapestuff::FixupStubb;

		fixuptable[domorphpointno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[domorphnpointsno].fixrtn = &shapestuff::FixupDoMorphNPoints;
		fixuptable[douserealtimeno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dotimerphaseno].fixrtn = &shapestuff::FixupDoTimerPhase;
		fixuptable[dobloblineno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dowheeldamageno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dolightno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[lightdatano].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dolighttimerno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dodigitdialno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[donianimvertsno].fixrtn = &shapestuff::FixupDoNiAnimVerts;
		fixuptable[dosetluminosityno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dobitsoffcockno].fixrtn = &shapestuff::FixupBitsOffCock;
		fixuptable[domorphsphereno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[domorphcylinderimapdno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doheathazeno].fixrtn = &shapestuff::FixupStubb;

		fixuptable[doifhard3dno].fixrtn = &shapestuff::FixupDoIfHard3d;
		fixuptable[domorphnsphrsno].fixrtn = &shapestuff::FixupDoMorphNSphrs;
		fixuptable[domorphnsphrsimapdno].fixrtn = &shapestuff::FixupDoMorphNSphrsImapd;

		fixuptable[dosetposeno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doenvanimno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dontrianglesno].fixrtn = &shapestuff::FixupDoNTriangles;
		fixuptable[donmaxpointsno].fixrtn = &shapestuff::FixupDoNMaxPoints;
		fixuptable[doanimmatrixno].fixrtn = &shapestuff::FixupStubb;

		fixuptable[dobitsoffblokeno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosetmaterialtypeno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doanimtransformno].fixrtn = &shapestuff::FixupDoAnimTransform;
		fixuptable[docreatemirrorno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dointeractivehitboxno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dotmorphnpointsno].fixrtn = &shapestuff::FixupDoTMorphNPoints;
		fixuptable[doabsolutetimerphaseno].fixrtn = &shapestuff::FixupDoAbsTimerPhase;
		fixuptable[doanimtransformhpno].fixrtn = &shapestuff::FixupDoAnimTransformHP;
		fixuptable[doontimerno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dofingerno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[donanimvecno].fixrtn = &shapestuff::FixupNAnimVec;
		fixuptable[doambientonno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[doambientoffno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[domovegunno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dobitsoffcockunsetno].fixrtn = &shapestuff::FixupBitsOffCockUnSet;
		fixuptable[doneedleno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dosetblendtypeno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dousefadeenvelopeno].fixrtn = &shapestuff::FixupStubb;
		fixuptable[dorestorealphano].fixrtn = &shapestuff::FixupStubb;
		fixuptable[docollisiongotono].fixrtn = &shapestuff::FixupCollisionGoto;
		fixuptable[dosetzbiasno].fixrtn = &shapestuff::FixupStubb;

		fixuptable[dosetglassrangeno].fixrtn = &shapestuff::FixupStubb;
	}
	else
		_Error.EmitSysErr(__FILE__":Could not generate FixUpTable!");

}

ScaleType shapestuff::GetShapeScale(ShapeDescPtr spdptr)
{
	UWord	retval=(UWord )(spdptr->Type.scaletype);

	retval &= SHP_GRP;

	return (ScaleType )retval;
}
