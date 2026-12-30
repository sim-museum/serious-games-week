#ifndef	AREATYPE_Included
#define	AREATYPE_Included

#define	DEFAULT_AREATYPE 0

#include <IMAGEMAP.G>
#include "RANGES.H"
enum AreaType {
	AT_darkGrass=0, AT_midGrass,	AT_lightGrass,	AT_garden,
	AT_golfCourse,	AT_field1,		AT_field2,		AT_field3,		
	AT_field4,		AT_field5,		AT_spread1,		AT_spread2,		
	AT_spread3,		AT_spread4,		AT_spread5,		AT_woods,		
	AT_swamp,		AT_rough,		AT_roughGrass,	AT_patchyGrass,	
	AT_sea,			AT_stream,		AT_village,		AT_denseTown,	
	AT_sparseTown,	AT_denseCity,	AT_sparseCity,	AT_cityBase,	
	AT_sand,		AT_whiteChalk,	AT_airField,	AT_urbanBuildup,

	AT_MASK=0x1F,
	AT_ROT0=0x1F,	AT_ROT1=0x3F,	AT_ROT2=	0x5F,	AT_ROT3=0x7F, 
	RT_Lowest=128,
	RT_ARoad=RT_Lowest,
	RT_BRoad,
	RT_MinorRoad,
	RT_Footpath,
	RT_AirField,

	RT_MajorRail=134,
	RT_MinorRail,

	RT_MajorRiver=140,
	RT_MinorRiver,
	RT_Tributary,

	RT_Coast=148,
	RT_Cliff=149,
	RT_CliffRot=149+32,
	RT_HedgerowThick=150,
	RT_HedgerowThin,

	RT_magic=1,													
	HEDGE_HEIGHT=1500,
	AT_NULL=255,
	RT_NULL=255,
	FULLHTOFFSET=32,
	PT_NULL = 255,

	RA_AROAD = 128 - RT_Lowest,
	RA_BROAD = 129 - RT_Lowest,
	RA_CROSSING1 = 132 - RT_Lowest,
	RA_CROSSING2 = 133 - RT_Lowest,
	RA_MAJORRAIL = 134 - RT_Lowest,
	RA_MINORRAIL = 135 - RT_Lowest,
	RA_ROADJUNCTION = 136 - RT_Lowest,
	RA_RAILJUNCTION = 137 - RT_Lowest,
	RA_MAJRAILROADJUNCT = 138 - RT_Lowest,
	RA_MINRAILROADJUNCT = 139 - RT_Lowest,
	RA_MAJORRIVER = 140 - RT_Lowest,
	RA_MINORRIVER = 141 - RT_Lowest,
	RA_CROSSING3 = 144 - RT_Lowest,
	RA_CROSSING4 = 145 - RT_Lowest,
	RA_RIVAROADJUNCT = 152 - RT_Lowest,
	RA_RIVBROADJUNCT = 154 - RT_Lowest,
	RA_RIVMINRAILJUNCT = 155 - RT_Lowest,
	RA_RIVMAJRAILJUNCT = 156 - RT_Lowest
};

inline bool IsWidenedCrossing( UByte at, int pointcount )
{
	if ( pointcount == 3 )
		return true;
	ULong at_shift = 1UL<<(at&AT_MASK);
	const ULong at_shift_mask =
				(1UL<<(RA_CROSSING1)) |
				(1UL<<(RA_CROSSING2)) |
				(1UL<<(RA_ROADJUNCTION)) |
				(1UL<<(RA_RAILJUNCTION)) |
				(1UL<<(RA_MAJRAILROADJUNCT)) |
				(1UL<<(RA_MINRAILROADJUNCT)) |
				(1UL<<(RA_CROSSING3)) |
				(1UL<<(RA_CROSSING4)) |
				(1UL<<(RA_RIVAROADJUNCT)) |
				(1UL<<(RA_RIVBROADJUNCT)) |
				(1UL<<(RA_RIVAROADJUNCT)) |
				(1UL<<(RA_RIVMINRAILJUNCT)) |
				(1UL<<(RA_RIVMAJRAILJUNCT));
	return ( (at_shift&at_shift_mask) != 0 );
}

inline bool IsWideRotation( UByte at )
{
	at-=RT_Lowest;
	return ( at > AT_ROT0 );
}

inline bool IsWidened( const UByte at )
{
	return (at>=RT_Lowest);
}

enum	RaiseFlag { NORAISE, FULLRAISE };
const ImageMapNumber NULLIMAGE	=	(ImageMapNumber)    0;

struct raiseTable
{
	ImageMapNumber sideImage;
	SLong rot0Alt;
	SLong rot1Alt;
	SLong rot2Alt;
	SLong rot3Alt;
	UByte rot0index;
	UByte rot1index;
	UByte rot2index;
	UByte rot3index;
};

extern raiseTable RaiseLookUp[];

inline ImageMapNumber GetSideImage(UByte at)
{
	return RaiseLookUp[at&AT_MASK].sideImage;
}

inline RaiseFlag PreCalcRaise( const long viewer_y, SLong &hedgeHeight )
{
	static RaiseFlag oldflg = FULLRAISE;
	RaiseFlag flg;
	if ( viewer_y>FT_10000)		flg = NORAISE;
	else						flg = FULLRAISE;

	if (flg != oldflg)
	{
		oldflg = flg;
		switch ( flg )
		{
			case FULLRAISE:
			{
				hedgeHeight = HEDGE_HEIGHT;
				for ( int i=0; i<FULLHTOFFSET; i++ )
					memcpy( &RaiseLookUp[i].rot0Alt,&RaiseLookUp[i+FULLHTOFFSET].rot0Alt,sizeof( SLong )*4 );
			}
			break;
			case NORAISE:
			{
				hedgeHeight = 0.0;
				for ( int i=0; i<FULLHTOFFSET; i++ )
				{
					RaiseLookUp[i].rot0Alt=0;
					RaiseLookUp[i].rot1Alt=0;
					RaiseLookUp[i].rot2Alt=0;
					RaiseLookUp[i].rot3Alt=0;
				}
			}
			break;
			default:
			_assume(0);
			break;
		}
	}
	return flg;
}

inline long GetUnscaledRaiseHt( UByte at )
{
	long retVal;
	switch (at|AT_MASK)
	{
	case AT_ROT0:
		retVal = RaiseLookUp[(at&AT_MASK)+FULLHTOFFSET].rot0Alt; 
		break;
	case AT_ROT1:
		retVal = RaiseLookUp[(at&AT_MASK)+FULLHTOFFSET].rot1Alt;
		break;
	case AT_ROT2:
		retVal = RaiseLookUp[(at&AT_MASK)+FULLHTOFFSET].rot2Alt;
		break;
	case AT_ROT3:
		retVal = RaiseLookUp[(at&AT_MASK)+FULLHTOFFSET].rot3Alt;
		break;
	default:
		retVal = 0;
		break;
	}
	return retVal;
}

inline int GetRaisePtOffset( UByte at )
{
	int ptOffset;
	if ( at == AT_NULL )
		ptOffset = 0;
	else 
	{
		switch (at|AT_MASK)
		{
		case AT_ROT0:
			ptOffset = RaiseLookUp[at&AT_MASK].rot0index;
			break;
		case AT_ROT1:
			ptOffset = RaiseLookUp[at&AT_MASK].rot1index;
			break;
		case AT_ROT2:
			ptOffset = RaiseLookUp[at&AT_MASK].rot2index;
			break;
		case AT_ROT3:
			ptOffset = RaiseLookUp[at&AT_MASK].rot3index;
			break;
		default:
			ptOffset = 0;
			break;
		}
	}
	return ptOffset;
}

inline long GetRaiseInfo( UByte at, int& ptOffset )
{
	long retVal;
	if ( at == AT_NULL )
		retVal = 0;
	else 
	{
		switch (at|AT_MASK)
		{
		case AT_ROT0:
			retVal = RaiseLookUp[at&AT_MASK].rot0Alt; 
			ptOffset = RaiseLookUp[at&AT_MASK].rot0index;
			break;
		case AT_ROT1:
			retVal = RaiseLookUp[at&AT_MASK].rot1Alt;
			ptOffset = RaiseLookUp[at&AT_MASK].rot1index;
			break;
		case AT_ROT2:
			retVal = RaiseLookUp[at&AT_MASK].rot2Alt;
			ptOffset = RaiseLookUp[at&AT_MASK].rot2index;
			break;
		case AT_ROT3:
			retVal = RaiseLookUp[at&AT_MASK].rot3Alt;
			ptOffset = RaiseLookUp[at&AT_MASK].rot3index;
			break;
		default:
			retVal = 0;
			break;
		}
	}
	return retVal;
}

inline long GetRaiseHeight( UByte at )
{
	long retVal;
	if ( at == AT_NULL )
		retVal = 0;
	else 
	{
		switch (at|AT_MASK)
		{
		case AT_ROT0:
			retVal = RaiseLookUp[at&AT_MASK].rot0Alt; 
			break;
		case AT_ROT1:
			retVal = RaiseLookUp[at&AT_MASK].rot1Alt;
			break;
		case AT_ROT2:
			retVal = RaiseLookUp[at&AT_MASK].rot2Alt;
			break;
		case AT_ROT3:
			retVal = RaiseLookUp[at&AT_MASK].rot3Alt;
			break;
		default:
			retVal = 0;
			break;
		}
	}
	return retVal;
}

const int NUM_SIDE_TYPES = 98;

struct raiseSide
{
	UByte lowerAT;
	UByte higherAT;
	raiseSide() {}
	raiseSide( UByte low, UByte high )
	{
		lowerAT = low;
		higherAT = high;
	}
	inline bool operator==( const raiseSide &other )
	{
		return (
					GetRaisePtOffset(lowerAT) == GetRaisePtOffset(other.lowerAT) &&
					higherAT == other.higherAT );
	}
	inline bool isWanted()
	{
		return ( GetUnscaledRaiseHt( higherAT ) > GetUnscaledRaiseHt( lowerAT ) );
	}
};

inline bool IsCliffBottom(UByte at) 
{
	ULong at_shift = 1UL<<(at&AT_MASK);
	const ULong at_shift_mask =
				(1UL<<(AT_sea)) |
				(1UL<<(AT_sand)) |
				(1UL<<(AT_whiteChalk));
	return ( (at_shift&at_shift_mask) != 0 );

}
inline bool IsRaised(UByte at) 
{
	ULong at_shift = 1UL<<(at&AT_MASK);
	const ULong at_shift_mask =
				(1UL<<(AT_denseTown)) |
				(1UL<<(AT_denseCity)) |
				(1UL<<(AT_woods))     |
				(1UL<<(AT_sparseCity));				
return ( (at_shift&at_shift_mask) != 0 );

}
inline bool IsHirez(UByte at)
{
	ULong at_shift = 1UL<<(at&AT_MASK);
	const ULong at_shift_mask =
				(1UL<<(AT_village)) |
				(1UL<<(AT_denseTown)) |
				(1UL<<(AT_sparseTown)) |
				(1UL<<(AT_denseCity)) |
				(1UL<<(AT_sparseCity));
	return ( (at_shift&at_shift_mask) != 0 );

}
inline bool IsWater(UByte at) 
{
	ULong at_shift = 1UL<<(at&AT_MASK);
	const ULong at_shift_mask =
				(1UL<<(AT_sea)) |
				(1UL<<(AT_stream));
	return ( (at_shift&at_shift_mask) != 0 );

}
inline bool IsForest(UByte at) {at&=AT_MASK; return (at==AT_woods);}
inline bool IsWooded(UByte at) {return false;}
inline bool IsValidRoute(UByte at) 
{
	ULong at_shift = 1UL<<(at&AT_MASK);
	const ULong at_shift_mask =
				(1UL<<(RT_ARoad-RT_Lowest)) |
				(1UL<<(RT_BRoad-RT_Lowest)) |
				(1UL<<(RT_MinorRoad-RT_Lowest)) |
				(1UL<<(RT_Footpath-RT_Lowest)) |
				(1UL<<(RT_MajorRail-RT_Lowest)) |
				(1UL<<(RT_MinorRail-RT_Lowest)) |
				(1UL<<(RT_MajorRiver-RT_Lowest)) |
				(1UL<<(RT_MinorRiver-RT_Lowest)) |
				(1UL<<(RT_Tributary-RT_Lowest)) |
				(1UL<<(RT_HedgerowThick-RT_Lowest)) |
				(1UL<<(RT_HedgerowThin-RT_Lowest)) |
				(1UL<<(RT_Coast-RT_Lowest)) |
				(1UL<<(RT_AirField-RT_Lowest)) |
				(1UL<<(RT_Cliff-RT_Lowest));

	return ( (at_shift&at_shift_mask) != 0 );
}

inline bool IsCliffRoute(UByte at)
{
	at-=RT_Lowest;
	at&=AT_MASK;
	at+=RT_Lowest;
	return ( at == RT_Cliff );
}

#endif
