#ifndef	SOURCE
#define	SOURCE
void* __cdecl operator new(unsigned int nSize,const char* FileName, int nLine)
{ return operator new (nSize);}
void  __cdecl operator delete(void* v,char const *,int)	
{ operator delete(v);}

	#define	UNIQUEIDVALS_Included
enum	UniqueID
	{
		UID_Null				=	0x000,
		UID_NULL				=	0x000,
		PilotedSepID			=	0x000,
		IllegalSepID			=	0x3fff,
		UID_BIT15				=	0x8000,
		UID_BIT14				=	0x4000,
		AbsolutingSepID			=	0xffff
	};

	#define	 NOWORLDINCASSERT
	#include	"BFCOMMON.H"

UWord	filenestlevel=0;
UWord	Current_Level=0;
UFILE*	UIDlistfile=NULL;
int		unshaped3ds=0;
enum	{MAXUIDTABLESIZE=100};
int		uidtable1[MAXUIDTABLESIZE+5], uidtable2[MAXUIDTABLESIZE+5];
int		uidtablesize=0;
int		newuidcount=0;

char*	Flag_On_SysErr=NULL;



struct	FLineSplits
{
	enum	{SPLITSSIZE=2000,NAMEBUFFERSIZE=20000,NAMEBUFFERSIZESAFE=20050};
	struct S
	{
		int		srclinenum;
		char*	filename;
		int		filelinenum;
	}	splits[2000];

	int	currsrcline;
	int nextsplit;
	int	nextstack;
	int	nextcharb;

	int		linestack[20];
	char	namebuffer[NAMEBUFFERSIZESAFE];




	int	Push(char* name);
	int	Pop();
	int	OverName(char* name);

	char*	operator	[]	(int);
	int		operator	+	(int);
	operator	int	()	{return currsrcline;}
	int operator	=(int i)	{return (currsrcline=i);}
	int operator	++()	{return (++currsrcline);}
	int operator	++(int )	{return (currsrcline++);}

	S&		Split(int);

}	linesplits={{0,"Internal",0},10,1};


#undef	EmitSysErr
void	EmitSysErrM(char* fmt,...)
{
	if (UIDlistfile)
	{
		fprintf(UIDlistfile,"#endif\n");
		fclose(UIDlistfile);
	}
	va_list	marker;
	va_start(marker,fmt);
	printf("Error : "  " %s(%i)\n",
				linesplits[linesplits],linesplits+linesplits);				
	vprintf(fmt,marker);
	printf("\n");
	if (!Flag_On_SysErr)
		getchar();
	else
	{
		FILE* fil=fopen(Flag_On_SysErr,"wt");
		fprintf(fil,"..\\%s(%i):",linesplits[linesplits],linesplits+linesplits);
		vfprintf(fil,fmt,marker);
		fprintf(fil,"\n");
		fclose(fil);
	}
	exit(10);
}

void	EmitWarningM(char* fmt,...)
{
	va_list	marker;
	va_start(marker,fmt);
	printf("Warning: "  " %s(%i):",
				linesplits[linesplits],linesplits+linesplits);				
	vprintf(fmt,marker);
	printf("\n");
}

#define	EmitSysErr		printf("Source line: " __FILE__ "(%i)\n", __LINE__ ),EmitSysErrM
#define	EmitWarning		printf("Source line: " __FILE__ "(%i)\n", __LINE__ ),EmitWarningM

	
char*	FLineSplits::operator	[]	(int i)
{
	return	Split(i).filename;
}

int	FLineSplits::operator	+	(int i)
{
	S& s=Split(i);
	return	(i-s.srclinenum+s.filelinenum);
}
FLineSplits::S&	FLineSplits::Split(int i)
{
	int	split;
	for (split=nextsplit;i<splits[split].srclinenum;split--)
	{}
	return	splits[split];
}

int	FLineSplits::Push(char* name)
{
	linestack[nextstack++]=nextsplit;
	S& split=splits[nextsplit++];
	split.srclinenum=currsrcline;
	split.filename=namebuffer+nextcharb;
	split.filelinenum=0;
	while (name[0])
		namebuffer[nextcharb++]=*name++;
	namebuffer[nextcharb++]=0;
	splits[nextsplit].srclinenum=0x7fffffff;
	if (nextcharb>=NAMEBUFFERSIZE) EmitSysErr("Exceeded pathnames space (10K)");
	if (nextsplit>=SPLITSSIZE) EmitSysErr("Exceeded #include splits space (2K)");
	return currsrcline;
}

int	FLineSplits::Pop()
{
	int splitnum=linestack[--nextstack];
	if (splitnum)
	{
		S& split=splits[nextsplit++];
		split.srclinenum=currsrcline;
		split.filename=splits[splitnum-1].filename;
		split.filelinenum=
				splits[splitnum-1].filelinenum
				-splits[splitnum-1].srclinenum
				+splits[splitnum].srclinenum;
	}
	splits[nextsplit].srclinenum=0x7fffffff;
	if (nextsplit>NAMEBUFFERSIZE) EmitSysErr("Exceeded #include splits space (2K)");
	return currsrcline;
}
int	FLineSplits::OverName(char* name)
{
	S& split=splits[nextsplit];
	split.srclinenum=currsrcline;
	split.filename=namebuffer+nextcharb;
	split.filelinenum=0;
	strcpy(namebuffer+nextcharb,name);
	return currsrcline;
}





struct
{
	UFILE*	openhandle;
	char*	dirname;
	int		dirnum;
}	Battle_Dirs[256]={{0,0,0}};

struct	RecurseChk;
struct	RecurseChk
{
	void* v1;
	static 	RecurseChk*	base;
	RecurseChk*	next;
	RecurseChk(void* v)
		{next=base;v1=v;base=this;}
	~RecurseChk()
		{RecurseChk** s=&base;while (*s!=this) s=&s[0]->next;*s=next;}
	operator int()
		{RecurseChk* s=next;while (s && s->v1!=v1) s=s->next;return(!s);}
}*	RecurseChk::base=NULL;
#define	RECURSECHK		RecurseChk recursechk(this);if(recursechk)

#define	Assert(expr)	((expr)?((void)0):(EmitSysErr("Assert failed: " #expr),((void)0)))
#define	NAssert(expr)	((expr)?(EmitSysErr("Assert succeeded: " #expr),((void)0)):((void)0))

struct	TokenInit
{
	char*	tokentext;
	UsageType	usage;
	TokenCode	tokencode;
	Defined		defined;
};

typedef struct	DataInst	*DataRef;

struct	TokenName:public	TokenInit
{
	int			srcfline;			
	DataRef		instance;

	string	TokenText();
	TokenName()
	{
		tokencode=T_unknown;
		instance=NULL;
	}
void	SaveTxt(ufile	ofile,int	depth);
};

string	itsanint="<integer value>";
string	itsaseq="<sequence>";
string	itsanono="<no name>";


	string	TokenName::TokenText()
	{
		if (this==NULL)			return(itsanono);
		if (tokentext)			return(tokentext);
		if (tokencode==T_int)	return(itsanint);
		return(itsaseq);
	}
#define	ACCEPTCASELIST							   						\
			case	T_3dsref:	case	T_mainprog:						\
			case	T_bfsave:	case	T_itemgrp:	case	T_gndgrp:	\
			case	T_itemS:	case	T_itemG:	case	T_itemA:	\
			case	T_target:	case	T_pos:		case	T_abs:		\
			case	T_inwing:	case	T_inform:	case	T_leader:	\
			case	T_skill:	case	T_morale:	case	T_character:\
			case	T_x:		case	T_y:		case	T_z:		\
			case	T_enum:		case	T_UIDband:	case	T_briefID:	\
			case	T_type:		case	T_duty:		case	T_form:		\
			case	T_angle:	case	T_bearing:	case	T_asimuth:	\
			case	T_hdg:		case	T_pitch:	case	T_roll:		\
			case	T_setUID:	case	T_setval:						\
			case	T_random:	case	T_select:	case	T_list:		\
			case	T_airgrp:	case	T_route:						\
			case	T_waypoint:	case	T_vel:		case	T_paintscheme:\
			case	T_rel:		case	T_att:		case	T_attacker:	\
			case	T_damage:	case	T_squadron:	case	T_home:		\
			case	T_nation:	case	T_shape:	case	T_follower:	\
			case	T_move:		case	T_wpact:						\
			case	T_start:	case	T_window:	case	T_event:	\
			case	T_hours:	case	T_mins:		case	T_secs:		\
			case	T_range:	case	T_count:	case	T_bombs:	\
			case	T_icpt:		case	T_rangepc:						\
			case	T_comment:	case	T_name:		case	T_family:	\
			case	T_applyac:	case	T_applyelt:	case	T_applyflight:	\
			case	T_applygroup:	case	T_applywave:	\

char	*whitechars=" \t",
		*endchars=" \n\t" "<{([)}>],;+=:*@?";
TokenInit	fixedtokens[]=
	{
		{"{",U_punctuation,T_brktopen},
		{"(",U_punctuation,T_brktopen},
		{"[",U_punctuation,T_brktopen},
		{"<",U_punctuation,T_brktopen},
		{"}",U_punctuation,T_brktclose},
		{")",U_punctuation,T_brktclose},
		{"]",U_punctuation,T_brktclose},
		{">",U_punctuation,T_brktclose},
		{",",U_punctuation,T_comma},
		{";",U_punctuation,T_comma},
		{"+",U_punctuation,T_comma},
		{"=",U_punctuation,T_equals},
		{":",U_punctuation,T_equals},
		{"*",U_punctuation,T_times},
		{"@",U_punctuation,T_times},
		{"?",U_punctuation,T_question},

		{"BattleField",U_typename,T_bfsave},
		{"ItemGroup",U_typename,T_itemgrp},
		{"GroundGroup",U_typename,T_gndgrp},
		{"GroundForm",U_typename,T_gndgrp},
		{"AirGroup",U_typename,T_airgrp},
		{"AirForm",U_typename,T_airgrp},
		{"Route",U_typename,T_route},
		{"SimpleItem",U_typename,T_itemS},
		{"Item",U_typename,T_itemS},
		{"GroundItem",U_typename,T_itemG},
		{"MobileItem",U_typename,T_itemG},
		{"Aircraft",U_typename,T_itemA},
		{"AirItem",U_typename,T_itemA},
		{"Target",U_typename,T_target},
		{"Leader",U_typename,T_leader},
		{"Follower",U_typename,T_follower},
		{"WayPoint",U_typename,T_waypoint},
		{"Posn",U_typename,T_pos},
		{"Position",U_typename,T_pos},
		{"Abs",U_typename,T_abs},
		{"Rel",U_typename,T_rel},
		{"Attitude",U_typename,T_att},
		{"NumInWing",U_typename,T_inwing},
		{"NumInForm",U_typename,T_inform},
		{"Damage",U_typename,T_damage},
		{"Level",U_typename,T_level},
		{"Vel",U_typename,T_vel},
		{"X",U_typename,T_x},
		{"Y",U_typename,T_y},
		{"Z",U_typename,T_z},
		{"UIDBand",U_typename,T_UIDband},
		{"SetUID",U_typename,T_setUID},
		{"BriefID",U_typename,T_briefID},
		{"Side",U_typename,T_nation},
		{"Shape",U_typename,T_shape},
		{"Type",U_typename,T_type},
		{"Duty",U_typename,T_duty},
		{"Formation",U_typename,T_form},
		{"MoveCode",U_typename,T_move},
		{"Action",U_typename,T_wpact},
		{"Angle",U_typename,T_angle},
		{"Heading",U_typename,T_hdg},
		{"Pitch",U_typename,T_pitch},
		{"Roll",U_typename,T_roll},
		{"Asimuth",U_typename,T_asimuth},
		{"Bearing",U_typename,T_bearing},
		{"Range",U_typename,T_range},
		{"FileName",U_typename,T_fname},
		{"#INCLUDE",U_typename,T_include},
		{"Int",U_typename,T_count},
		{"Count",U_typename,T_count},
		{"Setval",U_typename,T_setval},
		{"Event",U_typename,T_event},
		{"Start",U_typename,T_start},
		{"Time",U_typename,T_start},
		{"StartTime",U_typename,T_start},
		{"Window",U_typename,T_window},
		{"WindowTime",U_typename,T_window},
		{"H",U_typename,T_hours},
		{"Hours",U_typename,T_hours},
		{"M",U_typename,T_mins},
		{"Mins",U_typename,T_mins},
		{"S",U_typename,T_secs},
		{"Secs",U_typename,T_secs},
		{"Skill",U_typename,T_skill},
		{"Morale",U_typename,T_morale},
		{"Character",U_typename,T_character},
		{"Style",U_typename,T_character},
		{"Random",U_typename,T_random},
		{"Select",U_typename,T_select},
		{"Intercept",U_typename,T_icpt},
		{"RangePercent",U_typename,T_rangepc},
		{"List",U_typename,T_list},
		{"PaintScheme",U_typename,T_paintscheme},
		{"Squadron",U_typename,T_squadron},
		{"Home",U_typename,T_home},
		{"Attacker",U_typename,T_attacker},
		{"Bombs",U_typename,T_bombs},
		{"Comment",U_typename,T_comment},
		{"Title",U_typename,T_name},
		{"Family",U_typename,T_family},
		{"ApplyAC",U_typename,T_applyac},
		{"ApplyElt",U_typename,T_applyelt},
		{"ApplyFlight",U_typename,T_applyflight},
		{"ApplyGroup",U_typename,T_applygroup},
		{"ApplyWave",U_typename,T_applywave},

		{"enum",U_typename,T_enum},
		{"const",U_value,T_enum},

		{"Named",U_typename,T_named},
		{"object",U_typename,T_object},
		{"Vertex",U_typename,T_vertex},
		{"Vertices",U_typename,T_vertex},
		{"Face",U_typename,T_face},
		{"Faces",U_typename,T_face},
		{"A",U_typename,T_a},
		{"B",U_typename,T_b},
		{"C",U_typename,T_c},
		{"Mtl",U_typename,T_mtl},
		{"Material",U_typename,T_mtl},

		{"",U_punctuation,T_unknown}
	};
DataInst*	toplevel_bfsave			(file	ifile,TokenName	*pvalue);
DataInst*	toplevel_itemgrp		(file	ifile,TokenName	*type);
DataInst*	toplevel_gndgrp			(file	ifile,TokenName	*value);
DataInst*	toplevel_airgrp			(file	ifile,TokenName	*value);
DataInst*	toplevel_route			(file	ifile,TokenName	*value);
DataInst*	toplevel_itemS			(file	ifile,TokenName	*value);
DataInst*	toplevel_itemG			(file	ifile,TokenName	*value);
DataInst*	toplevel_itemA			(file	ifile,TokenName	*value);
DataInst*	toplevel_itemU			(file	ifile,TokenName	*value);
DataInst*	toplevel_waypoint		(file	ifile,TokenName	*value);
DataInst*	toplevel_pos			(file	ifile,TokenName	*value);
DataInst*	toplevel_abs			(file	ifile,TokenName	*value);
DataInst*	toplevel_rel			(file	ifile,TokenName	*value);
DataInst*	toplevel_att			(file	ifile,TokenName	*value);
DataInst*	toplevel_inwing			(file	ifile,TokenName	*value);
DataInst*	toplevel_inform			(file	ifile,TokenName	*value);
DataInst*	toplevel_skill			(file	ifile,TokenName	*value);
DataInst*	toplevel_morale			(file	ifile,TokenName	*value);
DataInst*	toplevel_character		(file	ifile,TokenName	*value);
DataInst*	toplevel_damage			(file	ifile,TokenName	*value);
DataInst*	toplevel_level			(file	ifile,TokenName	*value);
DataInst*	toplevel_x				(file	ifile,TokenName	*value);
DataInst*	toplevel_y				(file	ifile,TokenName	*value);
DataInst*	toplevel_z				(file	ifile,TokenName	*value);
DataInst*	toplevel_vel			(file	ifile,TokenName	*pvalue);
DataInst*	toplevel_range			(file	ifile,TokenName	*pvalue);
DataInst*	toplevel_count			(file	ifile,TokenName	*pvalue);
DataInst*	toplevel_UIDband		(file	ifile,TokenName	*value);
DataInst*	toplevel_briefID		(file	ifile,TokenName	*value);
DataInst*	toplevel_nation			(file	ifile,TokenName	*value);
DataInst*	toplevel_shape			(file	ifile,TokenName	*value);
DataInst*	toplevel_type			(file	ifile,TokenName	*value);
DataInst*	toplevel_duty			(file	ifile,TokenName	*value);
DataInst*	toplevel_form			(file	ifile,TokenName	*value);
DataInst*	toplevel_move			(file	ifile,TokenName	*value);
DataInst*	toplevel_wpact			(file	ifile,TokenName	*value);
DataInst*	toplevel_apply			(file	ifile,TokenName	*value,TokenCode);


DataInst*	toplevel_bearing		(file	ifile,TokenName	*value);
DataInst*	toplevel_pitch			(file	ifile,TokenName	*value);
DataInst*	toplevel_roll			(file	ifile,TokenName	*value);
DataInst*	toplevel_fname			(TokenName*&evalue,TokenName	*pvalue);
DataInst*	toplevel_event			(file	ifile,TokenName	*value);
DataInst*	numeric_event			(file	ifile,TokenName	*value);
DataInst*	toplevel_enumval		(file	ifile,TokenName	*value,TokenCode);
DataInst*	toplevel_enumorint		(file	ifile,TokenName	*value,TokenCode);
DataInst*	toplevel_enumorangle	(file	ifile,TokenName	*value,TokenCode);
DataInst*	toplevel_text			(file	ifile,TokenName	*value,TokenCode);
DataInst*	toplevel_time			(file	ifile,TokenName	*value,TokenCode);
DataInst*	toplevel_hours			(file	ifile,TokenName	*value);
DataInst*	toplevel_mins			(file	ifile,TokenName	*value);
DataInst*	toplevel_secs			(file	ifile,TokenName	*value);
DataInst*	toplevel_bombs			(file	ifile,TokenName	*value);
DataInst*	itemlevel_setUID		(file	ifile,TokenName	*value);
DataInst*	toplevel_rangepc		(file	ifile,TokenName	*pvalue);
DataInst*	toplevel_target			(file	ifile,TokenName	*pvalue,TokenCode tokencode);
DataInst*	toplevel_leader			(file	ifile,TokenName	*pvalue);
DataInst*	toplevel_follower		(file	ifile,TokenName	*pvalue);
DataInst*	toplevel_attacker		(file	ifile,TokenName	*pvalue);
DataInst*	toplevel_home			(file	ifile,TokenName	*pvalue);
DataInst*	toplevel_paintscheme	(file	ifile,TokenName	*pvalue);
DataInst*	toplevel_squadron		(file	ifile,TokenName	*pvalue);
ufile	writefile(char*	name,char mode,char* dirname=NULL);
void	studiointerpreter(file	ifile);
struct ChainInst;

struct	Coordinates
{
	int 	x, y, z;
};

struct	Connections
{
	int		a, b, c;
};

char	wordbuff[256]={0};
char	fbuff[10]="fault   ";

TokenCode	parentcode;

char*	getcodename(TokenCode code)
{
 	switch (code)
	{
	case T_sortentry:	return("sortentry");
	case T_unknown:		return("unknown");
	case T_brktopen:	return("brkt(open");
	case T_brktclose:	return("brkt)close");
	case T_comma:		return("comma(,)");
	case T_equals:		return("equals(=)");
	case T_times:		return("times(*)");
	case T_question:	return("question(?)");
	case T_int:			return("int");
	case T_nint:		return("negint");
	case T_byte:		return("byte");
	case T_word:		return("word");
	case T_long:		return("long");
	case T_nbyte:		return("nbyte");
	case T_nword:		return("nword");
	case T_nlong:		return("nlong");
	case T_count:		return("count");
	case T_include:		return("include");
	case T_3dsref:		return("3dsref");
	case T_mainprog:	return("mainprog");
	case T_bfsave:		return("bfsave");
	case T_itemgrp:		return("itemgrp");
	case T_gndgrp:		return("gndgrp");
	case T_airgrp:		return("airgrp");
	case T_route:		return("route");
	case T_itemS:		return("itemS");
	case T_itemG:		return("itemG");
	case T_itemA:		return("itemA");
	case T_waypoint:	return("waypoint");
	case T_target:		return("target");
	case T_attacker:		return("attacker");
	case T_pos:			return("pos");
	case T_abs:			return("abs");
	case T_rel:			return("rel");
	case T_att:			return("att");
	case T_inwing:		return("inwing");
	case T_inform:		return("inform");
	case T_damage:		return("damage");
	case T_level:		return("level");
	case T_skill:		return("skill");
	case T_morale:		return("morale");
	case T_character:		return("character");
	case T_x:			return("x");
	case T_y:			return("y");
	case T_z:			return("z");
	case T_enum:		return("enum");
	case T_UIDband:		return("UIDband");
	case T_briefID:		return("briefID");
	case T_nation:		return("nation");
	case T_shape:		return("shape");
	case T_bombs:		return("bombs");
	case T_type:		return("type");
	case T_duty:		return("duty");
	case T_form:		return("form");
	case T_move:		return("move");
	case T_wpact:		return("wpact");
	case T_angle:		return("angle");
	case T_bearing:		return("bearing");
	case T_asimuth:		return("asimuth");
	case T_range:		return("range");
	case T_hdg:			return("hdg");
	case T_pitch:		return("pitch");
	case T_roll:		return("roll");
	case T_fname:		return("fname");
	case T_setUID:		return("setUID");
	case T_setval:		return("setval");
	case T_random:		return("random");
	case T_select:		return("select");
	case T_repeat:		return("repeat");
	case T_linklist:	return("linklist");
	case T_everything:	return("everything");
	case T_event:		return("Event");
	case T_start:		return("StartTime");
	case T_window:		return("WindowTime");
	case T_hours:		return("Hours");
	case T_mins:		return("Mins");
	case T_secs:		return("Secs");
	case T_named:		return("Named");
	case T_object:		return("Object");
	case T_vertex:		return("Vertex");
	case T_face:		return("Face");
	case T_a:	  		return("A");
	case T_b:			return("B");
	case T_c:			return("C");
	case T_mtl:			return("Material");
	case T_icpt:		return("Intercept");
	case T_rangepc:		return("Range%");
	case T_leader:		return("Leader");
	case T_follower:	return("Follower");
	case T_list:		return("List");
	case T_vel:			return("Vel");
	case T_paintscheme:	return("Paint");
	case T_squadron:	return("Squad");
	case T_name:	return("Title");
	case T_comment:	return("Comment");
	case T_family:	return("Family");
	}
	fbuff[6]=code/10+'0';
	fbuff[7]=code%10+'0';
	return(fbuff);
}
Bool	findspelling(char*	newname,TokenName*	&newtoken);

void	sayout(ufile	ofile,int	depth,char* rtype,TokenCode tokencode,char* anytext,Defined defined)
{

	TokenName*	tmptoken=NULL;
	if (defined==D_used)
	{
			findspelling(anytext,tmptoken);
			filenestlevel=1;
			printf("Undefined: %s. From %s(%i) Type: %s\n",
					anytext,linesplits[tmptoken->srcfline],linesplits+tmptoken->srcfline,getcodename(tokencode)
					);
	}
	if (ofile)
	{
		int i=0;
		while (i<depth)	fputc(wordbuff[i++],ofile);
		fprintf(ofile,"%-16s (%-8s) \"%s\"",rtype,getcodename(tokencode),anytext);
		if (tmptoken)
			fprintf(ofile,"		<-NOT DEFINED!\n");
		else
			fprintf(ofile,"\n");
}	}

void	sayout(ufile	ofile,int	depth,char* rtype,TokenCode tokencode,int anytext,Defined defined)
{
	if (defined==D_used)
	{
	}
	if (ofile)
	{
		int i=0;
		while (i<depth)	fputc(wordbuff[i++],ofile);
		fprintf(ofile,"%-16s (%-8s) =%00i 0x%04x",rtype,getcodename(tokencode),anytext,anytext);
		if (defined==D_used)
			fprintf(ofile,"		<-NOT DEFINED!\n");
		else
			fprintf(ofile,"\n");
}	}

struct	DataInst
{
	TokenName*	tokentext;
	string	TokenText()	{if (tokentext) return tokentext->TokenText(); else return NULL;}
	Defined	Defined()	{if (tokentext) return tokentext->defined; else return D_defused;}
	TokenCode	tokencode;
virtual	void	SaveTxt(ufile	ofile,int depth)=0;
virtual	void	PreSave(ufile	ofile,int depth)=0;
virtual void	PreSave2(ufile	ofile,int depth)=0;
virtual	void	SaveBin(ufile	ofile,int depth)=0;
virtual	DataInst*	FindNode(TokenCode	t,int	level)=0;
virtual	DataInst&	operator=(DataInst &src)=0;
};

struct	NoValInst:public	DataInst
{
	NoValInst()	{};
	DataInst&	operator=(DataInst &src)
	{	return(NoValInst&) (DataInst::operator =(src));}
	void	SaveTxt(ufile	ofile,int depth)
	{sayout(ofile,depth,"Simple Data",tokencode,TokenText(),Defined());}
	void	PreSave(ufile	,int )	{;}
	void	PreSave2(ufile	,int )	{;}
	void	SaveBin(ufile	,int )	{;}
	DataInst*	FindNode(TokenCode	t,int	level);
};
struct	FNameInst:public	DataInst
{
	TokenName*	filenumtext;
	DataInst*	filenumber;
	FNameInst()	{};
	DataInst&	operator=(DataInst &src)
	{	return(NoValInst&) (DataInst::operator =(src));}
	void	SaveTxt(ufile	ofile,int depth);
	void	PreSave(ufile	,int )	{;}
	virtual	DataInst*	FindNode(TokenCode	t,int	level)	{return(NULL);}
	void	PreSave2(ufile	,int );
	void	SaveBin(ufile	,int )	{;}
};
struct	IntegerInst:public	DataInst
{
	int	value;
	IntegerInst()	{tokencode=T_int;value=-1;tokentext=NULL;}
	void	SaveTxt(ufile	ofile,int depth);
DataInst&	operator=(DataInst &src)
	{return(operator=((IntegerInst&) src));}
IntegerInst&	operator=(IntegerInst &src);
	void	PreSave(ufile	,int )	{;}
	void	PreSave2(ufile	,int )	{;}
	void	SaveBin(ufile	ofile,int );
	DataInst*	FindNode(TokenCode	t,int	level);
};
struct	StringInst:public	DataInst
{
	StringInst(TokenCode c,TokenName* t)	{tokencode=c;tokentext=t;}
	void	SaveTxt(ufile	ofile,int depth);
DataInst&	operator=(DataInst &src)
	{return(operator=((StringInst&) src));}
StringInst&	operator=(StringInst &src);
	void	PreSave(ufile	,int )	{;}
	void	PreSave2(ufile	,int )	{;}
	void	SaveBin(ufile	ofile,int );
	DataInst*	FindNode(TokenCode	t,int	level);
};

struct	LinkInst;
struct	LinkInst:public	DataInst
{
	DataRef		dataref;
	LinkInst	*sibling;
	LinkInst()
	{
		tokencode=T_linklist;tokentext=NULL;
		dataref=NULL;sibling=NULL;
	}
	void	SaveTxt(ufile	ofile,int depth);

DataInst&	operator=(DataInst &src)
	{return(operator=((LinkInst&) src));}
	LinkInst&	operator=(LinkInst &src);
	void	PreSave(ufile	ofile,int depth);
	void	PreSave2(ufile	ofile,int	depth);
	DataInst*	FindNode(TokenCode	t,int	level);
	void	SaveBin(ufile	ofile,int depth);
};

struct ChainInst:public DataInst
{
	DataRef		dataref;
	ChainInst (TokenCode T)
	{
		tokencode=T;
		dataref=NULL;
		tokentext=NULL;
	}
	void	SaveTxt(ufile	ofile,int depth);
DataInst&	operator=(DataInst &src)
	{return(operator=((ChainInst&) src));}
	ChainInst&	operator=(ChainInst &src);
	void	PreSave(ufile	ofile,int depth);
	void	PreSave2(ufile	ofile,int	depth);
	DataInst*	FindNode(TokenCode	t,int	level);
	void	SaveBin(ufile	ofile,int depth);

};

	void	LinkInst::PreSave(ufile	ofile,int depth)
	{
		LinkInst*	This=this;
		do{
			if	(This->dataref)
					This->dataref->PreSave(ofile,depth+1);

		}while ((This=This->sibling)!=NULL);
	}

	void	ChainInst::PreSave(ufile	ofile,int depth)
	{if (	(tokencode!=T_linklist)
		 && (tokencode!=T_nint)
		 && (tokencode!=T_int)	)

		if (	(tokencode == T_target)
			)
		{
			DataInst	*tmpptr,*lookptr;
			LinkInst	*tmplink;
			ChainInst	*tmpchain;
			lookptr = dataref;
			if 		(lookptr->tokencode==T_airgrp)
				lookptr = lookptr->FindNode(T_itemA,5);
			elseif 	(lookptr->tokencode==T_gndgrp)
				lookptr = lookptr->FindNode(T_itemG,5);
			if (lookptr==NULL)
			{
				EmitSysErr("No mobile items in group??");
			}
			tmpptr = lookptr->FindNode(T_setUID,3);
			if (tmpptr == NULL)
			{
				TokenCode	tmptoken;
				switch(lookptr->tokencode)
				{
				case T_itemA:
				case T_itemG:
				case T_itemS:
				case T_waypoint:
				{
					TokenName 	*newtoken;
					char		buffer[10];

					tmpchain = (ChainInst*) lookptr;
					tmplink = (LinkInst*) tmpchain->dataref;
					Assert(tmplink->tokencode == T_linklist);

					while(tmplink->sibling)
						tmplink = tmplink->sibling;

					tmplink = (LinkInst*)
						(tmplink->sibling = new LinkInst);

					Assert(tmplink&&"memory!");

					strcpy(wordbuff,"UI_");
					strcat(wordbuff,ltoa(newuidcount,buffer,10));

					findspelling(wordbuff,newtoken);

					tmplink->dataref = 
						newtoken->instance = itemlevel_setUID(NULL,newtoken);

					newtoken->defined=D_defined;
					newtoken->usage=U_structrtn;
					newtoken->tokencode=T_setUID;

					newuidcount = newuidcount + 1;
					dataref=tmplink->dataref;
				}
				break;
				case T_setUID:
				break;
				}
			}
			else
				dataref = tmpptr;
		}
		elseif
			(dataref)
				dataref->PreSave(ofile,depth+1);
	}

void	LinkInst::PreSave2(ufile	ofile,int	depth)
{
	LinkInst	*This = this;
	int			uidindex;
	int			count;
	ChainInst	*setuidnode, *uidbandnode;
	int			uidval;

	do
	{
		setuidnode = (ChainInst*) This->dataref;

		if (	(setuidnode)
			&&	(setuidnode->tokencode == T_setUID)
			&&	(setuidnode->dataref->tokencode == T_int)
			&&	(((IntegerInst*) setuidnode->dataref)->value == -1))
		{
			setuidnode->tokentext->defined=D_defused;
			uidbandnode = (ChainInst*) this->FindNode(T_UIDband,5);

			if (uidbandnode)
				uidval= ((IntegerInst*) uidbandnode->dataref)->value;
			else
			{
				switch(parentcode)
				{
				default_neverreferenced;
				case T_itemA:
					uidval = RealAcBAND;
				break;
				case T_itemG:
					uidval = BritMobileBAND;
				break;
				case T_itemS:
					uidval = NeutMiscBAND;
				break;
				case T_waypoint:
					uidval = WayPointBAND;
				break;
				}
			}

			uidindex = -1;
			count = 0;

			while(count < uidtablesize)
			{
				if (uidtable1[count] == uidval)
				{
					uidindex = count;
					break;
				}

				count = count + 1;
			}

			if (uidindex == -1)
				EmitSysErr("UIDband %1 not known!",uidval);

			if (uidtable2[uidindex] < uidtable1[uidindex])
				EmitSysErr("UIDband full! Number %x",uidval);

			((IntegerInst*) setuidnode->dataref)->value = uidtable2[uidindex];
			if (UIDlistfile)
				fprintf(UIDlistfile,"		%s=0x%04x,\n",setuidnode->TokenText(),uidtable2[uidindex]);
			uidtable2[uidindex]--;
		}
		else
		if	(This->dataref)
				This->dataref->PreSave2(ofile,depth+1);

	}while ((This=This->sibling)!=NULL);
}
	void	ChainInst::PreSave2(ufile	ofile,int	depth)
	{
		if (	(tokencode == T_itemA)
			||	(tokencode == T_itemG)
			||	(tokencode == T_itemS)
			||	(tokencode == T_waypoint))
			parentcode = tokencode;
		else
		if (	tokencode == T_setUID
			&&	(dataref->tokencode == T_int)
			&& 	(((IntegerInst*) dataref)->value == -1)
			)
			tokentext->defined=D_used;
		if (dataref)
			dataref->PreSave2(ofile,depth+1);
	}

void	FNameInst::PreSave2(ufile	,int )
{
	IntegerInst	*tmp=(IntegerInst*)filenumber;
	if (tmp)
	{

		int i=tmp->value>>8;
		if (++Battle_Dirs[i].dirnum>255)
			EmitSysErr("Too many files in directory: %s",Battle_Dirs[i].dirname);
		tmp->value+=Battle_Dirs[i].dirnum;
		char*	s1=TokenText();
		if (*s1<='\"')	s1++;
		char*	s2=s1;
		while (*s2>'\"')	s2++;
		*s2=0;
		if (filenumtext)
			fprintf(Battle_Dirs[i].openhandle,"\t%s\t%s\n",
				s1,filenumtext->tokentext);
		else
			fprintf(Battle_Dirs[i].openhandle,"\t%s\n",
				s1);
}	}

	void	FNameInst::SaveTxt(ufile	ofile,int depth)
	{
		RECURSECHK
		{
			sayout(ofile,depth,"File Name",tokencode,TokenText(),Defined());
			string s=TokenText();
			while (*s && *s!='.' && *s!='\\') s++;
			if (s-TokenText()>8)
			{
				s=TokenText();
				printf("File name truncated. %s --> %c%c%c%c%c%c%c%c (%s)\n",
					s,s[0],s[1],s[2],s[3],s[4],s[5],s[6],s[7],filenumtext->TokenText());
			}

			sayout(ofile,depth,"File Equate",tokencode,filenumtext->TokenText(),Defined());
			if (filenumber)
				filenumber->SaveTxt(ofile,depth+1);
		}
	}

	void	IntegerInst::SaveTxt(ufile	ofile,int depth)
	{
		RECURSECHK
		{
			if (tokencode==T_int)
				sayout(ofile,depth,"Integer Data",tokencode,value,Defined());
	 		elseif (tokencode==T_nint)
				sayout(ofile,depth,"Integer Data",tokencode,-value,Defined());
	 		else
				sayout(ofile,depth,"Integer Bad!",tokencode,value,Defined());
	}	}

	void	StringInst::SaveTxt(ufile	ofile,int depth)
	{
		RECURSECHK
		{
			if (tokencode==T_name || tokencode==T_comment || tokencode==T_family)
				sayout(ofile,depth,"String Data",tokencode,TokenText(),D_defused);
	 		else
				sayout(ofile,depth,"String bad!",tokencode,TokenText(),D_defused);
	}	}


	void	LinkInst::SaveTxt(ufile	ofile,int depth)
	{
		RECURSECHK
		{
			LinkInst*	This=this;
			do{
				if (This->tokencode==T_linklist)
					sayout(ofile,depth,"Link",This->tokencode,This->TokenText(),This->Defined());
				else
					sayout(ofile,depth,"Bad Link",This->tokencode,This->TokenText(),This->Defined());
				if (This->sibling)
					wordbuff[depth]='|';
				else
					wordbuff[depth]=' ';
				wordbuff[depth+1]=' ';
				if (This->dataref)
					This->dataref->SaveTxt(ofile,depth+1);
			}while ((This=This->sibling)!=NULL);
	}	}

	void	ChainInst::SaveTxt(ufile	ofile,int depth)
	{
		RECURSECHK
		{
			if (	(tokencode!=T_linklist)
			 && (tokencode!=T_nint)
			 && (tokencode!=T_int)	)
				sayout(ofile,depth,"Chain",tokencode,TokenText(),Defined());
			else
				sayout(ofile,depth,"Bad Chain",tokencode,TokenText(),Defined());
			wordbuff[depth]=' ';
			wordbuff[depth+1]=' ';
			if (dataref)
			dataref->SaveTxt(ofile,depth+1);
	}	}

	void	IntegerInst::SaveBin(ufile	ofile,int )
	{
		fputc(tokencode,ofile);
		fwrite(&value,4,1,ofile);
	}

	void	StringInst::SaveBin(ufile	ofile,int )
	{
		fputc(tokencode,ofile);
		char* txt=TokenText();
		int len=strlen(txt)-1;
		fputc(len,ofile);
		fwrite(txt+1,len,1,ofile);
	}


	void	LinkInst::SaveBin(ufile	ofile,int depth)
	{
	if (dataref)
		dataref->SaveBin(ofile,depth+1);
	if (sibling)
		sibling->SaveBin(ofile,depth);
	}

	DataInst*	ChainInst::FindNode(TokenCode	t,int	level)
	{
		if ((this != NULL) && (level > 0))
			if (tokencode == t)
				return(this);
			else
				return(dataref->FindNode(t,level-1));
		else
			return(NULL);
	}

	DataInst*	IntegerInst::FindNode(TokenCode	t,int	level)
	{
		if (	(tokencode == t)
			&&	(level != 0)	)
			return(this);
		else
			return(NULL);
	}

	DataInst*	StringInst::FindNode(TokenCode	t,int	level)
	{
		if (	(tokencode == t)
			&&	(level != 0)	)
			return(this);
		else
			return(NULL);
	}

	DataInst*	NoValInst::FindNode(TokenCode	t,int	level)
	{
		if (	(tokencode == t)
			&&	(level != 0)	)
			return(this);
		else
			return(NULL);
	}

	DataInst*	LinkInst::FindNode(TokenCode	t,int	level)
	{

		LinkInst	*This = this;

		while ((This != NULL) && (level > 0))
		{
			if (This->tokencode == t)
				return(This);
			else
			{
DataInst*		tmpptr = This->dataref->FindNode(t,level-1);

				if (tmpptr)
					return(tmpptr);
			}

			This = This->sibling;
		}
			
		return(NULL);
	}

LinkInst&	LinkInst::operator=(LinkInst &src)
	{
	dataref=src.dataref;sibling=src.sibling;
	return(LinkInst&) (DataInst::operator =(src));
	}

IntegerInst&	IntegerInst::operator=(IntegerInst &src)
	{
	value=src.value;
	return(IntegerInst&) (DataInst::operator =(src));
	}
StringInst&	StringInst::operator=(StringInst &src)
	{
	return(StringInst&) (DataInst::operator =(src));
	}

DataInst&	DataInst::operator=(DataInst &src)
	{
		if (src.tokentext)
			tokentext=src.tokentext;
		if (tokencode!=src.tokencode)
			EmitSysErr("Internal error - copying between different types!");
		return	(*this);
	}

ChainInst&	ChainInst::operator=(ChainInst &src)
	{
	dataref=src.dataref;
	return(ChainInst&) (DataInst::operator =(src));
	}
int		CountLinkInsts(LinkInst* ref)
{
int	i=0;
	while (ref)
	{
		if (ref->dataref)
			if (ref->dataref->tokencode==T_linklist)
				i+=CountLinkInsts((LinkInst*)	ref->dataref);
			elseif (	ref->dataref->tokencode!=T_fname
					&&	ref->dataref->tokencode!=T_level
					)
				i++;
			else;
		ref=ref->sibling;
	}
	return(i);
}

UFILE*		FindFileNameInBF(LinkInst*	ref)
{
	UFILE*	s;
	while (ref)
	{
		if (ref->dataref)
			if (ref->dataref->tokencode==T_linklist)
			{
				s=FindFileNameInBF((LinkInst*)	ref->dataref);
				if (s)	return(s);
			}
			elseif (ref->dataref->tokencode==T_bfsave)
			{
				s=FindFileNameInBF((LinkInst*)	ref->dataref);
				if (s)	return(s);
			}
			elseif (ref->dataref->tokencode==T_fname)
			{

				char* s1=ref->dataref->tokentext->tokentext;
				while (*s1<='\"')	s1++;
				char* s2=s1;
				while (*s2>'\"')	s2++;
				*s2=0;
				int dirnum=				((IntegerInst*)
									((FNameInst*)
									ref->dataref)
										->filenumber)
											->value;
				char* s3=Battle_Dirs[dirnum>>8].dirname;
				return(writefile(s1,'b',s3));
			}
			else;
		ref=ref->sibling;
	}
	return(NULL);
}

	void	ChainInst::SaveBin(ufile	ofile,int depth)
	{
		if (ofile)
			switch (tokencode)
			{
			ACCEPTCASELIST
				fputc(tokencode,ofile);
				if (dataref && dataref->tokencode==T_linklist)
				{
					fputc(T_linklist,ofile);
					fputc(CountLinkInsts((LinkInst*) dataref),ofile);
				}
				if (dataref)
					dataref->SaveBin(ofile,depth+1);
				else
					fputc(-1,ofile);
			break;
			case	T_fname:
			case	T_level:
			break;
			default:
				EmitSysErr("Not expecting that symbol in chain node: %s",getcodename(tokencode));
			}
		elseif (tokencode==T_everything)
			dataref->SaveBin(ofile,depth+1);
		elseif (tokencode==T_bfsave)
		{
			UFILE*		MyTmpFile=FindFileNameInBF((LinkInst*) dataref);
			if (MyTmpFile)
			{
					fprintf(MyTmpFile,"BATTLEFIELD %s\032\n",(string) (__DATE__));
					fputc(0,MyTmpFile);
					fputc(T_bfsave,MyTmpFile);
					fputc(T_linklist,MyTmpFile);
					fputc(CountLinkInsts((LinkInst*) dataref),MyTmpFile);
	
				dataref->SaveBin(MyTmpFile,depth+1);
				fclose(MyTmpFile);
			}
			else
				EmitSysErr("No filename in BFSave. The concept of partial BFs not implemented!");
		}
		else
			;
	}
class	LPair
{
LinkInst	*head,
			*tail;
public:
	LPair()
		{tail=head=new LinkInst;
		Assert(head&&"Memory!");}
	void Add(DataInst	*d)
		{
			tail->sibling=new LinkInst;
			tail=tail->sibling;
			tail->sibling=NULL;
			tail->dataref=d;
		}
ChainInst*
	Code(TokenCode T,TokenName *name)
		{
ChainInst*	tmp=new ChainInst(T);
			Assert(tmp&&"Memory!");
			tmp->tokentext=name;
			tmp->dataref=head->sibling;
			delete	head;
			head=NULL;
			tail=NULL;
			return(tmp);
		}
};

ChainInst	*treeroot=NULL;
LPair	 	treelist;

string	getword(file	ifile);
char*	safetext(char* oldtext);
file	readfile(char*	name)
{
	file	myfile=fopen(name,"rt");
	if (myfile==NULL)
	{
		if (	*(int*)name==*(int*)"BFIE"
			&&	*(int*)(name+4)==*(int*)"LDS\\")
		{
			char buff[100];
			strcpy(buff,Battle_Dirs[110].dirname);
			strcat(buff,name+7);
			myfile=fopen(buff,"rt");
			if (myfile==NULL)
				if (*(int*)buff==*(int*)"..\\g")
					myfile=fopen(buff+8,"rt");

			linesplits.Push(name);
		}
		if (myfile==NULL)
			EmitSysErr("Error opening file %s!",name);

	}
	else
		linesplits.Push(name);
	return(myfile);
}

char	filebuff[80];
int	fileend;
void	setwritefile(char* path)
{
	fileend=0;
	if (path==NULL)
	{
		filebuff[0]=0;
	}
	else
	{
		while (*path)	filebuff[fileend++]=*(path++);
		if (	(filebuff[fileend-1]!=':')
			&&	(filebuff[fileend-1]!='\\')	)
			filebuff[fileend++]='\\';
	}
}
ufile	writefile(char*	name,char mode,char* dirname)
{
	linesplits.OverName(name);
	if (dirname)
		setwritefile(dirname);
	int i=fileend;
	while (*name)
		filebuff[i++]=*(name++);
	filebuff[i++]=0;
	ufile	myfile=fopen(filebuff,mode);
	if (myfile==NULL)
		EmitSysErr("Error opening file!");
	return(myfile);
}
struct	TokenSpell:public	DataInst
{		
	TokenName*	spelling[256];

	TokenSpell()
	{
		tokencode=T_sortentry;
		tokentext=NULL;
		int i=256;
		while (i--)
			spelling[i]=NULL;
	}
DataInst&	operator=(DataInst&)
	{
		EmitSysErr("Can't copy TokeSpell records");
		return(*this);
	}
void	SaveTxt(ufile	ofile,int	depth)
	{
		int i=' '-1;
		while (++i<'~')
			if (spelling[i-' '])
			{	
			 	sayout(ofile,depth,(char*) (&i),tokencode,spelling[i-' ']->TokenText(),D_defused);
				spelling[i-' ']->SaveTxt(ofile,depth+1);
			}
	}

	void	PreSave(ufile	,int )
	{;}
	void	PreSave2(ufile	,int )
	{;}
	DataInst*	FindNode(TokenCode,int)
	{
		return(NULL);
	}
	void	SaveBin(ufile	,int )
	{
		EmitSysErr("Can't binary save the dictionary! Neat idea, though!");
	}

};
void	TokenName::SaveTxt(ufile	ofile,int	depth)
	{
		if (instance==NULL)
			sayout(ofile,depth,"<leaf>",tokencode,TokenText(),D_defused);
		else
			instance->SaveTxt(ofile,depth);
	}
TokenSpell	FirstSpell;
TokenName	statictoken;
IntegerInst	staticinteger;

Bool	testspelling(char*	newname,TokenName*	&newtoken)
{

TokenSpell	*spellhunt=&FirstSpell;
int			compcharnum=0;
UByte		compchar;
newtoken=NULL;
	compchar=newname[compcharnum];
	if ((compchar>='0')&&(compchar<='9'))
		return(FALSE);
	else
	{
		while  (	(compchar)
		   		&&	(spellhunt->spelling[compchar])
		   		&&	(spellhunt->spelling[compchar]->tokencode==T_sortentry)
				)
			{
				spellhunt=(TokenSpell*) spellhunt->spelling[compchar]->instance;
				compchar=newname[++compcharnum];
			}
	
		if (spellhunt->spelling[compchar]==NULL)
			return(FALSE);

int		fwdcharnum=compcharnum;
char	*targ=spellhunt->spelling[compchar]->tokentext;
		while (newname[fwdcharnum] && (newname[fwdcharnum]==targ[fwdcharnum]))
			fwdcharnum++;
		if (newname[fwdcharnum]==targ[fwdcharnum])
		{
			newtoken=spellhunt->spelling[compchar];
			return(TRUE);
		}
		return(FALSE);
	}
}

char*	safetext(char* oldtext)
{
 	if (oldtext!=wordbuff)
		return(oldtext);
char*
	retval=new char [strlen(oldtext)+1];
	Assert(retval&&"Memory!");
	strcpy(retval,oldtext);
	return(retval);
}

Bool	findspelling(char*	newname,TokenName*	&newtoken)
{

TokenSpell
	*spellhunt=&FirstSpell;
int	compcharnum=0;
UByte
	compchar=newname[0];
    if (compchar=='-' && newname[1] >='A')
	{
		TokenName* srctoken;
		if (testspelling(newname+1,srctoken)==FALSE)
			EmitSysErr("Expecting named int to negate, but got unknown %s",newname+1);

		DataInst* link=(DataInst*) srctoken->instance;
		while (link->tokencode==T_count)
			link=((LinkInst*)link)->dataref;

		if (link->tokencode!=T_nint	&& link->tokencode!=T_int)
			EmitSysErr("Expecting named int to negate, but %s is type %s",
				newname,getcodename(link->tokencode));
		{
			IntegerInst* src=(IntegerInst*)link;
		 	IntegerInst* trg=new IntegerInst;Assert(trg&&"memory!");
			*trg=*src;
			newtoken=&statictoken;
			statictoken.tokentext=newname;
			statictoken.usage=U_value;
			statictoken.defined=D_defined;
			statictoken.srcfline=linesplits;
			statictoken.instance=trg;
			if (src->tokencode==T_nint)
				statictoken.tokencode=
					trg->tokencode=T_int;
			else
				statictoken.tokencode=
					trg->tokencode=T_nint;
			return(TRUE);
		}
	}
	else
	if (((compchar>='0')&&(compchar<='9'))||(compchar=='-'))
	{
		newtoken=&statictoken;
		statictoken.tokentext=newname;
		statictoken.usage=U_value;
		statictoken.defined=D_defined;
		statictoken.srcfline=linesplits;
		statictoken.instance=new IntegerInst;Assert(statictoken.instance&&"memory!");

		if (compchar=='-')
		{
			statictoken.instance->tokencode=
				statictoken.tokencode=T_nint;
			compchar=*(++newname);
			if (!((compchar>='0')&&(compchar<='9')))
				EmitSysErr("Expecting digit after '-', but found %s",newname);
		}
		else
			statictoken.instance->tokencode=
				statictoken.tokencode=T_int;


int		base=(compchar=='0')?8:10;
		compcharnum=compchar-'0';
		compchar=*++newname;
		if ((compchar=='x')||(compchar=='X'))
		{
			base=16;
			compchar=*++newname;
		}
		while (compchar)
		{
			if ((compchar>'9') || (compchar<'0'))
				if (compchar<'A')
					EmitSysErr("Number not terminated correctly: %s",statictoken.tokentext);
				else
					compchar=(char) ((compchar&0x1f)+9);
			else
				compchar=(char) (compchar&0x0f);
			if (compchar>=base)
				EmitSysErr("Number not terminated correctly: %s",statictoken.tokentext);
			compcharnum=compcharnum*base+compchar;
			compchar=*++newname;
		}
		statictoken.tokentext=NULL;
		((IntegerInst*) statictoken.instance)->value=compcharnum;
		return(FALSE);
	}
	else
	{
		while  (	(compchar)
		   		&&	(spellhunt->spelling[compchar])
		   		&&	(spellhunt->spelling[compchar]->tokencode==T_sortentry)
				)
			{
				spellhunt=(TokenSpell*) spellhunt->spelling[compchar]->instance;
				compchar=newname[++compcharnum];
			}
	
		if (	(compchar==0)
			&&	(spellhunt->spelling[0])
			&&	(spellhunt->spelling[0]->tokentext[compcharnum]==0)
			)
		{
			newtoken=spellhunt->spelling[0];		
			return(TRUE);
		}
	
		if (spellhunt->spelling[compchar]==NULL)
		{
			newtoken=spellhunt->spelling[compchar]=new TokenName;Assert(newtoken&&"memory!");
			newtoken->tokentext=safetext(newname);
			newtoken->srcfline=linesplits;
			return(FALSE);
		}
	int	fwdcharnum=compcharnum;
	char	*targ=spellhunt->spelling[compchar]->tokentext;
		while (newname[fwdcharnum] && (newname[fwdcharnum]==targ[fwdcharnum]))
			fwdcharnum++;
		if (newname[fwdcharnum]==targ[fwdcharnum])
		{
			newtoken=spellhunt->spelling[compchar];
			return(TRUE);
		}
	UByte	oldspellingletter;
		do
		{
			compcharnum++;
	TokenSpell*
			newspellpage=new TokenSpell;	Assert(newspellpage&&"memory!");
			oldspellingletter=targ[compcharnum];
			newspellpage->spelling[oldspellingletter]=spellhunt->spelling[compchar];
			spellhunt->spelling[compchar]=new TokenName;	Assert(spellhunt->spelling[compchar]&&"memory!");
			spellhunt->spelling[compchar]->tokentext=safetext(newname);
			spellhunt->spelling[compchar]->tokencode=T_sortentry;
			spellhunt->spelling[compchar]->srcfline=0;
			spellhunt->spelling[compchar]->instance=newspellpage;

			spellhunt=newspellpage;
			compchar=newname[compcharnum];
		} while (compchar==oldspellingletter);

		spellhunt->spelling[compchar]=newtoken=new TokenName;	Assert(newtoken&&"memory!");
		spellhunt->spelling[compchar]->tokentext=safetext(newname);
		spellhunt->spelling[compchar]->tokencode=T_unknown;
		spellhunt->spelling[compchar]->srcfline=linesplits;

		return(FALSE);
	}
}

Bool	findspelling(file	ifile,TokenName*	&newtoken)
{
	return(findspelling(getword(ifile),newtoken));
}

void	addspelling(TokenInit tokentoadd)
{
TokenName	*newtoken;
	linesplits++;
	if (findspelling(tokentoadd.tokentext,newtoken))
		EmitSysErr("Already in dictionary: (%s) ",tokentoadd.tokentext);
	newtoken->usage=tokentoadd.usage;
	newtoken->tokencode=tokentoadd.tokencode;
	newtoken->defined=D_defined;
	newtoken->instance=NULL;
}

	
void	addfixedspellings()
{
TokenInit	*newtoken=fixedtokens;
	while (newtoken->tokentext[0])
		addspelling(*(newtoken++));
}

Bool	stripwhite(file	ifile)
{
char c;
	for(;;)
	{
		if (feof(ifile))	return (FALSE);
		c=(char) fgetc(ifile);
		if (feof(ifile))	return (FALSE);
		if (c=='/')
		{
			c='\n';
			while (fgetc(ifile)!=c)
				if (feof(ifile))	return (FALSE);
		}
string	p1=whitechars;
		if (c=='\n')
			linesplits++;
		else
			while ((c!=*p1) && *p1) p1++;
	breakif (*p1==0);
	}
 if (feof(ifile))	return (FALSE);
 ungetc(c,ifile);
 return(TRUE);
}

string	getword(file	ifile)
{
char c;
string
	myword=NULL;
	if (!stripwhite(ifile))
		return(NULL);
	else
	{
	 	c=(char) fgetc(ifile);
string 	outbuf=wordbuff;
		myword=outbuf;
string	p1=endchars;
		while ((c!=*p1) && *p1) p1++;	
		if (*p1)
		{
			*(outbuf++)=c;
			*outbuf=0;
			return (myword);
		}
		else
		{	
			for(;;)
			{
				*(outbuf++)=c;
				*outbuf=0;
				c=(char) fgetc(ifile);
				if (feof(ifile))	return (myword);
string			p1=endchars;
				while ((c!=*p1) && *p1) p1++;
			breakif (*p1);
			}
			ungetc(c,ifile);
			return (myword);
		}
	}
}

Bool	scantoword(file	ifile,UsageType	usage,TokenCode tokencode)
{
char*	nextword;
TokenName	*tokenname;
	while((nextword=getword(ifile))!=NULL)
	 	if (testspelling(nextword,tokenname))
			if (	(tokenname->usage==usage)
				&&	(tokenname->tokencode==tokencode)
				)
				return (TRUE);
	return (FALSE);
}

void	GetValue(file	ifile,TokenName* &type,TokenName* &newname,TokenName* &value,TokenName* &sep)
{
	findspelling(ifile,type);
	if (	(type->usage==U_value)
		||	(type->usage==U_structrtn)	)
	{
		value=type;
		newname=NULL;
		findspelling(getword(ifile),sep);
		if (	(sep->tokencode!=T_comma)
			&&	(sep->tokencode!=T_brktclose)	)
			EmitSysErr("Expecting '}' or ',' after uncast %s. Got %s!",
				type->TokenText(),sep->TokenText());
	}
	else
	if (type->usage!=U_typename)
		if (type->tokencode==T_unknown)
			EmitSysErr("Type name was expected. Encountered undefined %s",
				type->TokenText());
		elseif (type->tokencode==T_brktclose)
			EmitSysErr("Type name expected but got '}'. Empty braces not supported");
		elseif (type->tokencode==T_comma)
			EmitSysErr("Type name expected but got ','. Empty fields not supported");
		elseif (type->tokencode==T_brktopen)
		{
			value=sep=type;
			newname=NULL;
		}
		else
			EmitSysErr("Type name was expected, but encountered %s",
				type->TokenText());
	else
	{

		findspelling(ifile,newname);

		if (newname->tokencode==T_equals)
			EmitSysErr("Setval doesn't allow assignment!");

		if (newname->tokencode==T_brktopen)
		{
			value=sep=newname;
			newname=NULL;
		}
		else
		{
			findspelling(ifile,sep);
			if (	(sep->tokencode==T_brktclose)
				||	(sep->tokencode==T_comma)
				||	(sep->tokencode==T_times)
				)
			{
				value=newname;
				newname=NULL;
			}
			else
				EmitSysErr("Expression too complex in setval: encountered %s",newname->TokenText());
		}
	}
}
void	GetTypeAndValue(file	ifile,TokenName* &type,TokenName* &newname,TokenName* &value,TokenName* &sep)
{
	findspelling(ifile,type);
	if (	(type->usage==U_value)
		||	(type->usage==U_structrtn)	)
	{
		value=type;
		newname=NULL;
		findspelling(getword(ifile),sep);
		if (	(sep->tokencode!=T_comma)
			&&	(sep->tokencode!=T_brktclose)	)
			EmitSysErr("Expecting '}' or ',' after uncast %s. Got %s!",
				type->TokenText(),sep->TokenText());
	}
	else
	if (type->usage!=U_typename)
		if (type->tokencode==T_unknown)
			EmitSysErr("Type name was expected. Encountered undefined %s",
				type->TokenText());
		elseif (type->tokencode==T_brktclose)
			EmitSysErr("Type name expected but got '}'. Empty braces not supported");
		elseif (type->tokencode==T_comma)
			EmitSysErr("Type name expected but got ','. Empty fields not supported");
		else
			EmitSysErr("Type name was expected, but encountered %s",
				type->TokenText());
	else
	{

		findspelling(ifile,newname);

		if (newname->tokencode==T_equals)
			findspelling(ifile,newname);

		if (newname->tokencode==T_brktopen)
		{
			value=sep=newname;
			newname=NULL;
		}
		else
		{
			findspelling(ifile,sep);
			if (	(sep->tokencode==T_brktclose)
				||	(sep->tokencode==T_comma)
				||	(sep->tokencode==T_times)
				)
			{
				value=newname;
				newname=NULL;
			}
			elseif (sep->tokencode!=T_equals)
				EmitSysErr("Expecting one of '*},=' after %s %s, but found %s",
					type->TokenText(),
					newname->TokenText(),
					sep->TokenText());
			else
			{
				if (	(newname->tokencode!=T_unknown)
					&&	(newname->defined!=D_used)	)
					EmitSysErr("Symbol already defined in assignment: %s\n"
								"Previous definition: %s(%i)",
								newname->TokenText(),
								linesplits[newname->srcfline],linesplits+newname->srcfline);
				findspelling(ifile,value);
				if (value->tokencode==T_brktopen)
				{
					sep=value;
				}
				else
				{
					findspelling(ifile,sep);
					if (!(	(sep->tokencode==T_brktclose)
						 || (sep->tokencode==T_comma)
						 || (sep->tokencode==T_times)
						))
						EmitSysErr("Expecting ',' or '}' after %s. Got %s",
							value->TokenText(),sep->TokenText());
				}
			}
		}
	}
}

Bool	getlistseparator(file	ifile,TokenName	*sep)
{
	if (	(sep->tokencode==T_brktopen)
		||	(sep->tokencode==T_times)
		)
		findspelling(ifile,sep);
	if (sep->tokencode==T_brktclose)	return(TRUE);
	if (sep->tokencode!=T_comma)
		EmitSysErr("Expecting comma to separate fields, but got %s",
			sep->TokenText());
	return(FALSE);
}

DataInst*	initchainref(TokenName *pvalue,TokenCode	T)
{
		pvalue->instance=new ChainInst(T);	Assert(pvalue->instance&&"memory!");
		pvalue->instance->tokentext=pvalue;
		pvalue->instance->tokencode=
			pvalue->tokencode=T;
		pvalue->usage=U_structrtn;
		pvalue->defined=D_used;
		return(pvalue->instance);
}

void	setupnewnamereference(TokenName *newname,DataInst* &retval)
{
	if (newname && retval)
	{
		if (newname->instance)
		{
			if (newname->instance==retval)
				EmitSysErr("Simple self-reference by %s",
					newname->TokenText());
			if (newname->tokencode!=retval->tokencode)
				EmitSysErr("Forward reference type doesn't match this declaration: %s\n"
							"Forward referenced from %s(%i)",
							newname->TokenText(),linesplits[newname->srcfline],linesplits+newname->srcfline);
			*(newname->instance)=*retval;
			delete retval;
			retval=newname->instance;
			retval->tokentext=newname;
			newname->defined=D_defused;
			newname->srcfline=linesplits;
		}
		else
		{
			if (	(retval->tokentext==NULL)
				||	(retval->tokentext->usage==U_punctuation)	)
				retval->tokentext=newname;
			newname->tokencode=retval->tokencode;
			newname->instance=retval;
			newname->defined=D_defined;
			newname->usage=U_structrtn;
		}
	}
}

int	repeattest(int	bitlist,int	toggle,int	blocker,char* group,char* tokentext)
{
if (bitlist&toggle)
	EmitSysErr("%s repeated in %s",tokentext,group);
elseif (bitlist&blocker)
	EmitSysErr("%s after Item in %s",tokentext,group);
else
	bitlist|=toggle;
	return(bitlist);
}

void	ProcessEnumStatement(file	ifile)
{

char*
	nextword;
TokenName
	*tokenname;
	nextword=getword(ifile);
	if (testspelling(nextword,tokenname) && (tokenname->usage==U_enumequiv))
	{
TokenCode
		tokencode=tokenname->tokencode;
		nextword=getword(ifile);
		if (	testspelling(nextword,tokenname)
			&&	(tokenname->tokencode==T_brktopen)
			)
		{
			nextword=getword(ifile);
TokenName	*newword=NULL;
Bool		oldspelling=findspelling(nextword,newword);
int			lastval=0;

			while(newword->tokencode!=T_brktclose)
			{
				if (oldspelling)
					EmitSysErr("Not expecting known word at start of ENUM: %s",nextword);
				else
				{
					nextword=getword(ifile);
					findspelling(nextword,tokenname);
					if (tokenname->tokencode==T_equals)
					{
						nextword=getword(ifile);
						if	(	!findspelling(nextword,tokenname)
							 && (tokenname->tokencode!=T_int)
							 && (tokenname->tokencode!=T_nint)
							)
							EmitSysErr("RHS of assignment not defined in ENUM: %s=%s",
								newword->TokenText(),nextword);
						if (!(	(tokenname->tokencode==T_int)
							||	(tokenname->tokencode==T_nint)
							||	(	(tokenname->tokencode==tokencode)
									&& (tokenname->usage==U_value)
								)
							))
							EmitSysErr("RHS of assignment not correct type in ENUM: %s=%s",
								newword->TokenText(),nextword);
						newword->usage=U_value;
						newword->tokencode=tokencode;
						newword->defined=D_defined;
						newword->instance=new ChainInst(tokencode);	Assert(newword->instance&&"memory!");
						newword->instance->tokentext=newword;
						((ChainInst*) newword->instance)->dataref=tokenname->instance;
						if (tokenname->instance->tokencode!=T_int)
							lastval=((IntegerInst*) ((ChainInst*)tokenname->instance)->dataref)->value;
						else
							lastval=((IntegerInst*) tokenname->instance)->value;

						if (tokencode == T_UIDband)
						{
							uidtable1[uidtablesize] = lastval;
							uidtablesize++;
							Assert(uidtablesize<MAXUIDTABLESIZE);
						}

						if (tokenname->instance->tokencode==T_nint)	lastval=-lastval;
						lastval++;
						nextword=getword(ifile);
						findspelling(nextword,tokenname);
						if (	(tokenname->tokencode!=T_comma)
							&&	(tokenname->tokencode!=T_brktclose)	)
							EmitSysErr("Expected one of ',}' but got '%s' after '%s=1234' in ENUM:",
									nextword,newword->TokenText());
					}
					else
					if (	(tokenname->tokencode!=T_comma)
						&&	(tokenname->tokencode!=T_brktclose)	)
						EmitSysErr("Expected one of '=,}' but got '%s' after '%s' in ENUM:",
								nextword,newword->TokenText());
					else
					{
						newword->usage=U_value;
						newword->tokencode=tokencode;
						newword->defined=D_defined;
						newword->instance=new ChainInst(tokencode);	Assert(newword->instance&&"memory!");
						((ChainInst*) newword->instance)->dataref=new IntegerInst;	Assert(((ChainInst*) newword->instance)->dataref&&"memory!");
						newword->instance->tokentext=newword;
						((ChainInst*) newword->instance)->dataref->tokentext=newword;
						if (lastval>=0)
						{
							((IntegerInst*)	((ChainInst*) newword->instance)->dataref)->value=lastval;
							((ChainInst*) newword->instance)->dataref->tokencode=T_int;
						}
						else
						{
							((IntegerInst*)	((ChainInst*) newword->instance)->dataref)->value=-lastval;
							((ChainInst*) newword->instance)->dataref->tokencode=T_nint;
						}
						if (tokencode == T_UIDband)
						{
							uidtable1[uidtablesize] = lastval;
							uidtablesize++;
						}
						lastval++;
					}
				}
				if (tokenname->tokencode==T_brktclose)
					newword=tokenname;
				else
				{
					nextword=getword(ifile);
					oldspelling=findspelling(nextword,newword);
				}
			}
		}			
	}
}

void	sortuidtable()
{

	Bool	found;
	int		tempno,	counter;

	do
	{
		found = FALSE;
	
		for (counter = 0; counter < uidtablesize-1; counter ++)
		 	if (uidtable1[counter] > uidtable1[counter+1])
		 	{
			 		
				tempno = uidtable1[counter+1];
		 		uidtable1[counter+1] = uidtable1[counter];
		 		uidtable1[counter] = tempno;
			 
				found = TRUE;
		 	}
			else 
			if (uidtable1[counter] == uidtable1[counter+1])
			{
				for (int co2=counter+1;co2<uidtablesize-1;co2++)
					uidtable1[co2] = uidtable1[co2+1];
				uidtablesize--;
			}

	}
	while(found);

	for (counter = 0; counter < uidtablesize-1; counter ++)
		uidtable2[counter] = uidtable1[counter+1] - 1;

 	uidtable2[uidtablesize-1] = uidtable1[uidtablesize-1];
}

void	ProcessConstStatement(file	ifile)
{
char*
	nextword;
TokenName
	*tokenname;
	nextword=getword(ifile);
	if (testspelling(nextword,tokenname) && (tokenname->usage==U_enumequiv))
	{
TokenCode
		tokencode=tokenname->tokencode;
TokenName
		*newword=NULL;
		nextword=getword(ifile);
		if (!findspelling(nextword,newword))
			for(;;)
			{
				nextword=getword(ifile);
				findspelling(nextword,tokenname);
				if (tokenname->tokencode!=T_equals)
					EmitSysErr("Expecting '=' after %s, but found %s!",
						newword->TokenText(),nextword);
				nextword=getword(ifile);
				findspelling(nextword,tokenname);
				while (tokenname->tokencode==T_brktopen)
				{
					nextword=getword(ifile);
					findspelling(nextword,tokenname);
					if (	(tokenname->usage!=U_enumequiv)
						||	(tokenname->tokencode!=tokencode))
						EmitSysErr("const TYPE and =(TYPE) do not match! %s",
							nextword);
					nextword=getword(ifile);
					findspelling(nextword,tokenname);
					if (tokenname->tokencode!=T_brktclose)
						EmitSysErr("Expecting closing bracket after type in const, but got %s",
							nextword);
					nextword=getword(ifile);
					findspelling(nextword,tokenname);
				}
				if (tokenname->usage!=U_value)
					if (tokenname->tokencode==T_unknown)
						EmitSysErr("Symbol %s not defined yet. Possibly not listed type?",
							nextword);
				else
					EmitSysErr("Expecting int or defined enum value, but found %s",
							nextword);
				newword->usage=U_value;
				newword->tokencode=tokencode;
				newword->defined=D_defined;

				if (tokenname->tokencode==tokencode)
				{
					newword->instance=tokenname->instance;
					newword->instance->tokencode=tokencode;
					newword->instance->tokentext=newword;
				}
				else
				{
					newword->instance=new ChainInst(tokencode);	Assert(newword->instance&&"memory!");
					newword->instance->tokentext=newword;
					if (tokenname->tokencode==T_int)
						((ChainInst*) newword->instance)->dataref=tokenname->instance;
					elseif (tokenname->tokencode==T_nint)
						((ChainInst*) newword->instance)->dataref=tokenname->instance;
					else
						((ChainInst*) newword->instance)->dataref=
							((ChainInst*) tokenname->instance)->dataref;
				}

				nextword=getword(ifile);
				testspelling(nextword,tokenname);
				if (tokenname->tokencode!=T_comma)
					EmitSysErr("Expecting one of ',;', but got %s",nextword);
			breakif (tokenname->tokentext[0]==';');
				nextword=getword(ifile);
				if (findspelling(nextword,newword))
					EmitSysErr("Const enum already defined: %s",nextword);
}	}		} 

void	interpretenums(file	ifile)
{
char*	nextword;
TokenName
	*tokenname;
	while (stripwhite(ifile))
	{
		nextword=getword(ifile);
	 	if (	testspelling(nextword,tokenname)
			&&	(tokenname->tokencode==T_enum)	)
		{
			if (tokenname->usage==U_value)
				ProcessConstStatement(ifile);
			else
			if (tokenname->usage==U_typename)
				ProcessEnumStatement(ifile);
		}
	}
	fclose(ifile);
}

void	add3dsentry(string	name,int	X,int	Y,int	Z,string	shapename)
{
ChainInst	*tmpchain;
LinkInst	*tmplink;
IntegerInst		*tmpint;
TokenName	*entry,*shapeinst;
char		*permname, *permshape;

	if (name)
	{
		permname = new char[strlen(name)+1];	Assert(permname&&"memory!");
		strcpy(permname,name);
	}
	else
		permname = NULL;

	if (shapename && *shapename)
	{
		permshape = new char[strlen(shapename)+1];	Assert(permshape&&"memory!");
		strcpy(permshape,shapename);
	}
	else
		permshape = NULL;

	findspelling(permname,entry);
	if (entry->tokencode!=T_unknown)
		EmitSysErr("%s already loaded from 3ds file.",permname);
	entry->tokencode=T_3dsref;
	entry->defined=D_defined;
	entry->usage=U_structrtn;

	if (permshape && *permshape)
	{
		findspelling(permshape,shapeinst);
		if (shapeinst->tokencode==T_unknown)
			EmitWarning("Shape (%s)  requested by 3ds item (%s) not recognised.",
				permshape,permname);
		else
		if (	(shapeinst->tokencode!=T_shape)
			||	(shapeinst->usage!=U_value)	)
			EmitWarning("Symbol (%s)  requested by 3ds item (%s) not a shape.",
				permshape,permname);
	}
	else
		unshaped3ds++;

	entry->instance=
		tmpchain=new ChainInst(T_3dsref);	Assert(tmpchain&&"memory!");
	tmpchain->dataref=
		tmplink=new LinkInst;	Assert(tmplink&&"memory!");


	if (permshape)
		tmplink->dataref=shapeinst->instance;
	else
		tmplink->dataref=NULL;
	tmplink->tokentext=NULL;

	tmplink=
		tmplink->sibling=new LinkInst;	Assert(tmplink&&"memory!");
	tmplink->tokentext=NULL;


	tmplink->dataref=
		tmpchain=new ChainInst(T_pos);	Assert(tmpchain&&"memory!");
	tmpchain=(ChainInst*)
		(tmpchain->dataref=new ChainInst(T_abs));	Assert(tmpchain&&"memory!");
	tmpchain->tokentext=NULL;


	tmpchain->dataref=
		tmplink=new LinkInst;	Assert(tmplink&&"memory!");
	tmpchain->tokentext=NULL;

	tmplink->dataref=
		tmpchain=new ChainInst(T_x);	Assert(tmpchain&&"memory!");
	tmpchain->tokentext=NULL;
	
	
	tmpchain->dataref=
		tmpint=new IntegerInst;	Assert(tmpint&&"memory!");
	tmpint->tokentext=NULL;


	tmpint->value=X;
	tmplink=
		tmplink->sibling=new LinkInst;	Assert(tmplink&&"memory!");

	tmplink->tokentext=NULL;

	tmplink->dataref=
		tmpchain=new ChainInst(T_y);	Assert(tmpchain&&"memory!");
	tmpchain->tokentext=NULL;

	tmpchain->dataref=
		tmpint=new IntegerInst;	Assert(tmpint&&"memory!");
	tmpint->tokentext=NULL;


	tmpint->value=Y;
	tmplink=
		tmplink->sibling=new LinkInst;	Assert(tmplink&&"memory!");

	tmplink->tokentext=NULL;

	tmplink->dataref=
		tmpchain=new ChainInst(T_z);	Assert(tmpchain&&"memory!");

	tmpchain->tokentext=NULL;

	tmpchain->dataref=
		tmpint=new IntegerInst;	Assert(tmpint&&"memory!");
	tmpint->tokentext=NULL;

	tmpint->value=Z;

}

void	addassocenum(string name,TokenCode T)
{
TokenName	*entry;
	findspelling(name,entry);
	if (entry->tokencode!=T_unknown)
		EmitSysErr("%s enum to type association already defined.",name);
	entry->tokencode=T;
	entry->usage=U_enumequiv;
	entry->defined=D_defined;
	entry->instance=NULL;
}
void	addglobalentry(ufile gf,string	name,TokenCode T)
{
static	globaltableentry=0;
ChainInst	*tmpchain;
IntegerInst		*tmpint;
TokenName	*entry;
FILE*	f;
	findspelling(name,entry);
	if (entry->tokencode!=T_unknown)
		EmitSysErr("%s global variable already defined.",name);
	entry->tokencode=T;
	entry->usage=U_value;
	entry->defined=D_defined;
	entry->instance=
		tmpchain=new ChainInst(T);	Assert(tmpchain&&"memory!");
	tmpchain=(ChainInst*)
		(tmpchain->dataref=new ChainInst(T_mainprog));	Assert(tmpchain&&"memory!");
	tmpchain->dataref=
		tmpint=new IntegerInst;	Assert(tmpint&&"memory!");
	tmpint->value=globaltableentry++;
	fprintf(gf,"\t\t{(void*) &GR_%s},\n",entry->TokenText());
}

void	interpretglobals(file	ifile,ufile globfile)
{

char*	nextword;
TokenName	*tokenname;
TokenCode	tokentype;
	findspelling(ifile,tokenname);
	if (tokenname->tokencode!=T_brktopen)
		EmitSysErr("Globals list file must start with '{'");
	for(;;)
	{
		findspelling(ifile,tokenname);
		if (	(tokenname->usage!=U_typename)
			&&	(tokenname->usage!=U_enumequiv)	)
			EmitSysErr("Expecting type name, but found %s",
				tokenname->TokenText());
		tokentype=tokenname->tokencode;
		nextword=getword(ifile);
		if (!testspelling(nextword,tokenname))
			addglobalentry(globfile,nextword,tokentype);
		elseif	(tokenname->tokencode!=T_brktopen)
			EmitSysErr("Expecting list of globals, but found %S",
				tokenname->TokenText());
		else
			for (;;)
			{
				nextword=getword(ifile);
				addglobalentry(globfile,nextword,tokentype);
				findspelling(ifile,tokenname);
			breakif (tokenname->tokencode==T_brktclose);
				if (tokenname->tokencode!=T_comma)
					EmitSysErr("Expecting comma, but got %s",
						tokenname->TokenText());
			}
		findspelling(ifile,tokenname);
	breakif (tokenname->tokencode==T_brktclose);
		if (tokenname->tokencode!=T_comma)
			EmitSysErr("Expecting comma, but got %s",
				tokenname->TokenText());
	}			
	fclose(ifile);
}

void	associateenums(file	ifile)
{

char*	nextword;
TokenName	*tokenname;
TokenCode	tokentype;
	findspelling(ifile,tokenname);
	if (tokenname->tokencode!=T_brktopen)
		EmitSysErr("Enum assoc list file must start with '{'");
	for(;;)
	{
		findspelling(ifile,tokenname);
		if (	(tokenname->usage!=U_typename)
			&&	(tokenname->usage!=U_enumequiv)	)
			EmitSysErr("Expecting type name, but found %s",
				tokenname->TokenText());
		tokentype=tokenname->tokencode;
		nextword=getword(ifile);
		if (!testspelling(nextword,tokenname))
			addassocenum(nextword,tokentype);
		elseif	(tokenname->tokencode!=T_brktopen)
			EmitSysErr("Expecting list of enums, but found %S",
				tokenname->TokenText());
		else
			for (;;)
			{
				nextword=getword(ifile);
				addassocenum(nextword,tokentype);
				findspelling(ifile,tokenname);
			breakif (tokenname->tokencode==T_brktclose);
				if (tokenname->tokencode!=T_comma)
					EmitSysErr("Expecting comma, but got %s",
						tokenname->TokenText());
			}
		findspelling(ifile,tokenname);
	breakif (tokenname->tokencode==T_brktclose);
		if (tokenname->tokencode!=T_comma)
			EmitSysErr("Expecting comma, but got %s",
				tokenname->TokenText());
	}			
	fclose(ifile);
}

void	interpretresponse(string	name)
{
TokenName	*tokenname;
UWord	bufname,bufline;
file	ifile=readfile(name);
ufile	globfile=fopen("h\\bfrefs.g",'t');
	fprintf(globfile,"GlobalRef	BFieldGlobalTable[]=	{\n");
	findspelling(ifile,tokenname);
	if (tokenname->tokencode!=T_brktopen)
		EmitSysErr("Initialisation response file must start with '{'");
	for(;;)
	{
		findspelling(ifile,tokenname);
		if (tokenname->tokencode==T_setval)
		{
			interpretglobals(readfile(getword(ifile)),globfile);
			linesplits.Pop();
		}
		elseif (tokenname->tokencode==T_enum)
		{
			interpretenums(readfile(getword(ifile)));
			linesplits.Pop();
		}
		elseif (tokenname->tokencode==T_type)
		{
			associateenums(readfile(getword(ifile)));
			linesplits.Pop();
		}
		elseif (tokenname->tokencode==T_pos)
		{
			studiointerpreter(readfile(getword(ifile)));
			linesplits.Pop();
		}
		else
			EmitSysErr("Unexpected symbol in initialisation response file: %s",tokenname->TokenText());
		findspelling(ifile,tokenname);
	breakif (tokenname->tokencode==T_brktclose);
		if (tokenname->tokencode!=T_comma)
			EmitSysErr("Expecting comma, but got %s",
				tokenname->TokenText());

	}
	fprintf(globfile,"\t\tNULL};\n");
fclose(globfile);
}

DataInst*	bfsave_setval(file	ifile,TokenName	*pvalue)
{
TokenName	*type,	*newname,	*value,	*sep;
DataInst	*v2;
LPair		list;
TokenCode	globalcode,sourcecode;
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("SetVal syntax is SetVal {global,srcval}");
	{
		GetTypeAndValue(ifile,type,newname,value,sep);
		if (newname!=NULL)
			EmitSysErr("Can't assign inside setval!!!");
		if (	(value->usage!=U_value)
			||	(value->defined==D_used)
			||	(value->tokencode==T_int)
			||	(value->tokencode==T_nint)
			||	(value->instance==NULL)
			||	(((ChainInst*) value->instance)->dataref->tokencode!=T_mainprog)
			)
			EmitSysErr("Target for SetVal (%s) is not a main prog variable",
								value->TokenText());
		if (type->tokencode!=value->tokencode)
			EmitSysErr("Type satatement at start of setval is irrelevent and wrong");
		globalcode=value->instance->tokencode;

		list.Add(value->instance);

		if (getlistseparator(ifile,sep))
			EmitSysErr("Need 2 parameters in setval");

		GetValue(ifile,type,newname,value,sep);
		if (newname!=NULL)
			EmitSysErr("Can't assign inside setval!!!");
		if (	globalcode!=T_setUID	)
			sourcecode=globalcode;
		else
			sourcecode=type->tokencode;
		switch (sourcecode)
		{
		case T_character:
		case T_UIDband:
		case T_briefID:
		case T_nation:
		case T_shape:
		case T_type:
		case T_duty:
		case T_form:
		case T_move:
		case T_event:
		case T_wpact:
		case T_squadron:
			v2=toplevel_enumval(ifile,value,sourcecode);
			if (v2->tokencode!=type->tokencode)
				EmitSysErr("2nd parameter type not as stated");
		break;
		case T_paintscheme:
		case T_inwing:
		case T_inform:
		case T_skill:
		case T_morale:
		case T_damage:
		case T_x:
		case T_y:
		case T_z:
		case T_range:
		case T_rangepc:
		case T_count:
		case T_hours:
		case T_mins:
		case T_secs:
		case T_bombs:
			v2=toplevel_enumorint(ifile,value,sourcecode);
		break;
		case T_asimuth:
		case T_bearing:
		case T_pitch:
		case T_hdg:
		case T_roll:
		case T_angle:
			v2=toplevel_enumorangle(ifile,value,sourcecode);
		break;
		case T_setUID:
		case T_target:
		case T_itemA:
		case T_itemS:
		case T_itemG:
		case T_waypoint:
		case T_int:
			if (globalcode!=T_setUID)
				EmitSysErr("Input for setval is item, but global var is not UniqueID!");
			v2=toplevel_target(ifile,value,sourcecode);
		break;
		default:
			EmitSysErr("Can't handle %s in setval.",getcodename(type->tokencode));

		}
		if (!getlistseparator(ifile,sep))
			EmitSysErr("Only 2 parameters in setval");
		list.Add(v2);
		return(list.Code(T_setval,pvalue));
	}
}
DataInst*	toplevel_bfsave(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_bfsave;
TokenName	*type,	*newname,	*value,	*sep;
DataInst	*retval;
LPair		list;
Bool	fnamerepeat=FALSE;
	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Battlefield argument must be Battlefield type, not %s",
			pvalue->TokenText());
	{
UWord	LevelBackup=Current_Level;
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
			case T_event:
				retval=toplevel_event(ifile,value);
			break;
			case T_comment:
				retval=toplevel_text(ifile,value,T_comment);
			break;
			case T_name:
				retval=toplevel_text(ifile,value,T_name);
			break;
			case T_family:
				retval=toplevel_text(ifile,value,T_family);
			break;
			case T_itemS:
				retval=toplevel_itemS(ifile,value);
			break;
			case T_itemgrp:
				retval=toplevel_itemgrp(ifile,value);
			break;
			case T_gndgrp:
				retval=toplevel_gndgrp(ifile,value);
			break;
			case T_airgrp:
				retval=toplevel_airgrp(ifile,value);
			break;
			case T_route:
				retval=toplevel_route(ifile,value);
			break;
			case T_fname:
				fnamerepeat=(Bool)
					repeattest(fnamerepeat,TRUE,0,"BattleField",type->TokenText());
				retval=toplevel_fname(newname,value);
			break;
			case T_setval:
				retval=bfsave_setval(ifile,value);
			break;
			case T_level:
				retval=toplevel_level(ifile,value);
			break;
			case T_waypoint:
				retval=toplevel_waypoint(ifile,value);
				if (newname!=NULL)
					EmitSysErr("Trying to define waypoint in top level. Only set up fwd ref here!");
			break;
			default:
				EmitSysErr("Type of symbol not valid within BattleField: %s",
					type->TokenText());
			}
			if (type->tokencode!=T_waypoint)
			{
				setupnewnamereference(newname,retval);
				list.Add(retval);
			}
		breakif (getlistseparator(ifile,sep));
		}
		Current_Level=LevelBackup;
		return(list.Code(T_T,pvalue));
	}
}

DataInst*	toplevel_itemgrp(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_itemgrp;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode==T_itemS)
	{
		list.Add(pvalue->instance);
		return(list.Code(T_T,pvalue));
	}
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be ItemGrp type , not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
			case T_target:
				retval=toplevel_target(ifile,value,T_target);
			break;
			case T_inform:
				retval=toplevel_inform(ifile,value);
			break;
			case T_itemS:
				retval=toplevel_itemS(ifile,value);
			break;
			case T_itemgrp:
				retval=toplevel_itemgrp(ifile,value);
			break;
			case T_gndgrp:
				retval=toplevel_gndgrp(ifile,value);
			break;
			case T_airgrp:
				retval=toplevel_airgrp(ifile,value);
			break;
			case T_pos:
				retval=toplevel_pos(ifile,value);
				if (newname!=NULL)
					EmitSysErr("'POS name= {' is only acceptable syntax for POS in itemgrp");
			break;
			default:
				EmitSysErr("Type of symbol not valid within ItemGrp: %s",
					type->TokenText());
			}

			setupnewnamereference(newname,retval);
			if (type->tokencode!=T_pos)
				list.Add(retval);
		breakif (getlistseparator(ifile,sep));
		}
	return(list.Code(T_T,pvalue));
	}
}

DataInst*	toplevel_gndgrp(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_gndgrp;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;
enum		XClusive
			{Xzero=0,Xinform=1,Xpos=2,Xroute=4,Xform=8,Xitem=16}
			Xclusive=Xzero;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be gndgrp type, not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
			case T_inform:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xinform,Xitem,"Groundgroup",type->TokenText());
				retval=toplevel_inform(ifile,value);
			break;
			case T_pos:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xpos,Xitem,"Groundgroup",type->TokenText());
				retval=toplevel_pos(ifile,value);
			break;
			case T_route:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xroute,Xitem,"Groundgroup",type->TokenText());
				retval=toplevel_route(ifile,value);
			break;
			case T_form:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xform,Xitem,"Groundgroup",type->TokenText());
				retval=toplevel_form(ifile,value);
			break;
			case T_itemG:
					Xclusive=(XClusive)(Xclusive|Xitem);
				retval=toplevel_itemG(ifile,value);
			break;
			default:
				EmitSysErr("Type of symbol not valid within GroundGrp: %s",
					type->TokenText());
			}

			setupnewnamereference(newname,retval);
			list.Add(retval);
		breakif (getlistseparator(ifile,sep));
		}
	return(list.Code(T_T,pvalue));
	}
}

DataInst*	toplevel_airgrp(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_airgrp;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;
enum		XClusive
			{Xzero=0,Xinform=1,Xpos=2,Xroute=4,Xform=8,Xitem=16,Xinwing=32,Xduty=64,Xhdg=128}
			Xclusive=Xzero;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be airgrp type, not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
			case T_inform:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xinform,Xitem,"Airgroup",type->TokenText());
				retval=toplevel_inform(ifile,value);
			break;
			case T_duty:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xduty,Xitem,"Airgroup",type->TokenText());
				retval=toplevel_duty(ifile,value);
			break;
			case T_inwing:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xinwing,Xitem,"Airgroup",type->TokenText());
				retval=toplevel_inwing(ifile,value);
			break;
			case T_pos:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xpos,Xitem,"Airgroup",type->TokenText());
				retval=toplevel_pos(ifile,value);
			break;
			case T_route:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xroute,Xitem,"Airgroup",type->TokenText());
				retval=toplevel_route(ifile,value);
			break;
			case T_form:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xform,Xitem,"Airgroup",type->TokenText());
				retval=toplevel_form(ifile,value);
			break;
			case T_itemA:
					Xclusive=(XClusive)(Xclusive|Xitem);
				retval=toplevel_itemA(ifile,value);
			break;
			default:
				EmitSysErr("Type of symbol not valid within AirGroup: %s",
					type->TokenText());
			}

			setupnewnamereference(newname,retval);
			list.Add(retval);
		breakif (getlistseparator(ifile,sep));
		}
	return(list.Code(T_T,pvalue));
	}
}

DataInst*	toplevel_route(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_route;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;
	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (	pvalue->tokencode==T_waypoint
		||	pvalue->tokencode==T_setUID	)
	{
		DataInst 	*retval=toplevel_target(ifile,pvalue,T_target);
ChainInst*
		retval2=new ChainInst(T_route);	Assert(retval2&&"memory!");
		retval2->dataref=retval;
		return(retval2);
	}
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be Route type , not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
			case T_waypoint:
				retval=toplevel_waypoint(ifile,value);
				setupnewnamereference(newname,retval);
				list.Add(retval);
			break;
			case T_pos:
				retval=toplevel_pos(ifile,value);
				if (newname!=NULL)
					EmitSysErr("'POS name= {' is only acceptable syntax for POS in route");
			break;
			default:
				EmitSysErr("Type of symbol not valid within Route: %s",
					type->TokenText());
			}

		breakif (getlistseparator(ifile,sep));
		}
	return(list.Code(T_T,pvalue));
	}
}

DataInst*	itemlevel_setUID(file	,TokenName	*pvalue)
{
	if (pvalue->tokencode==T_unknown)
	{
ChainInst*
		tmpchain;
		pvalue->instance=
			tmpchain=
				new ChainInst(T_setUID);	Assert(tmpchain&&"memory!");
		tmpchain->dataref=new IntegerInst;	Assert(tmpchain->dataref&&"memory!");
		tmpchain->dataref->tokentext=
			tmpchain->tokentext=
				pvalue;
		pvalue->usage=U_value;
		pvalue->defined=D_defused;
		pvalue->tokencode=T_setUID;
	}
	else
	if (pvalue->tokencode!=T_setUID)
		EmitSysErr("Expecting unique name to assign UID, but found %s (type %s)",
					pvalue->tokentext,getcodename(pvalue->tokencode));
	return(pvalue->instance);
}
DataInst*	toplevel_itemS(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_itemS;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;
enum		XClusive
			{Xzero=0,XsetUID=1,Xpos=2,Xshape=4,Xband=8,Xbrief=16,Xhdg=32}
			Xclusive=Xzero;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode==T_3dsref)
	{
		retval=new ChainInst(T_itemS);	Assert(retval&&"memory!");
		((ChainInst*) retval)->dataref=((ChainInst*) pvalue->instance)->dataref;
		return(retval);
	}
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be SimpleItem type, not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
			case T_event:
				retval=toplevel_event(ifile,value);
			break;
			case T_setUID:
				Xclusive=(XClusive)
					repeattest(Xclusive,XsetUID,0,"SimpleItem",type->TokenText());
				retval=itemlevel_setUID(ifile,value);
			break;
			case T_pos:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xpos,Xhdg,"SimpleItem",type->TokenText());
				retval=toplevel_pos(ifile,value);
			break;
			case T_shape:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xshape,0,"SimpleItem",type->TokenText());
				retval=toplevel_shape(ifile,value);
			break;
			case T_UIDband:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xband,0,"SimpleItem",type->TokenText());
				if (Xclusive&XsetUID)
					EmitSysErr("UID band set after UID set!");
				retval=toplevel_UIDband(ifile,value);
			break;
			case T_hdg:
			case T_bearing:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xhdg,0,"SimpleItem",type->TokenText());
				retval=toplevel_bearing(ifile,value);
			break;
	 		case T_target:
			{
				Xclusive=(XClusive)
					repeattest(Xclusive,Xhdg,0,"SimpleItem",type->TokenText());
				ChainInst* rv2=new ChainInst(T_target);
				rv2->dataref=toplevel_pos(ifile,value);
				retval=rv2;
			}
			break;

			default:
				EmitSysErr("Type of symbol not valid within SimpleItem: %s",
					type->TokenText());
			}

			setupnewnamereference(newname,retval);
			list.Add(retval);
		breakif (getlistseparator(ifile,sep));
		}
		if (!(Xclusive & Xpos))
			EmitSysErr("No pos in simple item!");

	return(list.Code(T_T,pvalue));
	}
}

DataInst*	toplevel_itemG(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_itemG;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;
enum		XClusive
			{Xzero=0,XsetUID=1,Xnat=2,Xshape=4,Xband=8,Xmove=16,Xform=32,Xattitude=64,
			Xleader=128,Xevent=256,Xtype=512,Xvel=1024}
			Xclusive=Xzero;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be GroundItem type, not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
			case T_setUID:
				Xclusive=(XClusive)
					repeattest(Xclusive,XsetUID,0,"GroundItem",type->TokenText());
				retval=itemlevel_setUID(ifile,value);
			break;
			case T_nation:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xnat,0,"GroundItem",type->TokenText());
				retval=toplevel_nation(ifile,value);
			break;
			case T_form:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xform,0,"GroundItem",type->TokenText());
				retval=toplevel_form(ifile,value);
			break;
			case T_shape:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xshape,0,"GroundItem",type->TokenText());
				retval=toplevel_shape(ifile,value);
			break;
			case T_UIDband:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xband,0,"GroundItem",type->TokenText());
				if (Xclusive&XsetUID)
					EmitSysErr("UID band set after UID set!");
				retval=toplevel_UIDband(ifile,value);
			break;
			case T_move:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xmove,0,"GroundItem",type->TokenText());
				retval=toplevel_move(ifile,value);
			break;
			case T_att:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xattitude,0,"GroundItem",type->TokenText());
				retval=toplevel_att(ifile,value);
			break;
			case T_leader:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xleader,0,"AirItem",type->TokenText());
				retval=toplevel_leader(ifile,value);
			break;
			case T_event:
				retval=toplevel_event(ifile,value);
			break;
			case T_type:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xtype,0,"AirItem",type->TokenText());
				retval=toplevel_type(ifile,value);
			break;
			case T_vel:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xvel,0,"AirItem",type->TokenText());
				retval=toplevel_vel(ifile,value);
			break;
			default:
				EmitSysErr("Type of symbol not valid within GroundItem: %s",
					type->TokenText());
			}

			setupnewnamereference(newname,retval);
			list.Add(retval);
		breakif (getlistseparator(ifile,sep));
		}
	return(list.Code(T_T,pvalue));
	}
}

DataInst*	toplevel_attacker(file	ifile,TokenName	*pvalue)
{
	DataInst 	*retval=toplevel_target(ifile,pvalue,T_target);
ChainInst*
		retval2=new ChainInst(T_attacker);	Assert(retval2&&"memory!");
		retval2->dataref=retval;
		return(retval2);
}

DataInst*	toplevel_leader(file	ifile,TokenName	*pvalue)
{
	DataInst 	*retval=toplevel_target(ifile,pvalue,T_target);
ChainInst*
		retval2=new ChainInst(T_leader);	Assert(retval2&&"memory!");
		retval2->dataref=retval;
		return(retval2);
}

DataInst*	toplevel_follower(file	ifile,TokenName	*pvalue)
{
	DataInst 	*retval=toplevel_target(ifile,pvalue,T_target);
ChainInst*
		retval2=new ChainInst(T_follower);	Assert(retval2&&"memory!");
		retval2->dataref=retval;
		return(retval2);
}

DataInst*	toplevel_home(file	ifile,TokenName	*pvalue)
{
	DataInst 	*retval=toplevel_target(ifile,pvalue,T_target);
ChainInst*
		retval2=new ChainInst(T_home);	Assert(retval2&&"memory!");
		retval2->dataref=retval;
		return(retval2);
}

DataInst*	toplevel_target(file	ifile,TokenName	*pvalue,TokenCode tokencode)
{
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
	if (pvalue->tokencode==T_unknown && tokencode==T_target)
		return(initchainref(pvalue,tokencode));
	if (pvalue->tokencode==T_target)
		return(pvalue->instance);
	if (pvalue->tokencode==T_int)
	{
ChainInst*
		retval2=new ChainInst(T_target);	Assert(retval2&&"memory!");
		retval2->dataref=pvalue->instance;
		return(retval2);
	}
	type = value = pvalue;
	newname=NULL;
	if (pvalue->tokencode==T_brktopen)
		GetTypeAndValue(ifile,type,newname,value,sep);
	if (tokencode==T_target)
			tokencode=type->tokencode;

	if (type)
	switch (tokencode)
	{
	case T_itemS:
			retval=toplevel_itemS(ifile,value);
		break;
	case T_itemG:
			retval=toplevel_itemG(ifile,value);
		break;
	case T_itemA:
			retval=toplevel_itemA(ifile,value);
		break;
	case T_itemgrp:
		retval=toplevel_itemgrp(ifile,value);
	break;
	case T_gndgrp:
		retval=toplevel_gndgrp(ifile,value);
	break;
	case T_airgrp:
		retval=toplevel_airgrp(ifile,value);
	break;
	case T_route:
		retval=toplevel_route(ifile,value);
	break;
	case T_waypoint:
		retval=toplevel_waypoint(ifile,value);
	break;
	case T_setUID:
		retval=itemlevel_setUID(ifile,value);
	break;
	default:
		EmitSysErr("Expecting Item variant inside Target");
	}
	setupnewnamereference(newname,retval);
	if (value!=pvalue)
		if (!getlistseparator(ifile,sep))
			EmitSysErr("Can only specify 1 item in Target");
	{
ChainInst*
		retval2=new ChainInst(T_target);	Assert(retval2&&"memory!");
		retval2->dataref=retval;
		return(retval2);
	}
}
DataInst*	toplevel_itemA(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_itemA;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;
enum		XClusive
			{Xzero=0,XsetUID=1,Xnat=2,Xshape=4,Xband=8,Xmove=16,Xskill=32,
			Xdamage=64,
			Xtarget=128,Xtype=256,Xduty=512,Xform=1024,Xattitude=2048,
			Xmorale=4096,Xapplywave=8192,Xevent=16384,Xleader=32768,
			Xattacker=65536,Xvel=0x20000,Xsquad=0x40000,Xhome=0x80000,Xfollower=0x100000,Xbombs=0x200000
			}
			Xclusive=Xzero;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be AirItem type, not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
			case T_name:
				retval=toplevel_text(ifile,value,T_name);
			break;
			case T_setUID:
				Xclusive=(XClusive)
					repeattest(Xclusive,XsetUID,0,"AirItem",type->TokenText());
				retval=itemlevel_setUID(ifile,value);
			break;
			case T_nation:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xnat,0,"AirItem",type->TokenText());
				retval=toplevel_nation(ifile,value);
			break;
			case T_shape:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xshape,0,"AirItem",type->TokenText());
				retval=toplevel_shape(ifile,value);
			break;
			case T_type:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xtype,0,"AirItem",type->TokenText());
				retval=toplevel_type(ifile,value);
			break;
			case T_vel:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xvel,0,"AirItem",type->TokenText());
				retval=toplevel_vel(ifile,value);
			break;
			case T_UIDband:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xband,0,"AirItem",type->TokenText());
				if (Xclusive&XsetUID)
					EmitSysErr("UID band set after UID set!");
				retval=toplevel_UIDband(ifile,value);
			break;
			case T_move:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xmove,0,"AirItem",type->TokenText());
				retval=toplevel_move(ifile,value);
			break;
			case T_skill:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xskill,0,"AirItem",type->TokenText());
				retval=toplevel_skill(ifile,value);
			break;
			case T_morale:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xmorale,0,"AirItem",type->TokenText());
				retval=toplevel_morale(ifile,value);
			break;
			case T_damage:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xdamage,0,"AirItem","Damage (Use a list)");
				retval=toplevel_damage(ifile,value);
			break;
			case T_target:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xtarget,0,"AirItem",type->TokenText());
				retval=toplevel_target(ifile,value,type->tokencode);
			break;
			case T_leader:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xleader,0,"AirItem",type->TokenText());
				retval=toplevel_leader(ifile,value);
			break;
			case T_attacker:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xattacker,0,"AirItem",type->TokenText());
				retval=toplevel_attacker(ifile,value);
			break;
			case T_follower:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xfollower,0,"AirItem",type->TokenText());
				retval=toplevel_follower(ifile,value);
			break;
			case T_home:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xhome,0,"AirItem",type->TokenText());
				retval=toplevel_home(ifile,value);
			break;
			case T_event:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xevent,0,"AirItem",type->TokenText());
				retval=toplevel_event(ifile,value);
			break;
			case T_bombs:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xbombs,0,"AirItem",type->TokenText());
				retval=toplevel_bombs(ifile,value);
			break;
			case T_att:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xattitude,0,"AirItem",type->TokenText());
				retval=toplevel_att(ifile,value);
			break;
			case T_applywave:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xapplywave,0,"AirItem",type->TokenText());
				retval=toplevel_apply(ifile,value,T_applywave);
			break;

			case T_paintscheme:
				retval=toplevel_paintscheme(ifile,value);
			break;
			case T_squadron:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xsquad,0,"AirItem",type->TokenText());
				retval=toplevel_squadron(ifile,value);
			break;
			default:
				EmitSysErr("Type of symbol not valid within AirItem: %s",
					type->TokenText());
			}

			setupnewnamereference(newname,retval);
			list.Add(retval);
		breakif (getlistseparator(ifile,sep));
		}
	return(list.Code(T_T,pvalue));
	}
}

DataInst*	toplevel_waypoint(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_waypoint;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;
enum		XClusive
			{Xzero=0,
			XsetUID=1,Xpos=2,Xaction=4,Xtarget=8,Xrange=16,Xevent=32,Xvel=64,
			Xapplyac=128,Xapplyflight=256,Xapplygroup=512,Xapplywave=1024,Xapplyelt=2048,
			}
			Xclusive=Xzero;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode==T_3dsref)
	{
		return ((LinkInst*) ((ChainInst*) pvalue->instance)->dataref)->sibling->dataref;
	}
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be Waypoint type, not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
			case T_event:
				retval=toplevel_event(ifile,value);
			break;
			case T_start:
				retval=toplevel_time(ifile,value,T_start);
			break;
			case	T_vel:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xvel,0,"WayPoint",type->TokenText());
				retval=toplevel_vel(ifile,value);
			break;
			case T_range:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xrange,0,"WayPoint",type->TokenText());
				retval=toplevel_range(ifile,value);
			break;
			case T_rangepc:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xrange,0,"WayPoint",type->TokenText());
				retval=toplevel_rangepc(ifile,value);
			break;

			case T_setUID:
				Xclusive=(XClusive)
					repeattest(Xclusive,XsetUID,0,"WayPoint",type->TokenText());
				retval=itemlevel_setUID(ifile,value);
			break;
			case T_pos:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xpos,0,"WayPoint",type->TokenText());
				retval=toplevel_pos(ifile,value);
			break;
			case T_target:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xtarget,0,"WayPoint",type->TokenText());
				if (Xclusive&Xpos)
					EmitSysErr("Error: Target must come before pos.");
				retval=toplevel_target(ifile,value,type->tokencode);
			break;
			case T_wpact:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xaction,0,"WayPoint",type->TokenText());
				retval=toplevel_wpact(ifile,value);
			break;
			case T_applyac:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xapplyac,0,"WayPoint",type->TokenText());
				retval=toplevel_apply(ifile,value,T_applyac);
			break;
			case T_applyelt:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xapplyelt,0,"WayPoint",type->TokenText());
				retval=toplevel_apply(ifile,value,T_applyelt);
			break;
			case T_applyflight:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xapplyflight,0,"WayPoint",type->TokenText());
				retval=toplevel_apply(ifile,value,T_applyflight);
			break;
			case T_applygroup:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xapplygroup,0,"WayPoint",type->TokenText());
				retval=toplevel_apply(ifile,value,T_applygroup);
			break;
			case T_applywave:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xapplywave,0,"WayPoint",type->TokenText());
				retval=toplevel_apply(ifile,value,T_applywave);
			break;

			default:
				EmitSysErr("Type of symbol not valid within WayPoint: %s",
					type->TokenText());
			}

			setupnewnamereference(newname,retval);
			list.Add(retval);
		breakif (getlistseparator(ifile,sep));
		}
	return(list.Code(T_T,pvalue));
	}
}

DataInst*	toplevel_event(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_event;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;
enum		XClusive
			{Xzero=0,XsetUID=1,Xpos=2,Xaction=4,Xtarget=8,Xrange=16,Xevent=32}
			Xclusive=Xzero;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be Waypoint type, not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
			case T_comment:
				retval=toplevel_text(ifile,value,T_comment);
			break;
			case T_name:
				retval=toplevel_text(ifile,value,T_name);
			break;
			case T_event:
				retval=numeric_event(ifile,value);
			break;
			case T_start:
				retval=toplevel_time(ifile,value,T_start);
			break;
			case T_window:
				retval=toplevel_time(ifile,value,T_window);
			break;
			case T_setval:
				retval=bfsave_setval(ifile,value);
			break;
			default:
				EmitSysErr("Type of symbol not valid within WayPoint: %s",
					type->TokenText());
			}

			setupnewnamereference(newname,retval);
			list.Add(retval);
		breakif (getlistseparator(ifile,sep));
		}
	return(list.Code(T_T,pvalue));
	}

}
DataInst*	toplevel_time	(file	ifile,TokenName	*pvalue,TokenCode T_T)
{
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;
enum		XClusive
			{Xzero=0,Xatt=4,X_x=8,X_y=16,X_z=32,Xabs=64,Xrel=128}
			Xclusive=Xzero;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be time type, not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
 			case T_hours:
				retval=toplevel_hours(ifile,value);
			break;
 			case T_mins:
				retval=toplevel_mins(ifile,value);
			break;
 			case T_secs:
				retval=toplevel_secs(ifile,value);
			break;
			default:
				EmitSysErr("Type of symbol not valid within WayPoint: %s",
					type->TokenText());
			}

			setupnewnamereference(newname,retval);
			list.Add(retval);
		breakif (getlistseparator(ifile,sep));
		}
	return(list.Code(T_T,pvalue));
	}

}

DataInst*	toplevel_pos(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_pos;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;
enum		XClusive
			{Xzero=0,Xatt=4,X_x=8,X_y=16,X_z=32,Xabs=64,Xrel=128}
			Xclusive=Xzero;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode==T_3dsref)
	{
		return ((LinkInst*) ((ChainInst*) pvalue->instance)->dataref)->sibling->dataref;
	}
	else
	if (	(	(pvalue->tokencode==T_itemS)
			||	(pvalue->tokencode==T_itemG)
			||	(pvalue->tokencode==T_itemA)
			||	(pvalue->tokencode==T_waypoint)
			)
		||	(	(pvalue->tokencode==T_itemgrp)
			||	(pvalue->tokencode==T_gndgrp)
			||	(pvalue->tokencode==T_airgrp)
			)
		||	pvalue->tokencode==T_setUID
		)
	{
ChainInst*	retval=new ChainInst(T_pos);	Assert(retval&&"memory!");

		retval->dataref=new ChainInst(T_pos);	Assert(retval->dataref&&"memory!");

		ChainInst	*targptr;

		targptr = new ChainInst(T_target);	Assert(targptr&&"memory!");

  		targptr->dataref = pvalue->instance;

		((ChainInst*) retval->dataref)->dataref= targptr;

		return(retval);
	}
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be Pos (or item) type, not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
	 		case T_pos:
	 		case T_abs:
				if (
						(Xclusive&Xrel)
					)
					EmitWarning("First Abs after rel doesn't make sense!");
				Xclusive=(XClusive)(Xclusive|Xabs);
				retval=toplevel_abs(ifile,value);
			break;
	 		case T_rel:
				Xclusive=(XClusive)(Xclusive|Xrel);
				retval=toplevel_rel(ifile,value);
			break;
	 		case T_att:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xatt,0,"Position",type->TokenText());
				retval=toplevel_att(ifile,value);
			break;
	 		case T_x:
				Xclusive=(XClusive)
					repeattest(Xclusive,X_x,0,"Position",type->TokenText());
				retval=toplevel_x(ifile,value);
			break;
	 		case T_y:
				Xclusive=(XClusive)
					repeattest(Xclusive,X_y,0,"Position",type->TokenText());
				retval=toplevel_y(ifile,value);
			break;
	 		case T_z:
				Xclusive=(XClusive)
					repeattest(Xclusive,X_z,0,"Position",type->TokenText());
				retval=toplevel_z(ifile,value);
			break;
			default:
				EmitSysErr("Type of symbol not valid within Pos: %s",
					type->TokenText());
			}

			setupnewnamereference(newname,retval);
			list.Add(retval);
		breakif (getlistseparator(ifile,sep));
		}
	return(list.Code(T_T,pvalue));
	}
}
					   
DataInst*	toplevel_abs(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_abs;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;
enum		XClusive
			{Xzero=0,Xabs=4,X_x=8,X_y=16,X_z=32}
			Xclusive=Xzero;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (	pvalue->tokencode==T_T
	 	||	pvalue->tokencode==T_pos)
		return(pvalue->instance);
	else
	if (pvalue->tokencode==T_3dsref)
	{
		EmitSysErr("not handling pos renderer IDs here properly yet!");
	}
	else
	if (	(pvalue->tokencode==T_itemS)
		||	(pvalue->tokencode==T_itemG)
		||	(pvalue->tokencode==T_itemA)
		||	(pvalue->tokencode==T_waypoint)
		||	pvalue->tokencode==T_setUID
		)
	{
ChainInst*	retval=new ChainInst(T_pos);	Assert(retval&&"memory!");
		retval->dataref=new ChainInst(T_pos);	Assert(retval->dataref&&"memory!");

		ChainInst	*targptr;

		targptr = new ChainInst(T_target);	Assert(targptr&&"memory!");

  		targptr->dataref = pvalue->instance;

		((ChainInst*) retval->dataref)->dataref= targptr;
		
		return(retval);
	}
	else
	if (	(pvalue->tokencode==T_itemgrp)
		||	(pvalue->tokencode==T_gndgrp)
		||	(pvalue->tokencode==T_airgrp)
		)
	{
ChainInst*	retval=new ChainInst(T_pos);	Assert(retval&&"memory!");
		retval->dataref=new ChainInst(T_pos);	Assert(retval->dataref&&"memory!");
		((ChainInst*) retval->dataref)->dataref=pvalue->instance;
		return(retval);
	}
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be Abs (or item) type, not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
	 		case T_3dsref:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xabs,0,"Absolute",type->TokenText());
				if (Xclusive&(X_x|X_z))
					EmitSysErr("Can't define position after Abs X or Y");
				retval=((LinkInst*) ((ChainInst*) value->instance)->dataref)->sibling->dataref;
			break;
	 		case T_pos:
	 		case T_abs:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xabs,0,"Absolute",type->TokenText());
				if (Xclusive&(X_x|X_z))
					EmitSysErr("Can't define position after Abs X or Y");
				retval=toplevel_target(ifile,value,T_target);
			break;
			case T_setUID:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xabs,0,"Absolute",type->TokenText());
				if (Xclusive&(X_x|X_z))
					EmitSysErr("Can't define position after Abs X or Y");
				retval=toplevel_target(ifile,value,T_setUID);
			break;
	 		case T_x:
				Xclusive=(XClusive)
					repeattest(Xclusive,X_x,0,"Absolute",type->TokenText());
				if (Xclusive&Xabs)
					EmitSysErr("Can't define abs X after position");
				retval=toplevel_x(ifile,value);
			break;
	 		case T_y:
				Xclusive=(XClusive)
					repeattest(Xclusive,X_y,0,"Absolute",type->TokenText());
				retval=toplevel_y(ifile,value);
			break;
	 		case T_z:
				Xclusive=(XClusive)
					repeattest(Xclusive,X_z,0,"Absolute",type->TokenText());
				if (Xclusive&Xabs)
					EmitSysErr("Can't define abs Z after position");
				retval=toplevel_z(ifile,value);
			break;
			default:
				EmitSysErr("Type of symbol not valid within Absolute: %s",
					type->TokenText());
			}

			setupnewnamereference(newname,retval);
			list.Add(retval);
		breakif (getlistseparator(ifile,sep));
		}
	return(list.Code(T_T,pvalue));
	}
}

DataInst*	toplevel_icpt(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_icpt;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be Intercept type, not %s",
			pvalue->TokenText());
	{
		Bool	rv;
		int	i=1;
		for(rv=FALSE,i=2;i;rv=TRUE,i--)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
	 		case T_rel:
	 		case T_setUID:
	 		case T_target:
	 		case T_itemS:
	 		case T_itemG:
	 		case T_itemA:
	 		case T_waypoint:
				retval=toplevel_target(ifile,value,type->tokencode);
			break;
			case T_3dsref:
			case T_pos:
				retval=toplevel_pos(ifile,value);
			break;
			default:
				EmitSysErr("Type of symbol not valid within Intercept: %s - type %s",
					type->TokenText(),getcodename(type->tokencode));
			}

			setupnewnamereference(newname,retval);
			list.Add(retval);
		if (getlistseparator(ifile,sep)!=rv)
			EmitSysErr("Expecting 2 parameters in intercept");
		}
	return(list.Code(T_T,pvalue));
	}
}
DataInst*	toplevel_rel(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_rel;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;
enum		XClusive
			{Xzero=0,Xhdg=1,Xpitch=2,Xrange=4,X_x=8,X_y=16,X_z=32,Xtarg=64}
			Xclusive=Xzero;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be Abs (or item) type, not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
	 		case T_rel:
	 		case T_target:
	 		case T_itemG:
	 		case T_itemA:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xtarg,0,"Relative",type->TokenText());
				if (Xclusive&(Xhdg|Xpitch))
					EmitSysErr("Must define source attitude before rel hdg/pitch statement ");
				if (Xclusive&(X_x|X_z))
					EmitSysErr("Dont define source item for delta X,Z");
				retval=toplevel_target(ifile,value,type->tokencode);
			break;
			case T_icpt:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xtarg,0,"Relative",type->TokenText());
				retval=toplevel_icpt(ifile,value);
			break;
	 		case T_x:
				Xclusive=(XClusive)
					repeattest(Xclusive,X_x,0,"Relative",type->TokenText());
				if (Xclusive&(Xhdg|Xrange))
					EmitSysErr("Can't define rel X after hdg/range in 1 rel statement.");
				if (Xclusive&(Xtarg))
					EmitSysErr("Dont define source item for delta X,Z");
				retval=toplevel_x(ifile,value);
			break;
	 		case T_y:
				Xclusive=(XClusive)
					repeattest(Xclusive,X_y,0,"Relative",type->TokenText());
				if (Xclusive&(Xpitch))
					EmitSysErr("Can't define rel Y after asimuth pitch in 1 rel statement.");
				if (Xclusive&(Xtarg))
					EmitSysErr("Dont define source item for delta X,Z");
				retval=toplevel_y(ifile,value);
			break;
	 		case T_z:
				Xclusive=(XClusive)
					repeattest(Xclusive,X_z,0,"Relative",type->TokenText());
				if (Xclusive&(Xhdg|Xrange))
					EmitSysErr("Can't define rel Z after hdg/range in 1 rel statement.");
				retval=toplevel_z(ifile,value);
			break;
	 		case T_bearing:
	 		case T_hdg:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xhdg,0,"Relative",type->TokenText());
				if (Xclusive&(X_x|X_z))
					EmitSysErr("Can't define hdg/range after rel Z in 1 rel statement.");
				retval=toplevel_bearing(ifile,value);
			break;
	 		case T_asimuth:
	 		case T_pitch:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xpitch,0,"Relative",type->TokenText());
				if (Xclusive&X_y)
					EmitSysErr("Can't define asimuth after rel Y in 1 rel statement.");
				retval=toplevel_pitch(ifile,value);
			break;
			case T_range:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xrange,0,"Relative",type->TokenText());
				if (Xclusive&(X_x|X_z))
					EmitSysErr("Can't define hdg/range after rel Z in 1 rel statement.");
				retval=toplevel_range(ifile,value);
			break;
			case T_rangepc:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xrange,0,"Relative",type->TokenText());
				if (Xclusive&(X_x|X_z))
					EmitSysErr("Can't define hdg/range after rel Z in 1 rel statement.");
				retval=toplevel_rangepc(ifile,value);
			break;
			default:
				EmitSysErr("Type of symbol not valid within Relative: %s",
					type->TokenText());
			}

			setupnewnamereference(newname,retval);
			list.Add(retval);
		breakif (getlistseparator(ifile,sep));
		}
	if (	Xclusive&(Xhdg|Xpitch)
		 && !(Xclusive&(Xrange))
		)
		EmitSysErr("Rel statement contains bearing or asimuth, but no range!");
	return(list.Code(T_T,pvalue));
	}
}

DataInst*	toplevel_att(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_att;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;
enum		XClusive
			{Xzero=0,Xhdg=1,Xpitch=2,Xroll=4,Xtarg=8,Xrange=16}
			Xclusive=Xzero;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be Abs (or item) type, not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
	 		case T_rel:
	 		case T_target:
	 		case T_itemG:
	 		case T_itemA:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xtarg,0,"Attitude",type->TokenText());
				if (Xclusive&(Xhdg|Xpitch|Xroll))
					EmitSysErr("Item to copy hdg from must come before deltas!");
				retval=toplevel_target(ifile,value,type->tokencode);
			break;
			case T_icpt:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xtarg,0,"Relative",type->TokenText());
				retval=toplevel_icpt(ifile,value);
			break;
	 		case T_hdg:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xhdg,0,"Attitude",type->TokenText());
				retval=toplevel_bearing(ifile,value);
			break;
	 		case T_pitch:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xpitch,0,"Attitude",type->TokenText());
				retval=toplevel_pitch(ifile,value);
			break;
	 		case T_roll:
				Xclusive=(XClusive)
					repeattest(Xclusive,Xroll,0,"Attitude",type->TokenText());
				retval=toplevel_roll(ifile,value);
			break;
			default:
				EmitSysErr("Type of symbol not valid within Attitude: %s",
					type->TokenText());
			}

			setupnewnamereference(newname,retval);
			list.Add(retval);
		breakif (getlistseparator(ifile,sep));
		}
	return(list.Code(T_T,pvalue));
	}
}

DataInst*	toplevel_squadron(file	ifile,TokenName	*pvalue)
{
const	TokenCode	T_T=T_squadron;
TokenName	*type,*newname,*value,*sep;
DataInst 	*retval;
LPair	 	list;
enum		XClusive
			{Xzero=0,Xhome=1,Xtype=2,Xskill=4,Xchar=8,Xtext=16}
			Xclusive=Xzero;

	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,T_T));
	else
	if (pvalue->tokencode==T_T)
		return(pvalue->instance);
	else
	if (pvalue->tokencode!=T_brktopen)
		EmitSysErr("Argument must be Abs (or item) type, not %s",
			pvalue->TokenText());
	{
		for(;;)
		{
			GetTypeAndValue(ifile,type,newname,value,sep);
			if (type)
			switch (type->tokencode)
			{
			case T_squadron:
				 retval=toplevel_squadron(ifile,value);
			break;
			case T_paintscheme:
				 retval=toplevel_paintscheme(ifile,value);
			break;
			case T_home:
				 retval=toplevel_home(ifile,value);
			break;
			case T_type:
				 retval=toplevel_type(ifile,value);
			break;
			case T_skill:
				 retval=toplevel_skill(ifile,value);
			break;
			case T_character:
				 retval=toplevel_character(ifile,value);
			break;

			default:
				EmitSysErr("Type of symbol not valid within Attitude: %s",
					type->TokenText());
			}

			setupnewnamereference(newname,retval);
			list.Add(retval);
		breakif (getlistseparator(ifile,sep));
		}
	return(list.Code(T_T,pvalue));
	}


}

DataInst*	toplevel_paintscheme(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_paintscheme));
}

DataInst*	enumval_list(file	ifile,TokenName	*pvalue,TokenCode	defaultcode,TokenName* sep)
{
TokenName	*type,	*newname,	*value;
DataInst	*retval;
LPair	 	list;
TokenCode	retcode=defaultcode;
			retval=toplevel_enumval(ifile,pvalue,defaultcode);
			list.Add(retval);
			while (!getlistseparator(ifile,sep))
			{
				GetTypeAndValue(ifile,type,newname,value,sep);
				retval=toplevel_enumval(ifile,value,defaultcode);
				if (retval->tokencode!=defaultcode)
					if (	retval->tokencode==T_count
						||	retval->tokencode==T_int
						||	retval->tokencode==T_nint
						)
						retcode=T_count;
					else
						EmitSysErr("Entry in list not same as list type");
				list.Add(retval);
			}
			if (retcode==T_count)
				return(list.Code(T_list,pvalue));
			else
			{
			ChainInst*
				tmplink=new	ChainInst(defaultcode);	Assert(tmplink&&"memory!");
				tmplink->dataref=list.Code(T_list,pvalue);
				return(tmplink);
			}
}
DataInst*	toplevel_enumval(file	ifile,TokenName	*pvalue,TokenCode	defaultcode)
{
TokenName	*type,	*newname,	*value,	*sep;
DataInst	*retval;
LPair	 	list;
TokenCode	selcode=T_unknown,	conttype=T_count,
			starttype=T_count,steptype=T_count,divtype=T_count;
	if (pvalue->tokencode==T_unknown)
		return(initchainref(pvalue,defaultcode));
	else
	if (pvalue->tokencode!=T_brktopen)
		return(pvalue->instance);
	else
	{
		GetTypeAndValue(ifile,type,newname,value,sep);
		if (type)
		{
			if (newname)
				EmitSysErr("Can't perform assignment inside Random/Select");
			selcode=type->tokencode;

			if (selcode==T_list)
				RETURN(enumval_list(ifile, value,defaultcode,sep));

			if (	(selcode!=T_random)
				&&	(selcode!=T_select)
				)
				EmitSysErr("Expecting Select or Random inside enum{");
			retval=toplevel_enumval(ifile,value,defaultcode);
			list.Add(retval);
			conttype=retval->tokencode;

			if (!getlistseparator(ifile,sep))
			{
				GetTypeAndValue(ifile,type,newname,value,sep);
				if (newname)
					EmitSysErr("Can't perform assignment inside Random/Select");
				if (type)
				{
					retval=toplevel_enumval(ifile,value,defaultcode);
					list.Add(retval);
					starttype=conttype;
					conttype=retval->tokencode;

					if (!getlistseparator(ifile,sep))
					{
						GetTypeAndValue(ifile,type,newname,value,sep);
						if (newname)
							EmitSysErr("Can't perform assignment inside Random/Select");
						if (type)
						{
							retval=toplevel_enumval(ifile,value,defaultcode);
							list.Add(retval);
							steptype=retval->tokencode;

						}

						if (!getlistseparator(ifile,sep))
						{
							if (selcode==T_random)
								EmitSysErr("Only expecting 3 params in Random");

							GetTypeAndValue(ifile,type,newname,value,sep);
							if (newname)
								EmitSysErr("Can't perform assignment inside Random/Select");
							if (type)
							{
								retval=toplevel_enumval(ifile,value,defaultcode);
								list.Add(retval);
								divtype=retval->tokencode;

								if (!getlistseparator(ifile,sep))
									EmitSysErr("Only expecting 4 params in Select");
							}


						}

					}
				}
			}
		}
		if (	(steptype==T_count)||(steptype==T_nint)||(steptype==T_int)	)
			steptype=conttype;
		if (	(starttype==T_count)&&(starttype==T_nint)&&(starttype!=T_int)
			 && (starttype!=steptype)
			)
				EmitSysErr("A:Types don't match for params in Select/Random");
		if (	(steptype==T_count )
			&&	(defaultcode!=T_count)
			)
			return(list.Code(selcode,pvalue));
		else
		{
			if (steptype==T_int || steptype==T_nint)
				steptype=T_count;
			retval=new ChainInst(steptype);	Assert(retval&&"memory!");
			((ChainInst*) retval)->dataref=list.Code(selcode,pvalue);
			return(retval);
		}
	}
}

DataInst*	toplevel_enumorint(file	ifile,TokenName *pvalue,TokenCode T)
{
DataRef	tmpenumval=toplevel_enumval(ifile,pvalue,T);
	if (tmpenumval->tokencode==T)
		return(tmpenumval);
	else
	if (
			(tmpenumval->tokencode!=T_int)
		&&	(tmpenumval->tokencode!=T_nint)
		&&	(tmpenumval->tokencode!=T_count)
		&&	(tmpenumval->tokencode!=T_random)
		&&	(tmpenumval->tokencode!=T_list)
		&&	(tmpenumval->tokencode!=T_select)
		)
		EmitSysErr("Expecting integer for %s, but got %s",
			getcodename(T),
			pvalue->TokenText());
	{
	ChainInst*
		tmplink=new	ChainInst(T);	Assert(tmplink&&"memory!");
		tmplink->dataref=tmpenumval;
		return(tmplink);
	}
}
DataInst*	toplevel_enumorangle(file	ifile,TokenName *pvalue,TokenCode T)
{
DataRef	tmpenumval=toplevel_enumval(ifile,pvalue,T);
	if (tmpenumval->tokencode==T)
		return(tmpenumval);
	else
	if (
			(tmpenumval->tokencode!=T_int)
		&&	(tmpenumval->tokencode!=T_angle)
		&&	(tmpenumval->tokencode!=T_random)
		&&	(tmpenumval->tokencode!=T_list)
		&&	(tmpenumval->tokencode!=T_select)
		)
		EmitSysErr("Expecting angle for %s, but got %s",
			getcodename(T),
			pvalue->TokenText());
	{
	ChainInst*
		tmplink=new	ChainInst(T);	Assert(tmplink&&"memory!");
		tmplink->dataref=tmpenumval;
		return(tmplink);
	}
}

char* endstring="}";

DataInst*	toplevel_text(file	ifile,TokenName *pvalue,TokenCode T)
{
string 	outbuf=wordbuff;
char c;
TokenName* newtoken;
int bracount=1;
	*(outbuf++)=' ';
	if (pvalue->tokencode==T_brktopen)
	{
		int count=0;
		forever
		{
			c=(char) fgetc(ifile);
			if (c=='{')
				bracount++;
			if (c=='}')
				if (bracount--)
					break;
			if (count++<250)
				*(outbuf++)=c;
		}
		*outbuf=0;

		findspelling(wordbuff,newtoken);

		return (new StringInst(T,newtoken));

	}
	else
		EmitSysErr("Text comment not quoted? Use brackets to quote.");


	return (NULL);
}

DataInst*	toplevel_inwing(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_inwing));
}

DataInst*	toplevel_inform(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_inform));
}

DataInst*	toplevel_skill(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_skill));
}

DataInst*	toplevel_morale(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_morale));
}

DataInst*	toplevel_character(file	ifile,TokenName	*pvalue)
{
DataRef	tmpenumval=toplevel_enumval(ifile,pvalue,T_character);
	if (tmpenumval->tokencode!=T_character)
		EmitSysErr("Expecting character enum, but got %s",
			pvalue->TokenText());
		return(tmpenumval);

}

DataInst*	toplevel_damage(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_damage));
}

DataInst*	toplevel_bombs(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_bombs));
}

DataInst*	toplevel_vel(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_vel));
}

DataInst*	toplevel_level(file	ifile,TokenName	*pvalue)
{
ChainInst	*tmplink;
DataRef	tmpenumval=toplevel_enumval(ifile,pvalue,T_level);
	if (tmpenumval->tokencode==T_level)
		tmplink=(ChainInst*)tmpenumval;
	else
	if (	(tmpenumval->tokencode==T_random)
		||	(tmpenumval->tokencode==T_select)
		||	(tmpenumval->tokencode==T_list)
		)
		EmitSysErr("Can't set the Level to random!");
	else
	if (	(tmpenumval->tokencode!=T_int)
		&&	(tmpenumval->tokencode!=T_count)
		)
		EmitSysErr("Expecting integer for Level, but got %s",
			pvalue->TokenText());
	else
	{
		tmplink=new	ChainInst(T_level);	Assert(tmplink&&"memory!");
		tmplink->dataref=tmpenumval;
	}
	Current_Level=((IntegerInst*) ((ChainInst*) tmplink)->dataref)->value;
	return(tmplink);
}

DataInst*	toplevel_x(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_x));
}

DataInst*	toplevel_y(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_y));
}

DataInst*	toplevel_z(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_z));
}

DataInst*	toplevel_range(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_range));
}
DataInst*	toplevel_rangepc(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_rangepc));
}
DataInst*	toplevel_count(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_count));
}
DataInst*	toplevel_hours(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_hours));
}
DataInst*	toplevel_mins(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_mins));
}
DataInst*	toplevel_secs(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorint(ifile,pvalue,T_secs));
}
DataInst*	toplevel_UIDband(file	ifile,TokenName	*pvalue)
{
DataRef	tmpenumval=toplevel_enumval(ifile,pvalue,T_UIDband);
	if (tmpenumval->tokencode!=T_UIDband)
		EmitSysErr("Expecting UIDband enum, but got %s",
			pvalue->TokenText());
		return(tmpenumval);
}

DataInst*	toplevel_briefID(file	ifile,TokenName	*pvalue)
{
DataRef	tmpenumval=toplevel_enumval(ifile,pvalue,T_briefID);
	if (tmpenumval->tokencode!=T_briefID)
		EmitSysErr("Expecting briefUI enum, but got %s",
			pvalue->TokenText());
		return(tmpenumval);
}

DataInst*	toplevel_nation(file	ifile,TokenName	*pvalue)
{
DataRef	tmpenumval=toplevel_enumval(ifile,pvalue,T_nation);
	if (tmpenumval->tokencode!=T_nation)
		EmitSysErr("Expecting Nationality enum, but got %s",
			pvalue->TokenText());
		return(tmpenumval);
}

DataInst*	toplevel_shape(file	ifile,TokenName	*pvalue)
{
	if (pvalue->tokencode==T_3dsref)
	{
		EmitSysErr("Not handling 3ds items yet!");
	}
DataRef	tmpenumval=toplevel_enumval(ifile,pvalue,T_shape);
	if (tmpenumval->tokencode!=T_shape)
		EmitSysErr("Expecting shape enum, but got %s",
			pvalue->TokenText());
		return(tmpenumval);
}

DataInst*	toplevel_type(file	ifile,TokenName	*pvalue)
{
DataRef	tmpenumval=toplevel_enumval(ifile,pvalue,T_type);
	if (tmpenumval->tokencode!=T_type)
		EmitSysErr("Expecting planetype/trucktype enum, but got %s",
			pvalue->TokenText());
		return(tmpenumval);
}

DataInst*	toplevel_duty(file	ifile,TokenName	*pvalue)
{
DataRef	tmpenumval=toplevel_enumval(ifile,pvalue,T_duty);
	if (tmpenumval->tokencode!=T_duty)
		EmitSysErr("Expecting duty enum, but got %s",
			pvalue->TokenText());
		return(tmpenumval);
}

DataInst*	toplevel_form(file	ifile,TokenName	*pvalue)
{
DataRef	tmpenumval=toplevel_enumval(ifile,pvalue,T_form);
	if (tmpenumval->tokencode!=T_form)
		EmitSysErr("Expecting formation enum, but got %s",
			pvalue->TokenText());
		return(tmpenumval);
}

DataInst*	toplevel_move(file	ifile,TokenName	*pvalue)
{
DataRef	tmpenumval=toplevel_enumval(ifile,pvalue,T_move);
	if (tmpenumval->tokencode!=T_move)
		EmitSysErr("Expecting movecode/manoeuvre enum, but got %s",
			pvalue->TokenText());
		return(tmpenumval);
}

DataInst*	numeric_event(file	ifile,TokenName	*pvalue)
{
DataRef	tmpenumval=toplevel_enumval(ifile,pvalue,T_event);
	if (tmpenumval->tokencode==T_event)
		return(tmpenumval);
	else
	if (	tmpenumval->tokencode!=T_fname
		&&	tmpenumval->tokencode!=T_list
		&&	tmpenumval->tokencode!=T_random
		)
		EmitSysErr("Expecting Event name, but got %s",
			pvalue->TokenText());
	{
	ChainInst*
		tmplink=new	ChainInst(T_event);	Assert(tmplink&&"memory!");
		tmplink->dataref=tmpenumval;
		return(tmplink);
	}
}

DataInst*	toplevel_wpact(file	ifile,TokenName	*pvalue)
{
DataRef	tmpenumval=toplevel_enumval(ifile,pvalue,T_wpact);
	if (tmpenumval->tokencode!=T_wpact)
		EmitSysErr("Expecting waypoint action enum, but got %s",
			pvalue->TokenText());
		return(tmpenumval);
}
DataInst*	toplevel_apply(file	ifile,TokenName	*pvalue,TokenCode code)
{
	return(toplevel_enumorint(ifile,pvalue,code));
}

DataInst*	toplevel_bearing(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorangle(ifile,pvalue,T_bearing));
}

DataInst*	toplevel_pitch(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorangle(ifile,pvalue,T_pitch));
}

DataInst*	toplevel_roll(file	ifile,TokenName	*pvalue)
{
	return(toplevel_enumorangle(ifile,pvalue,T_roll));
}

DataInst*	toplevel_dirname(TokenName*&evalue,TokenName	*pvalue)
{
	if (pvalue->tokencode!=T_unknown)
		EmitSysErr("Expecting new directory name, not reference");
	{
		FNameInst	*tmp;
		pvalue->instance=
			tmp=new FNameInst;	Assert(tmp&&"memory!");
		tmp->tokentext=pvalue;
		tmp->filenumtext=evalue;
		tmp->tokencode=T_fname;
		tmp->filenumber=NULL;
		if (Battle_Dirs[Current_Level].dirname)
			EmitSysErr("Directory already named for level %i.\n Was: %s, Now: %s",
				Current_Level,Battle_Dirs[Current_Level].dirname,pvalue->TokenText());
		Battle_Dirs[Current_Level].dirname=pvalue->TokenText();
		pvalue->tokencode=T_fname;
		pvalue->usage=U_value;
		pvalue->defined=D_defined;
		if (!Current_Level)
			EmitSysErr("Level has not been set before first fname");
		evalue=NULL;
		return(tmp);
	}
}


DataInst*	toplevel_fname(TokenName*&evalue,TokenName	*pvalue)
{
	if (evalue)
	{
		if (evalue->tokencode==T_unknown)
		{
			evalue->instance=new ChainInst(T_event);
			evalue->instance->tokentext=evalue;
			evalue->tokencode=T_event;
		}
		else
		if (	evalue->tokencode!=T_event
			||	evalue->defined==D_defined
			||	evalue->defined==D_defused
			)
			EmitSysErr("Fwd ref to file (%s) wrong type - from %s(%i)",
				evalue->TokenText(),linesplits[evalue->srcfline],linesplits+evalue->srcfline);
		ChainInst*		tmpch;
		tmpch=(ChainInst*) evalue->instance;
		IntegerInst*	tmpint;
		tmpch->dataref=tmpint=new IntegerInst;
		tmpint->tokentext=evalue;
		evalue->defined=D_defused;
		evalue->usage=U_value;
	}
	if (pvalue->tokencode==T_unknown)
	{
		FNameInst	*tmp;
		pvalue->instance=
			tmp=new FNameInst;	Assert(tmp&&"memory!");
		tmp->tokentext=pvalue;
		tmp->filenumtext=evalue;
		tmp->tokencode=T_fname;
		if (evalue)
		{
			tmp->filenumber=((ChainInst*) evalue->instance)->dataref;
		}
		else
		{
			IntegerInst*	tmpint;
			tmp->filenumber=tmpint=new IntegerInst;
		}
		pvalue->tokencode=T_fname;
		pvalue->usage=U_value;
		pvalue->defined=D_defined;
		((IntegerInst*) tmp->filenumber)->value=Current_Level<<8;
		if (!Current_Level)
			EmitSysErr("Level has not been set before first fname");
		evalue=NULL;
		return(tmp);
	}
	else
	if (pvalue->tokencode!=T_fname)
		EmitSysErr("Expecting filename, but found %s",pvalue->tokentext);
	else
	if (pvalue->defined!=D_defined)
		EmitSysErr("Same filename saved twice!! %s",pvalue->tokentext);
	evalue=NULL;
	return(pvalue->instance);
}
void	OpenDirFiles()
{
	char outname[]="bfieldsA.fil";
	for (int i=0;i<256;i++)
		if (Battle_Dirs[i].dirname)
		{
			if ((Battle_Dirs[i].openhandle=fopen(outname,'t'))==0)
				EmitSysErr("Problems opening file lister: %s",outname);
			fprintf(Battle_Dirs[i].openhandle,"[files]\n%i	dir.dir	//%s\n",
				i,Battle_Dirs[i].dirname);
			outname[7]++;
		}
	if (outname[7]>'Z')
		EmitSysErr("Over 26 battlefield directories!!!");
}

void	CloseDirFiles()
{
	for (int i=0;i<256;i++)
		if (Battle_Dirs[i].openhandle)
			fclose(Battle_Dirs[i].openhandle);
}
Bool	processbfieldtext(file	ifile)
{
TokenName	*type,	*newname,	*value,	*sep;
DataInst	*retval;
	if (filenestlevel==0)
	{
		filenestlevel=1;
		findspelling(ifile,sep);
		if (sep->tokencode!=T_brktopen)
			EmitSysErr("Very bad start. Battlefield didn't start with '{'");
	}
	while (stripwhite(ifile))
	{
		GetTypeAndValue(ifile,type,newname,value,sep);
		if (	newname==NULL
			&& type->tokencode!=T_bfsave		
			&& type->tokencode!=T_fname
			&& type->tokencode!=T_level		
			&& type->tokencode!=T_include
			&& value->tokencode!=T_unknown
			)
			EmitWarning("Unnamed element at top level is not battlefield: %s",
					type->TokenText());
		if (type->tokencode==value->tokencode)
			retval=value->instance;
		else
			switch (type->tokencode)
			{
			case T_include:
			{
				if (newname)
					EmitSysErr("How can you assign an include file?");
				if (value->tokentext==NULL)
					EmitSysErr("Value for include has no text associated?");
string			filename=value->TokenText();
				if (	(filename[0]=='\"') || (filename[0]=='\'')	)
				{
string				t2=filename++;
					while ((*t2!='\"') && *(t2) && (*t2!='\''))	t2++;
					t2[0]=0;
				}


					processbfieldtext(readfile(filename));
					linesplits.Pop();
					retval=NULL;
			}
			break;
			case T_bfsave:
				retval=toplevel_bfsave(ifile,value);
			break;
			case T_itemgrp:
				retval=toplevel_itemgrp(ifile,value);
			break;
			case T_gndgrp:
				retval=toplevel_gndgrp(ifile,value);
			break;
			case T_airgrp:
				retval=toplevel_airgrp(ifile,value);
			break;
			case T_route:
				retval=toplevel_route(ifile,value);
			break;
			case T_itemS:
				retval=toplevel_itemS(ifile,value);
			break;
			case T_itemG:
				retval=toplevel_itemG(ifile,value);
			break;
			case T_itemA:
				retval=toplevel_itemA(ifile,value);
			break;
			case T_waypoint:
				retval=toplevel_waypoint(ifile,value);
			break;
			case T_target:
				retval=toplevel_target(ifile,value,T_target);
			break;
			case T_pos:
				if (value->tokencode==T_3dsref)
					retval=value->instance;
				else
					retval=toplevel_pos(ifile,value);
			break;
			case T_abs:
				retval=toplevel_abs(ifile,value);
			break;
			case T_rel:
				retval=toplevel_rel(ifile,value);
			break;
			case T_att:
				retval=toplevel_att(ifile,value);
			break;
			case T_inwing:
				retval=toplevel_inwing(ifile,value);
			break;
			case T_inform:
				retval=toplevel_inform(ifile,value);
			break;
			case T_skill:
				retval=toplevel_skill(ifile,value);
			break;
			case T_morale:
				retval=toplevel_morale(ifile,value);
			break;
			case T_character:
				retval=toplevel_character(ifile,value);
			break;
			case T_damage:
				retval=toplevel_damage(ifile,value);
			break;
			case T_bombs:
				retval=toplevel_bombs(ifile,value);
			break;
			case T_level:
				retval=toplevel_level(ifile,value);
			break;
			case T_x:
				retval=toplevel_x(ifile,value);
			break;
			case T_y:
				retval=toplevel_y(ifile,value);
			break;
			case T_z:
				retval=toplevel_z(ifile,value);
			break;
			case T_range:
				retval=toplevel_range(ifile,value);
			break;
			case T_vel:
				retval=toplevel_vel(ifile,value);
			break;
			case T_rangepc:
				retval=toplevel_rangepc(ifile,value);
			break;
			case T_int:
				retval=toplevel_count(ifile,value);
			break;
			case T_count:
				retval=toplevel_count(ifile,value);
			break;
			case T_UIDband:
				retval=toplevel_UIDband(ifile,value);
			break;
			case T_briefID:
				retval=toplevel_briefID(ifile,value);
			break;
			case T_nation:
				retval=toplevel_nation(ifile,value);
			break;
			case T_shape:
				retval=toplevel_shape(ifile,value);
			break;
			case T_type:
				retval=toplevel_type(ifile,value);
			break;
			case T_duty:
				retval=toplevel_duty(ifile,value);
			break;
			case T_form:
				retval=toplevel_form(ifile,value);
			break;
			case T_move:
				retval=toplevel_move(ifile,value);
			break;
			case T_wpact:
				retval=toplevel_wpact(ifile,value);
			break;
			case T_icpt:
				retval=toplevel_icpt(ifile,value);
			break;
			case T_bearing:
			case T_hdg:
				retval=toplevel_bearing(ifile,value);
			break;
			case T_asimuth:
			case T_pitch:
				retval=toplevel_pitch(ifile,value);
			break;
			case T_roll:
				retval=toplevel_roll(ifile,value);
			break;
			case T_event:
				retval=toplevel_event(ifile,value);
			break;
			case T_start:
				retval=toplevel_time(ifile,value,T_start);
			break;
			case T_window:
				retval=toplevel_time(ifile,value,T_start);
			break;
			case T_squadron:
				retval=toplevel_squadron(ifile,value);
			break;
			case T_paintscheme:
				retval=toplevel_paintscheme(ifile,value);
			break;
			case T_fname:
				if (newname)
					retval=toplevel_fname(newname,value);
				else
					retval=toplevel_dirname(newname,value);
			break;
			default:
				EmitSysErr("Can't have this type of symbol at top level: %s",
					type->TokenText());
			}

		setupnewnamereference(newname,retval);
		if (retval)	treelist.Add(retval);
 		
		if (getlistseparator(ifile,sep))
		{
			treeroot=treelist.Code(T_everything,NULL);
			return(FALSE);
		}
	}
	fclose(ifile);
	return(TRUE);
}
void	processbfieldtext(string name)
{
	processbfieldtext(readfile(name));
}

Bool	checktoken(file	ifile, string text, TokenCode requiredcode)
{
	TokenName	*tokenname;
	
	if (	testspelling(text,tokenname)
		&& (tokenname->tokencode == requiredcode)	)
	{
		text = getword(ifile);
		return(TRUE);
	}
	else
		return(FALSE);
}

Bool	isnumeric(string numtext, char &sign)
{
	char	compchar;

	compchar = numtext[0];
	sign = '+';

	if (((compchar >= '0') && (compchar <= '9')) || (compchar == '-'))
	{

		if (compchar == '-')
		{

			compchar = *(++numtext);

			if (!((compchar >= '0') &&( compchar <= '9')))
				EmitSysErr("Expecting digit after '-', but found %s",numtext);
			{
				sign = '-';
				return(TRUE);
			}
		}
		else
			return(TRUE);
	}
	else
		return(FALSE);
}

int		texttoint(string text)
{
	char		compchar, sign;
	int			places, count, coreno, fstdec;
	char		temp[80];


	compchar = text[0];
	places = 0;
	count = 0;
	fstdec = 0;
	coreno = 0;

	if (isnumeric(text,sign))
	{
		if (sign == '-')
			compchar = *++text;

		while (compchar && (places == 0))
		{
			if (compchar == '.')
			{
				places = count;
				fstdec = *++text-'0';
			}
			else
			{
				temp[count] = compchar;
				count = count + 1;
				compchar = *++text;
			}
		}

		temp[count] = NULL;

		coreno = atoi(temp);

		if ((places > 0) && (fstdec >= 5))
			coreno = coreno + 1;

		if (sign == '-')
		{
			coreno = 0 - coreno;
		}
	}
	else
		EmitSysErr("Failed to convert to number : %s", text);

		
	return(coreno);
}

string	striptilltoken(file	ifile, TokenCode requiredcode)
{
	char	*text;

	text = getword(ifile);

	while (!checktoken(ifile,text,requiredcode))
		text = getword(ifile);

	return(text);
}

void	pullvertex(file	ifile, int &x, int &y, int &z)
{
	char		*text;
	char		sign;

	x = 0; y = 0; z = 0;

	text = striptilltoken(ifile,T_vertex);	

	Assert (isnumeric(text,sign));
	{
		text = getword(ifile);

		Assert (text[0] == ':');
		{

			text = getword(ifile);

			Assert (	checktoken(ifile,text,T_x)
					&&	(text[0] == ':')	   		);
				x = texttoint(getword(ifile));

			text = getword(ifile);

			Assert (	checktoken(ifile,text,T_y)
					&&	(text[0] == ':')		   	);
				y = texttoint(getword(ifile));

			text = getword(ifile);

			Assert (	checktoken(ifile,text,T_z)
					&&	(text[0] == ':')		 	);
				z = texttoint(getword(ifile));

		}
	}
}

string	pullfaceline(file	ifile, int &a, int &b, int &c)
{
	char		*text;
	string		material;
	char		*temp;
	char		sign;
	int			count;
	char		charcopy;
	Bool		stop;

	a = -1; b = -1; c = -1;
	material = NULL;

	text = striptilltoken(ifile,T_face);

	Assert (isnumeric(text,sign));
	{
		text = getword(ifile);

		Assert (text[0] == ':');
		{
			text = getword(ifile);

			Assert (	checktoken(ifile,text,T_a)
					&&	(text[0] == ':')		  	);
			   	a = texttoint(getword(ifile));

			text = getword(ifile);

			Assert (	checktoken(ifile,text,T_b)
					&&	(text[0] == ':')		 	);
				b = texttoint(getword(ifile));

			text = getword(ifile);

			Assert (	checktoken(ifile,text,T_c)
					&&	(text[0] == ':')		  	);
				c = texttoint(getword(ifile));	 

			text = getword(ifile);

			while (!checktoken(ifile,text,T_mtl))
				text = getword(ifile);

			if (text[0] == ':')
			{
				material = temp = getword(ifile);
			
				count = 0;
				stop = FALSE;

				charcopy = temp[0];
				if (*temp=='"')
					material = ++temp;
				while (*temp!=0 && *temp!='"' && *temp!='.') temp++;
				*temp=0;
								
				if (strcmp(material,"Default") == 0)
					return(NULL);

			}
			else
				EmitSysErr("Material description not found!");

		}
	}

	return(material);
}

void	pullvertices(file	ifile, int noverts, Coordinates* &vertlist)
{
	int			count;
	int			x, y, z;

	vertlist = new Coordinates[noverts];	Assert(vertlist&&"memory!");

	striptilltoken(ifile,T_vertex);

	for(count=0; count<noverts; count++)
	{
	    pullvertex(ifile,x,y,z);
		vertlist[count].x = x * 100;
		vertlist[count].y = z * 100;
		vertlist[count].z = -y * 100;
	}
}

string	pullfaces(file	ifile, int nofaces, Connections* &facelist)
{
	char		*text, *material, *t2;
	int			count;
	int			a, b, c;

	facelist = new Connections[nofaces];	Assert(facelist&&"memory!");

	striptilltoken(ifile,T_face);

	text = pullfaceline(ifile,a,b,c);

	if (text)
	{
		t2=material = new char[strlen(text)+1]; Assert(material&&"memory!");
		while	(*text<='\"')	text++;
		while	(*text<='\"')	t2++[0]=text++[0];
		t2[0]=0;
	}
	else
		material = NULL;

	facelist[0].a = a;
	facelist[0].b = b;
	facelist[0].c = c;

	for(count=1; count<nofaces; count++)
	{
		pullfaceline(ifile,a,b,c);

		facelist[count].a = a;
		facelist[count].b = b;
		facelist[count].c = c;
	}

	return(material);
}

Bool	checkforroute(Connections *facelist, int nofaces, int noverts)
{
	int			common, number, count;
	Bool		isroute;
	int			prev1, prev2;

	if (noverts == 3)
		return(TRUE);

	isroute = TRUE;

	for(count = 1; count < nofaces; count ++)
	{
		common = 0;

		number = facelist[count].a;

	   	if (	(number == facelist[count-1].a) 
			||	(number == facelist[count-1].b) 
			||	(number == facelist[count-1].c)	)
					common = common + 1;

		number = facelist[count].b;

	   	if (	(number == facelist[count-1].a) 
			||	(number == facelist[count-1].b) 
			||	(number == facelist[count-1].c)	)
					common = common + 2;

		number = facelist[count].c;

	   	if (	(number == facelist[count-1].a) 
			||	(number == facelist[count-1].b) 
			||	(number == facelist[count-1].c)	)
					common = common + 4;

		switch (common)
		{
		case 1:
		{
		}
		break;
		case 2:
		{
		
			prev1 = facelist[count].a;
			prev2 = facelist[count].c;
			
			facelist[count].a = facelist[count].b;
			facelist[count].b = prev2;
			facelist[count].c = prev1;
		}
		break;
		case 4:
		{
			
			prev1 = facelist[count].b;
			prev2 = facelist[count].a;
			
			facelist[count].a = facelist[count].c;
			facelist[count].b = prev2;
			facelist[count].c = prev1;
		}
		break;
		default:
			isroute = FALSE;
		}
		
	}

	if (isroute)
	{
		number = facelist[0].a;

	   	if (number == facelist[1].a)
		{
			prev1 = facelist[0].a;
			prev2 = facelist[0].c;
			
			facelist[0].a = facelist[0].b;
			facelist[0].b = prev2;
			facelist[0].c = prev1;
		}

		number = facelist[0].b;

		if (number == facelist[1].a)
		{
			prev1 = facelist[0].b;
			prev2 = facelist[0].a;
			
			facelist[0].a = facelist[0].c;
			facelist[0].b = prev2;
			facelist[0].c = prev1;
		}

	}

	return(isroute);

}
	
void	get3dsentry(file	ifile)
{	
	char		name[80], *nexttext, letter;
	char		nvertstext[80], nfacestext[80];
	Bool		finished, route;
	int			noverts, nofaces, vfrom;
	Coordinates	*vertex;
	Connections	*face;
	char		tag[4];
	char		routename[80];
	char		*material;


	material=getword(ifile);
	nexttext=name;
	while (*material<='\"')	material++;
	while (*material>'\"')	nexttext++[0]=material++[0];
	nexttext[0]=0;

	finished = FALSE;

	nexttext=striptilltoken(ifile,T_vertex);
	Assert (*nexttext==':');
	noverts = texttoint(getword(ifile));
	nexttext = getword(ifile);
	nexttext = getword(ifile);
	Assert (*nexttext==':');
	nofaces = texttoint(getword(ifile));


	if (noverts <= 30)
	{
		pullvertices(ifile,noverts,vertex);
		material = pullfaces(ifile,nofaces,face);

		route = checkforroute(face,nofaces,noverts);

		if (route)
		{
			for(vfrom = 0; vfrom < noverts; vfrom++)
			{
				letter = (char)('A' + vfrom);

				tag[0] = '_';
				tag[1] = letter;
				tag[2] = 0;

				strcpy(routename,name);
				strcat(routename,tag);
				add3dsentry(routename, vertex[vfrom].x, vertex[vfrom].y,
							vertex[vfrom].z, NULL);
			}
		}
		else
			add3dsentry(name, vertex[0].x, vertex[0].y, vertex[0].z, material);
																
		delete []material;										
		delete []face;
		delete []vertex;
	}

}

void	studiointerpreter(file	ifile)
{
	char		*nexttext;

	while (stripwhite(ifile))
	{

		nexttext = getword(ifile);

		if (	checktoken(ifile,nexttext,T_named)
			&&	checktoken(ifile,nexttext,T_object)	)
		{
			if (nexttext[0] != ':')
				EmitSysErr("':' was expected...");

			get3dsentry(ifile);
 		}
	}

	fclose(ifile);
}

int	main(int	argc,string	argv[])
{

	if (argc<3)
		EmitSysErr("MakeBF: Battlefield binary maker.\n"
					"3 parameters:\n"
					"\tinitialising response file name,\n"
					"\tmain battlefield source file name,\n"
					"\toutput directory name(s) (linked to level?).\n"
					"\nPlease try again!\n"
				);
	if (argc==5)
	{
		Flag_On_SysErr=argv[4];
		argc=4;
	}
	addfixedspellings();
	interpretresponse(argv[1]);
	if (!(argc==4 && *(UWord*)argv[3]==*(UWord*)"-M"))
		if (unshaped3ds)
			EmitWarning("Total number of 3ds objects with no shape= %i",unshaped3ds);
	sortuidtable();
	processbfieldtext(argv[2]);
	setwritefile(argv[3]);
	ufile	outfile=NULL;
	filenestlevel=0;
	treeroot->SaveTxt(NULL,0);
	if (filenestlevel)	EmitSysErr("There were undefined symbols. Please investigate.");
	UFILE	StdOut;
	StdOut.written=TRUE;
	StdOut.f=stdout;
	OpenDirFiles();
 	treeroot->PreSave(&StdOut,0);
	if (argc==4 && *(UWord*)argv[3]==*(UWord*)"-M")
	{
		treeroot->PreSave2(&StdOut,0);
		argc=3;
	}
	else
	{
		UIDlistfile=fopen("h\\uidvals.g",'t');
		fprintf(UIDlistfile,"//----------------------------------------\n");
		fprintf(UIDlistfile,"//Filename:	h\\uidvals.g\n");
		fprintf(UIDlistfile,"//Made by:		Makebf\n");
		fprintf(UIDlistfile,"//Desc:		Included into uniqueid.g to name uids\n");
		fprintf(UIDlistfile,"//----------------------------------------\n");
		fprintf(UIDlistfile,"#ifndef	uidvals_included\n");
		fprintf(UIDlistfile,"#define	uidvals_included\n");
		treeroot->PreSave2(&StdOut,0);
		fprintf(UIDlistfile,"#endif\n");
		fclose(UIDlistfile);
		UIDlistfile=NULL;
	}

	CloseDirFiles();
	if (argc>3)
	 	treeroot->SaveTxt(outfile=writefile("TextFour.err",'t'),0);
	else
	 	treeroot->SaveTxt(outfile=NULL,0);
	if (filenestlevel)	EmitSysErr("There were undefined symbols. Please investigate.");
	if (outfile) fclose(outfile);
 	treeroot->SaveBin(NULL,0);
    return(0);
}

void item::InterceptandRange( COORDS3D * ) {}
item * WorldStuff::getfirstitem( short unsigned ) {return NULL;}
WorldStuff * mobileitem::currworld;
int TransientItem::transcount;

#endif
