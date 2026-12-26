#if defined(BOB_LINUX)
extern int g_bob_combo_unanswered;
#endif

#ifdef	SG2C_CLEANUP
#undef	SG2C_CLEANUP
#undef	SG2C_WRITEBACK
#undef	SG2C_DISPLAY
#undef	SG2C_CHANGELEVEL
#undef	SG2C_CHANGEFIELD
#undef	OPTIONS
#undef	BIT
#undef  ADDBIT
#undef	CHAR
#undef	TYPE
#undef  LOCAL
#undef  SETFIELD
#undef  PRESETLEVEL
#undef	LEVELS
#undef	NOLEVEL
#undef	POSTSETLEVEL
#undef	MASTER1
#undef	MASTER2
#endif

#ifdef SG2C_WRITEBACK
#undef SG2C_DISPLAY
#endif
#ifdef SG2C_CHANGELEVEL
#undef SG2C_DISPLAY
#endif
#ifdef SG2C_CHANGEFIELD
#undef SG2C_DISPLAY
#endif

#ifdef SG2C_DISPLAY

#undef	BIT
#undef  ADDBIT
#undef	CHAR
#undef	TYPE
#undef  LOCAL
#undef  SETFIELD
#undef  PRESETLEVEL
#undef	LEVELS
#undef	NOLEVEL
#undef	POSTSETLEVEL
#undef	MASTER1
#undef	MASTER2

#define BIT(fieldname,enumname)		val=(int)Save_Data.fieldname[enumname];
#define ADDBIT(field,enum1,enum2)	val=(int)Save_Data.field[enum1]+2*(int)Save_Data.field[enum2];
#define CHAR(fieldname,base,mul)	val=(int)(Save_Data.fieldname-base)/mul;
#define TYPE(fieldname,type)		val=(int)(Save_Data.fieldname);
#define LOCAL(name)					val=(int)name;
#define PRESETLEVEL(x)	}int SG2C_DISPLAY=0;{ int val=x;
#define LEVELS(l0,l1,l2,l3,l4)				   \
		if	(val!=l0)	SG2C_DISPLAY|=1;		\
		if	(val!=l1)	SG2C_DISPLAY|=2;		 \
		if	(val!=l2)	SG2C_DISPLAY|=4;		  \
		if	(val!=l3)	SG2C_DISPLAY|=8;		   \
		if	(val!=l4)	SG2C_DISPLAY|=16;

#define	NOLEVEL
#define DISABLEDINCOMMS
#define MASTER1
#define MASTER2

#define POSTSETLEVEL(custnum)	   \
	val=custnum;					\
	if (!(SG2C_DISPLAY&1))	val=0;	 \
	if (!(SG2C_DISPLAY&2))	val=1;	  \
	if (!(SG2C_DISPLAY&4))	val=2;	   \
	if (!(SG2C_DISPLAY&8))	val=3;		\
	if (!(SG2C_DISPLAY&16))	val=4;		 

#define SETFIELD(whatbit,whatcombo,whatstring,level)\
{\
	int val;\
	whatbit;\
	level;\
	CRCombo* rcombo=GetDlgItem(whatcombo);\
	rcombo->whatstring;\
	rcombo->SetIndex(val);\
}\


#endif
#ifdef SG2C_WRITEBACK

#undef	BIT
#undef  ADDBIT
#undef	CHAR
#undef	TYPE
#undef  LOCAL
#undef  SETFIELD
#undef  PRESETLEVEL
#undef	LEVELS
#undef	NOLEVEL
#undef	POSTSETLEVEL
#undef	MASTER1
#undef	MASTER2
#define MASTER1
#define MASTER2

#define BIT(fieldname,enumname)		if (val) Save_Data.fieldname|=enumname;else Save_Data.fieldname%=enumname;
#define ADDBIT(field,enum1,enum2)												\
	{	if (val&1) Save_Data.field|=enum1;else Save_Data.field%=enum1;	 \
		if (val&2) Save_Data.field|=enum2;else Save_Data.field%=enum2;	  \
	}

#define CHAR(fieldname,base,mul)	Save_Data.fieldname=val*mul+base;
#define TYPE(fieldname,type)		Save_Data.fieldname=type(val);
#define LOCAL(name)					name=val;
#define SETFIELD(whatbit,whatcombo,whatstring,level)\
{\
	int val;\
	CRCombo* rcombo=GetDlgItem(whatcombo);\
	val=rcombo->GetIndex();\
	\
	if (getenv("BOB_TRACE_SETFIELD"))\
		fprintf(stderr, "[setfield] combo id=%d -> val=%d\n", (int)(whatcombo), val);\
	\
	if (g_bob_combo_unanswered && !getenv("BOB_NO_COMBO_GUARD")) {\
		fprintf(stderr, "[setfield] combo id=%d: NOBODY ANSWERED - preference left unchanged\n",\
		        (int)(whatcombo));\
	} else {\
		whatbit;\
	}\
}

#undef SG2C_DISPLAY
#undef SG2C_WRITEBACK
#undef SG2C_CHANGELEVEL
#undef SG2C_CHANGEFIELD
#endif

#ifdef SG2C_CHANGELEVEL


#undef	BIT
#undef  ADDBIT
#undef	CHAR
#undef	TYPE
#undef  LOCAL
#undef  SETFIELD
#undef  PRESETLEVEL
#undef	LEVELS
#undef	NOLEVEL
#undef	POSTSETLEVEL
#undef	MASTER1
#undef	MASTER2

#define PRESETLEVEL(custlevel)			\
	if (rcombo->GetIndex()!=custlevel)		\
		SG2C_CHANGELEVEL=rcombo->GetIndex();	 \

#define BIT(a,b)
#define	ADDBIT(a,b,c)
#define CHAR(a,b,c)
#define	TYPE(a,b)
#define LOCAL()
#define MASTER1		int SG2C_CHANGELEVEL=-1;
#define MASTER2
#define POSTSETLEVEL(x)


#define	LEVELS(l0,l1,l2,l3,l4)							  \
	if		(SG2C_CHANGELEVEL==0)		rcombo->SetIndex(l0);\
	elseif	(SG2C_CHANGELEVEL==1)		rcombo->SetIndex(l1); \
	elseif	(SG2C_CHANGELEVEL==2)		rcombo->SetIndex(l2);  \
	elseif	(SG2C_CHANGELEVEL==3)		rcombo->SetIndex(l3);	\
	elseif	(SG2C_CHANGELEVEL==4)		rcombo->SetIndex(l4);	 \

#define SETFIELD(whatbit,whatcombo,whatstring,level)	\
whatbit													 \
{														  \
	CRCombo* rcombo=GetDlgItem(whatcombo); 				   \
	level													\
}												


#undef SG2C_DISPLAY
#undef SG2C_WRITEBACK
#undef SG2C_CHANGELEVEL
#undef SG2C_CHANGEFIELD
#endif
#ifdef SG2C_CHANGEFIELD
#undef	BIT
#undef  ADDBIT
#undef	CHAR
#undef	TYPE
#undef  LOCAL
#undef  SETFIELD
#undef  PRESETLEVEL
#undef	LEVELS
#undef	NOLEVEL
#undef	POSTSETLEVELS
#undef	MASTER1
#undef	MASTER2

#define SETFIELD(whatbit,whatcombo,whatstring,level) \
{													  \
	CRCombo* rcombo=GetDlgItem(whatcombo);			   \
	level												\
}

#define	POSTSETLEVEL(custind)
#define	NOLEVEL
#define LEVELS(a,b,c,d,e)

#define	PRESETLEVEL(custind)	rcombo->SetIndex(custind);

#undef SG2C_DISPLAY
#undef SG2C_WRITEBACK
#undef SG2C_CHANGELEVEL
#undef SG2C_CHANGEFIELD
#endif
