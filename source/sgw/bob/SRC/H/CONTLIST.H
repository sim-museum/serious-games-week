#ifndef	CONTLIST_Included
#define	CONTLIST_Included

#define	DEFAULT_CONTLIST 0

struct	ContourList
{
	ContourList()	{allocatednext=allocatedlist;allocatedlist=this;}
static
	void	FreeList();
	SWord	velx,velz;
	SLong	tilex,tilez;		
	int		currind;		
	SByte	vely[64];
							
	SLong	GetVVel(FormationItemPtr	it);
	void	MakeNewTable(FormationItemPtr	it);
static	
	ContourList*	allocatedlist;
	ContourList*	allocatednext;

};





#endif
