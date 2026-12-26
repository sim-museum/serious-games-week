#undef NODE
#define	NODE(num)		UID_BNW_##num##_XX
LocalUID::SuperBattleDesc	westbattledescs[]=
{

{	BATTLE("osan_s.bn","FIL_BAT_OSAN"),{NODE(1a),NODE(2a)},
{

	{
	PLACE(		1a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(TANKS,TANKS),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(1b,PHRASE_OPENGROUND),
		{NODE(1a),NODE(1c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(1c,PHRASE_OPENGROUND),
		{NODE(1b),NODE(1d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1d,PHRASE_HILLSIDE),
		{NODE(1c),NODE(1e)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Lft},
		{NODE(2c),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(1e,PHRASE_HILLSIDE),
		{NODE(1d),NODE(1f)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Rgt},
		{NODE(2c),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(1f,PHRASE_HILLSIDE),
		{NODE(1e),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2d),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(2a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(2b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
	},
	{
			PLACE(2b,PHRASE_OPENGROUND),
		{NODE(2a),NODE(2c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
	},
	{
			PLACE(2c,PHRASE_OPENGROUND),
		{NODE(2b),NODE(2d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
	},
	{
			PLACE(2d,PHRASE_HILLSIDE),
						{NODE(2c),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Lft},
	},

}
},

{	BATTLE("W7_UN.bn","FIL_BAT_W7_UN"),{NODE(1a),NODE(2a)},
{
	{	
			PLACE(0a,PHRASE_POSSTOWN),
		{UID_NULL,NODE(0b),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(0b,PHRASE_POSOTOWN),
		{NODE(0a),NODE(0c),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(1b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(0c,PHRASE_RIVERBANK),
		{NODE(0b),NODE(0d),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(1c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0d,PHRASE_BRIDGECROSSING),
		{NODE(0c),NODE(0e),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1d),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0e,PHRASE_BRIDGECROSSING),
		{NODE(0d),NODE(0f),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1e),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0f,PHRASE_POSMAINSTREET),
		{NODE(0e),UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(1f),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(1a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(1b),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1b,PHRASE_POSOTOWN),
		{NODE(1a),NODE(1c),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1c,PHRASE_PADDYFIELDS),
		{NODE(1b),NODE(1d),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1d,PHRASE_CROSSROADS),
		{NODE(1c),NODE(1e),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1e,PHRASE_POSCIVILIAN),
		{NODE(1d),NODE(1f),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1f,PHRASE_POSCIVILIAN),
		{NODE(1e),UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{	
			PLACE(2a,PHRASE_LINEMAINROAD),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{UID_NULL,
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
}
},

{	BATTLE("W6_UN.bn","FIL_BAT_W6_UN"),{NODE(1a),NODE(4a)},
{
	{	
			PLACE(0a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(1a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(0b,PHRASE_LINEMAINROAD),
		{NODE(0a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(1b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(1a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1b,PHRASE_LINEMAINROAD),
		{NODE(1a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(2b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(2a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(2b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(3a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(2b,PHRASE_LINEMAINROAD),
		{NODE(2a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(3b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(3a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(3b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(4a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(3b,PHRASE_LINEMAINROAD),
		{NODE(3a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(4b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(4a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(4b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(5a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(4b,PHRASE_LINEMAINROAD),
		{NODE(4a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(5a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(5a,PHRASE_LINEMAINROAD),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
		{UID_NULL,
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
}
},

{	BATTLE("W5_UN.bn","FIL_BAT_W5_UN"),{NODE(1a),NODE(3a)},
{
	{	
			PLACE(0a,PHRASE_TOWNCENTRE),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(ARTILLARY,TANKS),
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_THROUGHPADDY},
	},
	{
			PLACE(0b,PHRASE_TOWNCENTRE),
		{NODE(0a),NODE(0c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(TANKS,ARTILLARY),
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1b),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_THROUGHPADDY},
	},
	{
			PLACE(0c,PHRASE_TOWNCENTRE),
		{NODE(0b),NODE(0d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(TROOPSONLY,MORTAR),
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1c),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_THROUGHPADDY}
	},
	{
			PLACE(0d,PHRASE_TOWNCENTRE),
		{NODE(0c),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(MORTARTRUCK,MORTARTRUCK),
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1d),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_THROUGHPADDY}
	},

	{
			PLACE(1a,PHRASE_FERRYPOINT),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_CROSSOPEN}
	},
	{
			PLACE(1b,PHRASE_RIVERFORD),
		{NODE(1a),NODE(1c)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2b),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_CROSSOPEN}
	},
	{
			PLACE(1c,PHRASE_RIVERBANK),
		{NODE(1b),NODE(1d)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2b),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_CROSSOPEN}
	},
	{
			PLACE(1d,PHRASE_RIVERFORD),
		{NODE(1c),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2c),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_CROSSOPEN}
	},

	{
			PLACE(2a,PHRASE_POSOTOWN),
		{UID_NULL,NODE(2b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(3a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_USESIDESTREET}
	},
	{
			PLACE(2b,PHRASE_ENTRYTOTOWN),
		{NODE(2a),NODE(2c)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(3a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_ONMAINHIGHWAY}
	},
	{
			PLACE(2c,PHRASE_POSSTOWN),
		{NODE(2b),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(3a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_USESIDESTREET}
	},

	{
			PLACE(3a,PHRASE_POSCIVILIAN),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
	},

}
},

{	BATTLE("W4_UN.bn","FIL_BAT_W4_UN"),{NODE(1a),NODE(4a)},
{

	{
			PLACE(0a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(TANKS,TANKS),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0b,PHRASE_OPENGROUND),
		{NODE(0a),NODE(0c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_ATT_WtrTrp,BF_ATT_WtrTrp}
	},
	{
			PLACE(0c,PHRASE_OPENGROUND),
		{NODE(0b),NODE(0d)},
			{L::DEFENDEASY,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_ATT_WtrTrp,BF_ATT_WtrTrp}
	},
	{
			PLACE(0d,PHRASE_OPENGROUND),
		{NODE(0c),NODE(0e)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1d),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_ATT_WtrTrp,BF_ATT_WtrTrp}
	},
	{
			PLACE(0e,PHRASE_OPENGROUND),
		{NODE(0d),NODE(0f),F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1e),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_ATT_WtrTrp,BF_ATT_WtrTrp}
	},
	{
			PLACE(0f,PHRASE_LINEMAINROAD),
		{NODE(0e),UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Lft},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Bank,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Lft},
		{NODE(1f),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1a,PHRASE_LINEMAINROAD),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1b,PHRASE_LINEMAINROAD),
		{NODE(1a),NODE(1c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1c,PHRASE_FERRYPOINT),
		{NODE(1b),NODE(1d)},
			{L::DEFENDEASY,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1d,PHRASE_BRIDGECROSSING),
		{NODE(1c),NODE(1e)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1e,PHRASE_PADDYFIELDS),
		{NODE(1d),NODE(1f),F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1f,PHRASE_LINEMAINROAD),
		{NODE(1e),UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Bank,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Lft},
		{NODE(2d),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{
			PLACE(2a,PHRASE_LINEMAINROAD),
		{UID_NULL,NODE(2b),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(2b,PHRASE_POSOTOWN),
		{NODE(2a),NODE(2c),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(2c,PHRASE_POSOTOWN),
		{NODE(2b),NODE(2d),F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(3b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(2d,PHRASE_POSOTOWN),
		{NODE(2c),UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(3b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(3a,PHRASE_GROUPOFHUTS),
		{UID_NULL,NODE(3b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(4a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(3b,PHRASE_LINEMAINROAD),
		{NODE(3a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(4a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(4a,PHRASE_LINEMAINROAD),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
	},

}
},

{	BATTLE("W3_UN.bn","FIL_BAT_W3_UN"),{NODE(1a),NODE(2a)},
{
	{	
			PLACE(0a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1a),
				BF_MOV_LinFst,BF_MOV_LinFst,		BF_MOV_LinFst,BF_MOV_LinFst}
	},
	{
			PLACE(0b,PHRASE_OPENGROUND),
		{NODE(0a),NODE(0c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(1b),
				BF_MOV_LinFst,BF_MOV_LinFst,		BF_MOV_LinFst,BF_MOV_LinFst}
	},
	{
			PLACE(0c,PHRASE_OPENGROUND),
		{NODE(0b),NODE(0d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(1c),
				BF_MOV_ColFst,BF_MOV_ColFst,		BF_MOV_ColFst,BF_MOV_ColFst}
	},
	{
			PLACE(0d,PHRASE_OPENGROUND),
		{NODE(0c),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1d),
				BF_MOV_ColFst,BF_MOV_ColFst,		BF_MOV_ColFst,BF_MOV_ColFst}
	},

	{
			PLACE(1a,PHRASE_FORESTAREA),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2a),
				BF_MOV_ColFst,BF_MOV_ColFst,		BF_MOV_ColFst,BF_MOV_ColFst}
	},
	{
			PLACE(1b,PHRASE_OPENGROUND),
		{NODE(1a),NODE(1c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2a),
				BF_MOV_ColFst,BF_MOV_ColFst,		BF_MOV_ColFst,BF_MOV_ColFst}
	},
	{
			PLACE(1c,PHRASE_FORESTAREA),
		{NODE(1b),NODE(1d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2a),
				BF_MOV_ColFst,BF_MOV_ColFst,		BF_MOV_ColFst,BF_MOV_ColFst}
	},
	{
			PLACE(1d,PHRASE_LINEMAINROAD),
		{NODE(1c),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColFst,BF_MOV_ColFst,		BF_MOV_ColFst,BF_MOV_ColFst}
	},

	{	
			PLACE(2a,PHRASE_ENTRYTOTOWN),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{UID_NULL,
				BF_MOV_ColFst,BF_MOV_ColFst,		BF_MOV_ColFst,BF_MOV_ColFst}
	},
}
},

{	BATTLE("W2_UN.bn","FIL_BAT_W2_UN"),{NODE(0a),NODE(3a)},
{
	{	
			PLACE(0a,PHRASE_POSSTOWN),
		{UID_NULL,NODE(0b),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Lft},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(0b,PHRASE_POSOTOWN),
		{NODE(0a),NODE(0c),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Rgt},
			{INITFORCE(TANKS,TANKS),
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(1b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(0c,PHRASE_OPENGROUND),
		{NODE(0b),NODE(0d),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Rgt},
			{INITFORCE(ARTILLARY,TANKS),
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(1c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0d,PHRASE_OPENGROUND),
		{NODE(0c),NODE(0e),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,MORTARTRUCK),
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1d),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(0e,PHRASE_OPENGROUND),
		{NODE(0d),UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Lft},
			{INITFORCE(TANKS,TANKS),
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1e),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1a,PHRASE_POSOTOWN),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1b,PHRASE_POSCIVILIAN),
		{NODE(1a),NODE(1c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1c,PHRASE_POSMAINSTREET),
		{NODE(1b),NODE(1d)},
			{L::DEFENDEASY,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDEASY,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1d,PHRASE_LINEMAINROAD),
		{NODE(1c),NODE(1e)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Bank,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1e,PHRASE_ENTRYTOTOWN),
		{NODE(1d),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{	
			PLACE(2a,PHRASE_POSOTOWN),
		{UID_NULL,NODE(2b),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{	
			PLACE(2b,PHRASE_POSOTOWN),
		{NODE(2a),UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(3a,PHRASE_POSOTOWN),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
		{UID_NULL,
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
}
},

{	BATTLE("W1_UN.bn","FIL_BAT_W1_UN"),{NODE(1b),NODE(3a)},
{
	{
			PLACE(1a,RIVER_SOUTHWESTOFTOWN),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1b,RIVER_WESTOFTOWN),
		{NODE(1a),NODE(1c)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1c,RIVER_NORTHWESTOFTOWN),
		{NODE(1b),NODE(1d)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1d,RIVER_NORTHOFTOWN),
		{NODE(1c),NODE(1e)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Bank,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1e,RIVER_EASTOFTOWN),
		{NODE(1d),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{
			PLACE(2a,PHRASE_LINEMAINROAD),
		{UID_NULL,NODE(2b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(2b,PHRASE_LINEMAINROAD),
		{NODE(2a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(3a,SMALLHAMLETONROAD),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
		{NODE(4a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(4a,RESERVE),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
		{UID_NULL,
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

}
},

{	BATTLE("W2_RED.bn","FIL_BAT_W2_RED"),{NODE(0a),NODE(4a)},
{

	{	
			PLACE(0a,PHRASE_LINEMAINROAD),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(TANKS,TANKS),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{	
			PLACE(0b,PHRASE_LINEMAINROAD),
		{NODE(0a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(TANKS,TANKS),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{	
			PLACE(1a,PHRASE_LINEMAINROAD),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{	
			PLACE(1b,PHRASE_LINEMAINROAD),
		{NODE(1a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{	
			PLACE(2a,PHRASE_LINEMAINROAD),
		{UID_NULL,NODE(2b),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(2b,PHRASE_LINEMAINROAD),
		{NODE(2a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(3b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{	
			PLACE(3a,PHRASE_LINEMAINROAD),
		{UID_NULL,NODE(3b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(4a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{	
			PLACE(3b,PHRASE_LINEMAINROAD),
		{NODE(3a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(4a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{	
			PLACE(4a,PHRASE_LINEMAINROAD),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
	},

}
},

{	BATTLE("W3_RED.bn","FIL_BAT_W3_RED"),{NODE(1a),NODE(2a)},
{
	{	
			PLACE(0a,PHRASE_FORESTAREA),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1a),
				BF_MOV_LinFst,BF_MOV_LinFst,		BF_MOV_LinFst,BF_MOV_LinFst}
	},
	{
			PLACE(0b,PHRASE_OPENGROUND),
		{NODE(0a),NODE(0c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(1b),
				BF_MOV_LinFst,BF_MOV_LinFst,		BF_MOV_LinFst,BF_MOV_LinFst}
	},
	{
			PLACE(0c,PHRASE_OPENGROUND),
		{NODE(0b),NODE(0d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(1c),
				BF_MOV_ColFst,BF_MOV_ColFst,		BF_MOV_ColFst,BF_MOV_ColFst}
	},
	{
			PLACE(0d,PHRASE_OPENGROUND),
		{NODE(0c),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1d),
				BF_MOV_ColFst,BF_MOV_ColFst,		BF_MOV_ColFst,BF_MOV_ColFst}
	},

	{
			PLACE(1a,PHRASE_FORESTAREA),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2a),
				BF_MOV_ColFst,BF_MOV_ColFst,		BF_MOV_ColFst,BF_MOV_ColFst}
	},
	{
			PLACE(1b,PHRASE_OPENGROUND),
		{NODE(1a),NODE(1c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2a),
				BF_MOV_ColFst,BF_MOV_ColFst,		BF_MOV_ColFst,BF_MOV_ColFst}
	},
	{
			PLACE(1c,PHRASE_FORESTAREA),
		{NODE(1b),NODE(1d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2a),
				BF_MOV_ColFst,BF_MOV_ColFst,		BF_MOV_ColFst,BF_MOV_ColFst}
	},
	{
			PLACE(1d,PHRASE_LINEMAINROAD),
		{NODE(1c),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColFst,BF_MOV_ColFst,		BF_MOV_ColFst,BF_MOV_ColFst}
	},

	{	
			PLACE(2a,PHRASE_STREAM),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{UID_NULL,
				BF_MOV_ColFst,BF_MOV_ColFst,		BF_MOV_ColFst,BF_MOV_ColFst}
	},
}
},

{	BATTLE("W4_RED.bn","FIL_BAT_W4_RED"),{NODE(1a),NODE(2a)},
{

	{
			PLACE(0a,PHRASE_PADDYFIELDS),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0b,PHRASE_FERRYPOINT),
		{NODE(0a),NODE(0c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1b),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0c,PHRASE_POSSTOWN),
		{NODE(0b),NODE(0d)},
			{L::DEFENDEASY,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1c),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0d,PHRASE_BRIDGECROSSING),
		{NODE(0c),NODE(0e)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1d),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0e,PHRASE_POSOTOWN),
		{NODE(0d),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1e),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},

	{
			PLACE(1a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_RAILCUTTING}
	},
	{
			PLACE(1b,PHRASE_FERRYPOINT),
		{NODE(1a),NODE(1c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_CROSSOPEN}
	},
	{
			PLACE(1c,PHRASE_POSOTOWN),
		{NODE(1b),NODE(1d)},
			{L::DEFENDEASY,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDEASY,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_THROUGHBUILDINGS}
	},
	{
			PLACE(1d,PHRASE_LINEMAINROAD),
		{NODE(1c),NODE(1e)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_HEADMAINSTREET}
	},
	{
			PLACE(1e,PHRASE_POSMAINSTREET),
		{NODE(1d),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_THROUGHBUILDINGS}
	},

	{	
			PLACE(2a,PHRASE_POSCIVILIAN),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
	},

}
},

{	BATTLE("W5_RED.bn","FIL_BAT_W5_RED"),{NODE(1a),NODE(3a)},
{
	{	
			PLACE(0a,PHRASE_TOWNCENTRE),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(ARTILLARY,TANKS),
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_THROUGHPADDY},
	},
	{
			PLACE(0b,PHRASE_TOWNCENTRE),
		{NODE(0a),NODE(0c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(TANKS,ARTILLARY),
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1b),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_THROUGHPADDY},
	},
	{
			PLACE(0c,PHRASE_TOWNCENTRE),
		{NODE(0b),NODE(0d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(TROOPSONLY,MORTAR),
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1c),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_THROUGHPADDY}
	},
	{
			PLACE(0d,PHRASE_TOWNCENTRE),
		{NODE(0c),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(MORTARTRUCK,MORTARTRUCK),
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1d),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_THROUGHPADDY}
	},

	{
			PLACE(1a,PHRASE_FERRYPOINT),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_CROSSOPEN}
	},
	{
			PLACE(1b,PHRASE_RIVERFORD),
		{NODE(1a),NODE(1c)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2b),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_CROSSOPEN}
	},
	{
			PLACE(1c,PHRASE_RIVERBANK),
		{NODE(1b),NODE(1d)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2b),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_CROSSOPEN}
	},
	{
			PLACE(1d,PHRASE_RIVERFORD),
		{NODE(1c),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2c),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_CROSSOPEN}
	},

	{
			PLACE(2a,PHRASE_POSOTOWN),
		{UID_NULL,NODE(2b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(3a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_USESIDESTREET}
	},
	{
			PLACE(2b,PHRASE_ENTRYTOTOWN),
		{NODE(2a),NODE(2c)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(3a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_ONMAINHIGHWAY}
	},
	{
			PLACE(2c,PHRASE_POSSTOWN),
		{NODE(2b),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(3a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_USESIDESTREET}
	},

	{
			PLACE(3a,PHRASE_POSCIVILIAN),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Mid},
	},

}
},

{	BATTLE("W6_RED.bn","FIL_BAT_W6_RED"),{NODE(1a),NODE(4a)},
{

	{	
			PLACE(0a,PHRASE_LINEMAINROAD),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(1a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(0b,PHRASE_OPENGROUND),
		{NODE(0a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(1b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(1a,PHRASE_LINEMAINROAD),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1b,PHRASE_OPENGROUND),
		{NODE(1a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(2a,PHRASE_LINEMAINROAD),
		{UID_NULL,NODE(2b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(3a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(2b,PHRASE_OPENGROUND),
		{NODE(2a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(3b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(3a,PHRASE_LINEMAINROAD),
		{UID_NULL,NODE(3b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(4a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(3b,PHRASE_OPENGROUND),
		{NODE(3a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(4b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(4a,PHRASE_LINEMAINROAD),
		{UID_NULL,NODE(4b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(5a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(4b,PHRASE_OPENGROUND),
		{NODE(4a),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(5a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{	
			PLACE(5a,PHRASE_LINEMAINROAD),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
		{UID_NULL,
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

}
},

{	BATTLE("W7_RED.bn","FIL_BAT_W7_RED"),{NODE(1a),NODE(2a)},
{
	{	
			PLACE(0a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(0b),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(0b,PHRASE_POSOTOWN),
		{NODE(0a),NODE(0c),F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(1b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(0c,PHRASE_PADDYFIELDS),
		{NODE(0b),NODE(0d),F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(1c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0d,PHRASE_CROSSROADS),
		{NODE(0c),NODE(0e),F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1d),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0e,PHRASE_POSCIVILIAN),
		{NODE(0d),NODE(0f),F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1e),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0f,PHRASE_POSCIVILIAN),
		{NODE(0e),UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(1f),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{	
			PLACE(1a,PHRASE_POSSTOWN),
		{UID_NULL,NODE(1b),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(1b,PHRASE_POSOTOWN),
		{NODE(1a),NODE(1c),F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(1c,PHRASE_RIVERBANK),
		{NODE(1b),NODE(1d),F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1d,PHRASE_BRIDGECROSSING),
		{NODE(1c),NODE(1e),F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1e,PHRASE_BRIDGECROSSING),
		{NODE(1d),NODE(1f),F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1f,PHRASE_POSMAINSTREET),
		{NODE(1e),UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{	
			PLACE(2a,PHRASE_LINEMAINROAD),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{UID_NULL,
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
}
},

{	BATTLE("W1_Red.bn","FIL_BAT_W1_RED"),{NODE(1b),NODE(3a)},
{
	{
			PLACE(1a,RIVER_WESTOFTOWN),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1b,RIVER_NORTHWESTOFTOWN),
		{NODE(1a),NODE(1c)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1c,RIVER_NORTHOFTOWN),
		{NODE(1b),NODE(1d)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1d,MAINEASTHIGHWAY),
		{NODE(1c),UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Bank,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{
			PLACE(2a,PHRASE_LINEMAINROAD),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(3a,PHRASE_LINEMAINROAD),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Rgt},
		{UID_NULL,
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

}
},

{{NULL}}
};

