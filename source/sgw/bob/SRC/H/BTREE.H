#ifndef	BTREE_Included
#define	BTREE_Included

typedef	struct 	Base_Obj3D 	BaseObj3D,	*BaseObj3DPtr;
typedef	struct	Land_Obj 	LandObj3D,	*LandObj3DPtr;
typedef struct	Obj_3D		Obj3D,		*Obj3DPtr;

enum	ObjectType : int;

 struct	Obj_3D : public Base_Obj3D
 {
 	itemptr		ItemPtr;
 	animptr		AnimPtr;
 	fpCOORDS3D	Body;
 	UWord		Shape;
 	ANGLES		AngH,
 				AngC,
 				AngR;
	UByte		copySize;
	UByte		pad1;
	UByte		pad2;
	UByte		pad3;

 };


class	ViewPoint;
#define	DEFAULT_BTREE 0

class	btree
		{
			Obj3DPtr		*item_list_header;

			ANGLES	hdgBuffet,pitchBuffet,rollBuffet;

			SLong	farobj,
					objcount;

			BaseObj3DPtr	start_index;

			CLib3D *g_lpLib3d;
			ViewPoint* View_Point;
			SWord	item_list_index,
					item_list_size;

			public:
				CON				btree(SLong, SLong );
				DES				~btree();

				BaseObj3DPtr 	Get3DArea(ObjectType);
				void			SetupBTree(CLib3D *lib3d,ViewPoint* v)
								{g_lpLib3d=lib3d;View_Point=v;}
				void 			insert_object(BaseObj3DPtr );
				void 			insert_object2(BaseObj3DPtr );
				void			draw_object(CLib3D *,ViewPoint* vp);
				void			nz_draw_object(CLib3D *,ViewPoint* vp);
				void  			Clear3DArea();
				void			PreparePossMoveCycle();

				void SetHPRBuffet(ANGLES,ANGLES,ANGLES);

			struct ObjectRec
			{
				enum {MAX_OBJECTS=4096};

				ULong	numItems;
				bool	somethingvisible;
				D3DVECTOR pos[MAX_OBJECTS];
				D3DVALUE rad[MAX_OBJECTS];
				ULong itemFlag[MAX_OBJECTS];
				ULong range[MAX_OBJECTS];
				Obj_3D	obj3d[MAX_OBJECTS];
			};
			static ObjectRec objectRec;

			private:
				void  			recurse(BaseObj3DPtr );
				void  			nz_recurse(BaseObj3DPtr );
				void  			drw_obj(BaseObj3DPtr );
				void			drw_static(BaseObj3DPtr );
				void			drw_shadeoverride(BaseObj3DPtr );
				void			drw_mobile(BaseObj3DPtr );
				void			drw_shadow(BaseObj3DPtr );
				void			drw_cockpit(BaseObj3DPtr );
				BaseObj3DPtr	RecycleObj3D();
				void			drw_map(BaseObj3DPtr );

			protected:

		};

#endif
