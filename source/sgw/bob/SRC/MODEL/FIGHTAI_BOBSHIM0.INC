/* BOB-FAI-1: the places where MiG Alley's FIGHTAI.CPP called MA-only services, answered for Battle of Britain.
   Included before namespace fai. Everything here is a plain default; the 1940 data comes from the type files. */
/* the jet types of the original do not exist here: these never match a Battle of Britain type */
static const int F86 = -100, MIG15 = -101, CMIG15 = -102;
#include "BALLIST.H"
/* ballistics: no drag/drop model in this game's bullets (MA-BULLET-DRAG-1 is MA's) -- time of flight = range / muzzle velocity */
enum { MAR_50 = 0 };
static int ma_round_of_lt(int) { return 0; }
static double ma_tof_factor(int r, double alt, double d, double vm, double vme) { return bob_tof_factor(r, alt, d, vm, vme); }	/* BOB-FAI-1 s3: the round's own drag (BALLIST.H, as CalcLead) */
static bool ma_bdrag_old() { return true; }	/* no bullet drop term (the time of flight does carry the drag) */
static bool ma_bairframe_old() { return true; }
static const double ma_round_k7[4] = { 0, 0, 0, 0 };
static double ma_sigma14(double) { return 1.0; }
/* terrain outside the landscape (MA's height map) and the AI's visual-detection test: seen */
extern "C" int bob_coarse_ground_cm(long x_cm, long z_cm);	/* BOB-FAI-AGL-1: SRC/3D/MIGLAND.CPP, whole-map coarse grid, -1 unknown */
static int ma_hmap_ground_cm(long x, long z) { return bob_coarse_ground_cm(x, z); }
int bob_ai_los(AirStrucPtr eye, AirStrucPtr trg, float* azo, float* elo);	/* AI/MSGAI.CPP (AI-VIS-1): 0 seen, 1 airframe, 2 sun, 3 blocked, 4 no model */
static int ma_ai_los(AirStrucPtr e, AirStrucPtr t, float* a, float* l) { static const bool s_off = getenv("BOB_FAI_VIS_OFF") != 0; return s_off ? 0 : bob_ai_los(e, t, a, l); }
bool bdg_pilot_cant_aim(AirStrucPtr);
static bool ma_pilot_cant_aim(AirStrucPtr a) { return bdg_pilot_cant_aim(a); }	/* BOB-PILOT-MA-1 s2 (off unless BOB_FAI=1) */
template<class T> static inline T fai_max(T a, T b) { return a > b ? a : b; }
template<class T> static inline T fai_min(T a, T b) { return a < b ? a : b; }
int bdg_nerve(AirStrucPtr);	/* BOB-PILOT-MA-1: MOVECODE/MOVEALL.CPP sub-skill */
