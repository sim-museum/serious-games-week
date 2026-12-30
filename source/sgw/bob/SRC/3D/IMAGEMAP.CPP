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
#endif


#include "DOSDEFS.H"
#define F_GRAFIX 
#define F_SOUNDS 
#define F_BATTLE
#include "FILES.G"
#include "MYERROR.H"
#include "FILEMAN.H"
#include "MYANGLES.H"
#include "WORLDINC.H"
#include	"ANIMDATA.H"

#include "3DINSTR.H"
#include "SHAPES.H"
#include "IMAGEMAP.H"
#include "3DCODE.H"

#include	<stdio.h>
#include	"MONOTXT.H"
#ifdef BOB_LINUX
#include "bob_period_sky.h"
#endif

extern Error _Error;

 bool fNot16bit=false;

ImageMap Image_Map;

UByte *ReadLong(UByte *c, SLong &number)
{
	number=(c[0]<<24)+(c[1]<<16)+(c[2]<<8)+c[3];
	c+=4;
	return(c);
}

UByte *ReadWord(UByte *c, SWord &number)
{
	number=(c[0]<<8)+c[1];
	c+=2;
	return(c);
}
SLong SearchIFFHunks(SLong count,IFFHunkSearch* pSearch,UByte* ptr)
{

	SLong found=0;

	if (((ULong*)ptr)[0]==((ULong*)"FORM")[0])
	{
		ptr+=12;

		while (found!=count)
		{
			for (SLong i=0;i<count;i++)
				if (pSearch[i].hunkPtr==NULL &&
					pSearch[i].searchVal==*(ULong*)ptr)
				{
					pSearch[i].hunkPtr=ptr+8;
					found++;
					break;
				}

			if (*(ULong*)ptr==*(ULong*)"BODY") break;

			ptr+=(ptr[4]<<24)+(ptr[5]<<16)+(ptr[6]<<8)+ptr[7]+8;
		}
	}

	return found;
}

static char*	ImapNames[374]=
{
	{"......."},
	{"F51FIN"},
	{"F51FINB"},
	{"F51FUSEL"},
	{"F51INT"},
	{"F51NOSE"}, 
	{"F51PIT"},  
	{"F51TAIL"}, 
	{"F51WBL"},  
	{"F51WBR"},  
	{"F51WTL"},  
	{"F51WTR"},  
	{"SURFACE1"},
	{"SURFACE2"},
	{"SURFACE3"},
	{"SURFACE5"},
	{"SURFACE6"},
	{"SURFACE8"},
	{"SURFACE9"},
	{"SURFAC10"},
	{"SURFAC11"},
	{"SURFAC12"},
	{"SURFAC14"},
	{"SURFAC15"},
	{"SURFAC16"},
	{"SURFAC18"},
	{"SURFAC20"},
	{"SURFAC21"},
	{"SURFAC22"},
	{"SURFAC23"},
	{"SURFAC24"},
	{"SURFAC25"},
	{"F86BWL"},  
	{"F86BWR"},  
	{"F86CPIT"}, 
	{"F86EXHST"},
	{"F86FUSEL"},
	{"F86IN"},	 
	{"F86LFINB"},
	{"F86LFINT"},
	{"F86NOSE"}, 
	{"F86RFINB"},
	{"F86RFINT"},
	{"F86TAIL"}, 
	{"F86TWL"},  
	{"F86TWR"},  
	{"F84BTL"},  
	{"F84BTR"},  
	{"F84BWL"},  
	{"F84BWR"},  
	{"F84CPIT"}, 
	{"F84EXHST"},
	{"F84FUSEL"},
	{"F84NOSE"}, 
	{"F84TAIL"},
	{"F84TTL"},  
	{"F84TTR"},  
	{"F84TWL"},  
	{"F84TWR"},  
	{"F80BTL"},  
	{"F80BTR"},  
	{"F80BWL"},  
	{"F80BWR"},  
	{"F80CPIT"}, 
	{"F80EXHST"},
	{"F80FUSEL"},
	{"F80INT"},  
	{"F80TAIL"}, 
	{"F80TTL"},  
	{"F80TTR"},  
	{"F80TWL"},  
	{"F80TWR"},  
	{"M15BTL"},  
	{"M15BTR"},  
	{"M15BWL"},  
	{"M15BWR"},  
	{"M15EXHST"},
	{"M15FUSEL"},
	{"M15NOSE"}, 
	{"M15TAIL"}, 
	{"M15TTL"},  
	{"M15TTR"},  
	{"M15TWL"},  
	{"M15TWR"},  
	{"M15CPIT"}, 
	{"M15FUEL"}, 
	{"F86FUEL"}, 
	{"F80FUEL"}, 
	{"ROCKET"},  
	{"F84FUEL"}, 
	{"YAKBLWNG"},
	{"YAKBRWNG"},
	{"YAKBTAIL"},
	{"YAKFUSEL"},
	{"YAKTAIL"}, 
	{"YAKTLWNG"},
	{"YAKTRWNG"},
	{"YAKCPIT"}, 
	{"YAKFIN"},  
	{"B29FRENG"},
	{"B29VTAIL"},
	{"B26BLTL"}, 
	{"B26BLWI"}, 
	{"B26BRTL"}, 
	{"B26BRWI"}, 
	{"B26ENG"},  
	{"B26FREN"}, 
	{"B26FUSE"}, 
	{"B26LTL"},  
	{"B26LWIN"}, 
	{"B26RTL"},  
	{"B26RWIN"}, 
	{"B26SNSE"}, 
	{"B26VTAL"}, 
	{"F51FUEL"}, 
	{"F82FUSEL"},
	{"F82TLWNG"},
	{"F82TRWNG"},
	{"F82BLWNG"},
	{"F82BRWNG"},
	{"F82TOPC"}, 
	{"F82BOTC"}, 
	{"F82TAILT"},
	{"F82TAILB"},
	{"F82NOSE"}, 
	{"F82CPIT"}, 
	{"C54FUSEL"},
	{"C54LWIN"}, 
	{"C54RWIN"}, 
	{"C54NOSE"}, 
	{"C54TAILS"},
	{"C54VBITS"},
	{"CMIGFUSE"},
	{"CMIGTWL"}, 
	{"CMIGBWL"}, 
	{"CMIGTAIL"},
	{"CMIGNOSE"},
	{"CMIGFIN"}, 
	{"CMIGTWR"}, 
	{"CMIGBWR"}, 
	{"HUTTOP"},  
	{"B29TAILS"},
	{"B29PARTS"},
	{"B29NSES"}, 
	{"B29RWING"},
	{"B29LWING"},
	{"B26LWING"},
	{"B26RWING"},
	{"TBITS"},	 
	{"CORSBITS"},
	{"GL_MET"},  
	{"GL_MET1"}, 
	{"CIVIBITS"},
	{"T6TAIL"},  
	{"C47FUSEL"},
	{"C47TAILS"},
	{"HALFTRK"}, 
	{"FOODS"},	 
	{"NUMS"},	 
	{"TENGINE"}, 
	{"ERTRUCK"}, 
	{"CPTF86D1"},
	{"CPTF86D2"},
	{"CPTF86D3"},
	{"CPTF86D4"},
	{"CPTF86D5"},
	{"CPTF86D6"},
	{"CPTF86D7"},
	{"CPTF86D8"},
	{"CPTF86D9"},
	{"CPTF8610"},
	{"CPTF8611"},
	{"CPTF8612"},
	{"CPTF8613"},
	{"CPTF8615"},
	{"CPTF8616"},
	{"CPTF8617"},
	{"CPTF8618"},
	{"CPTF8619"},
	{"CPTF8620"},
	{"CPTF8621"},
	{"CPTF86AM"},
	{"CPTF86EW"},
	{"HQ"},	 
	{"CONAIR"},  
	{"MUSHYPEA"},
	{"NUMD"},	 
	{"SPLASH"},  
	{"TROOPS"},  
	{"CPTM15D1"},
	{"CPTM15D2"},
	{"CPTM15D3"},
	{"CPTM15D4"},
	{"CPTM15D7"},
	{"CPTM15D8"},
	{"CPTM15D9"},
	{"CPTM1510"},
	{"CPTM1511"},
	{"CPTM1512"},
	{"CPTM1513"},
	{"CPTM1514"},
	{"CPTM1515"},
	{"CPTM1516"},
	{"CPTM1517"},
	{"CPTM15WW"},
	{"CPTM15EW"},
	{"CPTF86FR"},
	{"CPTF86WF"},
	{"CPTF86WB"},
	{"CPTF86WD"},
	{"CPITF861"},
	{"CPITF862"},
	{"CPITF863"},
	{"CPITF864"},
	{"CPTM15TW"},
	{"CPTM15TE"},
	{"CPTM15BW"},
	{"CPTM15BE"},
	{"CPTM15DT"},
	{"CPITF511"},
	{"CPITF512"},
	{"CPITF513"},
	{"CPITF514"},
	{"CPTF51D1"},
	{"CPTF51D2"},
	{"CPTF51D3"},
	{"CPTF51D4"},
	{"CPTF51D5"},
	{"CPTF51D8"},
	{"CPTF51D9"},
	{"CPTF5111"},
	{"CPTF5113"},
	{"CPTF5114"},
	{"CPTF5115"},
	{"CPTF5116"},
	{"CPTF51LH"},
	{"CPTF51BT"},
	{"CPTF51W"}, 
	{"CITY1"},	 
	{"RPLYICNS"},
	{"CPTF86BK"},
	{"BRIBASE"}, 
	{"RANGE"},	 
	{"243"},
	{"244"},
	{"245"},
	{"246"},
	{"247"},
	{"248"},
	{"249"},
	{"250"},
	{"251"},
	{"252"},
	{"253"},
	{"254"},
	{"255"},
	{"256"},
	{"F51BLANK"},
	{"F51DECAL"},
	{"F51WHEEL"},
	{"BALFIRE"}, 
	{"BHOLE"},	 
	{"BIGEX"},	 
	{"CRATER"},  
	{"EXPLOMAP"},
	{"FBALL"},	 
	{"FIRE"},	 
	{"GFIRE2"},  
	{"HOLE"},	 
	{"PFIRE"},	 
	{"PILOT1"},  
	{"PILOT2"},  
	{"SMKMAP"},  
	{"SMKMAP2"}, 
	{"SMKMAP3"}, 
	{"SUNMAP"},  
	{"SURFACE4"},
	{"SURFACE7"},
	{"SURFAC13"},
	{"SURFAC17"},
	{"SURFAC19"},
	{"VAPOUR"},  
	{"WRECK"},	 
	{"BLANK"},	 
	{"F86WHEEL"},
	{"F86DECAL"},
	{"F84BRAKE"},
	{"F84STRUT"},
	{"F84WHEEL"},
	{"F80WHEEL"},
	{"M15GLASS"},
	{"M15WHEEL"},
	{"BOMB"},	 
	{"CLOUDX"},  
	{"CLOUDY"},  
	{"CLOUDZ"},  
	{"NK"},	 
	{"YAKWHEEL"},
	{"DUSTMAP"}, 
	{"SMKTRAIL"},
	{"FIRTRAIL"},
	{"MUSHYPEE"},
	{"PIT01"},	 
	{"F86CAN"},  
	{"PFAST"},	 
	{"F51CAN"},  
	{"F80CAN"},  
	{"F84CAN"},  
	{"M15CAN"},  
	{"YAKCAN"},  
	{"B26GEND"}, 
	{"B26GENP"}, 
	{"B26GLNP"}, 
	{"B26GLNS"}, 
	{"B26TURI"}, 
	{"PRFAST"},  
	{"F82CAN"},  
	{"USA"},	 
	{"F82INSIG"},
	{"B29NUM"},  
	{"B29WIN"},  
	{"B26NUM"},  
	{"B26NAM"},  
	{"B26USA"},  
	{"C54NUM"},  
	{"CHINA"},	 
	{"CMIGCAN"}, 
	{"GROUNDD"}, 
	{"GROUNDD2"},
	{"CORSFUSE"},
	{"CORSNAM"}, 
	{"VAPBLOB"}, 
	{"HO3S"},	 
	{"BMONKS"},  
	{"LENSFX"},  
	{"FLMEOUT1"},
	{"FAKE"},	 
	{"CPTF8614"},
	{"CPTF86HD"},
	{"CPTF86WL"},
	{"WHITEX"},  
	{"CPTF86M8"},
	{"LENSFX2"}, 
	{"DROPS"},	 
	{"EXPOL1"},  
	{"EXPOL2"},  
	{"NEXPLO"},  
	{"DIRT"},	 
	{"DIRTY"},	 
	{"FIRE2"},	 
	{"CPTM15D5"},
	{"CPTM15D6"},
	{"CPTM15HD"},
	{"CPTM15WL"},
	{"CPTM15AM"},
	{"DIRT2"},	 
	{"DIRT3"},	 
	{"MM15D11"}, 
	{"M15ART"},  
	{"CPTF86BT"},
	{"SLIP"},	 
	{"FLAT"},	 
	{"CPTF51HD"},
	{"CPTF5112"},
	{"REAR"},	 
	{"DIRT4"},	 
	{"CPTF51D7"},
	{"FLASHER"}, 
	{"SQUEAK"},  
	{"FONT"},	 
	{"EXHAUST"}, 
	{"BRIDGE"},  
	{"EXHAUST2"},
	{"HHAZE"}
};

#ifdef	_IMAP_MEM_DEBUG_

static	bool	memtable[512][512];

#endif

void	ImageMap::InitImageMaps()
{
	fileblock	*theblock = new fileblock (FIL_IMAP_DIRTABLE);
	if (theblock)
	{
		UWordP		dptr = (UWordP) getdata(theblock);
		SWord		nodirs = (*dptr++) + 1;
		SWord		i,noimaps;
		SLong		count;

		supercnt = nodirs;
		for (i = 0; i < nodirs; i++)
		{
			superimagemaptable[i].offset_8bit = *dptr++;
			superimagemaptable[i].offset_16bit = *dptr++;
			superimagemaptable[i].nomaps = *dptr++;

			noimaps = superimagemaptable[i].nomaps;
			if (noimaps)
			{
				superimagemaptable[i].imagemaptable = new ImageMapDescPtr[noimaps];
				for (list_index = 0; list_index < noimaps; list_index++)
					superimagemaptable[i].imagemaptable[list_index] = NULL;
			}
			else
				superimagemaptable[i].imagemaptable = NULL;
		}

		delete theblock;
	}
}

#ifdef	_IMAP_TEXTURE_MEM_
static FILE*	dfp;
static int dbg_total_mem;
#endif

ImageMap::ImageMap()
{
#ifdef	_IMAP_TEXTURE_MEM_
	dbg_total_mem = 0;
	total_ac_mem = 0;
	total_piloted_ac_mem = 0;
	total_cockpit_mem = 0;
	DoingAC = FALSE;
	DoingCock = FALSE;
	DoingPilotedAC = false;
	dfp = fopen("imdeb.txt","wt");
#endif

	SLong	i,count;
	ImageMapBitField*	imagemapfield;

	supercnt = 0;
	for (i=0; i<16; i++)
	{
		superimagemaptable[i].offset_8bit = 0;
		superimagemaptable[i].offset_16bit = 0;
		superimagemaptable[i].nomaps = 0;
		superimagemaptable[i].imagemaptable = NULL;

		imagemapfield = &superimagemaptable[i].imbf;
		for (count=ImageMapBitMIN;count<ImageMapBitMAX;count++)
			*imagemapfield%=(ImageMapBit)count;
	}

	list_index = 0;

	total_image_mem = 0;								


#ifdef	_IMAP_MEM_DEBUG_
	for (i=0; i < 512; i++)
	{
		for (int j=0; j < 512; j++)
		{
			memtable[i][j] = false;
		}
	}
#endif
}

ImageMap::~ImageMap()
{
#ifdef	_IMAP_TEXTURE_MEM_
	if (dfp)
	{
		fprintf(dfp,"\n\nTotal Imagemap mem used: %d\n",dbg_total_mem);
		fprintf(dfp,"Total AC mem used: %d\n",total_ac_mem);
		fprintf(dfp,"Piloted:\n");
		fprintf(dfp,"\tTotal a/c:\t%d\n",total_piloted_ac_mem);
		fprintf(dfp,"\tTotal cockpit:\t%d\n",total_cockpit_mem);
		fclose(dfp);
	}
#endif

  	UWord			index,j,max;							
	ImageMapDescPtr imgp;						

	for (j=0; j < supercnt; j++)
	{
		max = superimagemaptable[j].nomaps;
		for(index=0;index<max;index++)
		{
			imgp = superimagemaptable[j].imagemaptable[index];
  			if (imgp)
   			{
#ifdef	_IMAP_MEM_DEBUG_
	if (memtable[j][index])
		INT3;

	memtable[j][index] = true;
#endif
 				SWord imgwidth,imgheight;
 				imgwidth = imgp->w;
 				imgheight = imgp->h;
				total_image_mem -= imgwidth * imgheight;

				delete imgp;

				superimagemaptable[j].imagemaptable[index]=NULL;
   			}
		}

	   	delete [] superimagemaptable[j].imagemaptable;
	}

	supercnt = 0;
}

ImageMapDescPtr ImageMap::GetImageMapPtr(ImageMapNumber imagemap_number,Bool	skipmap)
{
	UWord	real_imagemap_number = imagemap_number & 0x7FFF; 
	UWord	file_no = real_imagemap_number & 0xFF;
	UWord	dir_no = real_imagemap_number >> 8; 
	assert (ULong(superimagemaptable[dir_no].imagemaptable[file_no])!=0xfdfdfdfd);
	if(superimagemaptable[dir_no].imagemaptable[file_no]==NULL)
	{
		Bool				is16 = FALSE;			
		ImageMapBitField*	imagemapfield = &superimagemaptable[dir_no].imbf;
		UWord				mapoff = superimagemaptable[dir_no].nomaps;

		if ((real_imagemap_number != imagemap_number) && !fNot16bit)
		{
			is16 = TRUE;
			*imagemapfield|=(ImageMapBit) (file_no + mapoff);
		}
		else
			*imagemapfield|=(ImageMapBit)file_no;

		LoadImageMap(&superimagemaptable[dir_no],file_no,is16,skipmap);
	}
	
	return(superimagemaptable[dir_no].imagemaptable[file_no]);
}

void ImageMap::AddImageMapToGlbList(UWord imageno)
{
#ifndef	_IMAP_TEXTURE_MEM_
	UWord	realmapno = imageno & 0x7FFF;
	UWord	dir_no = realmapno >> 8;
	UWord	file_no = realmapno & 0xFF;
	UWord	mapoff = superimagemaptable[dir_no].nomaps;

	ImageMapBitField* imagemapfield = &superimagemaptable[dir_no].imbf;

	if ((realmapno != imageno) && !fNot16bit)
		*imagemapfield|=(ImageMapBit) (file_no + mapoff);
	else
		*imagemapfield|=(ImageMapBit) file_no;
#endif
}

void ImageMap::LoadImageMapPtrs()
{
	int		index_list;
	int		i;
	ImageMapBitField* imagemapfield;
	UWord	maxmaps,mapoff;

	for (i=0; i < supercnt; i++)
	{
		imagemapfield = &superimagemaptable[i].imbf;
		mapoff = superimagemaptable[i].nomaps;
		maxmaps = mapoff << 1;

		for(index_list=ImageMapBitMIN;index_list<maxmaps;index_list++)
		{
			if ((*imagemapfield)[(ImageMapBit)index_list])
			{
				if (index_list < mapoff)
					LoadImageMap(&superimagemaptable[i],index_list,FALSE);
				else
					LoadImageMap(&superimagemaptable[i],(index_list - mapoff),TRUE);
			}
		}
	}
	File_Man.DiscardDirList(DIR_IMAGEMAP);
	File_Man.DiscardDirList(DIR_MASKMAP);
	File_Man.DiscardDirList(DIR_IMGMAP16);
	File_Man.DiscardDirList(DIR_MSKMAP16);
}
 
Bool ImageMap::LoadImageMap(SuperMap*	supermap, UWord file_no,Bool is16bit, Bool	skipmap)
{
	Bool 	ret_val = FALSE;

	assert (ULong(supermap->imagemaptable[file_no])!=0xfdfdfdfd);
	if(supermap->imagemaptable[file_no]==NULL)
	{
		ImageMapDescPtr imgp = new ImageMapDesc;
		if (imgp)
		{
			FileNum		imagemapfile;

			supermap->imagemaptable[file_no] = imgp;

			if (is16bit)
				imagemapfile = (FileNum) (file_no + supermap->offset_16bit);
			else
				imagemapfile = (FileNum) (file_no + supermap->offset_8bit);

			if (getenv("BOB_TRACE_IMAGEMAP")) {
				int _dir = -1;
				for (int _d = 0; _d < MaxMapDirs; _d++)
					if (&superimagemaptable[_d] == supermap) { _dir = _d; break; }
				const char* _path = File_Man.NameNumberedFileLessFail(imagemapfile);
				fprintf(stderr,"[imagemap] ptr=%p dir=%d file=%u ImageMapNumber=0x%04x "
				               "FileNum=%d (%s, off8=%u off16=%u) path=%s\n",
				        (void*)imgp, _dir, (unsigned)file_no,
				        (unsigned)((_dir << 8) | file_no), (int)imagemapfile,
				        is16bit ? "16bit" : "8bit",
				        (unsigned)supermap->offset_8bit, (unsigned)supermap->offset_16bit,
				        _path ? _path : "(null)");
			}

			fileblock	fblock = imagemapfile;

			imgp->FixLbmImageMap(&fblock);
#ifdef BOB_LINUX
			{
				int _sd = -1;
				for (int _d = 0; _d < MaxMapDirs; _d++) if (&superimagemaptable[_d] == supermap) { _sd = _d; break; }
				if (_sd >= 0) bob_psky_imagemap_loaded((long)((_sd << 8) | file_no), File_Man.NameNumberedFileLessFail(imagemapfile));
			}
#endif

#ifdef BOB_LINUX
			if (getenv("BOB_TRACE_IMAGEMAP") && imgp->body && imgp->w > 0 && imgp->h > 0) {
				const int _n = imgp->w * imgp->h;
				int _zero = 0, _distinct = 0; int _seen[256];
				for (int _i = 0; _i < 256; _i++) _seen[_i] = 0;
				for (int _i = 0; _i < _n; _i++) {
					const unsigned char _c = ((const unsigned char*)imgp->body)[_i];
					if (_c == 0) _zero++;
					if (!_seen[_c]) { _seen[_c] = 1; _distinct++; }
				}
				fprintf(stderr, "[imagemap]   %dx%d isMasked=%d alpha=%s  index0=%d of %d (%.1f%%)  distinct=%d\n",
				        (int)imgp->w, (int)imgp->h, (int)imgp->isMasked,
				        imgp->alpha ? "yes" : "no", _zero, _n, 100.0 * _zero / (double)_n, _distinct);
				fflush(stderr);
			}
#endif

			total_image_mem += imgp->w * imgp->h;

#ifdef	_IMAP_TEXTURE_MEM_
			SLong	imgwidth = imgp->w;
			SLong	imgheight = imgp->h;

			dbg_total_mem = total_image_mem;

 			if (DoingAC)
 			{
 				total_ac_mem += imgwidth*imgheight;
 			}
 			else
 			{
 				if (DoingCock)
 				{
 					total_cockpit_mem += imgwidth*imgheight;
 				}
				else
				{
					if (DoingPilotedAC)
						total_piloted_ac_mem += imgwidth*imgheight;
				}
 			}
#endif

			if (imgp->w == 0)
				INT3;

			ret_val = TRUE;
		}
		else
			_Error.EmitSysErr("COULD NOT ALLOCATE IMAGEMAP %d",file_no);
	}
	assert (ULong(supermap->imagemaptable[file_no])!=0xfdfdfdfd);
	return(ret_val);
}

void	ImageMap_Desc::FixLbmImageMap(fileblock* fblockptr)
{
	struct LbmSearch
	{
		IFFHunkSearch bmhd, cmap, alfa, body;
	}
	lbmSearch;

	const SLong searchCount=sizeof(LbmSearch)/sizeof(IFFHunkSearch);

	lbmSearch.bmhd.searchVal=*(ULong*)"BMHD";
	lbmSearch.cmap.searchVal=*(ULong*)"CMAP";
	lbmSearch.alfa.searchVal=*(ULong*)"ALFA";
	lbmSearch.body.searchVal=*(ULong*)"BODY";
	lbmSearch.bmhd.hunkPtr=
		lbmSearch.cmap.hunkPtr=
		lbmSearch.alfa.hunkPtr=
		lbmSearch.body.hunkPtr=NULL;

	UByte* buffer = (UByteP) fblockptr->getdata();
#if defined(BOB_LINUX)
	const UByteP	cend = buffer + fblockptr->getsize();
#endif
	UByte	*tmp;
	SWord	picwidth,picheight,picy,picx,x,y;
	SLong	blocksize;
	int		colline;

	picwidth = picheight = 1;

#if defined(BOB_LINUX)
	if (!buffer)
	{
		w = h = 1;
		isMasked = 1;
		hTextureMap = 0;
		body = new UByte[1];
		body[0] = 0;
		return;
	}
#endif
	SearchIFFHunks(searchCount,(IFFHunkSearch*)&lbmSearch,buffer);

	w=0;
	h=0;
	isMasked = 0;
	hTextureMap = 0;

	tmp = lbmSearch.bmhd.hunkPtr;
	if (tmp)
	{
		tmp = ReadWord(tmp,picwidth);
		tmp = ReadWord(tmp,picheight);
		tmp += 5;
		if (*tmp)
			isMasked = 1;
	}

	tmp = lbmSearch.cmap.hunkPtr;
	if (tmp)
	{
		UByteP	palptr;

		tmp = ReadLong((UByteP)(tmp-4),blocksize);

		if (blocksize < 256)
		{

			paletteindex = blocksize;
			tmp += blocksize;
		}
		else
		{
			palette = new UByte[blocksize];
			if (palette)
			{
				palptr = palette;

				for (colline = 0; colline < blocksize; colline++)
				{
					*palptr = *tmp;
					palptr++;
					tmp++;
				}
			}
		}
	}

	tmp = lbmSearch.alfa.hunkPtr;
	if (tmp)
	{
		alpha = new UByte[picwidth*picheight];
		if (alpha)
		{

			isMasked = 0;
			ULong	BytesPerScanLine = picwidth;
			UByteP	logicalscreenptr = alpha;

			int	y, x;
			for (y=0; y < picheight; y ++)
			{
				UByteP	c = tmp;
				SLong	width = picwidth;
				SLong	x = 0;
				SLong	minx = 0;
				SLong	maxx = picwidth - 1;

				#define	TRANSFERVALUESIZE	UByte
				#define	LOADVALUE(x)	TRANSFERVALUE=x
				#define	COPYVALUE(t,s)	*t++=s
				#define	return(s)

				{
				#include "LBMCPP.H"

				tmp = c;
				#undef	return
			}
		}
	}

	tmp = lbmSearch.body.hunkPtr;
	if (tmp)
	{
		body = new UByte[picwidth*picheight];
		if (body)
		{
			ULong	BytesPerScanLine = picwidth;
			UByteP	logicalscreenptr = body;

			w=picwidth;
			h=picheight;

			int	y, x;
			for (y=0; y < picheight; y ++)
			{
				UByteP	c = tmp;
				SLong	width = picwidth;
				SLong	x = 0;
				SLong	minx = 0;
				SLong	maxx = picwidth - 1;

				#define	TRANSFERVALUESIZE	UByte
				#define	LOADVALUE(x)	TRANSFERVALUE=x
				#define	COPYVALUE(t,s)	*t++=s
				#define	return(s)

				{
				#include "LBMCPP.H"

				tmp = c;
				#undef	return
			}
		}
	}


	}

void  ImageMap::FixupImageMap(void*	&dataarea,ULong&	datalengthin)
{
}

void ImageMap::UnLoadImageMap(ImageMapNumber imagemap_number)
{
 	UWord	file_no = imagemap_number & 0xFF;
	UWord	dir_no = imagemap_number >> 8;

	if(superimagemaptable[dir_no].imagemaptable[file_no]!=NULL)
	{
		ImageMapDescPtr imgp = superimagemaptable[dir_no].imagemaptable[file_no];				
		
		SWord imgwidth,imgheight;								
#ifdef	_IMAP_MEM_DEBUG_
	if (memtable[dir_no][file_no])
		INT3;

	memtable[dir_no][file_no] = true;
#endif
		imgwidth = imgp->w;										
		imgheight = imgp->h;									

		total_image_mem -= imgwidth*imgheight;					

		delete imgp;

		superimagemaptable[dir_no].imagemaptable[file_no] = NULL;		
	}
}

void ImageMap::UnLoadImageMapPtrs()
{
	UWord	index_list;
	int		i;
	UWord	file_no;
	ImageMapBitField* imagemapfield;
	UWord	maxmap, mapoff;

	for (i=0; i < supercnt; i++)
	{
		imagemapfield = &superimagemaptable[i].imbf;
		mapoff = superimagemaptable[i].nomaps;
		maxmap = mapoff << 1;

		for(index_list=ImageMapBitMIN;index_list<maxmap;index_list++)
		{
			if ((*imagemapfield)[(ImageMapBit)index_list])
			{
				*imagemapfield%=(ImageMapBit)index_list;

				file_no = index_list;
				if (index_list > mapoff)
					file_no -= mapoff;

#ifdef	_IMAP_MEM_DEBUG_
	if (superimagemaptable[i].imagemaptable[file_no])
	{
		if (memtable[i][file_no])
			INT3;

		memtable[i][file_no] = true;
	}
#endif
				UnLoadImageMapPtr(&superimagemaptable[i],file_no);
			}
		}
	}

	Three_Dee.newpalettes = NULL;					
}

void ImageMap::UnLoadImageMapPtr(SuperMap*	supermap, UWord	file_no)
{
	ImageMapDescPtr imgp = supermap->imagemaptable[file_no];
 	if (imgp)													
	{
		SWord imgwidth,imgheight;								

		imgwidth = imgp->w;										
		imgheight = imgp->h;									

		total_image_mem -= imgwidth*imgheight;					

		delete imgp;											
		supermap->imagemaptable[file_no] = NULL;
	}
}

void ImageMap::UnLoadImageMaps()
{
	UWord	index_list;
	int		i;
	UWord	file_no;
	ImageMapBitField* imagemapfield;
	UWord	maxmap;

	for (i=0; i < supercnt; i++)
	{
		maxmap = superimagemaptable[i].nomaps;
		for(file_no=0;file_no<maxmap;file_no++)
		{
#ifdef	_IMAP_MEM_DEBUG_
	if (superimagemaptable[i].imagemaptable[file_no])
	{
		if (memtable[i][file_no])
			INT3;

		memtable[i][file_no] = true;
	}
#endif
			UnLoadImageMapPtr(&superimagemaptable[i],file_no);
		}

		imagemapfield = &superimagemaptable[i].imbf;
		for (index_list=ImageMapBitMIN;index_list<ImageMapBitMAX;index_list++)
			*imagemapfield%=(ImageMapBit)index_list;
	}

	Three_Dee.newpalettes = NULL;
}

#if BOB_LINUX
extern "C" const void* bob_imagemap_ptr_of(long number)
{
	if (number < 0) return 0;
	return (const void*)Image_Map.GetImageMapPtrDontLoad((ImageMapNumber)number);
}

extern "C" long bob_imagemap_number_of(const void* p)
{
	if (!p) return -1;
	for (int d = 0; d < MaxMapDirs; d++)
		for (int f = 0; f < 256; f++) {
			ImageMapDescPtr q = Image_Map.GetImageMapPtrDontLoad((ImageMapNumber)((d << 8) | f));
			if (q && (const void*)q == p) return (long)((d << 8) | f);
		}
	return -1;
}
#endif
