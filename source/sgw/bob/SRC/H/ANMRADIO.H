#ifndef	ANMRADIO_Included
#define	ANMRADIO_Included

#define	DEFAULT_ANMRADIO 0



enum	VoxRandoms {
	VOX_RAND_1IN2 = 32768,
	VOX_RAND_1IN4 = 16384,
	VOX_RAND_1IN8 = 8192,
	VOX_RAND_1IN16 = 4096,
	VOX_RAND_1IN24 = 3072,
	VOX_RAND_1IN32 = 2048,
	VOX_RAND_1IN64 = 1024,
	VOX_RAND = VOX_RAND_1IN16
};

enum	RadioDamage {
	RADIO_NULL = 0,
	RADIO_GENERAL_LV1,
	RADIO_GENERAL_LV2,
	RADIO_ENGINEDAMAGE_LV1,
	RADIO_BLACKSMOKE,
	RADIO_FUELLEAK,
	RADIO_GLYCOL,
	RADIO_BADNEWS
};

struct	HitEffectRecord;

class	DamageChat
{
	AirStrucPtr	acHit;
	AirStrucPtr	acHitter;
	AirStrucPtr	buddy;
	AirStrucPtr	leader;
	Bool		acHitIsFriend;
	bool		acHitAlive;


public:

	void	ExecuteRadio(ItemPtr,ItemPtr,HitEffectRecord&);

	DamageChat();

	void	PlayerSideBlewUp(AirStrucPtr);
	void	OtherSideBlewUp(AirStrucPtr,AirStrucPtr,bool);
	void	PlayerSidePiledIn(AirStrucPtr);
	void	SayWeapon(SLong);



private:

	void	PlayerSideDamageLevel1();
	void	PlayerSideDamageLevel2();
	void	OtherSideDamageLevel1();
	void	OtherSideDamageLevel2();
	void	FuelLeak();
	void	LeaderLeaking();
	void	FollowerLeaking();
	void	FuelLeakMsg(AirStrucPtr);

	void	BlackSmoke();
	void	SmokingBadly(AirStrucPtr);
	void	BlackSmokeMsg(AirStrucPtr);

	void	EjectMsg(AirStrucPtr);

	void	PlayerSideKilled();
	void	OtherSideKilled();

	void	AlertGoHome(AirStrucPtr);

	void	EngineDamage();
	void	EngineDamageGlycol();

};

extern	DamageChat	_DamageChat;

#endif
