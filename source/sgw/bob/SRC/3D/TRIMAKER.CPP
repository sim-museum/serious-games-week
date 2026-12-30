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

#ifndef IN_MIGLAND_CPP

#define bool Bool
#define true TRUE
#define false FALSE

struct PntDef{
	UWord x,z;
	UWord alt;
	UByte used;
	UByte shadeVal;
};

#else

#define PntDef PointDef

#endif

Bool abortNow;

static SLong globalTriCount;

inline void minMax(SLong in1,SLong in2,SLong& minVal,SLong& maxVal)
{
	if (in1>in2) 	minVal=in2, maxVal=in1;
	else			minVal=in1, maxVal=in2;
}

inline void minMax(UWord in1,UWord in2,UWord in3,UWord& minVal,UWord& maxVal)
{
	if (in1>in2){
		if (in1>in3){
			maxVal=in1;
			if (in2<in3)	minVal=in2;
			else			minVal=in3;
		}else{
			maxVal=in3;
			if (in2<in1)	minVal=in2;
			else			minVal=in1;
		}
	}else{
		if (in2>in3){
			maxVal=in2;
			if (in1<in3)	minVal=in1;
			else			minVal=in3;
		}else{
			maxVal=in3;
			if (in1<in2)	minVal=in1;
			else			minVal=in2;
		}
	}
}

bool CheckTri(int pntCnt,UByte* polyDef,PntDef* pntArray,int p0,int p1,int p2)
{
	const bool INSIDE=false;
	const bool OUTSIDE=true;

	UByte i0=polyDef[p0];
	UByte i1=polyDef[p1];
	UByte i2=polyDef[p2];

	PntDef& pt0=pntArray[i0];
	PntDef& pt1=pntArray[i1];
	PntDef& pt2=pntArray[i2];

	SLong vi,vj,wi,wj;

	vi=SLong(pt1.x)-SLong(pt0.x);
	vj=SLong(pt1.z)-SLong(pt0.z);

	wi=SLong(pt1.x)-SLong(pt2.x);
	wj=SLong(pt1.z)-SLong(pt2.z);

	if (vi*wj>=wi*vj) return false;

	for (int x=(p2+1)%pntCnt;x!=p0;++x%=pntCnt)
	{
		UByte it=polyDef[x];

		if (it!=i0&&it!=i1&&it!=i2)
		{
			SWord ptx=pntArray[it].x;
			SWord ptz=pntArray[it].z;

			SWord x0,y0,x1,y1,x2,y2;

			x0=SWord(pt0.x)-ptx;
			y0=SWord(pt0.z)-ptz;

			if (x0==0 && y0==0) return false;

			x1=SWord(pt1.x)-ptx;
			y1=SWord(pt1.z)-ptz;

			if (x1==0 && y1==0) return false;

			x2=SWord(pt2.x)-ptx;
			y2=SWord(pt2.z)-ptz;

			if (x2==0 && y2==0) return false;

			if (!(x0>0 && x1>0 && x2>0))
			{
				if (x0>0 || x1>0 || x2>0) 
				{
					SWord count;
				
					if ((count=(y0==0)+(y1==0))==2 && (x0^x1)<0) 			
						return false;
					else if (count && (count=(y1==0)+(y2==0))==2 && (x1^x2)<0)	
						return false;
					else if (count && (count=(y2==0)+(y0==0))==2 && (x2^x0)<0)	
						return false;
					else if (!y0)
					{
						if ((y1^y2)<0) return false;
					}
					else if (!y1)
					{
						if ((y2^y0)<0) return false;
					}
					else if (!y2)
					{
						if ((y0^y1)<0) return false;
					}
					else
					{
						count=0;

						if ((y0^y1)<0)
						{
							if ((x0^x1)<0) 
							{
								SLong yiy0=SLong(-y0)<<16;
								SLong x1x0=SLong(x1-x0)<<16;
								SLong y1y0=SLong(y1-y0)<<16;
								SLong res=MULDIVSIN(yiy0,x1x0,y1y0)+(x0<<16);

								if (!((res+0x7F)&0xFFFFFF00)) return false;

								if (res>0) count++;
							}
							else count++;
						}

						if ((y1^y2)<0) 
						{
							if ((x1^x2)<0) 
							{
								SLong yiy1=SLong(-y1)<<16;
								SLong x2x1=SLong(x2-x1)<<16;
								SLong y2y1=SLong(y2-y1)<<16;
								SLong res=MULDIVSIN(yiy1,x2x1,y2y1)+(x1<<16);

								if (!((res+0x7F)&0xFFFFFF00)) return false;

								if (res>0) count++;
							}
							else count++;
						}

						if (count!=2)
						{
							if ((y2^y0)<0)
							{
								if ((x2^x0)<0) 
								{
									SLong yiy2=SLong(-y2)<<16;
									SLong x0x2=SLong(x0-x2)<<16;
									SLong y0y2=SLong(y0-y2)<<16;
									SLong res=MULDIVSIN(yiy2,x0x2,y0y2)+(x2<<16);

									if (!((res+0x7F)&0xFFFFFF00)) return false;
	
									if (res>0) count++;
								}
								else count++;
							}
					
							if (count&1) return false;
						}
					}
				}
				else if (x0==0 && x1==0)
				{
				 	if ((y0^y1)<0) return false;
				}
				else if (x1==0 && x2==0)
				{
				 	if ((y1^y2)<0) return false;
				}
				else if (x2==0 && x0==0)
				{
				 	if ((y2^y0)<0) return false;
				}
			}
		}
	}
	return true;
}

int genTri2(UByte pntCnt,PntDef* pntArray,UByte* orgPolyDesc,UByte*& triangleList)
{
	int totalFans=0;
	UByte* pTri=triangleList;
	int pointsLeft=pntCnt;

	UByte* localPoly=new UByte[pointsLeft];
	UByte* swapPoly=new UByte[pointsLeft];

	for (int x=0;x<pointsLeft;localPoly[x]=orgPolyDesc[x],x++) {}

	int fanMin=2;
	int p0=0;
	int testCnt=0;
	abortNow=FALSE;

	while (pointsLeft>3 && !abortNow)
	{
		int p1=(p0+1)%pointsLeft;
		int p2=(p0+2)%pointsLeft;
		int fanCount=0;

		while (CheckTri(pointsLeft,localPoly,pntArray,p0,p1,p2))
		{
			fanCount++;
			p1=p2;
			p2=(p1+1)%pointsLeft;
		}

		if (fanCount>=fanMin)
		{
			globalTriCount+=fanCount;
			*pTri++=UByte(fanCount);
			for (int x=0;x<fanCount+2;x++) *pTri++=localPoly[(p0+x)%pointsLeft];

			UByte* tmp=swapPoly;
			for (x=p1;x!=p0;x=(x+1)%pointsLeft) *tmp++=localPoly[x];
			*tmp++=localPoly[x]; 	
			tmp=swapPoly; swapPoly=localPoly; localPoly=tmp;
			p0=0;
			testCnt=0;
			fanMin=2;
			pointsLeft-=fanCount;
			totalFans++;
		}
		else
		{
		 	p0=(p0+1)%pointsLeft;
			testCnt++;

			if (testCnt==pointsLeft)
			{
				testCnt=0;
				if (fanMin==2)	fanMin=1;
				else			abortNow=TRUE;
			}
		}
	}

	if (pointsLeft==3&&!abortNow)
	{
		*pTri++=UByte(1);
		*pTri++=localPoly[0];
		*pTri++=localPoly[1];
		*pTri++=localPoly[2];

		totalFans++;
	}
	delete[]localPoly;
	delete[]swapPoly;

	triangleList=pTri;
	return totalFans;
}

void TrimakerTestCode()
{
}
