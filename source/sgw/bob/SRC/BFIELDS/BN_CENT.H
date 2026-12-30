#undef NODE
#define	NODE(num)		UID_BNC_##num##_XX

LocalUID::SuperBattleDesc	centralbattledescs[]=
{

{	BATTLE("C1_RED.bn","FIL_BAT_C1_RED"),{NODE(1a),NODE(4a)},
{

	{
			PLACE(0a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0b,PHRASE_OPENGROUND),
		{NODE(0a),NODE(0c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_ATT_WtrTrp,BF_ATT_WtrTrp}
	},
	{
			PLACE(0c,PHRASE_OPENGROUND),
		{NODE(0b),NODE(0d)},
			{L::DEFENDEASY,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDEASY,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_ATT_WtrTrp,BF_ATT_WtrTrp}
	},
	{
			PLACE(0d,PHRASE_OPENGROUND),
		{NODE(0c),NODE(0e)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1d),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_ATT_WtrTrp,BF_ATT_WtrTrp}
	},
	{
			PLACE(0e,PHRASE_OPENGROUND),
		{NODE(0d),NODE(0f),F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1e),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_ATT_WtrTrp,BF_ATT_WtrTrp}
	},
	{
			PLACE(0f,PHRASE_LINEMAINROAD),
		{NODE(0e),UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Lft},
			{L::NOADV,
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
			PLACE(1c,PHRASE_POSOTOWN),
		{NODE(1b),NODE(1d)},
			{L::DEFENDEASY,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDEASY,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1d,PHRASE_RIVERFORD),
		{NODE(1c),NODE(1e)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1e,PHRASE_POSSTOWN),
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

{	BATTLE("C2_RED.bn","FIL_BAT_C2_RED"),{NODE(1a),NODE(4a)},
{

	{
			PLACE(0a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{INITFORCE(TANKS,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1a),
				BF_C2R_0A1A, BF_C2R_0A1A, BF_C2R_0A1A, BF_C2R_0A1A}
	},
	{
			PLACE(0b,PHRASE_OPENGROUND),
		{NODE(0a),NODE(0c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0c,PHRASE_OPENGROUND),
		{NODE(0b),NODE(0d)},
			{L::DEFENDEASY,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Invis},
			{L::DEFENDEASY,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Invis},
		{NODE(1c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0d,PHRASE_OPENGROUND),
		{NODE(0c),NODE(0e)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Bank,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Lft},
		{NODE(1d),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0e,PHRASE_OPENGROUND),
		{NODE(0d),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1e),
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
			PLACE(1b,PHRASE_HILLROAD),
		{NODE(1a),NODE(1c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1c,PHRASE_RIDGELINE),
		{NODE(1b),NODE(1d)},
			{L::DEFENDEASY,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDEASY,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1d,PHRASE_HILLSIDE),
		{NODE(1c),NODE(1e)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1e,PHRASE_TREELINE),
		{NODE(1d),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	
	{
			PLACE(2a,PHRASE_TREELINE),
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
		{NODE(2a),NODE(2c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(2c,PHRASE_WOODEDAREA),
		{NODE(2b),NODE(2d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(3b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(2d,PHRASE_HILLROAD),
		{NODE(2c),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(3b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(3a,PHRASE_TOWNCENTRE),
		{UID_NULL,NODE(3b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(4a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{
			PLACE(3b,PHRASE_TOWNCENTRE),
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

{	BATTLE("C4_RED.bn","FIL_BAT_C4_RED"),{NODE(1a),NODE(3a)},
{

	{
			PLACE(0a,PHRASE_VALLEYFLOOR),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(MORTAR,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp,IDS_PHRASE_CROSSOPEN}
	},
	{
			PLACE(0b,PHRASE_HILLTOP),
		{NODE(0a),NODE(0c),F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,MORTAR),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_BASEOFSLOPE}
	},
	{
			PLACE(0c,PHRASE_HILLTOP),
		{NODE(0b),NODE(0d),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1c),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_INPASS}
	},
	{
			PLACE(0d,PHRASE_OPENGROUND),
		{NODE(0c),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(MORTARTRUCK,MORTAR),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1d),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp,IDS_PHRASE_ROUGHTERRAIN}
	},

	{	
			PLACE(1a,PHRASE_HILLROAD),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1b,PHRASE_HILLTOP),
		{NODE(1a),NODE(1c),F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_THROUGHTREES}
	},
	{
			PLACE(1c,PHRASE_TREELINE),
		{NODE(1b),NODE(1d),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST,IDS_PHRASE_THROUGHTREES}
	},
	{
			PLACE(1d,PHRASE_FORESTAREA),
		{NODE(1c),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp,IDS_PHRASE_SKIRTINGTREES}
	},

	{	
			PLACE(2a,PHRASE_POSCIVILIAN),
		{UID_NULL,NODE(2b),F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_INPASS}
	},
	{	
			PLACE(2b,PHRASE_POSMAINSTREET),
		{NODE(2a),UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_INPASS}
	},

	{
			PLACE(3a,PHRASE_BLOCKINGPOS),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_BlkSlt,BF_RET_Mid},
	},
}
},

{	BATTLE("C5_RED.bn","FIL_BAT_C5_RED"),{NODE(1a),NODE(4a)},
{

	{
			PLACE(0a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0b,PHRASE_OPENGROUND),
		{NODE(0a),NODE(0c),F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0c,PHRASE_OPENGROUND),
		{NODE(0b),NODE(0d),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0d,PHRASE_OPENGROUND),
		{NODE(0c),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1d),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{	
			PLACE(1a,PHRASE_STREAM),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1b,PHRASE_STREAM),
		{NODE(1a),NODE(1c),F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1c,PHRASE_HILLSIDE),
		{NODE(1b),NODE(1d),F::NOT_LEFT},
			{L::DEFENDEASY,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDEASY,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1d,PHRASE_LINEMAINROAD),
		{NODE(1c),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{	
			PLACE(2a,PHRASE_POSCIVILIAN),
		{UID_NULL,NODE(2b),F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{	
			PLACE(2b,PHRASE_RIVERFORD),
		{NODE(2a),UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(3a,PHRASE_POSMAINSTREET),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(4a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(4a,PHRASE_BLOCKINGPOS),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
	},
}
},

{	BATTLE("C6_RED.bn","FIL_BAT_C6_RED"),{NODE(1a),NODE(3a)},
{
	{	
			PLACE(0a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(MORTAR,MORTAR),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(0b,PHRASE_OPENGROUND),
		{NODE(0a),NODE(0c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(0c,PHRASE_SMALLVILLAGE),
		{NODE(0b),NODE(0d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TANKS,TANKS),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(0d,PHRASE_RIDGELINE),
		{NODE(0c),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1d),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{	
			PLACE(1a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1b,PHRASE_RIDGELINE),
		{NODE(1a),NODE(1c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1c,PHRASE_CROSSROADS),
		{NODE(1b),NODE(1d)},
			{INITFORCE(ARTILLARY,ARTILLARY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1d,PHRASE_VALLEYRIM),
		{NODE(1c),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{	
			PLACE(2a,PHRASE_ENTRYTOTOWN),
		{UID_NULL,NODE(2b),F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{	
			PLACE(2b,PHRASE_TREELINE),
		{NODE(2a),UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{	
			PLACE(3a,PHRASE_TOWNCENTRE),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{UID_NULL,
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	}
}
},

{	BATTLE("C7_RED.bn","FIL_BAT_C7_RED"),{NODE(1a),NODE(2a)},
{
	{	
			PLACE(0a,PHRASE_OPENGROUND),
						{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0b,PHRASE_OPENGROUND),
		{NODE(0a),NODE(0c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1b),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0c,PHRASE_OPENGROUND),
		{NODE(0b),NODE(0d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1c),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0d,PHRASE_OPENGROUND),
		{NODE(0c),NODE(0e)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1d),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0e,PHRASE_RIVERBANK),
		{NODE(0d),NODE(0f)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1e),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0f,PHRASE_OPENGROUND),
		{NODE(0e),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1f),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},

	{	
			PLACE(1a,PHRASE_ENTRYGULLEY),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1b,PHRASE_RIVERBANK),
		{NODE(1a),NODE(1c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1c,PHRASE_RIVERBANK),
		{NODE(1b),NODE(1d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1d,PHRASE_RIVERFORD),
		{NODE(1c),NODE(1e)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1e,PHRASE_OPENGROUND),
		{NODE(1d),NODE(1f)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1f,PHRASE_OPENGROUND),
		{NODE(1e),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},

	{	
			PLACE(2a,PHRASE_STREAM),
		{UID_NULL,NODE(2b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(2b,PHRASE_BRIDGECROSSING),
		{NODE(2a),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{	
			PLACE(3a,PHRASE_LINEMAINROAD),
		{UID_NULL,NODE(2b),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{UID_NULL,
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
}
},

{	BATTLE("C1_UN.bn","FIL_BAT_C1_UN"),{NODE(1a),NODE(2a)},
{

	{	
			PLACE(0a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(MORTAR,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1a),
				BF_C1U_0A1A,BF_C1U_0A1A,		BF_C1U_0A1A,BF_C1U_0A1A}
	},
	{	
			PLACE(0b,PHRASE_OPENGROUND),
		{NODE(0a),NODE(0c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TANKS,ARTILLARY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1b),
				BF_C1U_0B1B,BF_C1U_0B1B,		BF_C1U_0B1B,BF_C1U_0B1B}
	},
	{
			PLACE(0c,PHRASE_OPENGROUND),
		{NODE(0b),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDEASY,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(MORTAR,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp,IDS_PHRASE_THROUGHPADDY}
	},

	{	
			PLACE(1a,PHRASE_HILLSIDE),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp,IDS_PHRASE_BASEOFSLOPE}
	},
	{	
			PLACE(1b,PHRASE_VALLEYFLOOR),
		{NODE(1a),NODE(1c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp,IDS_PHRASE_INPASS}
	},
	{	
			PLACE(1c,PHRASE_RIDGELINE),
		{NODE(1b),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp,IDS_PHRASE_ROUGHTERRAIN}
	},

	{
			PLACE(2a,PHRASE_BLOCKINGPOS),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{UID_NULL,
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
}
},

{	BATTLE("C2_UN.bn","FIL_BAT_C2_UN"),{NODE(1a),NODE(2a)},
{

	{
			PLACE(0a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0b,PHRASE_OPENGROUND),
		{NODE(0a),NODE(0c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Mid},
		{NODE(1b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0c,PHRASE_OPENGROUND),
		{NODE(0b),NODE(0d)},
			{L::DEFENDEASY,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDEASY,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(0d,PHRASE_OPENGROUND),
		{NODE(0c),UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(1d),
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
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1c,PHRASE_POSOTOWN),
		{NODE(1b),NODE(1d)},
			{L::DEFENDEASY,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDEASY,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1d,PHRASE_RIVERFORD),
		{NODE(1c),UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
			{L::DEFENDADV,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Lft},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{
			PLACE(2a,PHRASE_CROSSROADS),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{UID_NULL,
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

}
},

{	BATTLE("C4_UN.bn","FIL_BAT_C4_UN"),{NODE(1a),NODE(3a)},
{

	{
			PLACE(0a,PHRASE_HILLROAD),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(MORTARTRUCK,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp,IDS_PHRASE_CROSSOPEN}
	},
	{
			PLACE(0b,PHRASE_HILLTOP),
		{NODE(0a),NODE(0c),F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,MORTAR),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_BASEOFSLOPE}
	},
	{
			PLACE(0c,PHRASE_TREELINE),
		{NODE(0b),NODE(0d),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1c),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_INPASS}
	},
	{
			PLACE(0d,PHRASE_FORESTAREA),
		{NODE(0c),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(MORTARTRUCK,MORTAR),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1d),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_ROUGHTERRAIN}
	},

	{	
			PLACE(1a,PHRASE_VALLEYFLOOR),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1b,PHRASE_HILLTOP),
		{NODE(1a),NODE(1c),F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_CROSSOPEN}
	},
	{
			PLACE(1c,PHRASE_HILLTOP),
		{NODE(1b),NODE(1d),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_CROSSOPEN}
	},
	{
			PLACE(1d,PHRASE_OPENGROUND),
		{NODE(1c),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Bank,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{	
			PLACE(2a,PHRASE_HILLROAD),
		{UID_NULL,NODE(2b),F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{	
			PLACE(2b,PHRASE_LINEMAINROAD),
		{NODE(2a),UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{
			PLACE(3a,PHRASE_TOWNCENTRE),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_Astern,	BF_DEF_BlkSlt,BF_RET_Mid},
	},
}
},

{	BATTLE("C5_UN.bn","FIL_BAT_C5_UN"),{NODE(1a),NODE(2a)},
{

	{
			PLACE(0a,PHRASE_RIVERBANK),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp,IDS_PHRASE_CROSSOPEN}
	},
	{
			PLACE(0b,PHRASE_VALLEYFLOOR),
		{NODE(0a),NODE(0c),F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_BASEOFSLOPE}
	},
	{
			PLACE(0c,PHRASE_HILLTOP),
		{NODE(0b),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1c),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_INPASS}
	},

	{	
			PLACE(1a,PHRASE_RIVERBANK),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_ArcTrp,	BF_DEF_ArcSlt_N,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1b,PHRASE_VALLEYRIM),
		{NODE(1a),NODE(1c),F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp,IDS_PHRASE_INPASS}
	},
	{
			PLACE(1c,PHRASE_HILLTOP),
		{NODE(1b),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp,IDS_PHRASE_CROSSOPEN}
	},

	{	
			PLACE(2a,PHRASE_CROSSROADS),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
	},
}
},

{	BATTLE("C6_UN.bn","FIL_BAT_C6_UN"),{NODE(1a),NODE(3a)},
{
	{	
			PLACE(0a,PHRASE_ENTRYTOTOWN),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(MORTAR,MORTAR),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(0b,PHRASE_ENTRYTOTOWN),
		{NODE(0a),NODE(0c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(0c,PHRASE_ENTRYTOTOWN),
		{NODE(0b),NODE(0d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TANKS,TANKS),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(0d,PHRASE_ENTRYTOTOWN),
		{NODE(0c),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1d),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{	
			PLACE(1a,PHRASE_OPENGROUND),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1b,PHRASE_RIDGELINE),
		{NODE(1a),NODE(1c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1c,PHRASE_CROSSROADS),
		{NODE(1b),NODE(1d)},
			{INITFORCE(ARTILLARY,ARTILLARY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{	
			PLACE(1d,PHRASE_VALLEYRIM),
		{NODE(1c),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{	
			PLACE(2a,PHRASE_HILLSIDE),
		{UID_NULL,NODE(2b),F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{	
			PLACE(2b,PHRASE_RIDGELINE),
		{NODE(2a),UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},

	{	
			PLACE(3a,PHRASE_SMALLVILLAGE),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Rgt},
		{UID_NULL,
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	}
}
},

{	BATTLE("C7_UN.bn","FIL_BAT_C7_UN"),{NODE(1a),NODE(2a)},
{
	{	
			PLACE(0a,PHRASE_ENTRYGULLEY),
		{UID_NULL,NODE(0b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0b,PHRASE_RIVERBANK),
		{NODE(0a),NODE(0c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1b),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0c,PHRASE_RIVERBANK),
		{NODE(0b),NODE(0d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1c),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0d,PHRASE_RIVERFORD),
		{NODE(0c),NODE(0e)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1d),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0e,PHRASE_OPENGROUND),
		{NODE(0d),NODE(0f)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1e),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(0f,PHRASE_OPENGROUND),
		{NODE(0e),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1f),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},

	{	
			PLACE(1a,PHRASE_OPENGROUND),
						{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1b,PHRASE_OPENGROUND),
		{NODE(1a),NODE(1c)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1c,PHRASE_OPENGROUND),
		{NODE(1b),NODE(1d)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1d,PHRASE_OPENGROUND),
		{NODE(1c),NODE(1e)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1e,PHRASE_RIVERBANK),
		{NODE(1d),NODE(1f)},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_StandOff,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
	},
	{
			PLACE(1f,PHRASE_OPENGROUND),
		{NODE(1e),UID_NULL,F::NOT_RIGHT},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_FAST,BF_FAST,		BF_FAST,BF_FAST}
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

{	BATTLE("C3_UN.bn","FIL_BAT_C3_UN"),{NODE(1b),NODE(4a)},
{
	{	
			PLACE(0a,PHRASE_POSOTOWN),
		{NODE(0b),UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,TROOPSONLY),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1a),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{	
			PLACE(0b,PHRASE_POSOTOWN),
		{NODE(0c),NODE(0a),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(TROOPSONLY,MORTAR),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1b),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{	
			PLACE(0c,PHRASE_POSOTOWN),
		{NODE(0d),NODE(0b),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(ARTILLARY,MORTAR),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1c),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	{	
			PLACE(0d,PHRASE_POSOTOWN),
		{UID_NULL,NODE(0c),F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{INITFORCE(MORTARTRUCK,MORTAR),
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(1d),
				BF_MOV_LinTrp,BF_MOV_LinTrp,		BF_MOV_LinTrp,BF_MOV_LinTrp}
	},
	
	{	
			PLACE(1a,PHRASE_HILLSIDE),
		{NODE(1b),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_LinFst,BF_MOV_LinFst,		BF_MOV_LinFst,BF_MOV_LinFst}
	},
	{	
			PLACE(1b,PHRASE_HILLTOWN),
		{NODE(1c),NODE(1a)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_LinFst,BF_MOV_LinFst,		BF_MOV_LinFst,BF_MOV_LinFst}
	},
	{	
			PLACE(1c,PHRASE_PADDYFIELDS),
		{NODE(1d),NODE(1b)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_LinFst,BF_MOV_LinFst,		BF_MOV_LinFst,BF_MOV_LinFst}
	},
	{	
			PLACE(1d,PHRASE_ENTRYGULLEY),
		{UID_NULL,NODE(1c),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2b),
				BF_MOV_LinFst,BF_MOV_LinFst,		BF_MOV_LinFst,BF_MOV_LinFst}
	},

	{	
			PLACE(2a,PHRASE_GROUPOFHUTS),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinFst,BF_MOV_LinFst,		BF_MOV_LinFst,BF_MOV_LinFst}
	},

	{	
			PLACE(2b,PHRASE_POSMAINSTREET),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_LinFst,BF_MOV_LinFst,		BF_MOV_LinFst,BF_MOV_LinFst}
	},

	{	
			PLACE(3a,PHRASE_BLOCKINGPOS),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(4a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{	
			PLACE(4a,PHRASE_BLOCKINGPOS),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::NOADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{UID_NULL,
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},


}
},

{	BATTLE("C3_Red.bn","FIL_BAT_C3_RED"),{NODE(1b),NODE(4a)},
{	
	{
			PLACE(1a,PHRASE_HILLROAD),
		{UID_NULL,NODE(1b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1b,PHRASE_LINEMAINROAD),
		{NODE(1a),NODE(1c)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(2b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(1c,PHRASE_HILLROAD),
		{NODE(1b),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(2c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{
			PLACE(2a,PHRASE_HILLROAD),
		{UID_NULL,NODE(2b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(2b,PHRASE_LINEMAINROAD),
		{NODE(2a),NODE(2c)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(3b),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(2c,PHRASE_HILLROAD),
		{NODE(2b),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(3c),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{
			PLACE(3a,PHRASE_HILLROAD),
		{UID_NULL,NODE(3b),F::NOT_LEFT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(4a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(3b,PHRASE_LINEMAINROAD),
		{NODE(3a),NODE(3c)},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
		{NODE(4a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},
	{
			PLACE(3c,PHRASE_HILLROAD),
		{NODE(3b),UID_NULL,F::NOT_RIGHT},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_LinTrp,	BF_DEF_LinTrp,BF_RET_Invis},
		{NODE(4a),
				BF_MOV_ColTrp,BF_MOV_ColTrp,		BF_MOV_ColTrp,BF_MOV_ColTrp}
	},

	{
			PLACE(4a,PHRASE_LINEMAINROAD),
		{UID_NULL,UID_NULL,F::NOT_LINKED},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},
			{L::DEFENDADV,
				BF_HLD_Open,BF_ATT_PassTrp,	BF_DEF_BlkSlt,BF_RET_Mid},

	},

}
},
{{NULL}}
};
