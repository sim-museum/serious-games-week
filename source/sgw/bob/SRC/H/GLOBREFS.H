#ifdef	pass
#if	pass==1

#define	startstatic						\
enum	{	E_first_Static,

#define startglobal								\
enum	{	E_first_Global=(int)E_static_END,

#define	entry(name)	E_##name,

#define	endstatic						\
	E_static_END};

#define	endglobal						\
	E_global_END};						\
static	ULong	names[E_global_END]={0};

#endif

#if pass==2
#undef	startstatic
#undef	startglobal
#undef	endstatic
#undef	endglobal
#undef	entry

typedef	ULong& ULongRefBadTechniqueDoNotUse;
#define	startstatic						\
static	ULongRefBadTechniqueDoNotUse

#define startglobal								\
ULongRefBadTechniqueDoNotUse

#define	entry(name)	name=names[E_##name],

#define	endstatic						\
		LAST_STATIC=names[E_static_END];

#define	endglobal						\
		LAST_GLOBAL=names[E_global_END];

#endif

startstatic

entry(GR_Pack_BlankZero)
entry(GR_bluestrength)
entry(GR_bluefighters)
entry(GR_bluebombers)
entry(GR_redstrength)
entry(GR_redfighters)
entry(GR_redbombers)
entry(GR_greenstrength)
entry(GR_PlyrFormSize)
entry(GR_rndbluescouts)
entry(GR_PlyrWingSize)
entry(GR_EnemyWingSize00)
entry(GR_EnemyScoutType00)
entry(GR_EnemyChargeType00)
entry(GR_EnemyScoutType01)
entry(GR_EnemyChargeType01)
entry(GR_CampaignEnemyScoutType00)
entry(GR_CampaignEnemyChargeType00)
entry(GR_CampaignEnemyScoutType01)
entry(GR_CampaignEnemyChargeType01)
entry(GR_FriendlyChargeType00)
entry(GR_CampaignFriendlyScoutType00)
entry(GR_CampaignFriendlyChargeType00)
entry(GR_AngleStepSize)
entry(GR_HeightStepSize)
entry(GR_RangeStepSize)
entry(GR_EncounterSize)
entry(GR_ParentRand)
entry(GR_AngleSelect)
entry(GR_HeightSize)
entry(GR_RequiredNationality)
entry(GR_DesPitch)
entry(GR_DesHdg)
entry(GR_RandAngle)
entry(GR_PS_1)
entry(GR_PS_2)
entry(GR_PS_3)
entry(GR_PS_4)
entry(GR_PS_5)
entry(GR_PS_6)
entry(GR_PS_7)
entry(GR_PS_8)

entry(GR_FormType00)
entry(GR_FormType01)
entry(GR_FormType02)

entry(GR_EnemyScoutHomeBase)
entry(GR_EnemyChargeHomeBase)
entry(GR_FriendlyScoutHomeBase)
entry(GR_FriendlyChargeHomeBase)
entry(GR_FriendlyObjective)
entry(GR_EnemyObjective)
entry(GR_EnemyScoutMorale)
entry(GR_FriendlyScoutMorale)
entry(GR_EnemyScoutCharacter)
entry(GR_EnemyScoutTactician)
entry(GR_EnemyScoutMrAverage)
entry(GR_EnemyScoutCavalier)
entry(GR_FriendlyScoutCharacter)
entry(GR_FriendlyScoutTactician)
entry(GR_FriendlyScoutMrAverage)
entry(GR_FriendlyScoutCavalier)
entry(GR_FriendlyChargeCharacter)
entry(GR_FriendlyChargeMorale)
entry(GR_EnemyChargeCharacter)
entry(GR_EnemyChargeMorale)
entry(GR_FriendlyScoutSkillMin)
entry(GR_FriendlyChargeSkillMin)
entry(GR_EnemyScoutSkillMin)
entry(GR_EnemyChargeSkillMin)
entry(GR_FriendlyScoutSkillMax)
entry(GR_FriendlyChargeSkillMax)
entry(GR_EnemyScoutSkillMax)
entry(GR_EnemyChargeSkillMax)
entry(GR_ConvoyUid)
entry(GR_EnemyHomeBase)
entry(GR_FriendHomeBase)
entry(GR_WP3)
entry(GR_GunSite)
entry(GR_AAASite)
entry(GR_MainPosX)
entry(GR_MainPosY)
entry(GR_MainPosZ)
entry(GR_SubPosX)
entry(GR_SubPosY)
entry(GR_SubPosZ)
entry(GR_MainAction)
entry(GR_SubAction)

entry(GR_lastitem)
entry(GR_bfitem1)
entry(GR_bfitem2)
entry(GR_bfitem3)
entry(GR_bfitem4)
entry(GR_bfitem5)
entry(GR_bfitem6)
entry(GR_bfitem7)
entry(GR_ConvoyCount)
endstatic

startglobal

#else
#define	entry(name)	extern ULong& name;
#define	endglobal

extern	ULong GR_Pack_Target[];
extern	ULong GR_Scram_Alt[];
extern	ULong GR_Scram_AC[];
extern	ULong GR_Scram_Skill[];
extern	ULong GR_Scram_Squad[];
extern	ULong GR_Pack_Sq_Used[PT_GER_NONFLY+1];
extern	ULong GR_Pack_Targ[][2];
extern	ULong GR_Pack_Home[8];
extern	ULong GR_Pack_TakeTime[8][3];
#endif

entry(GR_Pack_Takeoff)
entry(GR_Pack_Regroup)
entry(GR_Pack_Dogleg)
entry(GR_WPP_TakeOff)
entry(GR_WPP_BombRendezvous)
entry(GR_WPP_EscRendezvous)
entry(GR_WPP_Dogleg)
entry(GR_WPP_IP)
entry(GR_WPP_EstPoint)
entry(GR_WPP_EscDisperse)
entry(GR_WPP_BombDisperse)
entry(GR_WPP_Landing)
entry(GR_WPC_TakeOff)
entry(GR_WPC_PatrolS)
entry(GR_WPC_PatrolE)
entry(GR_WPC_Landing)
entry(GR_WPP_Msg0)
entry(GR_WPP_Msg1)
entry(GR_WPP_Msg2)
entry(GR_WPP_Msg3)
entry(GR_WPP_Msg4)
entry(GR_WPP_Msg5)
entry(GR_WPP_Msg6)
entry(GR_WPP_Msg7)
entry(GR_WPP_Msg8)
entry(GR_WPP_Msg9)

entry(GR_MainObjective)
entry(GR_SubObjective)
entry(GR_NAT_ENEMY)
entry(GR_NAT_FRIEND)
entry(GR_Quit3DNow)
entry(GR_GlobalSkillMin)
entry(GR_GlobalSkillMax)
entry(GR_BLUESKILLCONFIG)
entry(GR_REDSKILLCONFIG)
entry(GR_FriendlyScoutType00)
entry(GR_EnemyScoutSquad)
entry(GR_FriendlyScoutSquad)
entry(GR_EnemyChargeSquad)
entry(GR_FriendlyChargeSquad)
entry(GR_CPP)
entry(GR_CWP)
entry(GR_CloudBase)
entry(GR_OkToQuit3DNow)
entry(GR_amberstrength)
entry(GR_H2H_PT1)
entry(GR_H2H_PT2)
entry(GR_H2H_PT3)
entry(GR_H2H_PT4)
entry(GR_H2H_PT5)
entry(GR_H2H_PT6)
entry(GR_H2H_PT7)
entry(GR_H2H_PT8)
entry(GR_firstobject)
entry(GR_WP2)
entry(GR_WP1)
entry(GR_FormSize00)
entry(GR_FormSize01)
entry(GR_FormSize02)
entry(GR_FormSize03)
entry(GR_TankShape)
entry(GR_TroopShape)
entry(GR_GunShape)
entry(GR_DefendBarageShape)
entry(GR_Truck1Shape)
entry(GR_Truck2Shape)
entry(GR_TentsShape)
entry(GR_ParkedACShape)
entry(GR_GroundForceType)
entry(GR_WaveNum)
entry(GR_TakeOffTime)
entry(GR_AAALevel64K)
entry(GR_movecode)
entry(GR_PackNum)
entry(GR_PackFilNum)
entry(GR_PackTrgNum)
entry(GR_TruckMoveCode)
entry(GR_ItemInfoOverride)
entry(GR_ItemWpOverride)
entry(GR_ItemXOverride)
entry(GR_ItemZOverride)
entry(GR_EyeCandyBand)
entry(GR_lastroutefirstwaypoint)
entry(GR_PACK_FIRST)
endglobal


#undef entry
#undef endglobal
