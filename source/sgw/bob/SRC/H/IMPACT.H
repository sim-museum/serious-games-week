#ifndef	IMPACT_Included
#define	IMPACT_Included

#define	DEFAULT_IMPACT 0

class	Impact
{
private:

	bool	CheapCol(ItemPtr, ItemPtr);


public:

	SLong 	GetDamageLoc(ShapeNum, animptr&);
	void	CollideAircraft(AirStrucPtr, AirStrucPtr);
	void	HitGroupElement(ItemPtr,ItemPtr,SLong index=-1, SLong amount=8, SLong damagetype=0);
	bool	HitGroup(ItemPtr,ItemPtr,SLong amount=24, SLong damagetype=0);
	void	HitAircraft(ItemPtr,ItemPtr, SLong amount=8, SLong damagetype=0);
	void	TestForBalloon(ItemPtr);



};

extern	Impact	Fake_Damage;



#endif
