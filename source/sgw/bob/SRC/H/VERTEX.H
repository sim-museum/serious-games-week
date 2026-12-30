#ifndef	VERTEX_Included
#define	VERTEX_Included

#define	DEFAULT_VERTEX 0

struct	vertex
{
	struct colour
	{
		UByte r,g,b,a;
	};
	IFShare	bx,by,bz;
	IFShare	sx,sy;
	IFShare	ix,iy;
	SLong	intensity;
	IFShare	bigsx;
	UWord	clipFlags;
	union
	{
		SLong	specular;
		colour col;
	};
	UByte	mist;
	UByte	snow;
};

#endif
