#ifndef	COLLIDED_Included
#define	COLLIDED_Included

#define	DEFAULT_COLLIDED 0

#include	"DOSDEFS.H"
#include	"WORLDINC.H"
#include	"MYVECTOR.H"
#include	"WORLD.H"
#include	"VIEWSEL.H"
#include	"MYERROR.H"
#include	"MYTIME.H"


class	Collide
{
	typedef	Bool (Collide::*CollRtnPtr) (	MovingItemPtr,
											itemptr,
											vector&
											);
	typedef	Bool (CollRtn)  	(	MovingItemPtr,
											itemptr,
											vector&
											);
	WorldStuff*	worldptr;

	CollRtnPtr	collrtnptr;

	SLong		srcrange;

	vector		sDIR,sPOS;

	vector		VT;

	ULong		currgrp;

	public:

		enum	Pos {NOTTOUCHED=0,
					LANDED_OK,
					WHEEL_AND_WING_TOUCH,
					LANDED_BELLY,
					PROP_TOUCH,
					NOSE_TOUCH,
					LEFT_WING_TOUCH,
					RIGHT_WING_TOUCH,
					TAIL_TOUCH
					};
				

		void	SetWorld	(WorldStuff* );

		SLong	GroundAltitude(COORDS3D&,UByte* pAreaType=NULL,bool fReallyGetData=false);
		SLong	RoughGroundAltitude(SLong,SLong,SLong);
		SLong	AccurateGroundAltitude(COORDS3D&);

		Collide::Pos	HaveWeLanded(AirStruc* ,ANGLES& pitch, ANGLES& roll,Bool isCrashed=FALSE);
		void			StillLanded(AirStruc* ,ANGLES& pitch, ANGLES& roll);

		UByte	GroupsHit	(MovingItemPtr,
							 itemptr,
							 vector&
							 );
		
		Bool	CollisionTest  (MovingItemPtr,
								itemptr&,
								vector&,
								SByte&
								);

		Bool	TransCollTest  (MovingItemPtr,
								itemptr&,
								vector&,
								SByte&
								);

		Bool	MobileHitItem  (MovingItemPtr,
								itemptr,
								vector&
								);

		Bool	QuikMobileHitItem  (MovingItemPtr,
									itemptr,
									vector&
									);

		Bool	RayHitTriangle (	const vector&,
									const vector&,
									const vector&,
									const vector&,
									const vector&,
									vector&
								);

		Bool	RayHitParallelogram	(	const vector&,
										const vector&,
										const vector&,
										const vector&,
										const vector&,
										vector&
									);

		Bool	RayHitSphere(	const vector&,
								const vector&,
								const vector&,
								SLong
							);

		SLong 	LowestSafeAlt(	AirStrucPtr,ANGLES,ANGLES);
		void	FindShadAngles(AirStrucPtr,ANGLES&,ANGLES&,ANGLES&);

		Bool	tdalt;

	private:

		SLong	CalcRange(MovingItemPtr ,SWord);

		Bool	InRange(const vector&, const vector&, SLong );

		Bool 	TouchedGround(	AirStrucPtr,ANGLES,ANGLES,Collide::Pos&,SLong,Bool isCrashed=FALSE);
		void 	FindRelPitchAndRoll(AirStrucPtr ac,ANGLES&,ANGLES&,ANGLES&);



};

extern	Collide	_Collide;

#endif
