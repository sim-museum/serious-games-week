#ifndef	LNCHRDAT_Included
#define	LNCHRDAT_Included

#define	DEFAULT_LNCHRDAT 0

struct	LaunchInfo
{
	LnchrType	lnchrtype;
	ULong		muzlvel;
	UByte		firingdelay;
	UByte		burstcount;
	ShapeNum	theShape;
};

static LaunchInfo	launcherdata[] =
{
	{LT_BULLET_RAF, 7470000,  8, 8, BULLET},
	{LT_BULLET_LUF, 8110000,  8, 8, BULLET},
	{LT_BULLET_REAR,8110000,  4, 8, BULLET},
	{LT_CANNON,     5490000,  8, 4, CANNON},
	{LT_BOMB,0,50,0,BOMB},
	{LT_BOMB500,0,50,0,BOMB},
	{LT_BOMBPAIR500,0,50,0,BOMB2},
	{LT_BOMB1000,0,50,0,BM1000},
	{LT_CONTACT,0,0,0}
};

#endif
