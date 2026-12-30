/* BOB-FAI-1: MiG Alley's campaign layers (LEARN-1/2, YALU, RED-LIMITS, MIG-BLESSE, radio follow-me) are not part of the
   Battle of Britain port. Their hooks stay in the decision code as the inactive side of each test. */
enum { BL_DEPTH = 0, BL_AVOID_RUN, BL_AVOID_ROUTE, BL_HOME_RUN, BL_SAFE, BL_UNSEEN, BL_BOUNCE_RUN, BL_BOUNCE_DEF, BL_N };
static bool bl_is_mig(AirStrucPtr) { return false; }
static bool bl_on(const Pilot&) { return false; }
static bool learn_on(AirStrucPtr);
static bool yalu_sabre(AirStrucPtr) { return false; }
static double bl_yalu_km(V3, V3* = 0) { return 1e9; }
static bool red_blocked(Pilot&, AirStrucPtr, AirStrucPtr) { return false; }
static void bl_look(Pilot&, AirStrucPtr) {}
static bool bl_seen(const Pilot&, int, double) { return true; }
static AirStrucPtr bl_nearest_seen(const Pilot&, AirStrucPtr, double& dn) { dn = 1e9; return 0; }
static void bl_event(Pilot&, AirStrucPtr, int) {}
static void bl_run(Pilot&, AirStrucPtr, int) {}
static bool bl_safe(const Pilot&, AirStrucPtr) { return false; }
static WayPointPtr bl_wp_over_yalu(AirStrucPtr, int&) { return 0; }
static bool bl_advantage(AirStrucPtr, AirStrucPtr) { return true; }
static bool bl_breakoff(Pilot&, AirStrucPtr, AirStrucPtr, double) { return false; }
static bool yalu_check(Pilot&, AirStrucPtr, AirStrucPtr) { return false; }
static bool red_check(Pilot&, AirStrucPtr, AirStrucPtr) { return false; }
static void announce(AirStrucPtr, int) {}
static bool yalu_tr() { return false; }
