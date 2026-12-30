#ifndef	imageMap_Included
#define	imageMap_Included

	#include	"FILEMAN.H"

	#include	"BITFIELD.H"

#define MaxNumberOfImageMaps 512
#define MaxMapDirs 			16

#ifndef	__BCPLUSPLUS__
enum	ImageMapNumber : int;
#else
typedef	int	ImageMapNumber;
#endif
typedef ImageMapNumber *ImageMapListPtr;
struct 	ImageMap_Desc;
typedef ImageMap_Desc
				ImageMapDesc,
				*ImageMapDescPtr;

MINMAX		(ImageMapBit,0,512);
MAKEFIELD 	(ImageMapBit,ImageMapBitMIN,ImageMapBitMAX);

class	 ImageMap
{
	struct	SuperMap
	{
		UWord				offset_8bit;
		UWord				offset_16bit;
		SWord				nomaps;
		ImageMapBitField	imbf;
		ImageMapDescPtr		*imagemaptable;
	};
	SuperMap		superimagemaptable[MaxMapDirs];
	SWord			supercnt;
	
	friend	class	fileblock;
	
	SLong			total_image_mem;
	SLong			total_ac_mem;
	SLong			total_piloted_ac_mem;
	SLong			total_cockpit_mem;

	UWord			list_size,
					list_index;

	SLong			failedcnt;

	public:
			Bool		DoingAC,DoingCock;
			bool		DoingPilotedAC;

			ImageMap();
   			~ImageMap(void );

			void	AddImageMapToGlbList(UWord );
			void 	UnLoadImageMapPtrs(void);
			void 	LoadImageMapPtrs();
 			ImageMapDescPtr	GetImageMapPtrDontLoad(ImageMapNumber imagemap_number)
			{
				UWord	real_imagemap_number = imagemap_number & 0x7FFF; 
				UWord	file_no = real_imagemap_number & 0xFF;
				UWord	dir_no = real_imagemap_number >> 8; 
				return	superimagemaptable[dir_no].imagemaptable[file_no];
			}

 			ImageMapDescPtr	GetImageMapPtr(ImageMapNumber,Bool	skipmap=FALSE);

			SLong	ImageMapMemUsed()	{return total_image_mem;};
			void	InitImageMaps();
			void 	UnLoadImageMaps();
		
	private:
			Bool 	LoadImageMap(SuperMap*,UWord,Bool,Bool	skipmap=FALSE);
			void 	UnLoadImageMap(ImageMapNumber);
			static  void 	FixupImageMap(void*	&dataarea,ULong&	datalengthin);
			void 	UnLoadImageMapPtr(SuperMap*,UWord);

	protected:

};

extern ImageMap  Image_Map;

#endif


