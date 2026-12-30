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

#include	<stdio.h>
#include	<windows.h>
#include	<math.h>
#define		F_GRAFIX
#define		F_SOUNDS
#define		F_BATTLE
#include	"DOSDEFS.H"
#include	"FILEMAN.H"
#include	"HARDPASM.H"
#include	"MATHASM.H"
#include	"MYMATH.H"
#include	"DISPLAY.H"
#include	"AREATYPE.H"
#include	"LANDSCAP.H"

#include "PROF.H"

#ifndef 	IN_MIGLAND_CPP
	#define		IN_MIGLAND_CPP	0
#endif

#ifndef	NDEBUG
#endif




LandMapNumRecord	lmnr;
LandMapNumRecord*	LandMapNum::pRecord=&lmnr;

struct raiseLnStore
{
	int next;

	UByte sideType;
	UByte pt[28];
	raiseLnStore()
	{
		next = 0;
	}
	inline bool addLn( UByte from, UByte to )
	{
		if ( next == 28 ) 
		{
			return false;
		}
		pt[next++]=from;
		pt[next++]=to;
		return true;
	}
#ifndef NDEBUG
	inline void output( UByte* &dest, int maxVertex )
#else
	inline void output( UByte* &dest )
#endif
	{
		*dest++=sideType;
		*dest++=UByte(next>>1);
		for ( int i = 0; i < next; i++ )
		{
#ifndef NDEBUG
			if ( pt[i] >= maxVertex )
				INT3;
#endif
			*dest++=pt[i];
		}
	}
};

const UByte NULLROW = 100;
struct raiseLnSorter
{
#ifndef NDEBUG
	int maxVertex;
#endif
	UByte sideToRow[NUM_SIDE_TYPES];
	raiseLnStore row[100];
	int next;
#ifndef NDEBUG
	raiseLnSorter( int maxVertexCount )
	{
		maxVertex = maxVertexCount;
#else
	raiseLnSorter()
	{
#endif
		next = 0;
		for ( int i = 0; i < NUM_SIDE_TYPES; i++ )
			sideToRow[i] = NULLROW;
	}

	inline void addLn( raiseSide side, UByte startP, UByte endP )
	{
		UByte sideType; for ( sideType = 0; sideType < NUM_SIDE_TYPES; sideType++ )
		{
			if ( Land_Scape.SideLookUp[sideType] == side )
				break;
		}
#ifndef NDEBUG
		if ( sideType == NUM_SIDE_TYPES )
			INT3;
		if ( startP >= maxVertex )
			INT3;
		if ( endP >= maxVertex )
			INT3;
#endif

		UByte rowN = sideToRow[sideType];
		if ( rowN == NULLROW || !row[rowN].addLn( startP, endP ) )
		{
			rowN = (UByte)next++;
#ifndef NDEBUG
			if ( rowN == NULLROW )
				INT3;
#endif
			sideToRow[sideType] = rowN;
			row[rowN].sideType = sideType;
			row[rowN].addLn( startP, endP );
		}
	}
	inline void output( UByte* &dest )
	{
		*dest++=next;
		for ( int i = 0; i<next; i++ )
		{
#ifndef NDEBUG
			row[i].output( dest, maxVertex );
#else
			row[i].output( dest );
#endif
		}
	}
};

struct ptLine
{
	UByte pt;
	UByte at;
	ptLine()
	{
		at = AT_NULL;
		pt = PT_NULL;
	}
};

const int MAX_LAND_POINT_CONNECTIONS = 5;

struct multiLnPt
{
	ptLine line[MAX_LAND_POINT_CONNECTIONS];
	inline void addLn( UByte at, UByte pt )
	{
		for ( int i = 0; i<MAX_LAND_POINT_CONNECTIONS; i++ )
			if ( line[i].pt == PT_NULL )
			{
				line[i].pt = pt;
				line[i].at = at;
				break;
			}
	}
};

void DebugPrintBlock(SLong world_x,SLong world_z)
{
	UByte block[128];
	block[4]=UByte(0);
	SLong xof=(world_x&0x1FFFFF)>>10;
	SLong val=world_x>>(17+3);
	block[2]=UByte(val&0x7)+'1';
	val>>=3;
	block[0]=UByte(val)+'1';
	SLong zof=2047-((world_z&0x1FFFFF)>>10);
	val=world_z>>(17+3);
	block[3]=UByte(val&0x7)+'1';
	val>>=3;
	block[1]=UByte(val)+'1';
	OutputDebugString((char*)block);
	sprintf((char*)block,", xoff %d",xof);
	OutputDebugString((char*)block);
	sprintf((char*)block,", zoff %d\n",zof);
	OutputDebugString((char*)block);
}

inline ULong _northIndex(SLong x,SLong z)
{
	return ((0x1FF&z)<<3)+(0x7&(x>>6));
}
inline ULong _northBlock(SLong x)
{
	return 0x7&(x>>(6+17));
}
inline ULong _eastIndex(SLong x,SLong z)
{
	SLong real_x=(x&~0x3F)+(0x3F-(x&0x3F));
	return ((real_x&0x1FF)<<3)+(0x7&(z>>6));
}
inline ULong _eastBlock(SLong z)
{
	return 0x7&(z>>(6+17));
}

inline ULong _seekNextIndex(ULong index)
{
#if defined(BOB_LINUX)
	return (index+1) & 0xFFF;
#else
	return index+1;
#endif
}

typedef class LSFileBlock
{
	void*			data;
	public:
	LSFileBlock(	FileNum myfile,
					SLong length=0x1000,
					SLong offset=0,
					Bool skipread=TRUE)
	{data=FILEMAN.loadCDfile(myfile,length,offset,skipread);}
	void *GetData()	{return (data);}
}
*LSFileBlockPtr;

#include	"MIGLAND.H"

#pragma auto_inline(off)

#include "JIMTRI.CPP"

const double PI = 3.141592654;

CDataBlock::CDataBlock(CCacheBlock* pCacheBlk,ULong dlen,UByte* pData)
{
	pCacheBlock=pCacheBlk;
	pCacheBlock->pData=this;
	dataLen=dlen;
	UByte*	pDataDest=&pDataStart;
	memcpy(pDataDest, pData, dlen);
}

CDataBlock::~CDataBlock()
{

	CCacheBlock* pTmp = pCacheBlock;

	pCacheBlock = NULL;
	if (pTmp!=NULL)	pTmp->Remove();
}

#undef new

void* CDataBlock::operator new(size_t sz,ULong dataLen)
{
	assert(pAlloc!=NULL&&" data block allocator not initialised");
	return (void*)pAlloc->Alloc(dataLen+sz);
}
#define new DEBUG_NEW

CPrimaryDB::CPrimaryDB(CPrimaryCB* pCacheBlk,ULong dlen,UByte* pData)
{
	pCacheBlock=pCacheBlk;
	pCacheBlock->pData=this;
	dataLen=dlen;
	UByte*	pDataDest=&pDataStart;
	memcpy(pDataDest, pData, dlen);
}

CPrimaryDB::~CPrimaryDB()
{

	CPrimaryCB* pTmp = pCacheBlock;

	pCacheBlock = NULL;
	if (pTmp!=NULL)	pTmp->Remove();
}

#undef new
void* CPrimaryDB::operator new(size_t sz,ULong dataLen)
{
	assert(pAlloc!=NULL&&" data block allocator not initialised");
	return (void*)pAlloc->Alloc(dataLen+sz);
}
#define new DEBUG_NEW

ULong l1st,l2nd,l3rd,l4th;

void CDecompressData::putline(SLong sx,SLong sy,SLong ex,SLong ey,SLong colour)
{
}

void CDecompressData::putpixel(SLong col,SLong x,SLong y)
{
}

void CDecompressData::CalculateNVecs(	PointDef* pntArray,UByte* polyDesc,
										NormalList* nList)
{
	if (!lightShadingEnabled) return;

	int fanCnt=*polyDesc++;

	while (fanCnt--)
	{
		int triCnt=*polyDesc++;
		int v1=*polyDesc++;
		int v3=*polyDesc++;

		NormalList fanPointNormal;
		fanPointNormal.count=0;
		fanPointNormal.ni=
		fanPointNormal.nj=
		fanPointNormal.nk=0.;

		while (triCnt--)
		{
		 	int v2=v3;
			v3=*polyDesc++;

			struct fVec
			{
				Float i,j,k;
			}
			a,b,c;

			a.i=512.*Float(pntArray[v1].x);
			a.j=_altitudeScale*Float(pntArray[v1].alt);
			a.k=130560.-512.*Float(pntArray[v1].z);

			b.i=512.*Float(pntArray[v2].x);
			b.j=_altitudeScale*Float(pntArray[v2].alt);
			b.k=130560.-512.*Float(pntArray[v2].z);

			c.i=512.*Float(pntArray[v3].x);
			c.j=_altitudeScale*Float(pntArray[v3].alt);
			c.k=130560.-512.*Float(pntArray[v3].z);

			b.i-=a.i; b.j-=a.j; b.k-=a.k;
			c.i-=a.i; c.j-=a.j; c.k-=a.k;

			a.i=(b.j*c.k)-(b.k*c.j);
			a.j=(b.k*c.i)-(b.i*c.k);
			a.k=(b.i*c.j)-(b.j*c.i);

			Float mag=(a.i*a.i)+(a.j*a.j)+(a.k*a.k);
			mag=sqrt(mag);
			if (mag!=0.)
			{
				a.i/=mag; a.j/=mag; a.k/=mag;

				fanPointNormal.ni+=a.i;
				fanPointNormal.nj+=a.j;
				fanPointNormal.nk+=a.k;
				fanPointNormal.count++;

				nList[v2].ni+=a.i;
				nList[v2].nj+=a.j;
				nList[v2].nk+=a.k;
				nList[v2].count++;

				nList[v3].ni+=a.i;
				nList[v3].nj+=a.j;
				nList[v3].nk+=a.k;
				nList[v3].count++;
			}
		}
		if (fanPointNormal.count>1)
		{
			Float mag=	(fanPointNormal.ni*fanPointNormal.ni)+
						(fanPointNormal.nj*fanPointNormal.nj)+
						(fanPointNormal.nk*fanPointNormal.nk);
			mag=sqrt(mag);
			fanPointNormal.ni/=mag;
			fanPointNormal.nj/=mag;
			fanPointNormal.nk/=mag;
		}
		nList[v1].ni+=fanPointNormal.ni;
		nList[v1].nj+=fanPointNormal.nj;
		nList[v1].nk+=fanPointNormal.nk;
		nList[v1].count++;
	}
}

CDecompressData::CDecompressData()
{
	lightShadingEnabled=false;

	pGenTri=genTri2;

	static PointList plReset =
	{0,0,
	{NULLCON,NULLCON,NULLCON,NULLCON},
	0,
	NULLCON,NULLCON,0,
	{NULLCON,NULLCON,NULLCON,NULLCON,NULLCON,NULLCON,NULLCON}
	};

	static PointList plPoint0 =
	{0,0,
	{1,NULLCON,NULLCON,NULLCON},
	0,
	1,3,0,
	{NULLCON,NULLCON,NULLCON,NULLCON,NULLCON,NULLCON,NULLCON}
	};

	static PointList plPoint1 =
	{256,0,
	{2,NULLCON,NULLCON,NULLCON},
	0,
	2,0,0,
	{NULLCON,NULLCON,NULLCON,NULLCON,NULLCON,NULLCON,NULLCON}
	};

	static PointList plPoint2 =
	{256,256,
	{3,NULLCON,NULLCON,NULLCON},
	0,
	3,1,0,
	{NULLCON,NULLCON,NULLCON,NULLCON,NULLCON,NULLCON,NULLCON}
	};

	static PointList plPoint3 =
	{0,256,
	{0,NULLCON,NULLCON,NULLCON},
	0,
	0,2,0,
	{NULLCON,NULLCON,NULLCON,NULLCON,NULLCON,NULLCON,NULLCON}
	};

	pplReset = &plReset;
	pplPoint0 = &plPoint0;
	pplPoint1 = &plPoint1;
	pplPoint2 = &plPoint2;
	pplPoint3 = &plPoint3;

	pDataStart=new UByte[TEMP_DECOMP_BUFF_SIZE];
}

CDecompressData::~CDecompressData()
{
	delete [] pDataStart;
}

void CDecompressData::FakePointsLinesPolys(UByte*& inptr,UWord result)
{
	Max_Points=4;
	topEdgeCnt=rightEdgeCnt=bottomEdgeCnt=leftEdgeCnt=0;
	lowestAlt=highestAlt=0;
	*PolyPtr++=JOIN_POLY_NEXT;
	*PolyPtr++=UByte(result);
	*PolyPtr++=3;
	*PolyPtr++=0;
	*PolyPtr++=1;
	*PolyPtr++=2;
	*PolyPtr++=3;
	*PolyPtr++=JOIN_ROAD_NEXT;
	*LinePtr++=JOIN_POLY_NEXT;
}

void CDecompressData::UnPack(ULong x,ULong z,UByte*& ip,CDataBlock*& pDataBlk)
{
#ifdef	_BLOCK_POS_DEBUGS_
	char	block[255];

	block[4]=char(0);
	SLong xof=(x&0x1FFFFF)>>10;
	SLong val=x>>(17+3);
	block[2]=char(val&0x7)+'1';
	val>>=3;
	block[0]=char(val)+'1';
	SLong zof=2047-((z&0x1FFFFF)>>10);
	val=z>>(17+3);
	block[3]=char(val&0x7)+'1';
	val>>=3;
	block[1]=char(val)+'1';

	UWord cw=GETFPCW();
	::AfxTrace("Loading Block: %s ... xoff = %d   zoff = %d\n",block,xof,zof);
	SETFPCW(cw);
#endif

	UByte* inptr=ip;
	static UByte LineBuff[6000];
	static UByte PolyBuff[6000];

	PolyStream=PolyPtr=PolyBuff;
	LineStream=LinePtr=LineBuff;

	lowestAlt=0x7FFFFFFF;
	highestAlt=0;

	UWord result=FindEdgePoints(inptr);

	if (result&0x8000)	FakePointsLinesPolys(inptr,result);
	else				FindPointsLinesPolys(inptr);

	MakeIntermediateData();

	CCacheBlock* pCacheBlk;
#undef new
	pCacheBlk = new CCacheBlock(x,z);
	pDataBlk = new(dataLen) CDataBlock(pCacheBlk,dataLen,pDataStart);
#define	new DEBUG_NEW
	pCacheBlk->Insert();

	ip=inptr;

#ifdef	_BLOCK_POS_DEBUGS_
	cw=GETFPCW();
	::AfxTrace("... O.K.\n");
	SETFPCW(cw);
#endif
}

SLong lastX,lastZ,lastRez;
void CDecompressData::DebugDumpIData(void* pVData)
{
	FILE* debFile=fopen("deb.txt","wt");

	UByte* pData=UByteP(pVData);

	fprintf(debFile,"lastX: %d lastZ: %d lastRez: %d\n\n",lastX,lastZ,lastRez);

	AltPointsHdr& aph=*(AltPointsHdr*)pData;

	fprintf(debFile,"struct AltPointsHdr\n");
	fprintf(debFile,"\tvertexCount: %d\n",aph.vertexCount);
	fprintf(debFile,"\ttopEdgePoints: %d\n",aph.topEdgePoints);
	fprintf(debFile,"\trightEdgePoints: %d\n",aph.rightEdgePoints);
	fprintf(debFile,"\tbottomEdgePoints: %d\n",aph.bottomEdgePoints);
	fprintf(debFile,"\tleftEdgePoints: %d\n",aph.leftEdgePoints);
	fprintf(debFile,"\tedgePointsStart: %d\n",aph.edgePointsStart);
	fprintf(debFile,"\tedgeListStart: %d\n",aph.edgeListStart);
	fprintf(debFile,"\tpolyDataStart: %d\n",aph.polyDataStart);
	fprintf(debFile,"\tedgeCount: %d\n\n",aph.edgeCount);

	PointDef* ppd=(PointDef*)(pData+sizeof(AltPointsHdr));

	int i; for (i=0;i<aph.vertexCount;i++){
		PointDef& pd=ppd[i];

		fprintf(debFile,"struct PointDef\n");
		fprintf(debFile,"\tx: %d\n",pd.x);
		fprintf(debFile,"\tz: %d\n",pd.z);
		fprintf(debFile,"\talt: %d\n",pd.alt);
		fprintf(debFile,"\tshadeVal: %d\n\n",pd.shadeVal);
	}

	pData=UByteP(&ppd[i]);
	EdgeDef* ped=(EdgeDef*)pData;
	for (i=0;i<aph.edgeCount;i++){
		EdgeDef& ed=ped[i];
		fprintf(debFile,"struct EdgeDef\n");
		fprintf(debFile,"\tstartPoint: %d\n",ed.startPoint);
		fprintf(debFile,"\tendPoint: %d\n",ed.endPoint);
		fprintf(debFile,"\tlength: %d\n",ed.length);
		fprintf(debFile,"\tnoOfPoints: %d\n",ed.noOfPoints);
		fprintf(debFile,"\tedgeOffset: %d\n",ed.edgeOffset);

		UByte* pEdgePointList=UByteP(&aph)+aph.edgePointsStart;
		if (ed.noOfPoints!=0){
			UByte* ptr=pEdgePointList+ed.edgeOffset;
			fprintf(debFile,"Edge points: ");
			int j; for (j=0;j<ed.noOfPoints;j++)
				fprintf(debFile,"%d,",ptr[j]);
			fprintf(debFile,"\n");
		}
	}

	pData=UByteP(&aph)+aph.polyDataStart;

	DrawDataHdr& ddh=*(DrawDataHdr*)pData;

	fprintf(debFile,"struct DrawDataHdr\n");
	fprintf(debFile,"\tnoOfPolys: %d\n",ddh.noOfPolys);
	fprintf(debFile,"\tnoOfLines: %d\n\n",ddh.noOfLines);

	pData+=sizeof(DrawDataHdr);

	fprintf(debFile,"Poly draw data\n");

	UByte* pDrw=pData;

	for (i=0;i<ddh.noOfPolys;i++){
		fprintf(debFile,"Colour: %d ",*pDrw++);
		int edges=*pDrw++;
		fprintf(debFile,"Edges: %d EdgeList: ",edges);
		int j; for (j=0;j<edges;j++){
		 	fprintf(debFile,"%d ",*pDrw++);
		}
		fprintf(debFile,"DirList: ");
		for (j=0;j<edges;j++){
			if (BITTEST(pDrw,j))	fprintf(debFile,"b");
			else					fprintf(debFile,"f");
		}
		fprintf(debFile,"\n");
		pDrw+=(edges+7)>>3;
	}

	fclose(debFile);
}

void CDecompressData::MakeIntData(	ULong x,ULong z,ULong rez,const bool doSheep,
									void* pData,
									CPrimaryDB*& pDataBlk)
{
	UnpackIntData((UByte*)pData,rez, x, z, doSheep);

 	CPrimaryCB*	pCacheBlk;
#undef new
 	pCacheBlk = new CPrimaryCB(x,z,rez);
 	pDataBlk = new(dataLen) CPrimaryDB(pCacheBlk,dataLen,pDataStart);
#define	new DEBUG_NEW
 	pCacheBlk->Insert();
}

#if defined(BOB_LINUX)
extern "C" int bob_sim_towns_flat(void)
{
	static int v = -1;
	if (v < 0) { const char* e = getenv("BOB_TOWNS_SOLID"); v = (e && *e == '1') ? 0 : 1; }
	return v;
}
static inline long SimRaiseHt(UByte type)
{
	if (type < 128 && bob_sim_towns_flat())
	{
		const int a = type & AT_MASK;
		if (a == AT_denseTown || a == AT_denseCity || a == AT_sparseCity) return 0;
	}
	return GetUnscaledRaiseHt(type);
}
#else
#define SimRaiseHt GetUnscaledRaiseHt
#endif
void CDecompressData::FindAltNType(SLong x,SLong z,DataRecord& dr,
									SLong& alt,UByte& type)
{
	UByte* pDS = UByteP(dr.pData);
	UByte* pDataStream=pDS;

	AltPointsHdr& aph=*(AltPointsHdr*)pDataStream;

	pDataStream+=sizeof(AltPointsHdr);

	PointDef* pntArray=(PointDef*)pDataStream;

	alt-=FT_500;
	if (alt<0)	alt=0;
	else		alt/=_altitudeScale;

	SLong i; for (i=0;i<aph.vertexCount;i++)
		if (pntArray[i].alt>=UWord(alt))
			break;

	if (i==aph.vertexCount)
	{
		alt=pntArray[0].alt;
		SLong i; for (i=1;i<aph.vertexCount;i++)
			if (pntArray[i].alt>alt)
				alt=pntArray[i].alt;
		alt*=_altitudeScale;
		return;
	}

	pDataStream+=sizeof(PointDef)*aph.vertexCount;

	DrawDataHdr& ddh=*(DrawDataHdr*)pDataStream;

	pDataStream+=sizeof(DrawDataHdr);

	int polyCnt=ddh.noOfPolys;

	UByte* isPointCliff = pDS+ddh.cliffOffset;
	if ( *isPointCliff++ )
	{
		PointDef droppedPoint[0xFF];
		{ 
			PointDef* dest = droppedPoint;
			PointDef* src = pntArray;
			for ( int j = 0; j< aph.vertexCount; j++ )
			{
				if ( isPointCliff++ )
				{
					*dest=*src++;
					dest->alt = 0;
					dest++;
				} else
				{
					*dest++=*src++;
				}
			}
		}
		while (polyCnt--)
		{
			type=*pDataStream++;
			if ( IsCliffBottom( type ) )
			{
	 			int fanCount=*pDataStream++;
				while (fanCount--)
				{
					int triCnt=*pDataStream++;
					int v1=*pDataStream++;
					int v3=*pDataStream++;
					while (triCnt--)
					{
						int v2=v3;
						v3=*pDataStream++;

						PointDef& p1=droppedPoint[v1];
						PointDef& p2=droppedPoint[v2];
						PointDef& p3=droppedPoint[v3];

						ULong minX,maxX;
						minMax(p1.x,p2.x,p3.x,minX,maxX);
						minX<<=9;
						maxX<<=9;

						if (x>=minX&&x<=maxX)
						{
							ULong minZ,maxZ;
							minMax(p1.z,p2.z,p3.z,minZ,maxZ);
							minZ<<=9;
							maxZ<<=9;

							if (z>=minZ&&z<=maxZ)
							{
								bool pointIn=HitTest(x,z,p1,p2,p3,alt);
								if (pointIn)
								{
									if (Save_Data.detail_3d[DETAIL3D_INCONSEQUENTIALS])
										alt+=SimRaiseHt(type);

									if (alt==0) alt=1;
									return;
								}
							}
						}
					}
				}
			} else
			{
	 			int fanCount=*pDataStream++;
				while (fanCount--)
				{
					int triCnt=*pDataStream++;
					int v1=*pDataStream++;
					int v3=*pDataStream++;
					while (triCnt--)
					{
						int v2=v3;
						v3=*pDataStream++;

						PointDef& p1=pntArray[v1];
						PointDef& p2=pntArray[v2];
						PointDef& p3=pntArray[v3];

						ULong minX,maxX;
						minMax(p1.x,p2.x,p3.x,minX,maxX);
						minX<<=9;
						maxX<<=9;

						if (x>=minX&&x<=maxX)
						{
							ULong minZ,maxZ;
							minMax(p1.z,p2.z,p3.z,minZ,maxZ);
							minZ<<=9;
							maxZ<<=9;

							if (z>=minZ&&z<=maxZ)
							{
								bool pointIn=HitTest(x,z,p1,p2,p3,alt);
								if (pointIn)
								{
									if (Save_Data.detail_3d[DETAIL3D_INCONSEQUENTIALS])
										alt+=SimRaiseHt(type);

									if (alt==0) alt=1;
									return;
								}
							}
						}
					}
				}
			}
		}
	} else
	{
		while (polyCnt--)
		{
			type=*pDataStream++;
	 		int fanCount=*pDataStream++;
			while (fanCount--)
			{
				int triCnt=*pDataStream++;
				int v1=*pDataStream++;
				int v3=*pDataStream++;
				while (triCnt--)
				{
					int v2=v3;
					v3=*pDataStream++;

					PointDef& p1=pntArray[v1];
					PointDef& p2=pntArray[v2];
					PointDef& p3=pntArray[v3];

					ULong minX,maxX;
					minMax(p1.x,p2.x,p3.x,minX,maxX);
					minX<<=9;
					maxX<<=9;

					if (x>=minX&&x<=maxX)
					{
						ULong minZ,maxZ;
						minMax(p1.z,p2.z,p3.z,minZ,maxZ);
						minZ<<=9;
						maxZ<<=9;

						if (z>=minZ&&z<=maxZ)
						{
							bool pointIn=HitTest(x,z,p1,p2,p3,alt);
							if (pointIn)
							{
								if (Save_Data.detail_3d[DETAIL3D_INCONSEQUENTIALS])
									alt+=SimRaiseHt(type);

								if (alt==0) alt=1;
								return;
							}
						}
					}
				}
			}
		}
	}
	alt=0;
}

void CDecompressData::FindRoughAlt(SLong x,SLong y,SLong z,DataRecord& dr,SLong& alt)
{
	const int SCALED_FT_2000=FT_2000/_altitudeScale;
	UByte* pDataStream=UByteP(dr.pData);
	AltPointsHdr& aph=*(AltPointsHdr*)pDataStream;
	pDataStream+=sizeof(AltPointsHdr);
	PointDef* pntArray=(PointDef*)pDataStream;
	y/=_altitudeScale;

	alt=0;
	SLong i; for (i=0;i<aph.vertexCount;i++)
	{
		if (pntArray[i].alt>=UWord(alt))
		{
			alt=pntArray[i].alt;
		 	if (alt+SCALED_FT_2000<y) break;
		}
	}
	alt*=_altitudeScale;
}

bool CDecompressData::HitTest(	SLong x,SLong z,
								PointDef& p1,PointDef& p2,PointDef& p3,
								SLong& alt)
{
	if ((ULong(p1.x)<<9)==x&&(ULong(p1.z)<<9)==z){
		alt=_altitudeScale*p1.alt;
		return true;
	}
	else if ((ULong(p2.x)<<9)==x&&(ULong(p2.z)<<9)==z){
		alt=_altitudeScale*p2.alt;
		return true;
	}
	else if ((ULong(p3.x)<<9)==x&&(ULong(p3.z)<<9)==z){
		alt=_altitudeScale*p3.alt;
		return true;
	}

	PointDef* pnt[3];

	pnt[0]=&p1;
	pnt[1]=&p2;
	pnt[2]=&p3;

	int i; for (i=0;i<3;i++){
		UWord val=PointInTriangle(x,z,*pnt[i],*pnt[(i+1)%3],*pnt[(i+2)%3],alt);
		if (val==0)	return false;
		else if (val==1)  return true;
	}
	return false;
}

UWord CDecompressData::PointInTriangle(	SLong x,SLong z,
										PointDef& p1,PointDef& p2,PointDef& p3,
										SLong& alt)
{
	const Float ABIT=.00000001;
	const Float ONE_PLUS_A_BIT=1.+ABIT;
	const Float ZERO_MINUS_A_BIT=0.-ABIT;

	struct fPnt{Float x,z,alt;};

	fPnt fp1,fp2,fp3,fpTest;

	fp1.x=Float(ULong(p1.x)<<9); fp1.z=Float(ULong(p1.z)<<9); fp1.alt=Float(p1.alt);
	fp2.x=Float(ULong(p2.x)<<9); fp2.z=Float(ULong(p2.z)<<9); fp2.alt=Float(p2.alt);
	fp3.x=Float(ULong(p3.x)<<9); fp3.z=Float(ULong(p3.z)<<9); fp3.alt=Float(p3.alt);

	fpTest.x=Float(x); fpTest.z=Float(z);

	fPnt a,b,q;

	a.x=fp3.x-fp1.x;
	a.z=fp3.z-fp1.z;
	a.alt=fp3.alt-fp1.alt;

	b.x=fp2.x-fp1.x;
	b.z=fp2.z-fp1.z;
	b.alt=fp2.alt-fp1.alt;

	if (a.z==0. || b.z==0. || (a.x*b.z==b.x*a.z)) return UWord(0xFFFF);

	q.x=fpTest.x-fp1.x;
	q.z=fpTest.z-fp1.z;

	Float u,v;

	if (a.z!=0.){
		v=(q.x*a.z-q.z*a.x)/(b.x*a.z-b.z*a.x);
		u=(q.z-v*b.z)/a.z;
	}
	else{
		u=(q.x*b.z-q.z*b.x)/(a.x*b.z-b.x*a.z);
		v=(q.z-u*a.z)/b.z;
	}

	if (u<ZERO_MINUS_A_BIT||u>ONE_PLUS_A_BIT) return UWord(0);
	if (v<ZERO_MINUS_A_BIT||v>ONE_PLUS_A_BIT) return UWord(0);

	if (u+v>ONE_PLUS_A_BIT) return UWord(0);

	q.alt=u*a.alt+v*b.alt;

	fpTest.alt=q.alt+fp1.alt;

	alt=SLong(_altitudeScale*fpTest.alt);

	return UWord(1);
}	

void CDecompressData::Skip(UByte*& ip,ULong blkCnt)
{
	UByte* inptr=ip;
	while(blkCnt--)
	{
#ifdef DO_LANDSCAPE_SKIPS
		if (inptr[0]==0x0D && inptr[1]==0x0A)
			inptr+=2;
#endif
#if defined(DEBUG_LANDSCAPE)
		inptr+=4;
#endif
		UWord result=SkipEdgePoints(inptr);
		if (result==1)		skipToNextFFFF(inptr);
		else if (result==0)	SkipPointsLinesPolys(inptr);
	}
	ip=inptr;
}

void CDecompressData::CopyData(UByte*& ip,UByte* pdst)
{
	UByte* inptr=ip;
#ifdef DO_LANDSCAPE_SKIPS
	if (inptr[0]==0x0D && inptr[1]==0x0A)
		inptr+=2;
#endif

#if defined(DEBUG_LANDSCAPE)
#ifdef _BLOCK_POS_DEBUGS_
	UWord cw=GETFPCW();
	::AfxTrace("Copying Block: %02x%02x%02x\n", inptr[2],inptr[1],inptr[0] );
	SETFPCW(cw);
#endif
	*pdst++=*inptr++;
	*pdst++=*inptr++;
	*pdst++=*inptr++;
	*pdst++=*inptr++;
#endif

	UWord result=copyHeader(inptr,pdst);
	if (result==1)		copyToNextFFFF(inptr,pdst);
	else if(result==0)	copyBody(inptr,pdst);
	ip=inptr;
}

void CDecompressData::copyToNextFFFF(UByte*& ip,UByte* pdst)
{
	UByte* inptr=ip;
	while (*(UWord*)inptr!=UWord(0xFFFF)) *pdst++=*inptr++;
	*(UWord*)pdst=UWord(0xFFFF);
	inptr+=2;
	ip=inptr;
}

void CDecompressData::skipToNextFFFF(UByte*& ip)
{
	UByte* inptr=ip;
	while (*(UWord*)inptr!=UWord(0xFFFF)) inptr++;
	inptr+=2;
	ip=inptr;
}

UWord CDecompressData::SkipEdgePoints(UByte*& ip)
{
	UByte* inptr=ip;
	UByte	tmp[5];

	pointdec[0]=*pplPoint0;
	pointdec[1]=*pplPoint1;
	pointdec[2]=*pplPoint2;
	pointdec[3]=*pplPoint3;

	int i; for (i=4;i<256;pointdec[i++]=*pplReset);

	Max_Points=4;

	UByte*	b0=tmp;
	tmp[0]=*inptr++;
	tmp[1]=*inptr++;
	tmp[2]=*inptr++;
	tmp[3]=*inptr++;
	if (tmp[0]==0xFF && tmp[1]==0xFF && tmp[3]==0xFF)	
	{
		ip=inptr;
		return UWord(2);
	}
	tmp[4]=*inptr++;

	altData=NO_ALT;
	if (tmp[0]&0x80)
	{
		tmp[0]&=0x7F;

		UByte x0=*inptr++;
		UByte x1=*inptr++;

		if (x0==0xFF && x1==0xFF)
		{
			altData=WORD_ALT;
			inptr+=12;
			ip=inptr;
			return UWord(1);
		}
		else
		{
			altData=BYTE_ALT;
			inptr+=4;
		}
	}

	int pts=*b0++;
	int upf=0;
	pointdec[upf].unpairedfrom[0]=1;
	if (pts)

	do{
		if (altData==NO_ALT)		inptr++;
		else if (altData==BYTE_ALT)	inptr+=2;
		else if (altData==WORD_ALT)	inptr+=4;

		PointsConnected(upf,Max_Points);
		pointdec[Max_Points].lastfrom=
			pointdec[Max_Points].unpairedfrom[0]=1;
		pointdec[Max_Points].lastto=upf;
		pointdec[upf].lastfrom=
			pointdec[upf].unpairedfrom[0]=
				Max_Points;
		pointdec[1].lastto=Max_Points;
		upf=Max_Points;
		Max_Points++;
	}while (--pts!=0);
	PointsConnected(upf,1);

	pts=*b0++;
	upf=1;
	pointdec[upf].unpairedfrom[0]=2;
	if (pts)
	do{
		if (altData==NO_ALT)		inptr++;
		else if (altData==BYTE_ALT)	inptr+=2;
		else if (altData==WORD_ALT)	inptr+=4;

		PointsConnected(upf,Max_Points);
		pointdec[Max_Points].lastfrom=
			pointdec[Max_Points].unpairedfrom[0]=2;
		pointdec[Max_Points].lastto=upf;
		pointdec[upf].lastfrom=
			pointdec[upf].unpairedfrom[0]=Max_Points;
		pointdec[2].lastto=Max_Points;
		upf=Max_Points;
		Max_Points++;
	}while (--pts!=0);
	PointsConnected(upf,2);

	pts=*b0++;
	upf=3;
	pointdec[2].unpairedfrom[0]=(UByte)upf;
	if (pts)
	do{
		if (altData==NO_ALT)		inptr++;
		else if (altData==BYTE_ALT)	inptr+=2;
		else if (altData==WORD_ALT)	inptr+=4;

		PointsConnected(upf,Max_Points);
		pointdec[Max_Points].lastfrom=
			pointdec[Max_Points].unpairedfrom[0]=(UByte)upf;
		pointdec[Max_Points].lastto=2;
		pointdec[upf].lastto=Max_Points;
		pointdec[2].lastfrom=
			pointdec[2].unpairedfrom[0]=Max_Points;
		upf=Max_Points;
		Max_Points++;
	}while (--pts!=0);
	PointsConnected(upf,2);

	pts=*b0++;
	upf=0;
	pointdec[3].unpairedfrom[0]=(UByte)upf;
	if (pts)
	do{
		if (altData==NO_ALT)		inptr++;
		else if (altData==BYTE_ALT)	inptr+=2;
		else if (altData==WORD_ALT)	inptr+=4;

		PointsConnected(upf,Max_Points);
		pointdec[Max_Points].lastfrom=
			pointdec[Max_Points].unpairedfrom[0]=(UByte)upf;
		pointdec[Max_Points].lastto=3;
		pointdec[upf].lastto=Max_Points;
		pointdec[3].lastfrom=
			pointdec[3].unpairedfrom[0]=Max_Points;
		upf=Max_Points;
		Max_Points++;
	}while (--pts!=0);
	PointsConnected(upf,3);

	Highest_Point_Defined=Max_Points;
	pts=*b0++;
	if (pts)
	do{
			Max_Points++;
	}while (--pts!=0);

	ip=inptr;
	return UWord(0);
}

UWord CDecompressData::copyHeader(UByte*& ip,UByte*& pdst)
{
	UByte* inptr=ip;
	UByte	tmp[5];

	pointdec[0]=*pplPoint0;
	pointdec[1]=*pplPoint1;
	pointdec[2]=*pplPoint2;
	pointdec[3]=*pplPoint3;

	int i; for (i=4;i<256;pointdec[i++]=*pplReset);

	Max_Points=4;

	UByte*	b0=tmp;
	*pdst++=tmp[0]=*inptr++;
	*pdst++=tmp[1]=*inptr++;
	*pdst++=tmp[2]=*inptr++;
	*pdst++=tmp[3]=*inptr++;

	if (tmp[0]==0xFF && tmp[1]==0xFF && tmp[3]==0xFF)	
	{
		ip=inptr;
		return UWord(2);
	}

	*pdst++=tmp[4]=*inptr++;

	altData=NO_ALT;
	if (tmp[0]&0x80)
	{
		tmp[0]&=0x7F;

		*pdst++=*inptr;
		*pdst++=*(inptr+1);

		if ((((*inptr++)<<8)+*inptr++)==0xFFFF)
		{
			altData=WORD_ALT;
			memcpy(pdst,inptr,12);
			pdst+=12;
			inptr+=12;
			ip=inptr;
			return UWord(1);
		}
		else
		{
			altData=BYTE_ALT;
			*pdst++=*inptr++;
			*pdst++=*inptr++;
			*pdst++=*inptr++;
			*pdst++=*inptr++;
		}
	}
	int pts=*b0++;
	int upf=0;
	pointdec[upf].unpairedfrom[0]=1;
	if (pts)

	do{
		if (altData==NO_ALT)
		{
			*pdst++=*inptr++;
		}
		else if (altData==BYTE_ALT)
		{
			*pdst++=*inptr++;
			*pdst++=*inptr++;
		}
		else if (altData==WORD_ALT)
		{
			*pdst++=*inptr++;
			*pdst++=*inptr++;
			*pdst++=*inptr++;
			*pdst++=*inptr++;
		}
		PointsConnected(upf,Max_Points);
		pointdec[Max_Points].lastfrom=
			pointdec[Max_Points].unpairedfrom[0]=1;
		pointdec[Max_Points].lastto=upf;
		pointdec[upf].lastfrom=
			pointdec[upf].unpairedfrom[0]=
				Max_Points;
		pointdec[1].lastto=Max_Points;
		upf=Max_Points;
		Max_Points++;
	}while (--pts!=0);
	PointsConnected(upf,1);

	pts=*b0++;
	upf=1;
	pointdec[upf].unpairedfrom[0]=2;
	if (pts)
	do{
		if (altData==NO_ALT)
		{
			*pdst++=*inptr++;
		}
		else if (altData==BYTE_ALT)
		{
			*pdst++=*inptr++;
			*pdst++=*inptr++;
		}
		else if (altData==WORD_ALT)
		{
			*pdst++=*inptr++;
			*pdst++=*inptr++;
			*pdst++=*inptr++;
			*pdst++=*inptr++;
		}
		PointsConnected(upf,Max_Points);
		pointdec[Max_Points].lastfrom=
			pointdec[Max_Points].unpairedfrom[0]=2;
		pointdec[Max_Points].lastto=upf;
		pointdec[upf].lastfrom=
			pointdec[upf].unpairedfrom[0]=Max_Points;
		pointdec[2].lastto=Max_Points;
		upf=Max_Points;
		Max_Points++;
	}while (--pts!=0);
	PointsConnected(upf,2);

	pts=*b0++;
	upf=3;
	pointdec[2].unpairedfrom[0]=(UByte)upf;
	if (pts)
	do{
		if (altData==NO_ALT)
		{
			*pdst++=*inptr++;
		}
		else if (altData==BYTE_ALT)
		{
			*pdst++=*inptr++;
			*pdst++=*inptr++;
		}
		else if (altData==WORD_ALT)
		{
			*pdst++=*inptr++;
			*pdst++=*inptr++;
			*pdst++=*inptr++;
			*pdst++=*inptr++;
		}
		PointsConnected(upf,Max_Points);
		pointdec[Max_Points].lastfrom=
			pointdec[Max_Points].unpairedfrom[0]=(UByte)upf;
		pointdec[Max_Points].lastto=2;
		pointdec[upf].lastto=Max_Points;
		pointdec[2].lastfrom=
			pointdec[2].unpairedfrom[0]=Max_Points;
		upf=Max_Points;
		Max_Points++;
	}while (--pts!=0);
	PointsConnected(upf,2);

	pts=*b0++;
	upf=0;
	pointdec[3].unpairedfrom[0]=(UByte)upf;
	if (pts)
	do{
		if (altData==NO_ALT)
		{
			*pdst++=*inptr++;
		}
		else if (altData==BYTE_ALT)
		{
			*pdst++=*inptr++;
			*pdst++=*inptr++;
		}
		else if (altData==WORD_ALT)
		{
			*pdst++=*inptr++;
			*pdst++=*inptr++;
			*pdst++=*inptr++;
			*pdst++=*inptr++;
		}
		PointsConnected(upf,Max_Points);
		pointdec[Max_Points].lastfrom=
			pointdec[Max_Points].unpairedfrom[0]=(UByte)upf;
		pointdec[Max_Points].lastto=3;
		pointdec[upf].lastto=Max_Points;
		pointdec[3].lastfrom=
			pointdec[3].unpairedfrom[0]=Max_Points;
		upf=Max_Points;
		Max_Points++;
	}while (--pts!=0);
	PointsConnected(upf,3);

	Highest_Point_Defined=Max_Points;
	pts=*b0++;
	if (pts)
	do{
			Max_Points++;
	}while (--pts!=0);

	ip=inptr;
	return UWord(0);
}


#define FAST_LAND "YES"
#include "DECOMP.CPP"
#undef FAST_LAND
#include "DECOMP.CPP"

void CDecompressData::FastSkipPLP(UByte*& inptr)
{
}

void CDecompressData::SkipPointsLinesPolys(UByte*& ip)
{
	UByte* inptr=ip;
	UByte	point=0;
	int	coordslastpoint=0;
	UByte endcode=*inptr++;
	for (int point=0;point<Max_Points;point++)
		while (pointdec[point].lastto==NULLCON || pointdec[point].unpairedfrom[0]!=NULLCON)
			if (endcode==JOIN_POLY_NEXT)
			{
				inptr++;
				coordslastpoint=point;

				int curr=point;
				int last=NULLCON;
				if (pointdec[curr].unpairedfrom)
					endcode=pointdec[curr].unpairedfrom[0];
				else
					endcode=*inptr++;

				while (endcode<JOIN_ROAD_NEXT)
				{
					if (endcode==JOIN_FOLLOW_TO)
						endcode=(UByte)pointdec[curr].lastto;
					elseif (endcode==JOIN_FOLLOW_FROM)
						endcode=(UByte)pointdec[curr].lastfrom;
					elseif (endcode==JOIN_NEW_COORDS)
					{
						endcode=Highest_Point_Defined++;

						if (altData==NO_ALT)		inptr+=2;
						else if (altData==BYTE_ALT)	inptr+=3;
						else if (altData==WORD_ALT)	inptr+=5;
					}
					coordslastpoint=endcode;
					PointsConnected(curr,endcode);

					if (last!=NULLCON)
						pointdec[curr].lastfrom=last;
					pointdec[curr].lastto=endcode;
					int i; for (i=0;i<4;i++)
						if (pointdec[curr].unpairedfrom[i]==endcode)
						{
							int j; for (j=i+1;j<4;j++)
								breakif (pointdec[curr].unpairedfrom[j]==NULLCON);
							pointdec[curr].unpairedfrom[i]=pointdec[curr].unpairedfrom[j-1];
							pointdec[curr].unpairedfrom[j-1]=NULLCON;
							break;
						}
					if (i==4)
					{
						int i; for (i=0;i<4;i++)
							breakif (pointdec[endcode].unpairedfrom[i]==NULLCON);
						pointdec[endcode].unpairedfrom[i]=(UByte)curr;
					}
					last=curr;
					curr=endcode;
					endcode=*inptr++;
				}
				PointsConnected(curr,point);
				pointdec[curr].lastfrom=last;
				pointdec[curr].lastto=point;
				pointdec[point].lastfrom=curr;
				int i; for (i=0;i<4;i++)
					if (pointdec[curr].unpairedfrom[i]==point)
					{
						int j; for (j=i+1;j<4;j++)
							breakif (pointdec[curr].unpairedfrom[j]==NULLCON);
						pointdec[curr].unpairedfrom[i]=pointdec[curr].unpairedfrom[j-1];
						pointdec[curr].unpairedfrom[j-1]=NULLCON;
						break;
					}
				if (i==4)
				{
					int i; for (i=0;i<4;i++)
						breakif (pointdec[point].unpairedfrom[i]==NULLCON);
					pointdec[point].unpairedfrom[i]=(UByte)curr;
				}

			}
			else
			{
				inptr++;
				int curr=point;
				endcode=(UByte)point;
				coordslastpoint=endcode;


				if (pointdec[curr].unpairedfrom)
				{
					endcode=pointdec[curr].unpairedfrom[0];
#ifdef	_DUFFDEBUG_
					if (endcode == JOIN_ROAD_NEXT)
						INT3;
#endif
				}
				else
					endcode=*inptr++;
				int last=NULLCON;
				while (endcode<JOIN_ROAD_NEXT)
				{
					if (endcode==JOIN_FOLLOW_TO)
						endcode=(UByte)pointdec[curr].lastto;
					elseif (endcode==JOIN_FOLLOW_FROM)
						endcode=(UByte)pointdec[curr].lastfrom;
					elseif (endcode==JOIN_NEW_COORDS)
					{
						endcode=Highest_Point_Defined++;
						if (altData==NO_ALT)		inptr+=2;
						else if (altData==BYTE_ALT)	inptr+=3;
						else if (altData==WORD_ALT)	inptr+=5;
					}
					PointsConnected(curr,endcode);
					coordslastpoint=endcode;

					if (last!=NULLCON)
						pointdec[curr].lastfrom=last;
					pointdec[curr].lastto=endcode;
					last=curr;
					curr=endcode;
					endcode=*inptr++;
				}
			}
	coordslastpoint=0;
	while (endcode!=JOIN_POLY_NEXT)
	{
		inptr++;
		endcode=*inptr++;
		if (endcode==JOIN_NEW_COORDS)
		{
			endcode=Highest_Point_Defined++;

			if (altData==NO_ALT)		inptr+=2;
			else if (altData==BYTE_ALT)	inptr+=3;
			else if (altData==WORD_ALT)	inptr+=5;
		}
		point=endcode;
		coordslastpoint=endcode;
		endcode=*inptr++;
		int curr=point;
		int last=NULLCON;
		while (endcode<JOIN_ROAD_NEXT)
		{
			if (endcode==JOIN_FOLLOW_TO)
				endcode=(UByte)pointdec[curr].lastto;
			elseif (endcode==JOIN_FOLLOW_FROM)
				endcode=(UByte)pointdec[curr].lastfrom;
			elseif (endcode==JOIN_NEW_COORDS)
			{
				endcode=Highest_Point_Defined++;

				if (altData==NO_ALT)		inptr+=2;
				else if (altData==BYTE_ALT)	inptr+=3;
				else if (altData==WORD_ALT)	inptr+=5;
			}
			PointsConnected(curr,endcode);
			coordslastpoint=endcode;
			if (last!=NULLCON)
				pointdec[curr].lastfrom=last;
			pointdec[curr].lastto=endcode;
			last=curr;
			curr=endcode;
			endcode=*inptr++;
		}
	}
	if (altData==WORD_ALT) inptr++;
	ip=inptr;
}

void CDecompressData::copyBody(UByte*& ip,UByte* pdst)
{
	UByte* inptr=ip;
	UByte	point=0;
	int	coordslastpoint=0;
	UByte endcode=*pdst++=*inptr++;
	for (int point=0;point<Max_Points;point++)
		while (pointdec[point].lastto==NULLCON || pointdec[point].unpairedfrom[0]!=NULLCON)
			if (endcode==JOIN_POLY_NEXT)
			{
				*pdst++=*inptr++;
				coordslastpoint=point;

				int curr=point;
				int last=NULLCON;
				if (pointdec[curr].unpairedfrom)
					endcode=pointdec[curr].unpairedfrom[0];
				else
					endcode=*pdst++=*inptr++;

				while (endcode<JOIN_ROAD_NEXT)
				{
					if (endcode==JOIN_FOLLOW_TO)
						endcode=(UByte)pointdec[curr].lastto;
					elseif (endcode==JOIN_FOLLOW_FROM)
						endcode=(UByte)pointdec[curr].lastfrom;
					elseif (endcode==JOIN_NEW_COORDS)
					{
						endcode=Highest_Point_Defined++;

						if (altData==NO_ALT)
						{
							*pdst++=*inptr++;
							*pdst++=*inptr++;
						}
						else if (altData==BYTE_ALT)
						{
							*pdst++=*inptr++;
							*pdst++=*inptr++;
							*pdst++=*inptr++;
						}
						else if (altData==WORD_ALT)
						{
							*pdst++=*inptr++;
							*pdst++=*inptr++;
							*pdst++=*inptr++;
							*pdst++=*inptr++;
							*pdst++=*inptr++;
						}
					}
					coordslastpoint=endcode;
					PointsConnected(curr,endcode);

					if (last!=NULLCON)
						pointdec[curr].lastfrom=last;
					pointdec[curr].lastto=endcode;
					int i; for (i=0;i<4;i++)
						if (pointdec[curr].unpairedfrom[i]==endcode)
						{
							int j; for (j=i+1;j<4;j++)
								breakif (pointdec[curr].unpairedfrom[j]==NULLCON);
							pointdec[curr].unpairedfrom[i]=pointdec[curr].unpairedfrom[j-1];
							pointdec[curr].unpairedfrom[j-1]=NULLCON;
							break;
						}
					if (i==4)
					{
						int i; for (i=0;i<4;i++)
							breakif (pointdec[endcode].unpairedfrom[i]==NULLCON);
						pointdec[endcode].unpairedfrom[i]=(UByte)curr;
					}
					last=curr;
					curr=endcode;
					endcode=*pdst++=*inptr++;
				}
				PointsConnected(curr,point);
				pointdec[curr].lastfrom=last;
				pointdec[curr].lastto=point;
				pointdec[point].lastfrom=curr;
				int i; for (i=0;i<4;i++)
					if (pointdec[curr].unpairedfrom[i]==point)
					{
						int j; for (j=i+1;j<4;j++)
							breakif (pointdec[curr].unpairedfrom[j]==NULLCON);
						pointdec[curr].unpairedfrom[i]=pointdec[curr].unpairedfrom[j-1];
						pointdec[curr].unpairedfrom[j-1]=NULLCON;
						break;
					}
				if (i==4)
				{
					int i; for (i=0;i<4;i++)
						breakif (pointdec[point].unpairedfrom[i]==NULLCON);
					pointdec[point].unpairedfrom[i]=(UByte)curr;
				}

			}
			else
			{
				*pdst++=*inptr++;
				int curr=point;
				endcode=(UByte)point;
				coordslastpoint=endcode;


				if (pointdec[curr].unpairedfrom)
					endcode=pointdec[curr].unpairedfrom[0];
				else
					endcode=*pdst++=*inptr++;
				int last=NULLCON;
				while (endcode<JOIN_ROAD_NEXT)
				{
					if (endcode==JOIN_FOLLOW_TO)
						endcode=(UByte)pointdec[curr].lastto;
					elseif (endcode==JOIN_FOLLOW_FROM)
						endcode=(UByte)pointdec[curr].lastfrom;
					elseif (endcode==JOIN_NEW_COORDS)
					{
						endcode=Highest_Point_Defined++;
						if (altData==NO_ALT)
						{
							*pdst++=*inptr++;
							*pdst++=*inptr++;
						}
						else if (altData==BYTE_ALT)
						{
							*pdst++=*inptr++;
							*pdst++=*inptr++;
							*pdst++=*inptr++;
						}
						else if (altData==WORD_ALT)
						{
							*pdst++=*inptr++;
							*pdst++=*inptr++;
							*pdst++=*inptr++;
							*pdst++=*inptr++;
							*pdst++=*inptr++;
						}
					}
					PointsConnected(curr,endcode);
					coordslastpoint=endcode;

					if (last!=NULLCON)
						pointdec[curr].lastfrom=last;
					pointdec[curr].lastto=endcode;
					last=curr;
					curr=endcode;
					endcode=*pdst++=*inptr++;
				}
			}
	coordslastpoint=0;
	while (endcode!=JOIN_POLY_NEXT)
	{
		*pdst++=*inptr++;
		endcode=*pdst++=*inptr++;
		if (endcode==JOIN_NEW_COORDS)
		{
			endcode=Highest_Point_Defined++;

			if (altData==NO_ALT)
			{
				*pdst++=*inptr++;
				*pdst++=*inptr++;
			}
			else if (altData==BYTE_ALT)
			{
				*pdst++=*inptr++;
				*pdst++=*inptr++;
				*pdst++=*inptr++;
			}
			else if (altData==WORD_ALT)
			{
				*pdst++=*inptr++;
				*pdst++=*inptr++;
				*pdst++=*inptr++;
				*pdst++=*inptr++;
				*pdst++=*inptr++;
			}
		}
		point=endcode;
		coordslastpoint=endcode;
		endcode=*pdst++=*inptr++;
		int curr=point;
		int last=NULLCON;
		while (endcode<JOIN_ROAD_NEXT)
		{
			if (endcode==JOIN_FOLLOW_TO)
				endcode=(UByte)pointdec[curr].lastto;
			elseif (endcode==JOIN_FOLLOW_FROM)
				endcode=(UByte)pointdec[curr].lastfrom;
			elseif (endcode==JOIN_NEW_COORDS)
			{
				endcode=Highest_Point_Defined++;

				if (altData==NO_ALT)
				{
					*pdst++=*inptr++;
					*pdst++=*inptr++;
				}
				else if (altData==BYTE_ALT)
				{
					*pdst++=*inptr++;
					*pdst++=*inptr++;
					*pdst++=*inptr++;
				}
				else if (altData==WORD_ALT)
				{
					*pdst++=*inptr++;
					*pdst++=*inptr++;
					*pdst++=*inptr++;
					*pdst++=*inptr++;
					*pdst++=*inptr++;
				}
			}
			PointsConnected(curr,endcode);
			coordslastpoint=endcode;
			if (last!=NULLCON)
				pointdec[curr].lastfrom=last;
			pointdec[curr].lastto=endcode;
			last=curr;
			curr=endcode;
			endcode=*pdst++=*inptr++;
		}
	}
	if (altData==WORD_ALT) *pdst++=*inptr++;
	ip=inptr;
}

inline void CDecompressData::RemoveStupids(UByte& pntCnt,UByte* orgPolyDesc)
{
	int i=0;
	while (i<pntCnt){
	 	int j=(i+1)%pntCnt;
		if (orgPolyDesc[i]==orgPolyDesc[j]){
			pntCnt--;
			if (j!=0)
				for (int k=i+1;k<pntCnt;k++) orgPolyDesc[k]=orgPolyDesc[k+1];
		}
		else i++;
	}
}

SLong CDecompressData::BuildTreeList(UByte* psrc,PointDef* ppd,SmallPoint*& smp)
{
	SmallPoint* ppoints=smp;
	ULong ave;
	SLong tot=0;
	UByte fanCnt=*psrc++;
	while (fanCnt--)
	{
		UByte triCnt=*psrc++;
		PointDef *pp0,*pp1,*pp2;
		pp0=ppd+*psrc++;
		pp2=ppd+*psrc++;
		while (triCnt--)
		{
			pp1=pp2;
			pp2=ppd+*psrc++;
			if (triCnt&1){
				ave=pp0->x+pp1->x+pp2->x; ave/=3;
				ppoints->x=UByte(ave);
				ave=pp0->z+pp1->z+pp2->z; ave/=3;
				ppoints->z=UByte(ave);
				ave=pp0->alt+pp1->alt+pp2->alt; ave/=3;
				ppoints->alt=UWord(ave);
				ppoints++;
				tot++;
			}
		}
	}
	smp=ppoints;
	return tot;
}

SLong CDecompressData::BuildWaveList(UByte* psrc,PointDef* ppd,SmallPoint*& smp)
{
	SmallPoint* ppoints=smp;
	ULong ave;
	SLong tot=0;
	UByte fanCnt=*psrc++;
	while (fanCnt--)
	{
		UByte triCnt=*psrc++;
		PointDef *pp0,*pp1,*pp2;
		pp0=ppd+*psrc++;
		pp2=ppd+*psrc++;
		while (triCnt--)
		{
			pp1=pp2;
			pp2=ppd+*psrc++;
			if (triCnt&1){
				ave=pp0->x+pp1->x+pp2->x; ave/=3;
				ppoints->x=UByte(ave);
				ave=pp0->z+pp1->z+pp2->z; ave/=3;
				ppoints->z=UByte(ave);
				ave=pp0->alt+pp1->alt+pp2->alt; ave/=3;
				ppoints->alt=UWord(ave);
				ppoints++;
				tot++;
			}
		}
	}
	smp=ppoints;
	return tot;
}

inline bool HasSheep(UByte at)
{
	if ( at<RT_Lowest )
	{
		ULong at_shift = 1UL<<(at&AT_MASK);
		const ULong at_shift_mask =
					(1UL<<(AT_spread1)) |
					(1UL<<(AT_spread2)) |
					(1UL<<(AT_spread3)) |
					(1UL<<(AT_spread4)) |
					(1UL<<(AT_spread5)) |
					(1UL<<(AT_rough)) |
					(1UL<<(AT_roughGrass)) |
					(1UL<<(AT_patchyGrass));
		return ( (at_shift&at_shift_mask) != 0 );
	} else return false;
}
inline bool HasCows(UByte at)
{
	if ( at<RT_Lowest )
	{
		ULong at_shift = 1UL<<(at&AT_MASK);
		const ULong at_shift_mask =
					(1UL<<(AT_midGrass)) |
					(1UL<<(AT_darkGrass));
		return ( (at_shift&at_shift_mask) != 0 );
	} else return false;

}
inline bool HasHayStacks(UByte at)
{
	if ( at<RT_Lowest )
	{
		ULong at_shift = 1UL<<(at&AT_MASK);
		const ULong at_shift_mask =
					(1UL<<(AT_field1)) |
					(1UL<<(AT_field2));
		return ( (at_shift&at_shift_mask) != 0 );
	} else return false;
}

inline void AddSheep( UByte* &pDst, UWord& sheepCount, const ULong x, const ULong z, const PointDef& p0, const PointDef& p1, const PointDef& p2, const int NUMPERTILE, int& cumItemCount )
{
#define INTERP( a, b, f ) ( float(a)+float((b)-(a))*float(f) )
#define SQ( a ) ((a)*(a))

	int areaCovered = SQ(p0.x-p1.x)+SQ(p0.z-p1.z)+SQ(p2.x-p1.x)+SQ(p2.z-p1.z)+SQ(p0.x-p2.x)+SQ(p0.z-p2.z);
	const int AREA_PER_SHEEP = (256*256*3)/NUMPERTILE;
	int numToDo = ((areaCovered/AREA_PER_SHEEP)&7)+1;

	while (numToDo--)
	{
		sheepCount++;
		cumItemCount++;
		COORDS3D* sheepPoint = (COORDS3D*)pDst;
		pDst+=sizeof( COORDS3D );
		
		float Scale1;
		float Scale2;

		switch ( numToDo )
		{
			case 7:
				Scale1 = float(UWord(UWord(p1.x+p2.x)&0xF))/20.f + 0.125f;
				Scale2 = float(UWord(UWord(p1.z+p2.x)&0xF))/20.f + 0.125f;
				break;
			case 6:
				Scale1 = float(UWord(UWord(p1.alt+p2.z)&0xF))/20.f + 0.125f;
				Scale2 = float(UWord(UWord(p1.alt+p2.alt)&0xF))/20.f + 0.125f;
				break;
			case 5:
				Scale1 = float(UWord(UWord(p0.z+p2.z)&0xF))/20.f + 0.125f;
				Scale2 = float(UWord(UWord(p0.x+p2.alt)&0xF))/20.f + 0.125f;
				break;
			case 4:
				Scale1 = float(UWord(UWord(p1.x+p0.z)&0xF))/20.f + 0.125f;
				Scale2 = float(UWord(UWord(p1.z+p0.alt)&0xF))/20.f + 0.125f;
				break;
			case 3:
				Scale1 = float(UWord(UWord(p0.x+p2.z)&0xF))/20.f + 0.125f;
				Scale2 = float(UWord(UWord(p1.z+p0.alt)&0xF))/20.f + 0.125f;
				break;
			case 2:
				Scale1 = float(UWord(UWord(p1.x+p0.z)&0xF))/20.f + 0.125f;
				Scale2 = float(UWord(UWord(p0.x+p2.alt)&0xF))/20.f + 0.125f;
				break;
			case 1:
				Scale1 = float(UWord(UWord(p2.alt+p2.z)&0xF))/20.f + 0.125f;
				Scale2 = float(UWord(UWord(p0.alt+p2.alt)&0xF))/20.f + 0.125f;
				break;
			case 0:
				Scale1 = float(UWord(UWord(p1.x+p2.z)&0xF))/20.f + 0.125f;
				Scale2 = float(UWord(UWord(p1.z+p2.alt)&0xF))/20.f + 0.125f;
				break;
			NODEFAULT;
		}

		float xPos = INTERP( int(p1.x)<<9, int(p2.x)<<9, Scale1 );
		float zPos = INTERP( int(256-p1.z)<<9, int(256-p2.z)<<9, Scale1 );
		float alt = INTERP( p1.alt<<_altitudeShift, p2.alt<<_altitudeShift, Scale1 );


		xPos = INTERP( xPos, int(p0.x)<<9, Scale2 );
		zPos = INTERP( zPos, int(256-p0.z)<<9, Scale2 );
		alt = INTERP( alt, p0.alt<<_altitudeShift, Scale2 );

		sheepPoint->X = xPos + x;
		sheepPoint->Z = zPos + z;
		sheepPoint->Y = alt;
		sheepPoint->Y++;
		sheepPoint++;
	}

#undef SQ
#undef INTERP

}

inline void CDecompressData::UnpackIntData(UByte* pSrc,const ULong rez, const ULong x, const ULong z, const bool doSheep, const bool onlyTexture )
{
	if ( onlyTexture )
	{
		_UnpackIntData( pSrc, rez, x, z, doSheep, true );
	} else
	{
		_UnpackIntData( pSrc, rez, x, z, doSheep, false );
	}
}
inline void CDecompressData::_UnpackIntData(UByte* pSrc,const ULong rez, const ULong x, const ULong z, const bool doSheep, const bool onlyTexture)
{

	SmallPoint ltl[128+32];
	SmallPoint* localTreeListPtr;
	localTreeListPtr=ltl;
	
	UByte edgeBuf[MAX_NUM_EDGES*8];
	UByte* pEdgeBuf = edgeBuf;

	UByte* pDst=pDataStart;
	AltPointsHdr& aphSrc=*(AltPointsHdr*)pSrc;

	AltPointsHdr& aphDst=*(AltPointsHdr*)pDst;
	aphDst=aphSrc;

	UByte* pBase=pSrc;

	pSrc+=sizeof(AltPointsHdr);
	pDst+=sizeof(AltPointsHdr);

	UByte* usageTbl=new UByte[256];
	memset(usageTbl,0,aphSrc.vertexCount);

	PointDef* ppdSrc=(PointDef*)pSrc;
	PointDef* ppdDst=(PointDef*)pDst;

	pSrc=(UByte*)(ppdSrc+aphSrc.vertexCount);

	int destPntCnt=0;
	if ( !onlyTexture && !aphSrc.hasCliffs )
	{
		DeRezEdges(	aphSrc.edgeCount,(EdgeDef*)pSrc,
					pBase+aphSrc.edgePointsStart,rez,
					usageTbl);

		int i; for (i=0;i<aphSrc.vertexCount;i++)
		{
			if (usageTbl[i]!=0x00)
			{
				usageTbl[i]=UByte(destPntCnt);
				PointDef& pds=ppdSrc[i];
				PointDef& pdd=ppdDst[destPntCnt++];
				pdd=pds;
			}
		}
	} else
	{
		DeRezEdges(	aphSrc.edgeCount,(EdgeDef*)pSrc,
					pBase+aphSrc.edgePointsStart,0,
					usageTbl);

		int i; for (i=0;i<aphSrc.vertexCount;i++)
		{
			usageTbl[i]=UByte(destPntCnt);
			PointDef& pds=ppdSrc[i];
			PointDef& pdd=ppdDst[destPntCnt++];
			pdd=pds;
		}
	}


	aphDst.vertexCount=destPntCnt;

	pDst=(UByte*)&ppdDst[destPntCnt];

	DrawDataHdr& ddhDst=*(DrawDataHdr*)pDst;
	pDst+=sizeof(DrawDataHdr);

	DrawDataHdr& ddhSrc=*(DrawDataHdr*)(pBase+aphSrc.polyDataStart);
	pSrc=UByteP(&ddhSrc)+sizeof(DrawDataHdr);

	ddhDst.noOfPolys=ddhSrc.noOfPolys;
	ddhDst.noOfLines=ddhSrc.noOfLines;

	UByte* polyData = pDst;

	globalTriCount=0;

	int i; for (i=0;i<ddhSrc.noOfPolys;i++)
	{

		UByte* abortPolyPtr=pDst;

		UByte areaType=*pSrc++;
		*pDst++=areaType;

		UByte* insTriCntHere=pDst++;

		UByte polyEdges=*pSrc++;

		UByte localPoly[256];
		UByte localPolyLen=0;
		UByte* dirFlags=pSrc+(polyEdges*2);
		UWord *edgIn = (UWord*)pSrc;
		int j; for (j=0;j<polyEdges;j++){
			int    edgeIndex=edgIn[j];
			UByte* pep=edgeLists[edgeIndex];
			bool edgeFlipped=(BITTEST(dirFlags,j));
			UByte pointsOnEdge=*pep++;
			if (!edgeFlipped){
				int k; for (k=0;k<pointsOnEdge-1;k++)
					localPoly[localPolyLen++]=usageTbl[pep[k]];
			}
			else{
				int k; for (k=pointsOnEdge-1;k>0;k--)
					localPoly[localPolyLen++]=usageTbl[pep[k]];
			}
		}

		RemoveStupids(localPolyLen,localPoly);

		if ( IsWidened( areaType ) && localPolyLen>=3 && ( rez>2 || !Save_Data.detail_3d[DETAIL3D_ROUTES]) )
		{
			if ( IsWidenedCrossing( areaType, localPolyLen ) )
			{
				for ( int i = localPolyLen-1; i!=0; i-- )
				{
					ppdDst[localPoly[i]] = ppdDst[localPoly[0]];
				}
			} 
			else
			{
				assert( localPolyLen==4&&"Error with landscape simplification!" );
				if ( IsWideRotation( areaType ) )
				{
					ppdDst[localPoly[0]] = ppdDst[localPoly[1]];
					ppdDst[localPoly[3]] = ppdDst[localPoly[2]];					

				} else
				{
					ppdDst[localPoly[3]] = ppdDst[localPoly[0]];
					ppdDst[localPoly[2]] = ppdDst[localPoly[1]];					
				}
			}
			localPolyLen=0;
		}

		if (localPolyLen<3){
			pDst=abortPolyPtr;
			ddhDst.noOfPolys--;
		}
		else
		{
			*pEdgeBuf++=areaType;
			*pEdgeBuf++=localPolyLen;
			for ( int i=0; i< localPolyLen; i++ )
			{
				*pEdgeBuf++=localPoly[i];
			}

			int totalFans=(*pGenTri)(localPolyLen,ppdDst,localPoly,pDst);
			if (totalFans==0)
			{
				pDst=abortPolyPtr;
				ddhDst.noOfPolys--;
			}
			else
			{
				*insTriCntHere=totalFans;
			}
		}

		pSrc+=(polyEdges*2)+((polyEdges+7)>>3);
	}

	ddhDst.totalTris=globalTriCount;
	ddhDst.lineOffset=uintptr_t(pDst)-uintptr_t(pDataStart);
	UByte *lineDB = pDst;
	for (i=0;i<ddhSrc.noOfLines;i++)
	{
		UByte* abortLinePtr=pDst;

		*pDst++=*pSrc++;
		UByte* insLinCntHere=pDst++;

		UByte lineEdges=*pSrc++;

		UByte localLine[MAX_NUM_EDGES];
		UByte localLineLen=0;
		UByte* dirFlags=pSrc+(lineEdges*2);
		UWord *edgIn = (UWord*)pSrc;

		int j; for (j=0;j<lineEdges;j++) 
		{
			int edgeIndex=edgIn[j];
			UByte* pep=edgeLists[edgeIndex];
			bool edgeFlipped=(BITTEST(dirFlags,j));

			UByte pointsOnEdge=*pep++;
			if (!edgeFlipped)
			{
				int k; for (k=0;k<pointsOnEdge;k++)
					localLine[localLineLen++]=usageTbl[pep[k]];
			} else
			{
				int k; for (k=pointsOnEdge-1;k>=0;k--)
					localLine[localLineLen++]=usageTbl[pep[k]];
			}
		}

		RemoveStupids(localLineLen,localLine);

		if (localLineLen<2)
		{
			pDst=abortLinePtr;
			ddhDst.noOfLines--;
		} else
		{
		 	*insLinCntHere=localLineLen;
			for (j=0;j<localLineLen;*pDst++=localLine[j],j++) 
			{  }
		}
		pSrc+=(lineEdges*2)+((lineEdges+7)>>3);
	}

	if ( onlyTexture )
	{
		delete[]usageTbl;

		aphDst.MakeChecksum();

		dataLen=uintptr_t(pDst)-uintptr_t(pDataStart);

		return;
	}

	ULong polyCount;
	ddhDst.noOfSheep = 0;
	ddhDst.sheepOffset = uintptr_t(pDst)-uintptr_t(pDataStart);
	if ( doSheep )
	{
		polyCount = ddhDst.noOfPolys;
		UByte curItemType = 0xFF;
		UWord* curItemCount = NULL;
		int cumItemCount = 0;

		while ( polyCount-- )
		{
			UByte at=*polyData++;
			UByte fanCount=*polyData++;
			if ( HasSheep( at ) )
			{
				if ( curItemType != ITEM_TYPE_SHEEP )
				{
					ddhDst.noOfSheep++;
					*pDst++=curItemType=ITEM_TYPE_SHEEP;
					curItemCount = (UWord*)pDst;
					*curItemCount = 0;
					pDst+=2;
				}
				while ( fanCount-- )
				{
					int triCount=(*polyData++);
					UByte mutVert=*polyData++;
					UByte endP = *polyData++;
					UByte startP;
					while (triCount--)
					{
						startP=endP;
						endP = *polyData++;
                        AddSheep( pDst, *curItemCount, x, z, ppdDst[mutVert], ppdDst[startP], ppdDst[endP], 32, cumItemCount );
					}
				}
			}
			else if ( HasCows( at ) )
			{
				if ( curItemType != ITEM_TYPE_COW )
				{
					ddhDst.noOfSheep++;
					*pDst++=curItemType=ITEM_TYPE_COW;
					curItemCount = (UWord*)pDst;
					*curItemCount = 0;
					pDst+=2;
				}
				while ( fanCount-- )
				{
					int triCount=(*polyData++);
					UByte mutVert=*polyData++;
					UByte endP = *polyData++;
					UByte startP;
					while (triCount--)
					{
						startP=endP;
						endP = *polyData++;
						AddSheep( pDst, *curItemCount, x, z, ppdDst[mutVert], ppdDst[startP], ppdDst[endP], 1, cumItemCount );
					}
				}
			}
			else if ( HasHayStacks( at ) )
			{
				if ( curItemType != ITEM_TYPE_HAYSTACK )
				{
					ddhDst.noOfSheep++;
					*pDst++=curItemType=ITEM_TYPE_HAYSTACK;
					curItemCount = (UWord*)pDst;
					*curItemCount = 0;
					pDst+=2;
				}
				while ( fanCount-- )
				{
					int triCount=(*polyData++);
					UByte mutVert=*polyData++;
					UByte endP = *polyData++;
					UByte startP;
					while (triCount--)
					{
						startP=endP;
						endP = *polyData++;
						AddSheep( pDst, *curItemCount, x, z, ppdDst[mutVert], ppdDst[startP], ppdDst[endP], 1, cumItemCount );
					}
				}
			} else
			{
				while ( fanCount-- )
				{
					int triCount=(*polyData++)+2;
					polyData+=triCount;
				}
			}
		}

		if ( cumItemCount < 6 )
		{
			ddhDst.noOfSheep = 0;
			pDst = (UByte*) (uintptr_t(pDataStart) + ddhDst.sheepOffset);
		}
	
		const int numEdgesToBlock = aphDst.topEdgePoints+aphDst.rightEdgePoints+3;
		UByte* treeLineDB = lineDB;
		int lineCount = ddhDst.noOfLines;
		UByte& treeCount = *pDst++;
		treeCount = 0;
		bool isPtTree[256];
		isPtTree[0] = false;

		memset( isPtTree+1, 1, numEdgesToBlock);
		memset( isPtTree+1+numEdgesToBlock, 0, 255-numEdgesToBlock );
		while ( lineCount-- )
		{
			UByte rt =*treeLineDB++;
			ULong secCount = (*treeLineDB++);
			if ( rt == RT_HedgerowThick || rt == RT_HedgerowThin )
			{
				while ( secCount-- )
				{
					if ( !isPtTree[*treeLineDB] )
					{
						treeCount++;
						isPtTree[*treeLineDB]=true;
						*pDst++=*treeLineDB;
					}
					treeLineDB++;
				}
			} else
			{
				treeLineDB+=secCount;
			}
		}

	}

	multiLnPt pointLnDB[255]; 
	polyCount = ddhDst.noOfPolys;
	pEdgeBuf = edgeBuf;
 	while ( polyCount-- )
	{
		UByte at = *pEdgeBuf++;
		UByte pointC = *pEdgeBuf++;
		UByte firstP = *pEdgeBuf++;
		UByte startP;
		UByte endP = firstP;

		#pragma warnmsg ( "sea normal fixes here" )
		if ( IsWater( at ) )
		{
			while ( --pointC )
			{
				startP = endP;
				endP = *pEdgeBuf++;
				pointLnDB[startP].addLn( at, endP ); 
				ppdDst[startP].shadeVal=0;
			}
			pointLnDB[endP].addLn( at, firstP );
			ppdDst[endP].shadeVal=0;

		} else
		{
			while ( --pointC )
			{
				startP = endP;
				endP = *pEdgeBuf++;
				pointLnDB[startP].addLn( at, endP ); 
			}
			pointLnDB[endP].addLn( at, firstP );
		}
	}

#ifndef NDEBUG
	raiseLnSorter sorter( destPntCnt );
#else
	raiseLnSorter sorter;
#endif
	for ( i = 0; i < destPntCnt; i++ )
	{
		for ( int k = 0; k < MAX_LAND_POINT_CONNECTIONS; k++ )
		{

			ptLine* along = &pointLnDB[i].line[k];
			if (along->pt == PT_NULL )
				break;
			ptLine* back;
			for ( int j = 0; j < MAX_LAND_POINT_CONNECTIONS; j++ )
			{
				back = &pointLnDB[along->pt].line[j];
				if ( back->pt == i )
					break;
			}
			raiseSide testMe( back->at, along->at );

			if ( testMe.isWanted() )
			{
				sorter.addLn( testMe, i, along->pt );
			}
		}
	}
	ddhDst.edgeOffset=uintptr_t(pDst)-uintptr_t(pDataStart);
	sorter.output( pDst );
	ddhDst.cliffOffset = uintptr_t(pDst)-uintptr_t(pDataStart);
	bool* cliffFlag = (bool*)pDst++;
	*cliffFlag = false;
	UByte* pointCliff = pDst;
	memset( pointCliff, 0, destPntCnt );

	int lineCount = ddhDst.noOfLines;
	while ( lineCount-- )
	{
		UByte rt =*lineDB++;
		ULong secCount = (*lineDB++);
		if ( IsCliffRoute(rt) )
		{
			*cliffFlag=true;
			while ( secCount-- )
			{
#pragma warnmsg ( "cliff normal fudges here" )
				pointCliff[*lineDB++]=true;
			}
		} else
		{
			lineDB+=secCount;
		}
	}

	if ( *cliffFlag )
	{
		pDst+= destPntCnt;
	}

	delete[]usageTbl;

	aphDst.MakeChecksum();

	dataLen=uintptr_t(pDst)-uintptr_t(pDataStart);
}

inline void CDecompressData::DeRezEdges(	ULong edgeCnt,EdgeDef* ped,
									UByte* pfrep,const ULong rez,
									UByte* usageTbl)
{
	UByte* pep=edgePoints;
	if ( rez == 0 )
	{
		int i; for (i=0;i<edgeCnt;i++)
		{
			EdgeDef& ed=ped[i];
			edgeLists[i]=pep;

			*pep++=ed.noOfPoints+2;

			*pep++=ed.startPoint;

			UByte* epl=pfrep+ed.edgeOffset;
			int j; for (j=0;j<ed.noOfPoints;j++)
			{
				UByte edgePoint=*epl++;
				*(usageTbl+edgePoint)=0xFF;
				*pep++=edgePoint;
			}

			*pep++=ed.endPoint;
			*(usageTbl+ed.startPoint)=0xFF;
			*(usageTbl+ed.endPoint)=0xFF;
		}
	} else
	{
		int i; for (i=0;i<edgeCnt;i++)
		{
			EdgeDef& ed=ped[i];
			*(usageTbl+ed.startPoint)=0xFF;
			*(usageTbl+ed.endPoint)=0xFF;
		}

		int dropcounter = 0;
		UByte* tabPos = usageTbl;
		for ( i=0; i<256; i++, tabPos++ )
		{
			if ( (!tabPos) && (dropcounter++ == rez) )
			{
				*tabPos = 0xFF;
				dropcounter = 0;
			}
		}

		for ( i=0;i<edgeCnt;i++)
		{
			UByte edgeLength=0;
			EdgeDef& ed=ped[i];
			edgeLists[i]=pep;

			UByte* insertEdgeLengthHere=pep++;

			*pep++=ed.startPoint;
			edgeLength++;

			UByte* epl=pfrep+ed.edgeOffset;
			int j; for (j=0;j<ed.noOfPoints;j++)
			{

				UByte edgePoint=*epl++;
				if (*(usageTbl+edgePoint)==0xFF)
				{
					*pep++=edgePoint;
					edgeLength++;
				}				
			}

			*pep++=ed.endPoint;
			edgeLength++;
			*insertEdgeLengthHere=edgeLength;
		}
	}
	
}

void CDecompressData::MakeIntermediateData()
{
	UByte* pDst=pDataStart;
	AltPointsHdr& aph=*(AltPointsHdr*)pDst;
	aph.vertexCount=Max_Points;

	aph.topEdgePoints=topEdgeCnt;
  	aph.rightEdgePoints=rightEdgeCnt;
   	aph.bottomEdgePoints=bottomEdgeCnt;
	aph.leftEdgePoints=leftEdgeCnt;

	aph.minAlt=lowestAlt;
	aph.maxAlt=highestAlt;

	UWord edgePointCount=4+topEdgeCnt+rightEdgeCnt+bottomEdgeCnt+leftEdgeCnt;

	pDst+=sizeof(aph);

	PointDef* ppd=(PointDef*)pDst;
	PointList* ppl=(PointList*)pointdec;
	int i; for (i=0;i<aph.vertexCount;i++){
	 	PointDef& pd=*ppd++;
		PointList& pl=*ppl++;
		pd.x=UWord(pl.x);
		pd.z=UWord(pl.y);
		pd.alt=UWord(pl.alt);
		pd.shadeVal=pl.shadeVal;
		pointFlags[i]=0;
	}

	GeneratePointFlags(edgePointCount);

	EdgeDef* ped=(EdgeDef*)ppd;
	edgeDefs=ped;
	aph.edgeListStart=uintptr_t(ped)-uintptr_t(&aph);

	GenerateEdges( aph.hasCliffs );

	aph.edgeCount=edgeCount;

	pDst=(UByte*)ped;
	pDst+=sizeof(EdgeDef)*edgeCount;
	aph.edgePointsStart=uintptr_t(pDst)-uintptr_t(&aph);

	for (i=0;i<edgePointLen;i++) *pDst++=edgePoints[i];

	aph.polyDataStart=uintptr_t(pDst)-uintptr_t(&aph);

	DrawDataHdr& ddh=*(DrawDataHdr*)pDst;
	pDst+=sizeof(ddh);
	ddh.noOfPolys=globalPolyCount;
	ddh.noOfLines=globalLineCount;

	for (i=0;i<polyStreamLen;i++) *pDst++=newPolyStream[i];
	for (i=0;i<lineStreamLen;i++) *pDst++=newLineStream[i];

	aph.MakeChecksum();

	dataLen=uintptr_t(pDst)-uintptr_t(&aph);
}

inline void CDecompressData::ResetRouteCon(UByte pntCnt)
{
 	int i; for (i=0;i<pntCnt;routeCon[i].flags=0,routeCon[i].count=0,i++) {}
}

void CDecompressData::GenerateEdges( UByte& hasCliffs )
{
	hasCliffs = 0;
	UByte polyBuf[256];
	UByte miniBuf[256];
	UByte pointCount=0;

	UByte* pData=PolyStream;

	UByte* ppd=newPolyStream;
	UByte* pld=newLineStream;
	UByte* pep=edgePoints;

	edgeCount=0;

	UByte code;

	globalPolyCount=0;
	globalLineCount=0;

	while ((code=*pData++)!=JOIN_ROAD_NEXT){
		if (code==JOIN_POLY_NEXT){
			if (pointCount!=0){
				globalPolyCount++;
				InsertEdgeDefs(pointCount,polyBuf,pep,ppd);
				pointCount=0;
			}
	 		*ppd++=*pData++;
			pData++;
			polyBuf[pointCount++]=*pData++;
		}
		else polyBuf[pointCount++]=code;
	}
	if (pointCount!=0) 
	{
		globalPolyCount++;
		InsertEdgeDefs(pointCount,polyBuf,pep,ppd);
	}

	pData=LineStream;

	pointCount=0;

	UByte initialRouteType;

	while ((code=*pData++)!=JOIN_POLY_NEXT)
	{
		if (code==JOIN_ROAD_NEXT)
		{
			if (pointCount!=0)
			{
				if (IsValidRoute(initialRouteType))
				{
					if (IsCliffRoute(initialRouteType))
						hasCliffs = 1;
					SLong lastIndex=0;
					*miniBuf=*polyBuf;
					for (SLong x=1;x<pointCount;x++)
					{
						SLong w=x-lastIndex;
						miniBuf[w]=polyBuf[x];
						if (pointFlags[miniBuf[w]]==PT_JUNCTION)
						{
								*pld++=initialRouteType;
							InsertEdgeDefs2(w+1,miniBuf,pep,pld);
							globalLineCount++;
							lastIndex=x;
							*miniBuf=miniBuf[w];
						}
					}
				}
				pointCount=0;
			}
			initialRouteType=*pData++;
			polyBuf[pointCount++]=*pData++;
		}
		else polyBuf[pointCount++]=code;
	}
	if (pointCount!=0 && IsValidRoute(initialRouteType)) 
	{
		if (IsCliffRoute(initialRouteType))
			hasCliffs = 1;

		SLong lastIndex=0;
		*miniBuf=*polyBuf;
		for (SLong x=1;x<pointCount;x++)
		{
			SLong w=x-lastIndex;
			miniBuf[w]=polyBuf[x];
			if (pointFlags[miniBuf[w]]==PT_JUNCTION)
			{
					*pld++=initialRouteType;
				InsertEdgeDefs2(w+1,miniBuf,pep,pld);
				globalLineCount++;
				lastIndex=x;
				*miniBuf=miniBuf[w];
			}
		}
	}

	polyStreamLen=uintptr_t(ppd)-uintptr_t(newPolyStream);
	lineStreamLen=uintptr_t(pld)-uintptr_t(newLineStream);
	edgePointLen=uintptr_t(pep)-uintptr_t(edgePoints);
}

void CDecompressData::InsertEdgeDefs(	UByte pntCnt,UByte* poly,
										UByte*& xpep,UByte*& xppd)
{
	UByte* pep=xpep;
	UByte* ppd=xppd;

	UByte dirFlags[MAX_NUM_EDGES];
	UWord i; for (i=0;i<MAX_NUM_EDGES/32;i++) *(ULong*)(dirFlags+(i<<2))=0L;

	for (i=0;i<pntCnt;i++){
		UByte point=poly[i];
		if (pointFlags[point]==PT_JUNCTION) break;
	}
	assert(i!=pntCnt&&"No junction points in poly?");

	UByte jStart=i;
	UByte jEnd;

	UByte localPoly[256];
	UByte localPolyLen=0;

	UByte* insertEdgeCountHere=ppd++;
	UByte  edgeCounter=0;

	UByte j; for (j=(i+1)%pntCnt;j!=i;j=(j+1)%pntCnt)
	{
		jEnd=j;
		UByte point=poly[jEnd];
		if (pointFlags[point]==PT_JUNCTION)
		{
			bool dirFlipped;
			UWord edgeIndex=AddEdge(poly[jStart],point,localPolyLen,localPoly,pep,dirFlipped);
			*((UWord*)ppd)=edgeIndex;
			ppd+=2;
			if (dirFlipped)
			 	BITSET(dirFlags,edgeCounter);
			edgeCounter++;
			localPolyLen=0;
			jStart=jEnd;
		}
		else localPoly[localPolyLen++]=poly[j];
	}
	bool dirFlipped;
	UWord edgeIndex=AddEdge(poly[jStart],poly[i],localPolyLen,localPoly,pep,dirFlipped);
	*((UWord*)ppd)=edgeIndex;
	ppd+=2;
	if (dirFlipped)
		BITSET(dirFlags,edgeCounter);

	edgeCounter++;

	*insertEdgeCountHere=edgeCounter;
	j=(edgeCounter+7)>>3;
	for (i=0;i<j;i++) *ppd++=dirFlags[i];

	xpep=pep;
	xppd=ppd;
}

void CDecompressData::InsertEdgeDefs2(	UByte pntCnt,UByte* line,
										UByte*& xpep,UByte*& xpld)
{
	UByte* pep=xpep;
	UByte* pld=xpld;

	UByte dirFlags[MAX_NUM_EDGES];
	UWord i; for (i=0;i<MAX_NUM_EDGES/32;i++) *(ULong*)(dirFlags+(i<<2))=0L;

	assert(	pointFlags[*line]==PT_JUNCTION &&
			pointFlags[*(line+pntCnt-1)]==PT_JUNCTION &&
			"First/Last point in line must be a junction point");

	UByte jStart=0;
	UByte jEnd;

	UByte localLine[256];
	UByte localLineLen=0;

	UByte* insertEdgeCountHere=pld++;
	UByte  edgeCounter=0;

	UByte j; for (j=1;j<pntCnt;j++){
		jEnd=j;
		UByte point=line[jEnd];
		if (pointFlags[point]==PT_JUNCTION)
		{
			bool dirFlipped;
			UWord edgeIndex=AddEdge(line[jStart],point,localLineLen,localLine,pep,dirFlipped);
			*((UWord*)pld)=edgeIndex;
			pld+=2;
			if (dirFlipped)
			 	BITSET(dirFlags,edgeCounter);
			edgeCounter++;
			localLineLen=0;
			jStart=jEnd;
		}
		else localLine[localLineLen++]=line[j];
	}

	*insertEdgeCountHere=edgeCounter;
	j=(edgeCounter+7)>>3;
	for (i=0;i<j;i++) *pld++=dirFlags[i];

	xpep=pep;
	xpld=pld;
}

UWord CDecompressData::AddEdge(	UByte jStart,UByte jEnd,
								UByte pntCnt,UByte* pntLst,
								UByte*& xpep, bool& dirFlipped)
{
	UByte* pep=xpep;

	dirFlipped=false;
	bool foundMatch=false;

	int i; for (i=0;i<edgeCount&&!foundMatch;i++)
	{
		EdgeDef& ed=edgeDefs[i];

		if (ed.startPoint==jStart &&
			ed.endPoint==jEnd &&
			ed.noOfPoints==pntCnt)
		{
			UByte* testEdge=edgePoints+ed.edgeOffset;
			int j; for (j=0;j<pntCnt&&testEdge[j]==pntLst[j];j++) {}
			if (j==pntCnt) foundMatch=true;
		}

		if (ed.startPoint==jEnd &&
			ed.endPoint==jStart &&
			ed.noOfPoints==pntCnt)
		{
			UByte* testEdge=edgePoints+ed.edgeOffset;
			int j; for (j=0;j<pntCnt&&testEdge[j]==pntLst[pntCnt-1-j];j++) {}
			if (j==pntCnt)
			{
				dirFlipped=true;
				foundMatch=true;
			}
		}
	}

	if (foundMatch) return UWord(i-1);

	EdgeDef& ed=edgeDefs[i];
	edgeCount++;
	assert(edgeCount<=MAX_NUM_EDGES&&"Edge list overflow");
	ed.startPoint=jStart;
	ed.endPoint=jEnd;
	ed.noOfPoints=pntCnt;
	if (pntCnt==0)
		ed.edgeOffset=UWord(0);
	else{
		ed.edgeOffset=UWord(uintptr_t(pep)-uintptr_t(edgePoints));
		int j; for (j=0;j<pntCnt;j++) *pep++=*pntLst++;
	}

	xpep=pep;
	return UWord(i);
}

void CDecompressData::GeneratePointFlags(UWord edgePointCount)
{
	ResetRouteCon(Max_Points);

	if (edgePointCount<Max_Points){
		UByte* pData=PolyStream;
		UByte code;
		UByte type = 0;
		UByte flag = 0;

		while ((code=*pData++)!=JOIN_ROAD_NEXT){
	 		if (code==JOIN_POLY_NEXT){
				type=*pData++;
				if (IsRaised(type))	flag=1;
				else flag=0;
				pData++;
				UByte point=*pData++;
				pointFlags[point]++;
				UByte rIndex=routeCon[point].count;
				routeCon[point].types[rIndex++]=type;
				routeCon[point].flags|=flag;
				assert(rIndex<9&&"More than 8 connection points?");
				routeCon[point].count=rIndex;
			}
			else{
				pointFlags[code]++;
			 	UByte rIndex=routeCon[code].count;
				routeCon[code].types[rIndex++]=type;
				routeCon[code].flags|=flag;
				assert(rIndex<9&&"More than 8 connection points?");
				routeCon[code].count=rIndex;
			}
		}

		pData=LineStream;

		UByte lastCode=JOIN_ROAD_NEXT;

		while ((code=*pData++)!=JOIN_POLY_NEXT){
			if (code==JOIN_ROAD_NEXT){
				type=*pData++;
				if (IsRaised(type))	flag=1;
				else flag=0;
				UByte point=*pData++;
				pointFlags[point]=3;
				UByte rIndex=routeCon[point].count;
				routeCon[point].types[rIndex++]=type;
				assert(rIndex<9&&"More than 8 connection points?");
				routeCon[point].count=rIndex;
				routeCon[point].flags|=flag;
				if (lastCode!=JOIN_ROAD_NEXT)
					pointFlags[lastCode]=3;
			}
			else{
			 	UByte rIndex=routeCon[code].count;
				routeCon[code].types[rIndex++]=type;
				routeCon[code].flags|=flag;
				assert(rIndex<9&&"More than 8 connection points?");
				routeCon[code].count=rIndex;
			}
			lastCode=code;
		}
		if (lastCode!=JOIN_ROAD_NEXT) pointFlags[lastCode]=3;
	}

	int i; for (i=0;i<edgePointCount;pointFlags[i++]=UByte(PT_JUNCTION)){}
	for (;i<Max_Points;i++){
		if (pointFlags[i]>2)	pointFlags[i]=UByte(PT_JUNCTION);
		else					pointFlags[i]=UByte(PT_EDGE);
	}
}

inline void CDecompressData::PointsConnected(SLong a,SLong b)
{
	UByte* ptr=pointdec[a].directionsused;
	while (*ptr!=NULLCON) if (*ptr++==UByte(b)) return;
	*ptr=UByte(b);
	ptr=pointdec[b].directionsused-1;
	while (*(++ptr)!=NULLCON) {}
	*ptr=UByte(a);
}

inline void CDecompressData::SetLVector(SLong li,SLong lj,SLong lk)
{
	wLi=double(li);
	wLj=double(lj);
	wLk=double(lk);
	double mag=wLi*wLi+wLj*wLj+wLk*wLk;
	mag=sqrt(mag);
	wLi/=mag;
	wLj/=mag;
	wLk/=mag;
}

void CDecompressData::AverageNormals(SLong pntCnt,PointDef* pntArray,UByte* renumber)
{
	if (!lightShadingEnabled) return;

	NormalList* nList=normalList;
	for (int x=0;x<pntCnt;x++)
	{
		NormalList& n=nList[renumber[x]];
		if (n.count!=1){
			Float mag=n.ni*n.ni+n.nj*n.nj+n.nk*n.nk;
			mag=sqrt(mag);
			n.ni/=mag;
			n.nj/=mag;
			n.nk/=mag;
		}

		Float dotp=n.ni*wLi+n.nj*wLj+n.nk*wLk;

		UByte val;
		if (dotp<0.) val=0;
		else val=UByte(255.*dotp);
		pntArray->shadeVal=val;
		pntArray++;
	}
}


const int MAX_CACHE_BLOCKS = 4096<<1;
const int MAIN_CACHE_MEM = 0x80000<<1;

CCacheBlock*		CCacheBlock::pHead=NULL;
CPrimaryCB*			CPrimaryCB::pHead=NULL;

CCacheBlockAlloc*	CCacheBlock::pAlloc=NULL;
CPrimaryCBAlloc*	CPrimaryCB::pAlloc=NULL;

CDataBlockAllocator* CDataBlock::pAlloc=NULL;
CPrimaryDBAllocator* CPrimaryDB::pAlloc=NULL;

CCacheBlock::~CCacheBlock()
{
	if (pData!=NULL) pData->pCacheBlock=NULL,pData=NULL;
}

#undef new
void* CCacheBlock::operator new(size_t)
{
	CCacheBlock* pCB=pAlloc->Alloc();
	return (void*)pCB;
}
#define	new DEBUG_NEW
void CCacheBlock::operator delete(void* pDMe)
{
	CCacheBlock* pDelMe=(CCacheBlock*)pDMe;
	pAlloc->Free(pDelMe);
	pDelMe->pParent=pDelMe->pNorth=pDelMe->pEast=(CCacheBlock*)0xCDCDCDCD;
}

void CCacheBlock::Insert()
{
	if (pHead==NULL){
		pNorth=pEast=pParent=NULL;
		pHead=this;
	}
	else{
		CCacheBlock* pScan = pHead;
		CCacheBlock* pPrev = NULL;

		while (pScan!=NULL && pScan->blockWz<blockWz){
			pPrev=pScan; pScan=pScan->pNorth;
		}
		if (pScan==NULL){
			pPrev->pNorth=this;
			pParent=pPrev;
			pNorth=pEast=NULL;
		}
		else{
			if (pScan->blockWz!=blockWz){
				if (pPrev==NULL){
					pHead=pScan->pParent=this;
					pNorth=pScan;
					pEast=pParent=NULL;
				}
				else{
					pPrev->pNorth=pScan->pParent=this;
					pNorth=pScan;
					pParent=pPrev;
					pEast=NULL;
				}
			}
			else{
				pPrev = NULL;
				while (pScan!=NULL && pScan->blockWx<blockWx){
			 		pPrev=pScan; pScan=pScan->pEast;
				}
				if (pScan==NULL){
					pPrev->pEast=this;
					pParent=pPrev;
					pNorth=pEast=NULL;
				}
				else{
					assert(pScan->blockWx!=blockWx&&" entry already cached");
					if (pPrev==NULL){
						pPrev=pScan->pParent;
						if (pPrev==NULL){
							pHead=this;
							pParent=NULL;
							pEast=pScan;
							pNorth=pScan->pNorth;
							pScan->pParent=this;
							pScan->pNorth=NULL;
							if (pNorth!=NULL) pNorth->pParent=this;
						}
						else{
							pPrev->pNorth=this;
							pParent=pPrev;
							pNorth=pScan->pNorth;
							pEast=pScan;
							pScan->pParent=this;
							pScan->pNorth=NULL;
							if (pNorth!=NULL) pNorth->pParent=this;
						}
					}
					else{
						pPrev->pEast=this;
						pParent=pPrev;
						pNorth=NULL;
						pEast=pScan;
						pScan->pParent=this;
					}
				}
			}
		}
	}
}

void CCacheBlock::Remove()
{
	if (pParent==NULL){
		if (pEast!=NULL){
			pHead=pEast;
			pHead->pParent=NULL;
			if ((pHead->pNorth=pNorth)!=NULL) pHead->pNorth->pParent=pHead;
		}
		else if (pNorth!=NULL){
			pHead=pNorth;
			pHead->pParent=NULL;
		}
		else pHead=NULL;
	}
	else{

		if (pParent->pEast==this){
			if ((pParent->pEast=pEast)!=NULL) pEast->pParent=pParent;
		}
		else if (pEast!=NULL){
			pParent->pNorth=pEast;
			pEast->pParent=pParent;
			if ((pEast->pNorth=pNorth)!=NULL) pEast->pNorth->pParent=pEast;
		}
		else if (pNorth!=NULL){
			pParent->pNorth=pNorth;
			pNorth->pParent=pParent;
		}
		else pParent->pNorth = NULL;
	}
	pNorth=pEast=pParent=(CCacheBlock*)0xCDCDCDCD;
	delete this;
}

bool CCacheBlock::Search(int wx,int wz,CDataBlock*& pDBlk)
{
	bool retval=true;

	wx>>=COORD_SCALE;
	wz>>=COORD_SCALE;

	CCacheBlock* pScan = pHead;

	while (pScan!=NULL && pScan->blockWz<wz) pScan=pScan->pNorth;

	if (pScan==NULL || pScan->blockWz!=wz)	retval=false;

	if (retval){
		while (pScan!=NULL && pScan->blockWx<wx) pScan=pScan->pEast;

		if (pScan==NULL || pScan->blockWx!=wx)	retval=false;
	}

	if (retval)	
	{
		pDBlk = pScan->pData;
	}

	return retval;
}

CPrimaryCB::~CPrimaryCB()
{
	if (pData!=NULL) pData->pCacheBlock=NULL,pData=NULL;
}

#undef new
void* CPrimaryCB::operator new(size_t)
{
	CPrimaryCB* pCB=pAlloc->Alloc();
	return (void*)pCB;
}
#define	new DEBUG_NEW
void CPrimaryCB::operator delete(void* pDMe)
{
	CPrimaryCB* pDelMe=(CPrimaryCB*)pDMe;
	pAlloc->Free(pDelMe);
	pDelMe->pParent=pDelMe->pNorth=pDelMe->pEast=(CPrimaryCB*)0xCDCDCDCD;
}

void CPrimaryCB::Insert()
{
	if (pHead==NULL){
		pNorth=pEast=pParent=NULL;
		pHead=this;
	}
	else{
		CPrimaryCB* pScan = pHead;
		CPrimaryCB* pPrev = NULL;

		while (pScan!=NULL && pScan->blockWz<blockWz){
			pPrev=pScan; pScan=pScan->pNorth;
		}
		if (pScan==NULL){
			pPrev->pNorth=this;
			pParent=pPrev;
			pNorth=pEast=NULL;
		}
		else{
			if (pScan->blockWz!=blockWz){
				if (pPrev==NULL){
					pHead=pScan->pParent=this;
					pNorth=pScan;
					pEast=pParent=NULL;
				}
				else{
					pPrev->pNorth=pScan->pParent=this;
					pNorth=pScan;
					pParent=pPrev;
					pEast=NULL;
				}
			}
			else{
				pPrev = NULL;
				while (pScan!=NULL && pScan->blockWx<blockWx){
			 		pPrev=pScan; pScan=pScan->pEast;
				}
				if (pScan==NULL){
					pPrev->pEast=this;
					pParent=pPrev;
					pNorth=pEast=NULL;
				}
				else{
					if (pPrev==NULL){
						pPrev=pScan->pParent;
						if (pPrev==NULL){
							pHead=this;
							pParent=NULL;
							pEast=pScan;
							pNorth=pScan->pNorth;
							pScan->pParent=this;
							pScan->pNorth=NULL;
							if (pNorth!=NULL) pNorth->pParent=this;
						}
						else{
							pPrev->pNorth=this;
							pParent=pPrev;
							pNorth=pScan->pNorth;
							pEast=pScan;
							pScan->pParent=this;
							pScan->pNorth=NULL;
							if (pNorth!=NULL) pNorth->pParent=this;
						}
					}
					else{
						pPrev->pEast=this;
						pParent=pPrev;
						pNorth=NULL;
						pEast=pScan;
						pScan->pParent=this;
					}
				}
			}
		}
	}
}

void CPrimaryCB::Remove()
{
	if (pParent==NULL){
		if (pEast!=NULL){
			pHead=pEast;
			pHead->pParent=NULL;
			if ((pHead->pNorth=pNorth)!=NULL) pHead->pNorth->pParent=pHead;
		}
		else if (pNorth!=NULL){
			pHead=pNorth;
			pHead->pParent=NULL;
		}
		else pHead=NULL;
	}
	else{

		if (pParent->pEast==this){
			if ((pParent->pEast=pEast)!=NULL) pEast->pParent=pParent;
		}
		else if (pEast!=NULL){
			pParent->pNorth=pEast;
			pEast->pParent=pParent;
			if ((pEast->pNorth=pNorth)!=NULL) pEast->pNorth->pParent=pEast;
		}
		else if (pNorth!=NULL){
			pParent->pNorth=pNorth;
			pNorth->pParent=pParent;
		}
		else pParent->pNorth = NULL;
	}
	pNorth=pEast=pParent=(CPrimaryCB*)0xCDCDCDCD;
	delete this;
}

UWord CPrimaryCB::Search(int wx,int wz,int rez,CPrimaryDB*& pDBlk)
{
	UWord retval=2;

	wx>>=COORD_SCALE;
	wz>>=COORD_SCALE;

	CPrimaryCB* pScan = pHead;

	while (pScan!=NULL && pScan->blockWz<wz) pScan=pScan->pNorth;

	if (pScan==NULL || pScan->blockWz!=wz)	retval=0;

	if (retval){
		while (pScan!=NULL && pScan->blockWx<wx) pScan=pScan->pEast;

		if (pScan==NULL || pScan->blockWx!=wx)	retval=0;
	}
	if (retval!=0){
		CPrimaryCB* pFound=NULL;
		int rezDelta=0x7FFFFFFF;
		while (pScan!=NULL && pScan->blockWx==wx){
			int thisDelta=rez-(int)pScan->resolution;
			thisDelta=(thisDelta<0)?-thisDelta:thisDelta;
			if (thisDelta<rezDelta){
				pFound=pScan;
				rezDelta=thisDelta;
			}
			pScan=pScan->pEast;
		}
		pDBlk = pFound->pData;
		if (pFound->resolution!=UWord(rez)) retval=1;
	}
	return retval;
}

ANGLES CMigLand::ClampAngle(ANGLES a)
{
	a+=ANGLES_45Deg;
	return (Angles)((int)a & 0xC000);
}

CMigLand::CMigLand()
{
	CCacheBlock::pHead=NULL;
	CPrimaryCB::pHead=NULL;

	CCacheBlock::pAlloc=NULL;
	CPrimaryCB::pAlloc=NULL;

	CDataBlock::pAlloc=NULL;
	CPrimaryDB::pAlloc=NULL;

 	currentFile	= CF_BAD;
	pMigIndex=new CMigIndex();
	pMigFMan=new CMigFMan();

	currentDirection = (Angles)0xFFFF;

	pMigFile = new CMigFile(0);
	pMigFile->pNorth=pMigIndex->pNorth;
	pMigFile->pEast=pMigIndex->pEast;

	pMigLandDecomp = new CDecompressData();
	pMigLandDecomp->treesEnabled=true;

	pMigFile->pDecomp=pMigLandDecomp;

	if (!CCacheBlock::pAlloc) CCacheBlock::pAlloc=new CCacheBlockAlloc(MAX_CACHE_BLOCKS);
	if (!CDataBlock::pAlloc) CDataBlock::pAlloc=new CDataBlockAllocator(MAIN_CACHE_MEM);

	if (!CPrimaryCB::pAlloc) CPrimaryCB::pAlloc=new CPrimaryCBAlloc(MAX_CACHE_BLOCKS);
	if (!CPrimaryDB::pAlloc) CPrimaryDB::pAlloc=new CPrimaryDBAllocator(MAIN_CACHE_MEM);
}

#if defined(BOB_LINUX)
bool g_bob_migland_teardown = false;
#endif
CMigLand::~CMigLand()
{
#if defined(BOB_LINUX)
	const bool bob_fast = !getenv("BOB_OLD_LANDTEARDOWN");
	if (bob_fast) g_bob_migland_teardown = true;
#endif
	delete pMigIndex;
	delete pMigFMan;
	pMigIndex=NULL;
	pMigFMan=NULL;

	if (CCacheBlock::pAlloc) delete CCacheBlock::pAlloc,CCacheBlock::pAlloc=NULL;
	if (CDataBlock::pAlloc) delete CDataBlock::pAlloc,CDataBlock::pAlloc=NULL;

	if (CPrimaryCB::pAlloc) delete CPrimaryCB::pAlloc,CPrimaryCB::pAlloc=NULL;
	if (CPrimaryDB::pAlloc) delete CPrimaryDB::pAlloc,CPrimaryDB::pAlloc=NULL;
#if defined(BOB_LINUX)
	if (bob_fast) { CCacheBlock::pHead = NULL; CPrimaryCB::pHead = NULL; g_bob_migland_teardown = false; }
#endif

	delete pMigLandDecomp;
	delete pMigFile;

	lmnr.Reset(DIR_LANDMAPS);
}

void CMigLand::BigInit(MovingItem* vp)
{
	delete pMigIndex;
	delete pMigFMan;
	pMigIndex=NULL;
	pMigFMan=NULL;

#if defined(BOB_LINUX)
	const bool bob_fast = !getenv("BOB_OLD_LANDTEARDOWN");
	if (bob_fast) g_bob_migland_teardown = true;
#endif
	if (CCacheBlock::pAlloc) delete CCacheBlock::pAlloc,CCacheBlock::pAlloc=NULL;
	if (CDataBlock::pAlloc) delete CDataBlock::pAlloc,CDataBlock::pAlloc=NULL;

	if (CPrimaryCB::pAlloc) delete CPrimaryCB::pAlloc,CPrimaryCB::pAlloc=NULL;
	if (CPrimaryDB::pAlloc) delete CPrimaryDB::pAlloc,CPrimaryDB::pAlloc=NULL;
#if defined(BOB_LINUX)
	g_bob_migland_teardown = false;
#endif

	delete pMigLandDecomp;
	delete pMigFile;

	CCacheBlock::pHead=NULL;
	CPrimaryCB::pHead=NULL;

	CCacheBlock::pAlloc=NULL;
	CPrimaryCB::pAlloc=NULL;

	CDataBlock::pAlloc=NULL;
	CPrimaryDB::pAlloc=NULL;

 	currentFile	= CF_BAD;
	pMigIndex=new CMigIndex();
	pMigFMan=new CMigFMan();

	currentDirection = (Angles)0xFFFF;

	pMigFile = new CMigFile(0);
	pMigFile->pNorth=pMigIndex->pNorth;
	pMigFile->pEast=pMigIndex->pEast;

	pMigLandDecomp = new CDecompressData();
	pMigLandDecomp->treesEnabled=true;

	pMigFile->pDecomp=pMigLandDecomp;

	if (!CCacheBlock::pAlloc) CCacheBlock::pAlloc=new CCacheBlockAlloc(MAX_CACHE_BLOCKS);
	if (!CDataBlock::pAlloc) CDataBlock::pAlloc=new CDataBlockAllocator(MAIN_CACHE_MEM);

	if (!CPrimaryCB::pAlloc) CPrimaryCB::pAlloc=new CPrimaryCBAlloc(MAX_CACHE_BLOCKS);
	if (!CPrimaryDB::pAlloc) CPrimaryDB::pAlloc=new CPrimaryDBAllocator(MAIN_CACHE_MEM);

 	pMigFile->SetViewpoint(vp);
	pMigFile->BigInit();
	pMigFile->ProcessSeekRequestsNF();
}

DataRecord CMigLand::GetData(ULong x,ULong z,ULong rez,const bool doSheep, DataRecord& dr)
{
	DataRecord retVal;

	CPrimaryCB* pPrimaryCB=CPrimaryCB::pHead;
	CPrimaryDB* pPrimaryDB=NULL;
	UWord located=0;

	if (pPrimaryCB) located=pPrimaryCB->Search(x,z,rez,pPrimaryDB);

	if (located==2 || (blocksDecompressed>MAX_DECOMP_BLOCKS && located==1))
	{
		retVal.pData=pPrimaryDB->DataStart();
		retVal.dataLen=pPrimaryDB->DataLen();
		return retVal;
	}
	blocksDecompressed++;

	pMigLandDecomp->MakeIntData(x,z,rez,doSheep,dr.pData,pPrimaryDB);

	retVal.pData=pPrimaryDB->DataStart();
	retVal.dataLen=pPrimaryDB->DataLen();

	return retVal;
}

DataRecord CMigLand::GetData(ULong x,ULong z)
{
	DataRecord retVal;
	retVal.x = x;
	retVal.z = z;

	CCacheBlock* pCache=CCacheBlock::pHead;
	CDataBlock* pData=NULL;
	bool bFound=false;

	if (pCache) bFound=pCache->Search(x,z,pData);

	if (bFound)
	{
		retVal.pData=pData->DataStart();
		retVal.dataLen=pData->DataLen();
	} else
	{
		UByte* ptr=pMigFMan->getdata(*pMigFile,*pMigLandDecomp,x,z);
		if ( ptr )
		{
			pMigLandDecomp->UnPack(x,z,ptr,pData);
			retVal.pData=pData->DataStart();
			retVal.dataLen=pData->DataLen();
		} else
		{
			retVal.setInvalid(); 
		}
	}

	return retVal;
}

UByte* CMigLand::MakeIData(const DataRecord& dr,const ULong rez)
{
	pMigLandDecomp->UnpackIntData((UByte*)dr.pData,rez,dr.x,dr.z,false,true);
	return (UByte*)pMigLandDecomp->pDataStart;
}

ImageMapDescPtr LandMapNum::GetLandMapPtr()
{
	return (*pRecord)[no];
}

LandMapNumRecord::LandMapNumRecord()
{
	whichDir=DIR_LANDMAPS;
	for(int i=0;i<MAXMAPS;i++)
	{
		lm[i].body=NULL;
		lm[i].palette=NULL;
		lm[i].alpha=NULL;
	}
}
LandMapNumRecord::~LandMapNumRecord()
{
	for(int i=0;i<MAXMAPS;i++)
		if (lm[i].body!=NULL)
		{
			Land_Scape.g_lpLib3d->UnloadTexture( lm + i );
			
			delete[] lm[i].body;
			delete[] lm[i].palette;
			delete[] lm[i].alpha;
			lm[i].body=NULL;
			lm[i].palette=NULL;
			lm[i].alpha=NULL;
		}
}
void LandMapNumRecord::Reset(FileNum dir)
{
	whichDir=dir;
	int i; for (i=0;i<MAXMAPS;i++)
		if (lm[i].body != NULL)
		{
	
			Land_Scape.g_lpLib3d->UnloadTexture( lm + i );

			delete[] lm[i].body;
			delete[] lm[i].palette;
			delete[] lm[i].alpha;
			lm[i].body=NULL;
			lm[i].palette=NULL;
			lm[i].alpha=NULL;
		}
}

void LandMapNumRecord::Switch(FileNum dir)
{
	if (dir==whichDir) return;
	whichDir=dir;
}
ImageMapDescPtr LandMapNumRecord::operator[] (int i)
{
	assert(i<MAXMAPS&&i>=0&&" landmapnumrecord index out of range");
	if (lm[i].body==NULL)
	{
		FileNum f=FileNum(whichDir+i);
		fileblock	fblock = f;

		lm[i].blendType = BLEND_AVERAGEALPHA;
		lm[i].FixLbmImageMap(&fblock);
		assert(lm[i].body&&" land map load failed");
	}
	return &lm[i];
}

LandMapNum::LandMapNum(FileNum f,FileNum dir)
{
	no=SWord(f-DIR_LANDMAPS);
	pRecord->Switch(dir);
}

void CMigLand::SetLVector(SLong li,SLong lj,SLong lk)
{
	pMigLandDecomp->SetLVector(li,lj,lk);
}

void CMigLand::GetShadowAngles(	COORDS3D& pos,ANGLES ang,
								ANGLES& reqPitch,ANGLES& reqRoll)
{
	pos.Y=0;
	pos.Y=GetAltitude(pos);
	COORDS3D frnt,side;
	frnt=side=pos;
	SWord sin_ang,cos_ang;
	Math_Lib.high_sin_cos(ang,sin_ang,cos_ang);
	frnt.X+=SLong(sin_ang>>(ANGLES_SHIFT-9));
	frnt.Z+=SLong(cos_ang>>(ANGLES_SHIFT-9));
	frnt.Y=0;
	frnt.Y=GetAltitude(frnt);
	ang+=ANGLES_90Deg;
	Math_Lib.high_sin_cos(ang,sin_ang,cos_ang);
	side.X+=SLong(sin_ang>>(ANGLES_SHIFT-9));
	side.Z+=SLong(cos_ang>>(ANGLES_SHIFT-9));
	side.Y=0;
	side.Y=GetAltitude(side);
	SWord hdgI,ptchI;
	SLong range;
	Math_Lib.HighIntercept(frnt.X-pos.X,frnt.Y-pos.Y,frnt.Z-pos.Z,range,hdgI,ptchI);
	reqPitch=(Angles)ptchI;
	Math_Lib.HighIntercept(side.X-pos.X,side.Y-pos.Y,side.Z-pos.Z,range,hdgI,ptchI);
	reqRoll=(Angles)-ptchI;
}

#if defined(BOB_LINUX)
extern "C" int bob_coarse_ground_cm(long x_cm, long z_cm);
extern thread_local int bdg_in_sim;
#include "../compat/bob_cliffs.h"
static int s_bobGroundDump = 0;
static inline SLong bob_cliff_alt(const COORDS3D& pos, SLong alt, UByte* pAreaType, UByte& lastHit)
{
	long m;
	if (s_bobGroundDump) return alt;
	if (bob_cliffs_height_cm(long(pos.X), long(pos.Z), &m) && m > alt) { alt = SLong(m); lastHit = AT_midGrass; if (pAreaType) *pAreaType = lastHit; }
	return alt;
}
#endif
SLong CMigLand::GetAltitude(COORDS3D& pos,UByte* pAreaType,bool fReallyGetData)
{

	DataRecord retVal;

#if defined(BOB_LINUX)
	if (bdg_in_sim && (!fReallyGetData || Three_Dee.nomorereallygetdata))
	{
	static int dg = -1; if (dg < 0) { const char* e = getenv("BOB_DET_GROUND"); dg = (e && e[0] == '0') ? 0 : (e && e[0] == '2') ? 2 : 1; }
		if (dg) { const int cg = bob_coarse_ground_cm(pos.X, pos.Z);
			if (cg >= 0 && (dg == 2 || pos.Y - cg > 10000)) { if (pAreaType) *pAreaType = (cg == 0) ? UByte(AT_sea) : UByte(AT_field1); return cg; } } }
#endif
	CPrimaryCB* pPrimaryCB=CPrimaryCB::pHead;
	CPrimaryDB* pPrimaryDB=NULL;
	UWord located=0;

	if (pPrimaryCB) located=pPrimaryCB->Search(pos.X,pos.Z,0,pPrimaryDB);
	{ static int tr=-1; if(tr<0) tr=getenv("BOB_TRACE_GND")?1:0;
	  if(tr){ extern long bdg_simtime_cs; static int ks[128]; static signed char st[128]; static int nk=0;
		const int key=int(pos.X>>17)*4096+int(pos.Z>>17); int q=0; while(q<nk&&ks[q]!=key) q++;
		if(q==nk&&nk<128){ ks[nk]=key; st[nk]=-1; nk++; }
		if(q<128&&st[q]!=(located?1:0)){ st[q]=located?1:0; fprintf(stderr,"[gnd] t=%ld blk %d %d -> %s really=%d\n",bdg_simtime_cs,int(pos.X>>17),int(pos.Z>>17),located?"HIT":"MISS",int(fReallyGetData)); } } }

	if (located!=0)
	{
		retVal.pData=pPrimaryDB->DataStart();
		retVal.dataLen=pPrimaryDB->DataLen();
		SLong xPos=(pos.X&0x1FFFF);
		SLong zPos=0x1FFFF-(pos.Z&0x1FFFF);
		SLong alt=pos.Y;
		pMigLandDecomp->FindAltNType(xPos,zPos,retVal,alt,lastGroundHit);
		if (pAreaType) *pAreaType=lastGroundHit;

#if defined(BOB_LINUX)
		alt = bob_cliff_alt(pos, alt, pAreaType, lastGroundHit);
#endif
		return alt;
	}
	else if (fReallyGetData && !Three_Dee.nomorereallygetdata)
	{
		const ULong GMask=~ULong(131072-1);
		SLong px,pz;
		px=pos.X>>17;
		pz=pos.Z>>17;
		pz=_northIndex(px,pz);
		SInfo sinfo=pMigFile->pNorth[pz];
		px&=0x3F;
		SeekStruc ss;
		ss.fileNum=FIL_AREAN_NUM;
		ss.seekPos=sinfo.offset;
		ss.dataLen=sinfo.length;
		ss.firstSkipIndex=px;
		ss.numBlocks=1;

		px=pos.X&GMask;
		pz=pos.Z&GMask;
		pMigFile->OneShotSeekRequest(px,pz,&ss,&retVal);
		SLong xPos=(pos.X&0x1FFFF);
		SLong zPos=0x1FFFF-(pos.Z&0x1FFFF);
		SLong alt=pos.Y;
		pMigLandDecomp->FindAltNType(xPos,zPos,retVal,alt,lastGroundHit);
		if (pAreaType) *pAreaType=lastGroundHit;

#if defined(BOB_LINUX)
		alt = bob_cliff_alt(pos, alt, pAreaType, lastGroundHit);
#endif
		return alt;
	}
	return 0;
}

#if defined(BOB_LINUX)
int CMigLand::BobBareGround(SLong x,SLong z,SLong& alt,UByte& type)
{
	CPrimaryCB* pPrimaryCB=CPrimaryCB::pHead;
	CPrimaryDB* pPrimaryDB=NULL;
	if (!pPrimaryCB || !pMigLandDecomp) return 0;
	const UWord located=pPrimaryCB->Search(x,z,0,pPrimaryDB);
	if (located==0 || !pPrimaryDB) return 0;
	DataRecord rec;
	rec.pData=pPrimaryDB->DataStart();
	rec.dataLen=pPrimaryDB->DataLen();
	SLong a=0; UByte t=0;
	pMigLandDecomp->FindAltNType(x&0x1FFFF,0x1FFFF-(z&0x1FFFF),rec,a,t);
	if (Save_Data.detail_3d[DETAIL3D_INCONSEQUENTIALS]) a-=SimRaiseHt(t);
	if (!s_bobGroundDump) { long m; if (bob_cliffs_height_cm(long(x), long(z), &m) && m > a) { a = SLong(m); t = AT_midGrass; } }
	alt=a; type=t;
	return located;
}
extern "C" int bob_scenery_ground_cm(long x, long z, long* alt_cm, unsigned char* type)
{
	if (!Three_Dee.pMigLand) return 0;
	SLong a=0; UByte t=0;
	const int r=Three_Dee.pMigLand->BobBareGround(SLong(x),SLong(z),a,t);
	if (r) { *alt_cm=long(a); *type=t; }
	return r;
}
#endif

SLong CMigLand::GetRoughAltitude(SLong x,SLong y,SLong z)
{
	DataRecord retVal;

	CPrimaryCB* pPrimaryCB=CPrimaryCB::pHead;
	CPrimaryDB* pPrimaryDB=NULL;
	UWord located=0;

	if (pPrimaryCB) located=pPrimaryCB->Search(x,z,0,pPrimaryDB);

	if (located!=0)
	{
		retVal.pData=pPrimaryDB->DataStart();
		retVal.dataLen=pPrimaryDB->DataLen();
		SLong xPos=(x>>9)&0xFF;
		SLong zPos=0xFF-(z>>9)&0xFF;
		SLong alt=0;
		pMigLandDecomp->FindRoughAlt(xPos,y,zPos,retVal,alt);
#if defined(BOB_LINUX)
		{ const long cm = bob_cliffs_block_max_cm(int(x >> 17), int(z >> 17)); if (cm > alt) alt = SLong(cm); }
#endif
		return alt;
	}
	return 0;
}

inline UByte CMigLand::GetAreaType() { return lastGroundHit&AT_MASK; }

bool CRectangularCache::AttemptSeek(SeekStrucP pSeek)
{
	LSFileBlockPtr reqFileP;

	reqFileP=new LSFileBlock(pSeek->fileNum,pSeek->dataLen,pSeek->seekPos,FALSE);

	UByte* srcP=(UByte*)reqFileP->GetData();

	if (srcP==NULL)
	{
		delete reqFileP;
		return false;
	}

	pDecomp->Skip(srcP,pSeek->firstSkipIndex);

	int i; for (i=0;i<pSeek->numBlocks;i++)
	{
		UByte* pdst=(UByte*)pSeek->blockPtrs[i];
		pDecomp->CopyData(srcP,pdst);
	}

	delete reqFileP;
	return true;
}

void CRectangularCache::AddSeekRequest(SeekStrucP pNewSeek)
{
#if !defined(NDEBUG)
	int i; for (i=pNewSeek->numBlocks-1;i>=0;i--)
		if (pNewSeek->blockPtrs[i]==NULL)
			{}
#endif
	if (pNewSeek->numBlocks+pNewSeek->firstSkipIndex>64)
		{}

	if (masterseeklist==NULL)
	{
		masterseeklist=new SeekStruc;
		*masterseeklist=*pNewSeek;
	}
	else
	{
		SeekStrucP pInsert=masterseeklist;

		while (pInsert->pNext!=NULL)
			pInsert=pInsert->pNext;

		pInsert->pNext=new SeekStruc;
		*(pInsert->pNext)=*pNewSeek;
		pInsert->pNext->pNext=NULL;
	}
}

void CRectangularCache::OneShotSeekRequest(SLong x,SLong z,SeekStrucP pSeek,DataRecord* pDR)
{

	CCacheBlock* pCache=CCacheBlock::pHead;
	CDataBlock* pData=NULL;
	if (pCache && pCache->Search(x,z,pData))
		return;

	static UByte destBuf[LARGEST_BLOCK_SIZE];
	LSFileBlockPtr reqFileP;
	reqFileP=new LSFileBlock(pSeek->fileNum,pSeek->dataLen,pSeek->seekPos,FALSE);
	UByte* pSrcData=(UByte*)reqFileP->GetData();
	pDecomp->Skip(pSrcData,pSeek->firstSkipIndex);
	pDecomp->CopyData(pSrcData,destBuf);
	UByte* pdb=destBuf;
#ifdef DO_LANDSCAPE_SKIPS
	if (pdb[0]==0x0D && pdb[1]==0x0A)
		pdb+=2;
#endif
#if defined(DEBUG_LANDSCAPE)
	pdb+=4;
#endif

	pDecomp->UnPack(x,z,pdb,pData);
	pDR->pData=pData->DataStart();
	pDR->dataLen=pData->DataLen();
	CPrimaryDB* pDB;
	pDecomp->MakeIntData(x,z,0,false,pDR->pData,pDB);
	pDR->pData=pDB->DataStart();
	pDR->dataLen=pDB->DataLen();

	delete reqFileP;
}

inline void CRectangularCache::ProcessSeekRequests2()
{
	assert( masterseeklist!=NULL );

	SeekStrucP pThisReq=masterseeklist;

	if (AttemptSeek(pThisReq)==true)
	{

		masterseeklist=pThisReq->pNext;
		delete pThisReq;
	}
}

void CRectangularCache::ProcessSeekRequestsNF()
{
	while (masterseeklist!=NULL)
	{
		SeekStrucP pThisReq=masterseeklist;
		masterseeklist=pThisReq->pNext;

		LSFileBlockPtr reqFileP;

		reqFileP=new LSFileBlock(pThisReq->fileNum,pThisReq->dataLen,pThisReq->seekPos,FALSE);

		UByte* pSrcData=(UByte*)reqFileP->GetData();

		pDecomp->Skip(pSrcData,pThisReq->firstSkipIndex);

		int i; for (i=0;i<pThisReq->numBlocks;i++)
		{
			UByte* pdst=(UByte*)pThisReq->blockPtrs[i];
			pDecomp->CopyData(pSrcData,pdst);
		}

		delete reqFileP;

		delete pThisReq;
	}
}

CRectangularCache::CRectangularCache(UWord dir)
{
	const SLong blksize=LARGEST_BLOCK_SIZE;

	fselitemp=NULL;
	masterseeklist=NULL;
	pingcounter=0;
	pingtimer=0;

	assert(blksize!=0&&"Try again!");

	pCBlkData=new SByteP[CENTER_WH*CENTER_WH];

	assert(pCBlkData!=NULL&&"Bugger!");

	int i; for (i=0;i<CENTER_WH;i++)
	{
		int j; for (j=0;j<CENTER_WH;j++)
		{
			pCBlkData[i*CENTER_WH+j]=new SByte[blksize];
			assert(pCBlkData[i*CENTER_WH+j]!=NULL&&"Bugger!");
		}
	}
}

CRectangularCache::~CRectangularCache()
{
	while (masterseeklist!=NULL)
	{
		SeekStrucP ptr=masterseeklist;
		masterseeklist=ptr->pNext;
		delete ptr;
	}
	int i; for (i=0;i<CENTER_WH;i++)
	{
		int j; for (j=0;j<CENTER_WH;j++)
		{
			delete[]pCBlkData[i*CENTER_WH+j];
		}
	}
	delete[]pCBlkData;
}

void CRectangularCache::ScrollSouth()
{
	SLong row,column;

	const SLong ROW_INDEX=(CENTER_WH-1)*CENTER_WH;

	SByteP temp[CENTER_WH];

	for (column=0;column<CENTER_WH;column++)
		temp[column]=pCBlkData[ROW_INDEX+column];

	for (row=CENTER_WH-1;row>0;row--)
	{
		SLong rowIndex=row*CENTER_WH;

		for (column=0;column<CENTER_WH;column++)
			pCBlkData[rowIndex+column]=pCBlkData[rowIndex-CENTER_WH+column];
	}

	for (column=0;column<CENTER_WH;column++)
		pCBlkData[column]=temp[column];
}

void CRectangularCache::ScrollNorth()
{
	SLong row,column,rowIndex;

	SByteP temp[CENTER_WH];

	for (column=0;column<CENTER_WH;column++)
		temp[column]=pCBlkData[column];

	for (row=0;row<CENTER_WH-1;row++)
	{
		rowIndex=row*CENTER_WH;

		for (column=0;column<CENTER_WH;column++)
			pCBlkData[rowIndex+column]=pCBlkData[rowIndex+CENTER_WH+column];
	}

	rowIndex=(CENTER_WH-1)*CENTER_WH;

	for (column=0;column<CENTER_WH;column++)
		pCBlkData[rowIndex+column]=temp[column];
}

void CRectangularCache::ScrollWest()
{
	SLong row,column,rowIndex;

	SByteP temp[CENTER_WH];

	for (row=0;row<CENTER_WH;row++)
	{
		rowIndex=row*CENTER_WH;

		temp[row]=pCBlkData[rowIndex];
	}

	for (column=0;column<CENTER_WH-1;column++)
	{
		for (row=0;row<CENTER_WH;row++)
		{
			rowIndex=row*CENTER_WH;
			pCBlkData[rowIndex+column]=pCBlkData[rowIndex+column+1];
		}
	}

	for (row=0;row<CENTER_WH;row++)
	{
		rowIndex=(CENTER_WH-1)+(row*CENTER_WH);

		pCBlkData[rowIndex]=temp[row];
	}
}

void CRectangularCache::ScrollEast()
{
	SLong row,column,rowIndex;

	SByteP temp[CENTER_WH];

	for (row=0;row<CENTER_WH;row++)
	{
		rowIndex=(CENTER_WH-1)+(row*CENTER_WH);

		temp[row]=pCBlkData[rowIndex];
	}

	for (column=CENTER_WH-1;column>0;column--)
	{
		for (row=0;row<CENTER_WH;row++)
		{
			rowIndex=row*CENTER_WH;

			pCBlkData[rowIndex+column]=pCBlkData[rowIndex+column-1];
		}
	}

	for (row=0;row<CENTER_WH;row++)
	{
		rowIndex=row*CENTER_WH;

		pCBlkData[rowIndex]=temp[row];
	}
}

void CRectangularCache::RecenterBuffer(SLong oldx,SLong oldz,SLong newx,SLong newz)
{
	SLong newxindex,newzindex;

	newxindex=(newx-oldx)/BLOCK_WIDTH;
	newzindex=(newz-oldz)/BLOCK_WIDTH;

	if (newxindex>0)		while (newxindex--)	{ScrollWest();}
	else if (newxindex<0)	while (newxindex++)	{ScrollEast();}
	if (newzindex>0)		while (newzindex--)	{ScrollSouth();}
	else if (newzindex<0)	while (newzindex++)	{ScrollNorth();}
}

void CRectangularCache::BuildNorthRequests()
{
	COORDS3D base=bufferbase;

	base.Z-=(CENTER_WH-1)*BLOCK_WIDTH;

	ULong farX=base.X+((CENTER_WH-1)*BLOCK_WIDTH);

	bool fTwoStrips=_northBlock(base.X)!=_northBlock(farX)?true:false;

	SByte** pDest=pCBlkData+(CENTER_WH*(CENTER_WH-1));

	int i; for (i=0;i<CENTER_WH;i++)
	{
		SByte** pLocalDest=pDest;
		pDest-=CENTER_WH;

		SeekStruc newSeek;

		SLong localX,localZ;
		localX=base.X>>17;
		localZ=base.Z>>17;
		base.Z+=BLOCK_WIDTH;

		if (!fTwoStrips)
		{
			ULong index,skipCnt;
			index=_northIndex(localX,localZ);
			skipCnt=0x3F&localX;

			SInfo info=pNorth[index];
			newSeek.fileNum=FIL_AREAN_NUM;
			newSeek.seekPos=info.offset;
			newSeek.dataLen=info.length;
			newSeek.firstSkipIndex=skipCnt;
			newSeek.numBlocks=CENTER_WH;
			SByte** pbptrs=newSeek.blockPtrs;
			int j; for (j=0;j<CENTER_WH;j++) *pbptrs++=*pLocalDest++;

			AddSeekRequest(&newSeek);
		}
		else
		{
			ULong index,skipCnt,numBlocks;
			index=_northIndex(localX,localZ);
			skipCnt=0x3F&localX;
			numBlocks=(0x40-skipCnt);

			SInfo info=pNorth[index];
			newSeek.fileNum=FIL_AREAN_NUM;
			newSeek.seekPos=info.offset;
			newSeek.dataLen=info.length;
			newSeek.firstSkipIndex=skipCnt;
			newSeek.numBlocks=numBlocks;
			SByte** pbptrs=newSeek.blockPtrs;
			int j; for (j=0;j<numBlocks;j++) *pbptrs++=*pLocalDest++;

			AddSeekRequest(&newSeek);

			numBlocks=CENTER_WH-numBlocks;
			info=pNorth[_seekNextIndex(index)];
			newSeek.seekPos=info.offset;
			newSeek.dataLen=info.length;
			newSeek.firstSkipIndex=0;
			newSeek.numBlocks=numBlocks;
			pbptrs=newSeek.blockPtrs;
			for (j=0;j<numBlocks;j++) *pbptrs++=*pLocalDest++;

			AddSeekRequest(&newSeek);
		}
	}
}

void CRectangularCache::BuildEastRequests()
{
	COORDS3D base=bufferbase;

	ULong farZ=bufferbase.Z-(CENTER_WH-1)*BLOCK_WIDTH;

	bool fTwoStrips=_eastBlock(base.Z)!=_eastBlock(farZ)?true:false;

	SByte** pDest=pCBlkData;

	int i; for (i=0;i<CENTER_WH;i++)
	{
		SByte** pLocalDest=pDest;
		pDest++;

		SeekStruc newSeek;
		SeekStruc newSeek2;

		SLong localX,localZ;
		localX=base.X>>17;
		localZ=base.Z>>17;
		base.X+=BLOCK_WIDTH;

		if (!fTwoStrips)
		{
			ULong index,skipCnt;

			index=_eastIndex(localX,localZ);
			skipCnt=0x3F-(localZ&0x3F);

			SInfo info=pEast[index];
			newSeek.fileNum=FIL_AREAE_NUM;
			newSeek.seekPos=info.offset;
			newSeek.dataLen=info.length;
			newSeek.firstSkipIndex=skipCnt;
			newSeek.numBlocks=CENTER_WH;
			SByte** pbptrs=newSeek.blockPtrs;
			int j; for (j=0;j<CENTER_WH;j++)
			{
				*pbptrs++=*pLocalDest;
				pLocalDest+=CENTER_WH;
			}
			AddSeekRequest(&newSeek);
		}
		else
		{
			ULong index,skipCnt,numBlocks;
			index=_eastIndex(localX,localZ);
			skipCnt=0x3F-(localZ&0x3F);
			numBlocks=0x40-skipCnt;

			SInfo info=pEast[index];
			newSeek.fileNum=FIL_AREAE_NUM;
			newSeek.seekPos=info.offset;
			newSeek.dataLen=info.length;
			newSeek.firstSkipIndex=skipCnt;
			newSeek.numBlocks=numBlocks;
			SByte** pbptrs=newSeek.blockPtrs;
			int j; for (j=0;j<numBlocks;j++)
			{
				*pbptrs++=*pLocalDest;
				pLocalDest+=CENTER_WH;
			}
			numBlocks=CENTER_WH-numBlocks;
			info=pEast[_seekNextIndex(index)];
			newSeek2.fileNum=FIL_AREAE_NUM;
			newSeek2.seekPos=info.offset;
			newSeek2.dataLen=info.length;
			newSeek2.firstSkipIndex=0;
			newSeek2.numBlocks=numBlocks;
			pbptrs=newSeek2.blockPtrs;
			for (j=0;j<numBlocks;j++)
			{
				*pbptrs++=*pLocalDest;
				pLocalDest+=CENTER_WH;
			}
			AddSeekRequest(&newSeek2);
			AddSeekRequest(&newSeek);
		}
	}
}

void CRectangularCache::BuildSouthRequests()
{
	BuildNorthRequests();
}

void CRectangularCache::BuildWestRequests()
{
	BuildEastRequests();
}

void CRectangularCache::BigRebuild()
{

	SLong lastbuffx,lastbuffz;

	lastbuffx=bufferbase.X; lastbuffz=bufferbase.Z;

	WhichWay whichway=currentdirection;

	FileNum	 whichfile;

	COORDS3D coords=fselitemp->World;

	coords.X&=0xFFFE0000;
	coords.Z&=0xFFFE0000;

	bufferbase.X=coords.X-(CENTER_HALF*BLOCK_WIDTH);
	bufferbase.Z=coords.Z+(CENTER_HALF*BLOCK_WIDTH);
	RecenterBuffer(	lastbuffx,lastbuffz,
					bufferbase.X,bufferbase.Z);

	BuildNorthRequests();

	switch (whichway)
	{
	case WW_north:
	whichfile=FIL_AREAN_NUM;
	break;

	case WW_east:
	whichfile=FIL_AREAE_NUM;
	break;

	case WW_south:
	whichfile=FIL_AREAN_NUM;
	break;

	case WW_west:
	whichfile=FIL_AREAE_NUM;
	break;
	}
}

void CRectangularCache::StillGoingNorth()
{
	ScrollSouth();
 	
	bufferbase.Z+=BLOCK_WIDTH;

	COORDS3D base=bufferbase;

	ULong farX=base.X+((CENTER_WH-1)*BLOCK_WIDTH);

	bool fTwoStrips=_northBlock(base.X)!=_northBlock(farX)?true:false;

	SByte** pDest=pCBlkData;

	SeekStruc newSeek;

	SLong localX,localZ;
	localX=base.X>>17;
	localZ=base.Z>>17;

	if (!fTwoStrips)
	{
		ULong index,skipCnt;
		index=_northIndex(localX,localZ);
		skipCnt=0x3F&localX;

		SInfo info=pNorth[index];
		newSeek.fileNum=FIL_AREAN_NUM;
		newSeek.seekPos=info.offset;
		newSeek.dataLen=info.length;
		newSeek.firstSkipIndex=skipCnt;
		newSeek.numBlocks=CENTER_WH;
		SByte** pbptrs=newSeek.blockPtrs;
		int j; for (j=0;j<CENTER_WH;j++) *pbptrs++=*pDest++;

		AddSeekRequest(&newSeek);
	}
	else
	{
		ULong index,skipCnt,numBlocks;
		index=_northIndex(localX,localZ);
		skipCnt=0x3F&localX;
		numBlocks=0x40-skipCnt;

		SInfo info=pNorth[index];
		newSeek.fileNum=FIL_AREAN_NUM;
		newSeek.seekPos=info.offset;
		newSeek.dataLen=info.length;
		newSeek.firstSkipIndex=skipCnt;
		newSeek.numBlocks=numBlocks;
		SByte** pbptrs=newSeek.blockPtrs;
		int j; for (j=0;j<numBlocks;j++) *pbptrs++=*pDest++;

		AddSeekRequest(&newSeek);

		numBlocks=CENTER_WH-numBlocks;
		info=pNorth[_seekNextIndex(index)];
		newSeek.seekPos=info.offset;
		newSeek.dataLen=info.length;
		newSeek.firstSkipIndex=0;
		newSeek.numBlocks=numBlocks;
		pbptrs=newSeek.blockPtrs;
		for (j=0;j<numBlocks;j++) *pbptrs++=*pDest++;

		AddSeekRequest(&newSeek);
	}
}

void CRectangularCache::StillGoingEast()
{
	ScrollWest();
 	
	bufferbase.X+=BLOCK_WIDTH;

	COORDS3D base=bufferbase;
	base.X+=((CENTER_WH-1)*BLOCK_WIDTH);

	ULong farZ=bufferbase.Z-(CENTER_WH-1)*BLOCK_WIDTH;

	bool fTwoStrips=_eastBlock(base.Z)!=_eastBlock(farZ)?true:false;

	SByte** pDest=pCBlkData+CENTER_WH-1;

	SeekStruc newSeek;

	SLong localX,localZ,otherZ;
	localX=base.X>>17;
	localZ=base.Z>>17;
	otherZ=farZ>>17;

	if (!fTwoStrips)
	{
		ULong index,skipCnt;
		index=_eastIndex(localX,localZ);
		skipCnt=0x3F-(localZ&0x3F);

		SInfo info=pEast[index];
		newSeek.fileNum=FIL_AREAE_NUM;
		newSeek.seekPos=info.offset;
		newSeek.dataLen=info.length;
		newSeek.firstSkipIndex=skipCnt;
		newSeek.numBlocks=CENTER_WH;
		SByte** pbptrs=newSeek.blockPtrs;
		int j; for (j=0;j<CENTER_WH;j++)
		{
			*pbptrs++=*pDest;
			pDest+=CENTER_WH;
		}
		AddSeekRequest(&newSeek);
	}
	else
	{
		ULong index,skipCnt,numBlocks;
		index=_eastIndex(localX,localZ);
		skipCnt=0x3F-(localZ&0x3F);
		numBlocks=(0x40-skipCnt);

		SInfo info=pEast[index];
		newSeek.fileNum=FIL_AREAE_NUM;
		newSeek.seekPos=info.offset;
		newSeek.dataLen=info.length;
		newSeek.firstSkipIndex=skipCnt;
		newSeek.numBlocks=numBlocks;
		SByte** pbptrs=newSeek.blockPtrs;
		int j; for (j=0;j<numBlocks;j++)
		{
			*pbptrs++=*pDest;
			pDest+=CENTER_WH;
		}
		AddSeekRequest(&newSeek);

		numBlocks=CENTER_WH-numBlocks;
		index=_eastIndex(localX,otherZ);
		info=pEast[index];
		newSeek.seekPos=info.offset;
		newSeek.dataLen=info.length;
		newSeek.firstSkipIndex=0;
		newSeek.numBlocks=numBlocks;
		pbptrs=newSeek.blockPtrs;
		for (j=0;j<numBlocks;j++)
		{
			*pbptrs++=*pDest;
			pDest+=CENTER_WH;
		}
		AddSeekRequest(&newSeek);
	}
}

void CRectangularCache::StillGoingSouth()
{
	ScrollNorth();
 	
	bufferbase.Z-=BLOCK_WIDTH;

	COORDS3D base=bufferbase;

	ULong farX=base.X+((CENTER_WH-1)*BLOCK_WIDTH);

	bool fTwoStrips=_northBlock(base.X)!=_northBlock(farX)?true:false;

	SByte** pDest=pCBlkData+(CENTER_WH-1)*CENTER_WH;

	SeekStruc newSeek;

	SLong localX,localZ;
	base.Z-=(CENTER_WH-1)*BLOCK_WIDTH;
	localX=base.X>>17;
	localZ=base.Z>>17;

	if (!fTwoStrips)
	{
		ULong index,skipCnt;
		index=_northIndex(localX,localZ);
		skipCnt=0x3F&localX;

		SInfo info=pNorth[index];
		newSeek.fileNum=FIL_AREAN_NUM;
		newSeek.seekPos=info.offset;
		newSeek.dataLen=info.length;
		newSeek.firstSkipIndex=skipCnt;
		newSeek.numBlocks=CENTER_WH;
		SByte** pbptrs=newSeek.blockPtrs;
		int j; for (j=0;j<CENTER_WH;j++) *pbptrs++=*pDest++;

		AddSeekRequest(&newSeek);
	}
	else
	{
		ULong index,skipCnt,numBlocks;
		index=_northIndex(localX,localZ);
		skipCnt=0x3F&localX;
		numBlocks=(0x40-skipCnt);

		SInfo info=pNorth[index];
		newSeek.fileNum=FIL_AREAN_NUM;
		newSeek.seekPos=info.offset;
		newSeek.dataLen=info.length;
		newSeek.firstSkipIndex=skipCnt;
		newSeek.numBlocks=numBlocks;
		SByte** pbptrs=newSeek.blockPtrs;
		int j; for (j=0;j<numBlocks;j++) *pbptrs++=*pDest++;

		AddSeekRequest(&newSeek);

		numBlocks=CENTER_WH-numBlocks;
		info=pNorth[_seekNextIndex(index)];
		newSeek.seekPos=info.offset;
		newSeek.dataLen=info.length;
		newSeek.firstSkipIndex=0;
		newSeek.numBlocks=numBlocks;
		pbptrs=newSeek.blockPtrs;
		for (j=0;j<numBlocks;j++) *pbptrs++=*pDest++;

		AddSeekRequest(&newSeek);
	}
}

void CRectangularCache::StillGoingWest()
{
	ScrollEast();
 	
	bufferbase.X-=BLOCK_WIDTH;

	COORDS3D base=bufferbase;

	ULong farZ=bufferbase.Z-(CENTER_WH-1)*BLOCK_WIDTH;

	bool fTwoStrips=_eastBlock(base.Z)!=_eastBlock(farZ)?true:false;

	SByte** pDest=pCBlkData;

	SeekStruc newSeek;

	SLong localX,localZ,otherZ;
	localX=base.X>>17;
	localZ=base.Z>>17;
	otherZ=farZ>>17;

	if (!fTwoStrips)
	{
		ULong index,skipCnt;
		index=_eastIndex(localX,localZ);
		skipCnt=0x3F-(localZ&0x3F);

		SInfo info=pEast[index];
		newSeek.fileNum=FIL_AREAE_NUM;
		newSeek.seekPos=info.offset;
		newSeek.dataLen=info.length;
		newSeek.firstSkipIndex=skipCnt;
		newSeek.numBlocks=CENTER_WH;
		SByte** pbptrs=newSeek.blockPtrs;
		int j; for (j=0;j<CENTER_WH;j++)
		{
			*pbptrs++=*pDest;
			pDest+=CENTER_WH;
		}
		AddSeekRequest(&newSeek);
	}
	else
	{
		ULong index,skipCnt,numBlocks;
		index=_eastIndex(localX,localZ);
		skipCnt=0x3F-(localZ&0x3F);
		numBlocks=(0x40-skipCnt);

		SInfo info=pEast[index];
		newSeek.fileNum=FIL_AREAE_NUM;
		newSeek.seekPos=info.offset;
		newSeek.dataLen=info.length;
		newSeek.firstSkipIndex=skipCnt;
		newSeek.numBlocks=numBlocks;
		SByte** pbptrs=newSeek.blockPtrs;
		int j; for (j=0;j<numBlocks;j++)
		{
			*pbptrs++=*pDest;
			pDest+=CENTER_WH;
		}
		AddSeekRequest(&newSeek);

		numBlocks=CENTER_WH-numBlocks;
		index=_eastIndex(localX,otherZ);
		info=pEast[index];
		newSeek.seekPos=info.offset;
		newSeek.dataLen=info.length;
		newSeek.firstSkipIndex=0;
		newSeek.numBlocks=numBlocks;
		pbptrs=newSeek.blockPtrs;
		for (j=0;j<numBlocks;j++)
		{
			*pbptrs++=*pDest;
			pDest+=CENTER_WH;
		}
		AddSeekRequest(&newSeek);
	}
}

void CRectangularCache::NowGoingNorth()
{
	currentdirection=WW_north;
	currentfilenum=FIL_AREAN_NUM;
	BigRebuild();
}

void CRectangularCache::NowGoingEast()
{
	currentdirection=WW_east;
	currentfilenum=FIL_AREAE_NUM;
	BigRebuild();
}

void CRectangularCache::NowGoingSouth()
{
	currentdirection=WW_south;
	currentfilenum=FIL_AREAN_NUM;
	BigRebuild();
}

void CRectangularCache::NowGoingWest()
{
	currentdirection=WW_west;
	currentfilenum=FIL_AREAE_NUM;
	BigRebuild();
}

CRectangularCache::WhichWay CRectangularCache::GetDirectionFlags()
{
	UWord		lhdg;
	WhichWay 	whichway;

	lhdg = (UWord )fselitemp->hdg;

	if (lhdg<=0x2000 || lhdg>0xE000)
		whichway=WW_north;
	else
	{
		if (lhdg>0x2000 && lhdg<=0x6000)
 			whichway=WW_east;
		else
		{
			if (lhdg>0x6000 && lhdg<=0xA000)
				whichway=WW_south;
			else
				whichway=WW_west;
		}
	}
	return (whichway);
}

CRectangularCache::WhichWay CRectangularCache::GetDirectionFlags2()
{
	SLong xindex,zindex;
	COORDS3D lcoords;

	lcoords=fselitemp->World;
	xindex=(lcoords.X>>8+(int)XZ_COL_SCALE) - (bufferbase.X>>8+(int)XZ_COL_SCALE);
	zindex=(bufferbase.Z>>8+(int)XZ_COL_SCALE) - (lcoords.Z>>8+(int)XZ_COL_SCALE);

	if (zindex<=MIN_BOUND)	return(WW_north);
	if (zindex>=MAX_BOUND)	return(WW_south);
	if (xindex<=MIN_BOUND)	return(WW_west);

	return(WW_east);
}

bool CRectangularCache::ProcessSeekRequests()
{
	if (v_p && v_p->Accel() && (v_p->drawSpecialFlags&VIEW_SPECIAL_MAP))
		return true;

	if (masterseeklist!=NULL)
	{
		pingtimer=0;
		pingcounter=0;
		ProcessSeekRequests2();
		if ( masterseeklist==NULL )
			return true;
		else
			return false;
	}

	SLong xindex,zindex;
	COORDS3D lcoords,bcoords;

	lcoords=fselitemp->World;
	bcoords=bufferbase;

	lcoords.X&=0xFFFE0000;
	lcoords.Z&=0xFFFE0000;

	xindex=(lcoords.X-bcoords.X)/BLOCK_WIDTH;
	zindex=(bcoords.Z-lcoords.Z)/BLOCK_WIDTH;

	if (xindex>MIN_BOUND && xindex<MAX_BOUND &&
		zindex>MIN_BOUND && zindex<MAX_BOUND)
	{
		return true;
	}

	WhichWay whichway=GetDirectionFlags2();

	if (whichway==currentdirection)
	{
		switch (whichway)
		{
		case WW_north:
		StillGoingNorth();
		break;
		case WW_east:
		StillGoingEast();
		break;
		case WW_south:
		StillGoingSouth();
		break;
		case WW_west:
		StillGoingWest();
		break;
		}
	}
	else
	{
		switch (whichway)
		{
		case WW_north:
		NowGoingNorth();
		break;
		case WW_east:
		NowGoingEast();
		break;
		case WW_south:
		NowGoingSouth();
		break;
		case WW_west:
		NowGoingWest();
		break;
		}
	}
	if (masterseeklist!=NULL && v_p && v_p->Accel())
		ProcessSeekRequestsNF();

	if ( masterseeklist==NULL )
		return true;
	else
		return false;
}

UByte* CRectangularCache::GetData(SLong x,SLong z)
{
	UByte*		retval = NULL;

	COORDS3D	lcoords;
	COORDS3D	bcoords=bufferbase;

	lcoords.X=x;
	lcoords.Y=0;
	lcoords.Z=z;

	lcoords.X&=0xFFFE0000;
	lcoords.Z&=0xFFFE0000;

	SLong xindex,zindex;

	xindex=(lcoords.X-bcoords.X)/BLOCK_WIDTH;
	zindex=(bcoords.Z-lcoords.Z)/BLOCK_WIDTH;

	if (xindex<0 || xindex>=CENTER_WH)	return(retval);
	if (zindex<0 || zindex>=CENTER_WH)	return(retval);

	retval=(UByte*)pCBlkData[xindex+(CENTER_WH*zindex)];

#ifdef DO_LANDSCAPE_SKIPS
	if (retval[0]==0x0D && retval[1]==0x0A)
		retval+=2;
#endif
#if defined(DEBUG_LANDSCAPE)
	return (4+retval);
#else
	return (retval);
#endif
}

void CRectangularCache::BigInit()
{
	FileNum whichfile;
	WhichWay whichway=GetDirectionFlags();

	COORDS3D coords=fselitemp->World;

	currentdirection=whichway;

	coords.X&=0xFFFE0000;
	coords.Z&=0xFFFE0000;

	bufferbase.X=coords.X-(CENTER_HALF*BLOCK_WIDTH);
	bufferbase.Z=coords.Z+(CENTER_HALF*BLOCK_WIDTH);

		whichfile = FIL_AREAN_NUM;
		BuildNorthRequests();
	currentfilenum = whichfile;
}

void CMigLand::SetViewpoint(MovingItem* ip)
{
	pMigFile->SetViewpoint(ip);
}

bool CMigLand::ProcessSeekRequests()
{
	return pMigFile->ProcessSeekRequests();
}

void CMigLand::BigRebuild()
{
	pMigFile->BigRebuild();
}

void	CMigLand::FreeTextures()
{
	lmnr.Reset(DIR_LANDMAPS);	
}

#if defined(BOB_LINUX)
#include <vector>
#include <fcntl.h>
#include <unistd.h>
#include <time.h>
static unsigned short* g_cgH = 0; static int g_cgX0 = 0, g_cgNX = 0, g_cgNZ = 0;
void CMigLand::MaBuildHeightMap(const char* path)
{
	int X0 = 0, NXB = 512, Z0 = 0, NZB = 512;
	if (const char* r = getenv("BOB_BUILD_HMAP_REGION")) { int a, c, n; if (sscanf(r, "%d,%d,%d", &a, &c, &n) == 3) { X0 = a; Z0 = c; NXB = NZB = n; } }
	const int S = 4, NX = NXB * S, NZ = NZB * S;
	LSFileBlock* wf = NULL; UByte *wst = NULL, *wp = NULL; int wi = 0, wg = -1, wz = -1; bool wbad = false;
	std::vector<unsigned short> h(size_t(NX) * NZ, 0xFFFF);
	int nread = 0, nempty = 0, ncached = 0, nfail = 0, nfault = 0; const time_t t0 = time(0);
	s_bobGroundDump = 1;
	for (int zb = Z0; zb < Z0 + NZB; zb++)
	{	for (int xb = X0; xb < X0 + NXB; xb++)
		{	const SInfo sinfo = pMigFile->pNorth[_northIndex(xb, zb)];
			if (!sinfo.length) { nempty++; for (int j = 0; j < S; j++) for (int i = 0; i < S; i++) h[size_t((zb - Z0) * S + j) * NX + (xb - X0) * S + i] = 0; continue; }
			SeekStruc ss; ss.fileNum = FIL_AREAN_NUM; ss.seekPos = sinfo.offset; ss.dataLen = sinfo.length; ss.firstSkipIndex = xb & 0x3f; ss.numBlocks = 1;
			DataRecord rv; rv.pData = NULL; rv.dataLen = 0;
			{
				const int g = xb >> 6, idx = xb & 0x3f;
				if (g != wg || zb != wz) { delete wf; wf = new LSFileBlock(FIL_AREAN_NUM, sinfo.length, sinfo.offset, FALSE); wst = wp = (UByte*)wf->GetData(); wi = 0; wg = g; wz = zb; wbad = false; }
				while (!wbad && wi < idx) { if (ULong(wp - wst) >= sinfo.length) { wbad = true; break; } pMigLandDecomp->Skip(wp, 1); wi++; }
				if (wbad || ULong(wp - wst) >= sinfo.length) { wbad = true; nfault++; continue; } }
			if (getenv("BOB_HMAP_TRACE")) { fprintf(stderr, "[hmapxz] %d %d off %lu len %lu\n", xb, zb, (unsigned long)sinfo.offset, (unsigned long)sinfo.length); fflush(stderr); }
			pMigFile->OneShotSeekRequest(SLong(xb) << 17, SLong(zb) << 17, &ss, &rv);
			if (rv.pData) nread++; else ncached++;
			for (int j = 0; j < S; j++) for (int i = 0; i < S; i++)
			{	COORDS3D q; q.X = (SLong(xb) << 17) + (2 * i + 1) * 0x4000; q.Z = (SLong(zb) << 17) + (2 * j + 1) * 0x4000; q.Y = 0;
				SLong alt = 0; bool ok = false;
				if (rv.pData) { alt = 0; UByte at = 0; pMigLandDecomp->FindAltNType(q.X & 0x1FFFF, 0x1FFFF - (q.Z & 0x1FFFF), rv, alt, at); ok = true; }
				else { alt = GetAltitude(q); ok = true; }
				if (!ok) { nfail++; continue; }
				const SLong m = alt / 100; h[size_t((zb - Z0) * S + j) * NX + (xb - X0) * S + i] = (unsigned short)(m < 0 ? 0 : m > 0xFFFE ? 0xFFFE : m); }
			if (rv.pData)
			{	CDataBlock* pd = NULL; if (CCacheBlock::pHead && CCacheBlock::pHead->Search(SLong(xb) << 17, SLong(zb) << 17, pd) && pd && pd->pCacheBlock) pd->pCacheBlock->Remove();
				CPrimaryDB* pp = NULL; if (CPrimaryCB::pHead && CPrimaryCB::pHead->Search(SLong(xb) << 17, SLong(zb) << 17, 0, pp) && pp && pp->pCacheBlock) pp->pCacheBlock->Remove(); } }
		delete wf; wf = NULL; wg = -1;
		if ((zb - Z0) % 64 == 63) fprintf(stderr, "[hmap] row %d/%d read %d cached %d empty %d, %lds\n", zb - Z0 + 1, NZB, nread, ncached, nempty, long(time(0) - t0)); }
	const int fd = ::open(path, O_WRONLY | O_CREAT | O_TRUNC, 0644); bool wr = false;
	if (fd >= 0) { const char mg[6] = { 'M', 'A', 'H', 'M', '1', 0 }; const int hd[4] = { X0, NXB, NZB, S };
		wr = ::write(fd, mg, 6) == 6 && ::write(fd, hd, 16) == 16 && ::write(fd, h.data(), h.size() * 2) == ssize_t(h.size() * 2); ::close(fd); }
	if (!wr) fprintf(stderr, "[hmap] WRITE FAILED %s\n", path);
	unsigned short mx = 0; size_t land = 0; for (size_t k = 0; k < h.size(); k++) if (h[k] != 0xFFFF) { if (h[k] > mx) mx = h[k]; land += h[k] > 0; }
	fprintf(stderr, "[hmap] wrote %s: %dx%d samples, blocks read %d cached %d empty %d past row end %d, land samples %zu, max %u m, %lds\n", path, NX, NZ, nread, ncached, nempty, nfault, land, mx, long(time(0) - t0));
	s_bobGroundDump = 0;
	if (X0 == 0 && NXB == 512 && NZB == 512 && nfault == 0)
	{	g_cgH = (unsigned short*)malloc(h.size() * 2); if (g_cgH) { memcpy(g_cgH, h.data(), h.size() * 2); g_cgX0 = 0; g_cgNX = NX; g_cgNZ = NZ; } }
}

static bool cg_load(const char* p)
{	const int fd = ::open(p, O_RDONLY); if (fd < 0) return false;
	char mg[6]; int hd[4]; const size_t n = size_t(2048) * 2048;
	bool ok = ::read(fd, mg, 6) == 6 && memcmp(mg, "MAHM1\0", 6) == 0 && ::read(fd, hd, 16) == 16 && hd[0] == 0 && hd[1] == 512 && hd[2] == 512 && hd[3] == 4;
	unsigned short* b = ok ? (unsigned short*)malloc(n * 2) : NULL;
	if (b) { size_t got = 0; while (got < n * 2) { const ssize_t r = ::read(fd, (char*)b + got, n * 2 - got); if (r <= 0) break; got += size_t(r); }
		char extra; if (got != n * 2 || ::read(fd, &extra, 1) != 0) { free(b); b = NULL; } }
	::close(fd); if (!b) return false;
	g_cgH = b; g_cgX0 = 0; g_cgNX = 2048; g_cgNZ = 2048; return true; }
void CMigLand::BobCoarseGroundInit()
{	static bool done = false; if (done) return; done = true;
	char cwd[900]; if (!getcwd(cwd, sizeof cwd)) strcpy(cwd, ".");
	const char* defName = bob_sim_towns_flat() ? "bobhmap2.bin" : "bobhmap1.bin";
	char path[1000], tmp[1010]; const char* nm = getenv("BOB_HMAP_FILE"); snprintf(path, sizeof path, "%s/%s", cwd, nm && *nm ? nm : defName);
	const time_t t0 = time(0); bool loaded = cg_load(path);
	if (!loaded)
	{	snprintf(tmp, sizeof tmp, "%s.%ld.tmp", path, (long)getpid());
		MaBuildHeightMap(tmp);
		if (g_cgH && rename(tmp, path) != 0) unlink(tmp); }
	fprintf(stderr, "[coarseagl] grid %s %s (%lds)%s\n", path, loaded ? "loaded" : "built", long(time(0) - t0), g_cgH ? "" : " FAILED");
	if (g_cgH && !getenv("REPLAYLAB_BOB_HMAP")) setenv("REPLAYLAB_BOB_HMAP", path, 1);
}
extern "C" int bob_coarse_ground_cm(long x_cm, long z_cm)
{	if (!g_cgH) return -1;
	const long long fx = (long long)x_cm - 16384 - (long long)g_cgX0 * 131072, fz = (long long)z_cm - 16384;
	long long ix = fx >> 15, iz = fz >> 15, ax = fx & 32767, az = fz & 32767;
	if (fx < 0) { ix = 0; ax = 0; } if (fz < 0) { iz = 0; az = 0; }
	if (ix >= g_cgNX - 1) { ix = g_cgNX - 2; ax = 32768; } if (iz >= g_cgNZ - 1) { iz = g_cgNZ - 2; az = 32768; }
	const unsigned short* p = g_cgH + (size_t)iz * g_cgNX + (size_t)ix, *q = p + g_cgNX;
	if (p[0] == 0xFFFF || p[1] == 0xFFFF || q[0] == 0xFFFF || q[1] == 0xFFFF) return -1;
	const long long a = (long long)p[0] * (32768 - ax) + (long long)p[1] * ax, b = (long long)q[0] * (32768 - ax) + (long long)q[1] * ax;
	const int r = (int)(((a * (32768 - az) + b * az) * 100) >> 30);
	long m; if (bob_cliffs_height_cm(x_cm, z_cm, &m) && m > r) return int(m);
	return r; }

void CMigLand::BobDumpGround(const char* out, const char* list)
{
	std::vector<int> bl; { std::string txt; const int lf = ::open(list, O_RDONLY); char buf[4096]; ssize_t r; if (lf >= 0) { while ((r = ::read(lf, buf, sizeof buf)) > 0) txt.append(buf, size_t(r)); ::close(lf); }
		const char* c = txt.c_str(); int a, b, n; while (sscanf(c, "%d %d%n", &a, &b, &n) == 2) { bl.push_back(a); bl.push_back(b); c += n; } }
	const int fd = ::open(out, O_WRONLY | O_CREAT | O_TRUNC, 0644); if (fd < 0) { fprintf(stderr, "[gdump] cannot write %s\n", out); return; }
	const int nb = int(bl.size() / 2); ::write(fd, "BOBGND1", 8); ::write(fd, &nb, 4);
	std::vector<int> h(65536); std::vector<unsigned char> t(65536); int nok = 0; const time_t t0 = time(0); s_bobGroundDump = 1;
	for (int k = 0; k < nb; k++)
	{	const int xb = bl[2 * k], zb = bl[2 * k + 1];
		std::fill(h.begin(), h.end(), 0); std::fill(t.begin(), t.end(), (unsigned char)AT_sea);
		const SInfo sinfo = pMigFile->pNorth[_northIndex(xb, zb)];
		bool got = false;
		if (sinfo.length)
		{
			LSFileBlock* wf = new LSFileBlock(FIL_AREAN_NUM, sinfo.length, sinfo.offset, FALSE); UByte* wst = (UByte*)wf->GetData(); UByte* wp = wst; bool bad = false;
			for (int wi = 0; wi < (xb & 0x3f); wi++) { if (ULong(wp - wst) >= sinfo.length) { bad = true; break; } pMigLandDecomp->Skip(wp, 1); }
			if (ULong(wp - wst) >= sinfo.length) bad = true;
			delete wf;
			if (!bad)
			{	SeekStruc ss; ss.fileNum = FIL_AREAN_NUM; ss.seekPos = sinfo.offset; ss.dataLen = sinfo.length; ss.firstSkipIndex = xb & 0x3f; ss.numBlocks = 1;
				DataRecord rv; rv.pData = NULL; rv.dataLen = 0;
				{
					CDataBlock* pd = NULL; if (CCacheBlock::pHead && CCacheBlock::pHead->Search(SLong(xb) << 17, SLong(zb) << 17, pd) && pd && pd->pCacheBlock) pd->pCacheBlock->Remove();
					CPrimaryDB* pp = NULL; if (CPrimaryCB::pHead && CPrimaryCB::pHead->Search(SLong(xb) << 17, SLong(zb) << 17, 0, pp) && pp && pp->pCacheBlock) pp->pCacheBlock->Remove(); }
				pMigFile->OneShotSeekRequest(SLong(xb) << 17, SLong(zb) << 17, &ss, &rv);
				if (rv.pData)
				{	got = true;
					for (int j = 0; j < 256; j++) for (int i = 0; i < 256; i++)
					{	SLong alt = 0; UByte at = 0;
						pMigLandDecomp->FindAltNType(SLong(i) * 512, 0x1FFFF - SLong(j) * 512, rv, alt, at);
						if (Save_Data.detail_3d[DETAIL3D_INCONSEQUENTIALS]) alt -= SimRaiseHt(at);
						h[j * 256 + i] = int(alt); t[j * 256 + i] = at; }
					CDataBlock* pd = NULL; if (CCacheBlock::pHead && CCacheBlock::pHead->Search(SLong(xb) << 17, SLong(zb) << 17, pd) && pd && pd->pCacheBlock) pd->pCacheBlock->Remove();
					CPrimaryDB* pp = NULL; if (CPrimaryCB::pHead && CPrimaryCB::pHead->Search(SLong(xb) << 17, SLong(zb) << 17, 0, pp) && pp && pp->pCacheBlock) pp->pCacheBlock->Remove(); }
				else
				{	int ok = 1, loc = 0;
					for (int j = 0; j < 256 && ok; j++) for (int i = 0; i < 256 && ok; i++)
					{	SLong alt = 0; UByte at = 0;
						ok = (loc = BobBareGround((SLong(xb) << 17) + SLong(i) * 512, (SLong(zb) << 17) + SLong(j) * 512, alt, at)) == 2;
						h[j * 256 + i] = int(alt); t[j * 256 + i] = at; }
					got = ok != 0; if (!ok) { std::fill(h.begin(), h.end(), 0); std::fill(t.begin(), t.end(), (unsigned char)AT_sea); } } } }
		if (!got && sinfo.length) fprintf(stderr, "[gdump] block %d %d: no data (rv %p)\n", xb, zb, (void*)0);
		nok += got;
		::write(fd, &xb, 4); ::write(fd, &zb, 4); ::write(fd, h.data(), 65536 * 4); ::write(fd, t.data(), 65536);
		if (k % 50 == 49) fprintf(stderr, "[gdump] %d/%d blocks, %lds\n", k + 1, nb, long(time(0) - t0)); }
	::close(fd);
	fprintf(stderr, "[gdump] wrote %s: %d blocks (%d with data), %lds\n", out, nb, nok, long(time(0) - t0));
}

void CMigLand::BobTestCliffs()
{
	long nIn = 0, nMis = 0, worst = 0;
	bob_cliffs_selftest(400, &nIn, &nMis, &worst);
	long n = 0, nm = 0, bad = 0, badBare = 0, badCoarse = 0, badType = 0; unsigned r = 12345;
	for (int xb = 0; xb < 512; xb++) for (int zb = 0; zb < 512; zb++)
	{	if (bob_cliffs_block_max_cm(xb, zb) < 0) continue;
		for (int k = 0; k < 400; k++)
		{	r = r * 1103515245u + 12345u; const SLong x = (SLong(xb) << 17) + SLong((r >> 8) % 131072); r = r * 1103515245u + 12345u; const SLong z = (SLong(zb) << 17) + SLong((r >> 8) % 131072);
			COORDS3D q; q.X = x; q.Y = 0; q.Z = z;
			UByte at = 0; const SLong sim = GetAltitude(q, &at, true);
			s_bobGroundDump = 1; SLong bare = 0; UByte bt = 0; const int loc = BobBareGround(x, z, bare, bt); s_bobGroundDump = 0;
			if (!loc) continue;
			SLong g = bare; if (Save_Data.detail_3d[DETAIL3D_INCONSEQUENTIALS]) g += SimRaiseHt(bt); if (g == 0) g = 1;
			long m = 0; const int def = bob_cliffs_height_cm(long(x), long(z), &m);
			const SLong expect = (def && m > g) ? SLong(m) : g;
			n++; nm += def && m > g;
			if (sim != expect) { if (bad < 8) fprintf(stderr, "[cliffs] test: sim %ld expected %ld (game %ld, M %ld def %d) at %ld %ld\n", long(sim), long(expect), long(g), m, def, long(x), long(z)); bad++; }
			if (def && m > g && at != AT_midGrass) badType++;
			SLong bb = 0; UByte bty = 0; BobBareGround(x, z, bb, bty);
			if (bb != ((def && m > bare) ? SLong(m) : bare)) badBare++;
			const int cg = bob_coarse_ground_cm(long(x), long(z)); if (def && cg >= 0 && cg < m) badCoarse++;
		}
		CDataBlock* pd = NULL; if (CCacheBlock::pHead && CCacheBlock::pHead->Search(SLong(xb) << 17, SLong(zb) << 17, pd) && pd && pd->pCacheBlock) pd->pCacheBlock->Remove();
		CPrimaryDB* pp = NULL; if (CPrimaryCB::pHead && CPrimaryCB::pHead->Search(SLong(xb) << 17, SLong(zb) << 17, 0, pp) && pp && pp->pCacheBlock) pp->pCacheBlock->Remove(); }
	fprintf(stderr, "[cliffs] test: %ld points in the cliff blocks, %ld on the cliffs (M above the game's ground); simulation != max(game, M): %ld; "
	        "surface type not grass there: %ld; scenery ground != max(bare, M): %ld; coarse read under M: %ld; drawn v simulation: %ld points inside, %ld coverage mismatches, worst %ld cm\n",
	        n, nm, bad, badType, badBare, badCoarse, nIn, nMis, worst);
}

void CMigLand::BobTestCoarseAgl()
{	static const struct { const char* n; long x, z; int exp; } pt[] = {
		{ "Dover cliffs", 37581639, 31957621, 100 }, { "Beachy Head", 31011019, 27491907, 160 }, { "Biggin Hill", 29401573, 33524534, 180 },
		{ "North Downs crest Westerham", 29668103, 32911313, 200 }, { "Box Hill", 27288859, 32608614, 170 }, { "Leith Hill", 26957465, 31762080, 290 },
		{ "Ditchling Beacon", 28745559, 29044327, 248 }, { "Weald Tonbridge", 31010605, 32168786, 50 }, { "Ashdown Forest", 29583571, 30841202, 190 },
		{ "Mid-Channel", 35255122, 24276328, 0 }, { "London", 28326552, 35274813, 15 }, { "Thames estuary", 33467333, 35315481, 0 },
		{ "Cap Gris Nez", 39263437, 29377803, 50 }, { "Calais", 40865753, 30303307, 5 }, { "Folkestone Downs", 36421467, 31524183, 150 },
		{ "Tangmere", 25058874, 28268066, 10 }, { "Tennyson Down IoW", 20116095, 26102573, 100 }, { "Butser Hill", 23357467, 29731642, 270 },
		{ "Salisbury Plain", 17490366, 31431947, 140 }, { "Brighton offshore", 28644067, 25930408, 0 } };
	const int np = int(sizeof pt / sizeof pt[0]); int hist[64]; memset(hist, 0, sizeof hist);
	int under = 0, over = 0, nl = 0; long sumabs = 0; int n = 0;
	for (int k = 0; k < np + 400; k++)
	{	COORDS3D q; q.Y = 0; const char* nm = "lattice";
		if (k < np) { q.X = pt[k].x; q.Z = pt[k].z; nm = pt[k].n; } else { const int i = (k - np) % 20, j = (k - np) / 20; q.X = 25400777 + i * 401777; q.Z = 29500333 + j * 401777; }
		const SLong ex = GetAltitude(q, NULL, true);
		{ const int xb = q.X >> 17, zb = q.Z >> 17; CDataBlock* pd = NULL; if (CCacheBlock::pHead && CCacheBlock::pHead->Search(SLong(xb) << 17, SLong(zb) << 17, pd) && pd && pd->pCacheBlock) pd->pCacheBlock->Remove();
		  CPrimaryDB* pp = NULL; if (CPrimaryCB::pHead && CPrimaryCB::pHead->Search(SLong(xb) << 17, SLong(zb) << 17, 0, pp) && pp && pp->pCacheBlock) pp->pCacheBlock->Remove(); }
		const int co = bob_coarse_ground_cm(q.X, q.Z);
		if (k < np) printf("[coarseagl] %-28s x %9ld z %9ld expect ~%3d m  coarse %5d.%02d m  exact %5d.%02d m\n", nm, long(q.X), long(q.Z), pt[k].exp, co / 100, co % 100, int(ex / 100), int(ex % 100));
		else { const int d = int(ex) - co; n++; sumabs += d < 0 ? -d : d; if (d > under) under = d; if (-d > over) over = -d; const int bi = d < 0 ? 0 : d / 500 + 1; hist[bi > 63 ? 63 : bi]++; if (ex > 2000) nl++; }
	}
	printf("[coarseagl] lattice %d points (%d over land > 20 m): exact above coarse by at most %d.%02d m, coarse above exact by at most %d.%02d m, mean |diff| %ld cm\n", n, nl, under / 100, under % 100, over / 100, over % 100, sumabs / (n ? n : 1));
	int c = 0; for (int b = 0; b < 64; b++) { c += hist[b]; if (hist[b]) printf("[coarseagl] exact-minus-coarse < %d m (0 = coarse above): cumulative %d of %d\n", b * 5, c, n); }
}
#endif
