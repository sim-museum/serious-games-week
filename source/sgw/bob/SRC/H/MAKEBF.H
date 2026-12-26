#ifndef	MAKEBF_Included
#define	MAKEBF_Included
	#include	"FLYINIT.H"

#define	DEFAULT_MAKEBF 0

enum	UsageType {
			U_typename,
			U_enumequiv,
			U_value,
			U_structrtn,
			U_punctuation
		};

enum	Defined {	D_dontcare=0,D_used=1,D_defined=2,D_defused=3};


enum	TokenCode {
			T_sortentry,T_unknown,
			T_brktopen,T_brktclose,T_comma,T_equals,T_times,
			T_question,
			T_int,T_byte,T_word,T_long,T_count,
			T_nint,T_nbyte,T_nword,T_nlong,
			T_include,
			T_3dsref,T_mainprog,

			T_bfsave,T_itemgrp,T_gndgrp,T_airgrp,T_route,
			T_itemS,T_itemG,T_itemA,T_waypoint,
			T_target,T_pos,T_abs,T_rel,T_att,T_leader,
			T_inwing,T_inform,T_damage,T_level,
			T_skill,T_morale,T_character,
			T_x,T_y,T_z,
			T_enum,T_UIDband,T_briefID,T_nation,T_shape,
			T_type,T_duty,T_form,T_move,T_wpact,
			T_angle,T_bearing,T_asimuth,T_range,
			T_hdg,T_pitch,T_roll,
			T_fname,T_setUID,T_setval,
			T_random,T_select,T_list,
			T_event,T_start,T_window,T_hours,T_mins,T_secs,
			T_vel,T_paintscheme,
			T_attmethod,T_pattern,T_radiosilence,
			T_repeat,  T_linklist,	T_everything,
			T_named, T_object, T_vertex,T_face,
			T_a, T_b, T_c, T_mtl,
			T_icpt,T_rangepc,
			T_squadron,T_home,T_follower,T_attacker,T_bombs,
			T_comment,T_name,T_family,
			T_applyac,T_applyelt,T_applyflight,T_applygroup,T_applywave,
			T_Last=255
		};

struct	GlobalRef
	{	void* reference;
		UWord	fieldsize:5,
				fieldshift:5,
				ptrindx:5,
				spare:1;
	};

extern	GlobalRef	BFieldGlobalTable[];



#endif
