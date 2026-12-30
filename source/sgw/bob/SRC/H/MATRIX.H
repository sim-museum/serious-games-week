#ifndef	matrix_Included
#define	matrix_Included

#include	"3DDEFS.H"
#include	"VERTEX.H"
#include	"DISPLAY.H"

class	matrix
		{
			Float	fpxscale,fpyscale,fpzscale;
			Float	aspectRatio;
			ANGLES	viewConeAngle;

			public:

			Float	fpMaximumZ;

				Float	FoV;

				void	SetZScale();
				void	TransformAngles(ANGLES,ANGLES,ANGLES,ANGLES&,ANGLES&,ANGLES&);

				void	ViewAnglesTransform(ANGLES,ANGLES,ANGLES,
											ANGLES,ANGLES,
											ANGLES&,ANGLES&,ANGLES&);

				void	TransformAnglesB(SLong,SLong,SLong,
										 ANGLES&,ANGLES&,ANGLES&,
										 ANGLES&,ANGLES&);

				void	generate(ANGLES, ANGLES, ANGLES, MATRIX_PTR);
				void	generate2(ANGLES, ANGLES, ANGLES, MATRIX_PTR);
				void	generater(ANGLES,MATRIX_PTR);
				void	generatep(ANGLES,MATRIX_PTR);
				void	generateh(ANGLES,MATRIX_PTR);

				void	inverse(ANGLES, ANGLES, ANGLES, MATRIX_PTR);

				UWord transform(MATRIX_PTR, SLong&, SLong&, SLong& );

				void	rotate(MATRIX_PTR,SLong&,SLong&,SLong&);

				UWord 	scaleto16bit(SLong&, SLong&, SLong& );

				void	multiply(MATRIX_PTR,MATRIX_PTR);

				Bool 	crossproduct(DoPointStruc &, DoPointStruc &, DoPointStruc &);

				Bool 	accuratecrossproduct(	DoPointStruc &,
												DoPointStruc &,
												DoPointStruc &);

				inline	SLong matrix::realZ(UWord scalefactor)
						{return(ZPlane>>scalefactor);};

				inline	ULong matrix::realZmsk(UWord scalefactor)
						{
							return((ULong )(((SLong )ZMask)>>scalefactor));
						};

				void	SetViewParams(Window*,ANGLES,SLong viewRange=0x7FFFFFFF);

				void	generate(ANGLES, ANGLES, ANGLES, FPMATRIX_PTR);
				void	generate2(ANGLES, ANGLES, ANGLES, FPMATRIX_PTR);
				void	inverse(ANGLES, ANGLES, ANGLES, FPMATRIX_PTR);
				void 	getxdeltas(FPMATRIX_PTR, IFShare& , IFShare& , IFShare& );
				void 	getzdeltas(FPMATRIX_PTR, IFShare& , IFShare& , IFShare& );
				UWord	transform(FPMATRIX_PTR, IFShare&, IFShare&, IFShare& );
				void	transform(FPMATRIX_PTR, DoPointStruc&);
				void	transform_y(FPMATRIX_PTR, SLong, IFShare&, IFShare&, IFShare& );
				UWord	transformNC(FPMATRIX_PTR, IFShare&, IFShare&, IFShare& );
				void	multiply(FPMATRIX_PTR, FPMATRIX_PTR);
				UWord	fptrans(FPMATRIX_PTR,IFShare&,IFShare&,IFShare&);
				void	Transform(FPMATRIX_PTR,Float&,Float&,Float&);


				void inverseMobileMatrix(ANGLES,ANGLES,ANGLES,FPMATRIX&);

				void Generate(ANGLES,ANGLES,ANGLES,FPMATRIX*);
				void GenerateV(ANGLES,ANGLES,ANGLES,FPMATRIX*);
				void Generate2(ANGLES,ANGLES,ANGLES,Float,FPMATRIX*);
				void GenerateXY(Float&,Float&);
				void GenerateRadar(ANGLES,ANGLES,ANGLES,FPMATRIX*);

				void	Generate3DS(Float*,SWord&,SWord&,SWord&);

inline void matrix::transformNC(FPMATRIX_PTR T, DoPointStruc* dp)
{
}

			private:
				void generateh(ANGLES,FPMATRIX&);
				void generatep(ANGLES,FPMATRIX&);
				void generater(ANGLES,FPMATRIX&);


			protected:

		};

extern	matrix	_matrix;

#endif
