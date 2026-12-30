#ifndef	ANIMMOVE_Included
#define	ANIMMOVE_Included

#define	DEFAULT_ANIMMOVE 0


enum	AnimMoves {
	BLOKE_NULL = -1,
	BLOKE_STAND = 0,
	BLOKE_WALK,
	BLOKE_RUN,
	BLOKE_DIVE,
	BLOKE_PULLCHUTE,
	BLOKE_GOODCHUTE,
	BLOKE_WAAAH,
	BLOKE_LANDGOOD,
	BLOKE_LANDSPLAT,
	BLOKE_DIVEFORCOVER,
	BLOKE_BORED1,
	BLOKE_BORED2,
	BLOKE_BORED3,
	BLOKE_BORED4,
	BLOKE_TALK1,
	BLOKE_TALK2,
	BLOKE_TALK3,
	BLOKE_TALK4,
	BLOKE_RUNCHICKEN,
	BLOKE_SHOT
};

enum	tAnimation {
	ANIMATION_STAND = 0,
	ANIMATION_BORED,
	ANIMATION_WALK,
	ANIMATION_RUN,
	ANIMATION_DIVE,
	ANIMATION_PULL_CHUTE,
	ANIMATION_GOOD_CHUTE,
	ANIMATION_AARGH,
	ANIMATION_LAND_GOOD,
	ANIMATION_LAND_SPLAT,
	ANIMATION_DIVE_FOR_COVER,
	ANIMATION_SHOT,
	ANIMATION_RUNCHICKEN,
	ANIMATION_TALK,
	ANIMATION_SHOTDEAD,

	ANIMATION_NULL,
	ANIMATION_LAST
} ;

enum	tClothing
{
	CLOTHING_RAFPILOT = 0,
	CLOTHING_LWPILOT,
	CLOTHING_GROUND,
	CLOTHING_WOMAN,
	CLOTHING_ENEMY,
	CLOTHING_FARMER,
	CLOTHING_CIVILIAN
} ;


#define	MAXANIMSCRIPT	16

class	ViewPoint;

struct	ANIMCONTROLSTRUC
{
	AnimMoves	from[MAXANIMSCRIPT];
	AnimMoves	mid[MAXANIMSCRIPT];
	AnimMoves	to[MAXANIMSCRIPT];
	UByte		acnt;

public:

	ANIMCONTROLSTRUC()	{acnt = 0;}
	~ANIMCONTROLSTRUC()	{acnt = 0;}

	void	SetAnim(AnimMoves pre, AnimMoves trans, AnimMoves post, SWord tokumtime=0) ;
	void	SetAnim(AnimMoves pre, AnimMoves post, SWord tokumtime=0) ;
	void	SetAnim(AnimMoves post, SWord tokumtime=0) ;

	AnimMoves	GetAnimMove(AnimMoves oldanim,AnimMoves&	trans)
	{
		int	i = 0;

 		while (i < acnt)
 		{
 			if ((from[i] == oldanim) || (from[i] == BLOKE_NULL))
 			{
 				trans = mid[i];
 				return(to[i]);
 			}
 			i++;
 		}
		trans = BLOKE_NULL;
		return(BLOKE_STAND);
	}

	AnimMoves	GetAnimMove();
};

class	AnimControl
{
	ANIMCONTROLSTRUC	animlist[ANIMATION_LAST];
	ViewPoint*			View_Point;
	
public:

	AnimControl();
	~AnimControl();

	ANIMCONTROLSTRUC*	GetAnimControl(tAnimation animtype) ;
	AnimMoves			GetAnimMove(tAnimation,AnimMoves,AnimMoves&);
	void				SetViewPoint(ViewPoint*);
	bool				SetPlayerAnim(ItemPtr, UWord);
	bool				Finished(ItemPtr,const tAnimation&);
	bool				NeverStarted(ItemPtr, const tAnimation&);



	
};

extern class AnimControl Anim_Control;

#endif
