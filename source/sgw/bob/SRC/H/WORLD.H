#ifndef	WORLD_Included
#define	WORLD_Included

#include	"WORLDINC.H"
class ViewPoint;

enum	{
	WORLD_2_SECTOR_SHIFT=	20,
	SECTOR_NUMBER_MASK 	=	0x001F,
	REAL_SECTOR_MASK	=	0xFE000000,
	SECTOR_SIZE			=	0x00100000,
	REAL_SECTOR_STEP	=	0x01000000,
		};
enum	{
	SECTOR_WH			=	32,
	SECTOR_MAXNUM		=	(int)SECTOR_WH*(int)SECTOR_WH
		};
#define	DEFAULT_WORLD 0

struct	RouteHdr
{
	RouteHdr	*next;
	UniqueID	waypoint;
	int			numusers;
};

class	WorldStuff
		{
public:
enum	{PITEMTABLESIZE = (int)IllegalBAND+1};
static	ItemBasePtr		pItem[PITEMTABLESIZE],
						pMapItemHead;
		RouteHdr	*routelist;
		Coords3D 	sunpos;
		ANGLES	sunhdg,sunpitch,sunrot;
		ViewPoint* vp;

private:

		friend	void mobileitem::MoveList(MobileItemPtr,WorldStuff&);

		friend  void TransientItem::MoveTransList(TransientItemPtr,WorldStuff&);

		itemptr	sectorlist[SECTOR_MAXNUM];

		public:

ItemBasePtr		ConvertPtrUID(UniqueID tmpUID);

			WorldStuff(void );

			~WorldStuff();

			void WorldStuff::AddToWorld(itemptr );

			void WorldStuff::RemoveFromWorld(itemptr );
			void RemoveFromSector(itemptr,UWord	sector_number);

			void WorldStuff::getsectornos(itemptr, UWord &x, UWord &y);

			UWord WorldStuff::makeindex(UWord x, UWord y);

			itemptr WorldStuff::getfirstitem(UWord );
			
			UWord WorldStuff::GetSector(itemptr );

			void	ClearWorld();
			
			Bool	SameSector(itemptr,itemptr);

			void	SetLaunchers();

			Bool	SectorEmpty(COORDS3D&);

			void	MakeSunPos(ViewPoint*);

			void	SetViewpoint(ViewPoint*);

			bool	NextItem(SLong&,ItemPtr&);

		private:

		protected:

		};

struct	WorldSearch
{
	int			sectornum;
	ItemPtr	currelt;
	WorldStuff*	world;
	CON	WorldSearch(WorldStuff*	w)
		{world=w;sectornum=-1;currelt=NULL;}
	
	ItemPtr	Next()
		{
			if (currelt)
				currelt=currelt->Next;
			if (!currelt)
			{
				while (sectornum<(int)SECTOR_MAXNUM-1)
				{
					sectornum++;
					currelt=world->getfirstitem((UWord)sectornum);
					if (currelt)
						return(currelt);
				}
		 		
			}
			return(currelt);
		}
};
#endif
