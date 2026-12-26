#ifndef	GROUPITT_Included
#define	GROUPITT_Included

#define	DEFAULT_GROUPITT 0

struct	_dogroup;
typedef	struct	_dogroup
DOGROUP,
*DOGROUP_PTR;


class	DeadStream;
#ifndef __clang__
class	DeadStream::DeadBlockItterator;
#endif
struct ITEM_STATUS;
struct GroupItterator
{
	CON	GroupItterator(ShapeNum	s)
	{	group=shape=s;deadstream=NULL;

		InitGroupFields();
	}
	CON	GroupItterator(ShapeNum	s,animptr& anim)
	{	group=shape=s;animdata=anim;deadstream=NULL;

		InitGroupFields();
	}
	CON	GroupItterator(ShapeNum	s,DeadStream::DeadBlockItterator* d)
	{	
		group=shape=s;
		if (d)
		{
			deadstream=DeadIttCopy(d);
			deadittfirstbyteptr=&deadittfirstbyte;
			NextDeadIttElt(deadstream,deadittfirstbyte,deadittpostlaunchercount,deadittpostlauncherdata);
		}
		else
			deadstream=d;

		InitGroupFields();
	}

	DES ~GroupItterator()
	{	DeadIttDelete(deadstream);}

	ShapeNum	group,
				shape;
	int			status;
	int			percentdamage;
	Coords3D	delta;
	bool		hitlimit;

	bool	operator++(int)
	{
		bool rv;
		if (noelements<=1)
		{
			rv=false;
			hitlimit=true;
		}
		else
		{
			rv=NextElement();
			if (rv && deadstream)
				NextDeadIttElt(deadstream,deadittfirstbyte,deadittpostlaunchercount,deadittpostlauncherdata);
		}
		return(rv);
	}				
	operator bool()	{return (!hitlimit);}

	int			NumElts();
	int			MaxDamagePoints();
	void		MaxKillTime(ITEM_STATUS&);
	int			EltAnimDataSize();
	int			EltLauncherDataSize(animptr&);
	int			PostLauncherDataSize();
	UByte&		AnimDataByte();
	MinAnimData&	AnimDataMAD();
	char*		PostLauncherDataLoc();
	void		ResetLaunchers();
	int			DamageWeight();
	bool		IsStoresToken();
	DOGROUP_PTR	GetGroupElt()	{return (DOGROUP_PTR)grpindexer;}
private:					
static 	DeadStream::DeadBlockItterator*	DeadIttCopy(DeadStream::DeadBlockItterator*);
static 	void	DeadIttDelete(DeadStream::DeadBlockItterator*);
static 	void	NextDeadIttElt(DeadStream::DeadBlockItterator*,UByte&di1b,int&diplc,char*&dipld);

	UByte		deadittfirstbyte;
	UByte*		deadittfirstbyteptr;

	int			deadittpostlaunchercount;
	char*		deadittpostlauncherdata;

	void		InitGroupFields();
	bool		NextElement();

	ULong		totalpoints;
	int			noelements;
	animptr		baseanimdata;
	animptr		animdata;
	char*		grpindexer;
	char*		basegrpindexer;
	DeadStream::DeadBlockItterator* deadstream;
public:
	animptr		GetAnimData()	{return(animdata);}
};


struct DamageDef
{
	UniqueID	memberid;
	UniqueID	loadedid;
	ITEM_STATUS	status;
	ITEM_STATUS	worstdamage;
	ShapeNum	shape;
	MinAnimData	firstanimbyte;
	int			animbytesskip,animbyteslen;
	char*		remaininganimbytes;
};

#endif

