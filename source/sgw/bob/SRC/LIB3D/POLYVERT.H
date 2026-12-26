#ifndef	POLYVERT_Included
#define	POLYVERT_Included

const D3DVALUE W_SCALE = 30.f;
const D3DVALUE BACK_Z = 1.0f;

#define	DEFAULT_POLYVERT 0

const UByte PRE_PROJECTED			= 0;
const UByte SPHERE_PROJECT			= 1;
const UByte SPHERE_PROJECT_1		= 2;
const UByte SPHERE_PROJECT_2		= 3;
const UByte SPHERE_PROJECT_BG		= 4;
const UByte SPHERE_PROJECT_DO_W		= 5;
const UByte STANDARD_PROJECT		= 6;
const UByte STANDARD_PROJECT_1		= 7;
const UByte STANDARD_PROJECT_2		= 8;
const UByte STANDARD_PROJECT_BG		= 9;
const UByte STANDARD_PROJECT_DO_W	= 10;
const UByte PROJECT_2D				= 11;
const UByte W_16BIT_OFFSET			= 12;

const D3DVALUE zFiddle = 4.0/D3DVALUE(ULong(1<<15));

inline ULong FPNormToLong(const D3DVALUE p)
{
	if (p>=1.0f)		return 0xFFFFFFFF;
	else if (p<=0.f)	return 0x00000000;
	return F2UL_Round(p*D3DVALUE(ULong(0xFFFFFFFF)));
}


typedef struct TNLSVertex
{
	R3DVERTEX r3dvert;
} TNLSVertex;

class Lib3D;

class SPolygon
{
public:
	static D3DVALUE zFactor;
	SPolygon *pNext;
	SVertex* pVertexList;
	Material	material;
	UWord		vertexcount;
	union
	{
		UWord		orcode;
		SWord		transMat;
	};
	union
	{
		UWord		andcode;
		struct {
			SByte		projMat;
			UByte		lightMode;
		};

	};
	ULong		zbuffer;
	UByte		projectType;
	D3DVALUE	zDepth2d;

	void CalcTransZ( const D3DVALUE zFarPlaneInv, const D3DVALUE tZBias )
	{
		D3DVALUE ztot=0.f;
		SVertex* pp = pVertexList;
		for (int q=vertexcount;q>0;q--)
		{
			ztot+=pp->hw;
			pp=pp->pNext;
		}
	ztot/=D3DVALUE(vertexcount);
	ztot+=tZBias;
	ztot*=zFarPlaneInv;
		zbuffer=FPNormToLong(ztot);
	}

	void SetTrans2DZ( ULong zBuffer2d )
	{
		zbuffer=zBuffer2d;
	}

	_R3DVERTEX3* CopyToVertexBuffer( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy ) const 
	{
		switch ( projectType )
		{
		case PRE_PROJECTED:
			bufferPos = AlredyProjectedCopy( bufferPos, cx, cy, sx, sy );
			break;
		case SPHERE_PROJECT:
			bufferPos = SphereProjectCopy( bufferPos, cx, cy, sx, sy, 0.0 );
			break;
		case SPHERE_PROJECT_1:
			bufferPos = SphereProjectCopy( bufferPos, cx, cy, sx, sy, zFiddle );
			break;
		case SPHERE_PROJECT_2:
			bufferPos = SphereProjectCopy( bufferPos, cx, cy, sx, sy, (zFiddle*2.0f) );
			break;
		case SPHERE_PROJECT_BG:
			bufferPos = SphereProjectCopyBG( bufferPos, cx, cy, sx, sy );
			break;
		case SPHERE_PROJECT_DO_W:
			bufferPos = SphereProjectCopyW( bufferPos, cx, cy, sx, sy, zFactor );
			break;
		case STANDARD_PROJECT:
			bufferPos = StandardProjectCopy( bufferPos, cx, cy, sx, sy, 0.0 );
			break;
		case STANDARD_PROJECT_1:
			bufferPos = StandardProjectCopy( bufferPos, cx, cy, sx, sy, zFiddle );
			break;
		case STANDARD_PROJECT_2:
			bufferPos = StandardProjectCopy( bufferPos, cx, cy, sx, sy, (zFiddle*2.0f) );
			break;
		case STANDARD_PROJECT_BG:
			bufferPos = StandardProjectCopyBG( bufferPos, cx, cy, sx, sy );
			break;
		case STANDARD_PROJECT_DO_W:
			bufferPos = StandardProjectCopyW( bufferPos, cx, cy, sx, sy, zFactor );
			break;
		case PROJECT_2D:
			bufferPos = Project2DCopy(  bufferPos, cx, cy, sx, sy );
			break;
		case PRE_PROJECTED + W_16BIT_OFFSET:
			bufferPos = AlredyProjectedCopy( bufferPos, cx, cy, sx, sy );
			break;
		case SPHERE_PROJECT + W_16BIT_OFFSET:
			bufferPos = SphereProjectCopy_16( bufferPos, cx, cy, sx, sy, 0.0 );
			break;
		case SPHERE_PROJECT_1 + W_16BIT_OFFSET:
			bufferPos = SphereProjectCopy ( bufferPos, cx, cy, sx, sy, zFiddle );
			break;
		case SPHERE_PROJECT_2 + W_16BIT_OFFSET:
			bufferPos = SphereProjectCopy ( bufferPos, cx, cy, sx, sy, (zFiddle*2.0f) );
			break;
		case SPHERE_PROJECT_BG + W_16BIT_OFFSET:
			bufferPos = SphereProjectCopyBG ( bufferPos, cx, cy, sx, sy );
			break;
		case SPHERE_PROJECT_DO_W + W_16BIT_OFFSET:
			bufferPos = SphereProjectCopyW_16( bufferPos, cx, cy, sx, sy, zFactor );
			break;
		case STANDARD_PROJECT + W_16BIT_OFFSET:
			bufferPos = StandardProjectCopy_16( bufferPos, cx, cy, sx, sy, 0.0 );
			break;
		case STANDARD_PROJECT_1 + W_16BIT_OFFSET:
			bufferPos = StandardProjectCopy_16( bufferPos, cx, cy, sx, sy, zFiddle );
			break;
		case STANDARD_PROJECT_2 + W_16BIT_OFFSET:
			bufferPos = StandardProjectCopy_16( bufferPos, cx, cy, sx, sy, (zFiddle*2.0f) );
			break;
		case STANDARD_PROJECT_BG+ W_16BIT_OFFSET:
			bufferPos = StandardProjectCopyBG_16( bufferPos, cx, cy, sx, sy );
			break;
		case STANDARD_PROJECT_DO_W + W_16BIT_OFFSET:
			bufferPos = StandardProjectCopyW_16( bufferPos, cx, cy, sx, sy, zFactor );
			break;
		case PROJECT_2D + W_16BIT_OFFSET:
			bufferPos = Project2DCopy(  bufferPos, cx, cy, sx, sy );
			break;

			NODEFAULT;
		}
		return bufferPos;
	}
	
	_R3DVERTEX3* AlredyProjectedCopy( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy ) const 
	{
		SVertex* curVert = pVertexList;
		for (int i=vertexcount;i>0;i--)
		{
			memcpy( bufferPos++, curVert, sizeof( R3DVERTEX2 ) );
			curVert=curVert->pNext;
		}
		return bufferPos;
	}

	_R3DVERTEX3* SphereProjectCopyBG( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy ) const 
	{
		SVertex* curVert = pVertexList;
		for (int i=vertexcount;i>0;i--)
		{
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			BACK_Z;
			bufferPos->rhw=			rhw;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
			bufferPos++;			
			curVert=curVert->pNext;
		}
		return bufferPos;
	}

	_R3DVERTEX3* SphereProjectCopyW( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
		SVertex* curVert = pVertexList;
		for (int i=vertexcount;i>0;i--)
		{
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			curVert->z*zFactor;
			bufferPos->rhw=			rhw;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
			bufferPos++;			
			curVert=curVert->pNext;
		}
		return bufferPos;
	}


	_R3DVERTEX3* SphereProjectCopy( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
		SVertex* curVert = pVertexList;
		for (int i=vertexcount;i>0;i--)
		{
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			(curVert->z*rhw)+zFactor;
			bufferPos->rhw=			rhw;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
			bufferPos++;			
			curVert=curVert->pNext;
		}
		return bufferPos;
	}

	_R3DVERTEX3* StandardProjectCopy( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const
	{
		SVertex* curVert = pVertexList;
		for (int i=vertexcount;i>0;i--)
		{
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			(curVert->z*rhw)+zFactor;
			bufferPos->rhw=			rhw;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) );
			bufferPos++;
			curVert=curVert->pNext;
		}
		return bufferPos;
	}

	_R3DVERTEX3* StandardProjectCopyW( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
		SVertex* curVert = pVertexList;
		for (int i=vertexcount;i>0;i--)
		{
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			curVert->z*zFactor;
			bufferPos->rhw=			rhw;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
			bufferPos++;			
			curVert=curVert->pNext;
		}
		return bufferPos;
	}

	_R3DVERTEX3* StandardProjectCopyBG( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy ) const 
	{
		SVertex* curVert = pVertexList;
		for (int i=vertexcount;i>0;i--)
		{
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			BACK_Z;
			bufferPos->rhw=			rhw;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
			bufferPos++;			
			curVert=curVert->pNext;
		}
		return bufferPos;
	}

	_R3DVERTEX3* Project2DCopy( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy ) const 
	{
		SVertex* curVert = pVertexList;
		for (int i=vertexcount;i>0;i--)
		{
			bufferPos->x=			curVert->x*sx+cx;
			bufferPos->y=			curVert->y*sy+cy;
			bufferPos->z=			zDepth2d;
			bufferPos->rhw=			1.0f-zDepth2d;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
			bufferPos++;			
			curVert=curVert->pNext;
		}
		return bufferPos;
	}

	_R3DVERTEX3* SphereProjectCopyW_16( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
		SVertex* curVert = pVertexList;
		for (int i=vertexcount;i>0;i--)
		{
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			curVert->z*zFactor;
			bufferPos->rhw=			rhw*W_SCALE;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
			bufferPos++;			
			curVert=curVert->pNext;
		}
		return bufferPos;
	}

	_R3DVERTEX3* SphereProjectCopy_16( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
		SVertex* curVert = pVertexList;
		for (int i=vertexcount;i>0;i--)
		{
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			(curVert->z*rhw)+zFactor;
			bufferPos->rhw=			rhw*W_SCALE;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
			bufferPos++;			
			curVert=curVert->pNext;
		}
		return bufferPos;
	}

	_R3DVERTEX3* SphereProjectCopyBG_16( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy ) const 
	{
		SVertex* curVert = pVertexList;
		for (int i=vertexcount;i>0;i--)
		{
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			BACK_Z;
			bufferPos->rhw=			rhw*W_SCALE;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
			bufferPos++;			
			curVert=curVert->pNext;
		}
		return bufferPos;
	}

	_R3DVERTEX3* StandardProjectCopy_16( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
		SVertex* curVert = pVertexList;
		for (int i=vertexcount;i>0;i--)
		{
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			(curVert->z*rhw)+zFactor;
			bufferPos->rhw=			rhw*W_SCALE;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
			bufferPos++;			
			curVert=curVert->pNext;
		}
		return bufferPos;
	}

	_R3DVERTEX3* StandardProjectCopyW_16( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
		SVertex* curVert = pVertexList;
		for (int i=vertexcount;i>0;i--)
		{
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			curVert->z*zFactor;
			bufferPos->rhw=			rhw*W_SCALE;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
			bufferPos++;			
			curVert=curVert->pNext;
		}
		return bufferPos;
	}

	_R3DVERTEX3* StandardProjectCopyBG_16( _R3DVERTEX3* bufferPos, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy ) const 
	{
		SVertex* curVert = pVertexList;
		for (int i=vertexcount;i>0;i--)
		{
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			BACK_Z;
			bufferPos->rhw=			rhw*W_SCALE;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
			bufferPos++;			
			curVert=curVert->pNext;
		}
		return bufferPos;
	}

#ifndef _NO_VERTEX_SHARING_HDR
	_R3DVERTEX3* CopyToIndexdedVB( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const UWord bufferPass, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy ) const 
	{
#define DO_INDEXED_COPY( arg )											\
{																		\
	SVertex* curVert = pVertexList;										\
	for (int i=vertexcount;i>0;i--)										\
	{																	\
		{ arg }															\
		*curPrimIndex++=												\
WORD( bufferPos-bufferStart );			\
									\
		bufferPos++;													\
		curVert=curVert->pNext;											\
	}																	\
	return bufferPos;													\
}

#define DO_INDEXED_COPY_SHARING( arg )									\
{																		\
	SVertex* curVert = pVertexList;										\
	for (int i=vertexcount;i>0;i--)										\
	{																	\
		if ( curVert->identical == NULL ||								\
			 curVert->identical->uploadPass != bufferPass )				\
		{ 									\
			{ arg }														\
			curVert->uploadPass = bufferPass;							\
			*curPrimIndex++=											\
				curVert->vertIndex =									\
					WORD( bufferPos-bufferStart );						\
			bufferPos++;												\
		} else															\
		{ 					\
			*curPrimIndex++=											\
				curVert->vertIndex=										\
					curVert->identical->vertIndex;						\
			curVert->uploadPass = bufferPass;							\
		}																\
		curVert=curVert->pNext;											\
	}																	\
	return bufferPos;													\
}

		switch ( projectType )
		{
		case PRE_PROJECTED:
			bufferPos = AlredyProjectedCopyI( bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy );
			break;
		case SPHERE_PROJECT:
			bufferPos = SphereProjectCopyI( bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy, 0.0 );
			break;
		case SPHERE_PROJECT_1:
			bufferPos = SphereProjectCopyI( bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy, zFiddle );
			break;
		case SPHERE_PROJECT_2:
			bufferPos = SphereProjectCopyI( bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy, (zFiddle*2.0f) );
			break;
		case SPHERE_PROJECT_BG:
			bufferPos = SphereProjectCopyBGI( bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy );
			break;
		case SPHERE_PROJECT_DO_W:
			bufferPos = SphereProjectCopyWI( bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy, zFactor );
			break;
		case STANDARD_PROJECT:
			bufferPos = StandardProjectCopyI( bufferPos, curPrimIndex, bufferStart, bufferPass, cx, cy, sx, sy, 0.0 );
			break;
		case STANDARD_PROJECT_1:
			bufferPos = StandardProjectCopyI( bufferPos, curPrimIndex, bufferStart, bufferPass, cx, cy, sx, sy, zFiddle );
			break;
		case STANDARD_PROJECT_2:
			bufferPos = StandardProjectCopyI( bufferPos, curPrimIndex, bufferStart, bufferPass, cx, cy, sx, sy, (zFiddle*2.0f) );
			break;
		case STANDARD_PROJECT_BG:
			bufferPos = StandardProjectCopyBGI( bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy );
			break;
		case STANDARD_PROJECT_DO_W:
			bufferPos = StandardProjectCopyWI( bufferPos, curPrimIndex, bufferStart, bufferPass, cx, cy, sx, sy, zFactor );
			break;
		case PROJECT_2D:
			bufferPos = Project2DCopyI(  bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy );
			break;
		case PRE_PROJECTED + W_16BIT_OFFSET:
			bufferPos = AlredyProjectedCopyI( bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy );
			break;
		case SPHERE_PROJECT + W_16BIT_OFFSET:
			bufferPos = SphereProjectCopy_16I( bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy, 0.0 );
			break;
		case SPHERE_PROJECT_1 + W_16BIT_OFFSET:
			bufferPos = SphereProjectCopyI ( bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy, zFiddle );
			break;
		case SPHERE_PROJECT_2 + W_16BIT_OFFSET:
			bufferPos = SphereProjectCopyI ( bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy, (zFiddle*2.0f) );
			break;
		case SPHERE_PROJECT_BG + W_16BIT_OFFSET:
			bufferPos = SphereProjectCopyBGI ( bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy );
			break;
		case SPHERE_PROJECT_DO_W + W_16BIT_OFFSET:
			bufferPos = SphereProjectCopyW_16I( bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy, zFactor );
			break;
		case STANDARD_PROJECT + W_16BIT_OFFSET:
			bufferPos = StandardProjectCopy_16I( bufferPos, curPrimIndex, bufferStart, bufferPass, cx, cy, sx, sy, 0.0 );
			break;
		case STANDARD_PROJECT_1 + W_16BIT_OFFSET:
			bufferPos = StandardProjectCopy_16I( bufferPos, curPrimIndex, bufferStart, bufferPass, cx, cy, sx, sy, zFiddle );
			break;
		case STANDARD_PROJECT_2 + W_16BIT_OFFSET:
			bufferPos = StandardProjectCopy_16I( bufferPos, curPrimIndex, bufferStart, bufferPass, cx, cy, sx, sy, (zFiddle*2.0f) );
			break;
		case STANDARD_PROJECT_BG+ W_16BIT_OFFSET:
			bufferPos = StandardProjectCopyBG_16I( bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy );
			break;
		case STANDARD_PROJECT_DO_W + W_16BIT_OFFSET:
			bufferPos = StandardProjectCopyW_16I( bufferPos, curPrimIndex, bufferStart, bufferPass, cx, cy, sx, sy, zFactor );
			break;
		case PROJECT_2D + W_16BIT_OFFSET:
			bufferPos = Project2DCopyI(  bufferPos, curPrimIndex, bufferStart, cx, cy, sx, sy );
			break;

			NODEFAULT;
		}
		return bufferPos;
	}
	
	_R3DVERTEX3* AlredyProjectedCopyI( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy ) const 
	{
		DO_INDEXED_COPY(
			memcpy( bufferPos, curVert, sizeof( R3DVERTEX2 ) );
		)
	}

	_R3DVERTEX3* SphereProjectCopyBGI( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy ) const 
	{
		DO_INDEXED_COPY(
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			BACK_Z;
			bufferPos->rhw=			rhw;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
		)
	}

	_R3DVERTEX3* SphereProjectCopyWI( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
		DO_INDEXED_COPY(
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			curVert->z*zFactor;
			bufferPos->rhw=			rhw;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
		)
	}


	_R3DVERTEX3* SphereProjectCopyI( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
		DO_INDEXED_COPY(
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			(curVert->z*rhw)+zFactor;
			bufferPos->rhw=			rhw;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
		)
	}

	_R3DVERTEX3* StandardProjectCopyI( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const UWord bufferPass, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
 		DO_INDEXED_COPY_SHARING(
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			(curVert->z*rhw)+zFactor;
			bufferPos->rhw=			rhw;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) );
 		)
	}

	_R3DVERTEX3* StandardProjectCopyWI( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const UWord bufferPass, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
		DO_INDEXED_COPY_SHARING (
				D3DVALUE rhw = 1.f/curVert->hw;
				bufferPos->x=			curVert->x*rhw*sx+cx;
				bufferPos->y=			curVert->y*rhw*sy+cy;
				bufferPos->z=			curVert->z*zFactor;
				bufferPos->rhw=			rhw;
				memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) );
		)
	}

	_R3DVERTEX3* StandardProjectCopyBGI( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy ) const 
	{
		DO_INDEXED_COPY(
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			BACK_Z;
			bufferPos->rhw=			rhw;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
		)
	}

	_R3DVERTEX3* Project2DCopyI( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy ) const 
	{
		DO_INDEXED_COPY(
			bufferPos->x=			curVert->x*sx+cx;
			bufferPos->y=			curVert->y*sy+cy;
			bufferPos->z=			zDepth2d;
			bufferPos->rhw=			1.0f-zDepth2d;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
		)
	}

	_R3DVERTEX3* SphereProjectCopyW_16I( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
		DO_INDEXED_COPY(
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			curVert->z*zFactor;
			bufferPos->rhw=			rhw*W_SCALE;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
		)
	}

	_R3DVERTEX3* SphereProjectCopy_16I( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
		DO_INDEXED_COPY(
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			(curVert->z*rhw)+zFactor;
			bufferPos->rhw=			rhw*W_SCALE;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
		)
	}

	_R3DVERTEX3* SphereProjectCopyBG_16I( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy ) const 
	{
		DO_INDEXED_COPY(
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			BACK_Z;
			bufferPos->rhw=			rhw*W_SCALE;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
		)
	}

	_R3DVERTEX3* StandardProjectCopy_16I( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const UWord bufferPass, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
		DO_INDEXED_COPY_SHARING(
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			(curVert->z*rhw)+zFactor;
			bufferPos->rhw=			rhw*W_SCALE;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
		)
	}

	_R3DVERTEX3* StandardProjectCopyW_16I( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const UWord bufferPass, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy, const D3DVALUE zFactor  ) const 
	{
		DO_INDEXED_COPY_SHARING(
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			curVert->z*zFactor;
			bufferPos->rhw=			rhw*W_SCALE;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
		)
	}

	_R3DVERTEX3* StandardProjectCopyBG_16I( _R3DVERTEX3* bufferPos, WORD* &curPrimIndex, const _R3DVERTEX3* bufferStart, const D3DVALUE cx, const D3DVALUE cy, const D3DVALUE sx, const D3DVALUE sy ) const 
	{
		DO_INDEXED_COPY(
			D3DVALUE rhw = 1.f/curVert->hw;
			bufferPos->x=			curVert->x*rhw*sx+cx;
			bufferPos->y=			curVert->y*rhw*sy+cy;
			bufferPos->z=			BACK_Z;
			bufferPos->rhw=			rhw*W_SCALE;
			memcpy( &bufferPos->color, &curVert->color, (2+(2*2))*sizeof( D3DVALUE ) ); 
		)
	}
#endif
};

typedef struct SLine
{
	struct SLine *pNext;
	SVertex		vertices[2];
	Material	material;
}
SLine;

typedef struct SPoint
{
	struct SPoint *pNext;
	SVertex		vertex;
}
SPoint;

#endif
