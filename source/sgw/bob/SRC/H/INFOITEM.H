#ifndef	INFOITEM_INCLUDED
#define	INFOITEM_INCLUDED
struct	info_event;
typedef	info_event* info_event_ptr;

struct	info_event_suicide_ptr
{
	info_event_ptr p;
	info_event_suicide_ptr()
	{	p=NULL;
	}
	info_event_suicide_ptr(info_event_ptr q)	{p=q;}
	DES	~info_event_suicide_ptr();
	info_event* operator= (info_event_ptr q)				{return p=q;}
	operator info_event_ptr& ()					{return p;}
	info_event_ptr* operator & ()				{return &p;}
	info_event_ptr operator ->()				{return p;}
	Bool	operator== (int i)				{if (p)	return FALSE;else return TRUE; }
	Bool	operator!= (int i)				{if (p)	return TRUE;else return FALSE; }
};

struct	info_event
#ifdef	BFNUMBER_Included
{
	SWord	FrFighterSq,FrBomberSq,EnFighterSq,EnBomberSq;
	SWord	used_redac,used_blueac;
	SWord	used_redmob,used_bluemob;
	SWord	used_statics,used_waypoints;
	
	int	usedsetvals,allsetvals;
	info_event()	{	usedsetvals=allsetvals=0;
						used_redac=used_blueac=
							used_redmob=used_bluemob=
								used_statics=used_waypoints=0;
						FrFighterSq=FrBomberSq=EnFighterSq=EnBomberSq=0;
					}
	~info_event()	{usedsetvals=allsetvals=0;}
	EventVar	setvals[MAXEVENTS];
	EventVal	starth;
	EventVal	startm;
	EventVal	starts;
	EventVal	winh;
	EventVal	winm;
	EventVal	wins;
	EventVal	bfields;

	info_event_suicide_ptr next;


				
}
#endif
;

#ifdef	BFNUMBER_Included
inline DES	info_event_suicide_ptr::~info_event_suicide_ptr()
{
	delete p;
}
#endif
structptr(info_base);
structptr(info_itemS);
structptr(info_waypoint);
structptr(info_grndgrp);
structptr(info_airgrp);
struct	EventVal;

#ifdef	BFNUMBER_Included
struct	info_base
					:hdgitem
{

	UWord	 	bfieldindex;
EventVal	uid,
			position;
protected:
	info_base()	{SGT=UID_Null;(int&)Next=-1;bfieldindex=1023;}
public:
	enum	VisibilityConditionSlot {VCS_BEFORE=0,VCS_AFTER,VCS_ICON,VCS_TABLESIZE};
	enum	VisibilityCondition {	VC_KNOWN=2,VC_DRAWN=4,VC_DRAWNLAST=1,
				VC_ALL=7,
				VC_REFRESHMASK=7,VC_DRAWMASK=6,	VC_NODRAW=2,
				VCW_HILIGHT=8
			};

};
					
struct	info_itemS
					:info_base
{
	info_event_suicide_ptr events;
EventVal	band,
			shape,
			attitude;
		info_itemS()	{Status.size=ITEMSIZE;}
	~info_itemS()
	{}
#ifndef __BCPLUSPLUS__
	VisibilityCondition	GetVC()
	{	return VisibilityCondition(Status.overview_BlueLaunch.value&VC_ALL);}
	VisibilityCondition	SetVC(VisibilityCondition newvc)
	{	VisibilityCondition rv=VisibilityCondition(Status.overview_BlueLaunch.value&VC_ALL);
		Status.overview_BlueLaunch.value=(Status.overview_BlueLaunch.value&~VC_ALL)+newvc;
		return rv;
	}
	VisibilityCondition	ClearDraw()
	{
		Status.overview_BlueLaunch.value&=~VC_DRAWN;
		return GetVC();
	}
	VisibilityCondition	SetDraw()
	{
		Status.overview_BlueLaunch.value|=VC_DRAWN;
		return GetVC();
	}
	VisibilityCondition	SetKnown()
	{
		Status.overview_BlueLaunch.value|=VC_KNOWN;
		return GetVC();
	}
	VisibilityCondition	ClearDrawLast()
	{
		Status.overview_BlueLaunch.value&=~VC_DRAWNLAST;
		return GetVC();
	}
	VisibilityCondition	SetDrawLast()
	{
		Status.overview_BlueLaunch.value|=VC_DRAWNLAST;
		return GetVC();
	}
	VisibilityCondition	UpdateDrawLast()
	{
		VisibilityCondition currcond=GetVC();
		if (currcond&VC_DRAWN)
			SetDrawLast();
		else
			ClearDrawLast();
		return GetVC();
	}
#endif
};
#ifndef __BCPLUSPLUS__
enum	SavedGlobrefs : int;
#endif
struct	info_waypoint
					:info_base
{
	info_event_suicide_ptr events;
UniqueID	prevwp;
UniqueID	nextwp;
UniqueID	owner;
EventVal	useexistingWP;
EventVal
			etah,
			etam,
			etas,
			vel,
			target,
			wpact,
			applygroup,
			applyflight,
			applyelt,
			applywave,
			range;
Bool		rangeispercent;
#ifndef __BCPLUSPLUS__
	UniqueID	NextWP(int squadindex,int targetnum=0x80000000);
#endif
	info_waypoint()
	{	rangeispercent=FALSE;
		prevwp=nextwp=UID_Null;
		Status.size=WAYPOINTSIZE;
		vc[0]=vc[1]=vc[2]=0;
	}
	~info_waypoint()
	{
	}
	char	vc[VCS_TABLESIZE];
#ifndef __BCPLUSPLUS__
	VisibilityCondition	GetVC(VisibilityConditionSlot s)
	{	return VisibilityCondition(vc[s]);}
	VisibilityCondition	SetVC(VisibilityConditionSlot s,VisibilityCondition newvc)
	{	VisibilityCondition rv=VisibilityCondition(vc[s]);
		vc[s]=newvc;
		return rv;
	}
	VisibilityCondition	SetKnown(VisibilityConditionSlot s)
	{
		vc[s]|=VC_KNOWN;
		vc[VCS_ICON]|=VC_KNOWN;
		return GetVC(s);
	}
	VisibilityCondition	SetDraw(VisibilityConditionSlot s)
	{
		vc[s]|=VC_DRAWN;
		vc[VCS_ICON]|=VC_DRAWN;
		return GetVC(s);
	}
	VisibilityCondition	ClearDraw(VisibilityConditionSlot s)
	{
		vc[s]&=~(VC_DRAWN+VCW_HILIGHT);
		return GetVC(s);
	}
	VisibilityCondition	SetHilight(VisibilityConditionSlot s)
	{
		vc[s]|=VC_DRAWN+VCW_HILIGHT;
		vc[VCS_ICON]|=VC_DRAWN+VCW_HILIGHT;
		return GetVC(s);
	}
	VisibilityCondition	ClearHilight(VisibilityConditionSlot s)
	{
		vc[s]&=~VCW_HILIGHT;
		return GetVC(s);
	}
	VisibilityCondition	UpdateDrawLast(VisibilityConditionSlot s)
	{
		VisibilityCondition currcond=GetVC(s);
		if (currcond&VC_DRAWN)
			SetDrawLast(s);
		else
			ClearDrawLast(s);
		return GetVC(s);
	}
	VisibilityCondition	ClearDrawLast(VisibilityConditionSlot s)
	{
		vc[s]&=~VC_DRAWNLAST;
		return GetVC(s);
	}
	VisibilityCondition	SetDrawLast(VisibilityConditionSlot s)
	{
		vc[s]|=VC_DRAWNLAST;
		return GetVC(s);
	}
#endif
};

struct	TargetConvoy;
struct	info_grndgrp
					:info_itemS
{
UniqueID	wpref;
EventVal	inform,
			form,
			nat,
			type,
			vel,
			damage,
			movecode,
			leader;
		info_grndgrp()	{Status.size=MOBILESIZE;wpref=UID_NULL;}
		~info_grndgrp()	{}
		void	AutoFollowWP(TargetConvoy* c);
		int		CruiseToWp(int seconds,bool isescortfighter,bool ignorewaypointrange=false);
		bool	GetCruiseToWp(int seconds,bool escortfighter,bool ignorerange,
					int& travel,info_waypoint* &wp,	WaypointOffsetSub& wos	);
		static void MoveConvoySAGs();
		int	GetCruiseAt(Coords3D& pos,ANGLES& pitchintercept=*(ANGLES*)NULL);
		int	GetMinVel(int* getmaxaswell=NULL);
		int	GetMinCruiseVel(int cruisevelin,int* getmaxaswell=NULL);

};
struct	Profile;
#ifndef	__BCPLUSPLUS__
enum	IconsUI : unsigned int;
#endif
struct	info_airgrp
					:info_grndgrp
{
Profile*	package;
EventVal
			inwing,
			duty,
			skill,
			morale,
			character,
			bombs,
			target,
			attacker,
			follower,
			homebase,
			squadname,
			attmethod,
			pattern,
			radiosilence,
			wpnum,
			applywave,
			paintrules[5];
int			usedpaintrules;

#ifndef	__BCPLUSPLUS__
	Coords3D	knownposition;
	ANGLES		knownhdg;
	int			knowntime;
	int			lasttime;
	IconsUI		knownicon;
#endif
		info_airgrp()	{Status.size=AIRSTRUCSIZE;package=NULL;usedpaintrules=0;
#ifndef	__BCPLUSPLUS__
						 knownicon=IconsUI(0);
#endif
		}
	~info_airgrp()		{}
}
#endif
;
#endif
