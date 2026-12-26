# Vancouver Ultimate

A women's ultimate game: seven against seven, self-refereed, in 3D. Built with Godot 4.

An early playable version: motion-captured athletes in team kits on a regulation field, playing full points
from the pull to a goal, under a high broadcast camera or a camera behind the play.

## Running it

Install Godot 4.7 (the standard build, not .NET) from godotengine.org, then from this folder:

    godot --path .

To watch the AI play both teams:

    godot --path . -- --autoplay

Pickup in the park straight away: `-- --pickup` (with `--autoplay` to watch it). `--cam=vista` holds a still view
across the field to the far side.

The intro, off unless Settings turns it on ("The intro as the game opens"; `ULT_INTRO=1` plays it for one run), is a
universe point, 13-13 in a game to 14, staged with the game's own players and throws
from a broadcast recording of a famous winning point and a player's account of it, three throws (no team or player is
named). It starts with the other team's deliberate punt: a high backhand from near midfield to a covered receiver in
White's end zone, not to score but to pin White there. It comes down untouched; White's defender picks it up and walks
it to the goal line while the other team runs down and sets its zone round her. White's handler, facing the cup,
hucks an outside-in looping forehand over it to a receiver who lays out for it near the right sideline almost halfway
up; the defence, sure it would not be caught, has already turned back, and the fast break is on. A cutter fakes back
and goes long past her, a floated backhand runs alongside her to well past midfield, and a long, careful forehand
finds the deepest player, alone two steps into the end zone. Neither of those throwers has a mark: the defence is
scrambling after the open deep players. From the disc on the goal line the beats keep the recording's times (the huck
at 4.2 s, the layout at 7, the last throw at 16.3, caught at about 18.6). Then the pile-up, in close: the scorer drops face down on the
grass, the first team-mates there dive on top of her, the rest drop to their knees round the pile and lean over it,
and the beaten sink to their knees, hands on their heads; the bench sprints on from the far sideline, some kneeling
round the pile, the rest jumping, arms up, and nobody stands still. About 37 seconds; any key, button or click skips it. (The menu's "Watch the intro" is set aside for now.)

### Builds

With Godot 4.7.2's export templates installed (the editor's Export dialog downloads them), from this folder:

    godot --headless --path . --export-release "Linux"
    godot --headless --path . --export-release "Windows"
    godot --headless --path . --export-release "macOS"
    godot --headless --path . --export-release "Handheld"

Each goes to `../ultimate_builds/<linux|windows|macos|handheld>/` as one file (the game packed inside). The macOS
build is a zipped app, signed ad hoc and not notarized: the first time, right-click it and choose Open. "Handheld"
is the Linux build for a handheld gaming PC: it starts full screen. On any screen smaller than 1600 x 900 (a
handheld's 1280 x 800, a small laptop) the text and panels are scaled down to fit.

## Two players

Plug two gamepads into the computer, turn on **Two game pads** in the settings and choose **Play a match** or **Pickup in the park** from the menu
(or start with `-- --players=2`, adding `--pickup` for pickup). The first pad plays White, the second the other team,
head to head on one screen. Whichever team has the disc, its pad throws and the other pad defends; after a turnover
they swap. Each pad uses the controls below as for one player.

- **The huddle:** each pad's panel shows its own team. LB and RB set the line, Y and B the defence or offence, and
  the D-pad the force. Each pad's A says its team is ready, and the point starts once both have pressed it.
- **Pulls:** the pulling team's pad pulls.
- **Calls:** the fouled player's pad calls the foul with R3. The other pad answers with A (no contest) or B
  (contest), and the caller can retract with B.
- **Start:** either pad's Start brings up the menu for both.

The keyboard and mouse stay the first player's. At 100% realism (Settings) each pad has its own player's view: the
first in the game's window, the second full screen on the second monitor (with one monitor, a window beside it).

**Practice** with **Two game pads** on (the settings) gives pad 2 the side the computer plays in each practice with an opponent:

- **Throws:** the two take turns, one throw each, with White's thrower. Whoever's turn it is has the controls, and
  the other pad waits (its Start still pauses). Each keeps her own hits and streak, shown side by side at the top.
  The level is shared: either player's hits open the next one, and LB and RB in the menu change it.
- **Offence:** pad 1 attacks with White, pad 2 defends.
- **Defence 1:** pad 2 throws to her receiver (the right stick sends her cut), pad 1 guards the receiver.
- **Mark:** pad 2 throws, pad 1 marks her.
- **Defence 2:** pad 2 attacks with the whole team, pad 1 defends.
- **Swap pads:** the second pad plays White, so the other player gets the first pad's side.

LB and RB in the menu still step through the sessions, and the two players stay two through all of them.

## Pickup in the park

The match is the women's game. Pickup, on the main menu, is the way in: an informal game in a city park, for
learning, under the mixed rules.

The game opens on the main menu with **Pickup in the park** chosen and a pickup game of the computer's players behind
it, with every throw of the bundle on show (PO 12-19). It plays on while the menu is up, uses none of your settings
that change play and is never saved or scored. Choose a row to start it; close the menu without choosing (`Esc`, or
`B` / `Start`) and your own pickup game starts. The menu remembers the game you last chose (Pickup, Play a match or
Practice) for the next start. Under the rows, one line says what each is:

- **Pickup:** an informal game in the park, five a side, to 5 points; the computer's players use every throw, the
  disc physics demo's rolled-over upside-down backhand among them, and play the variety throw challenge as a team: a
  throw one of the team made in its last 19 throws (yours count too) is not chosen again, unless fewer than 10 others
  fit the moment (then the one made longest ago comes back).
- **A match:** the full game in the stadium, seven a side, to 15 points with half time at 8.

- **The park:** a large park at the east end of False Creek, after reference photos of Vancouver's parks (the game's
  name, PO 11-08), laid out so the backdrop tells you which way you face on all four sides (PO 11-21). A lawn of
  uneven greens with cones for the end zones (the same field, no paint) and plenty of open space round it. Along one
  sideline a path, a sand beach with bleached driftwood logs and the water, with a forested shore and jagged,
  layered mountains with snow on the peaks across it; the water bends round behind the west end, the city's towers
  across it in the distance; behind the east end only, a dense wall of tall firs and cedars (whorls of drooping
  needle sprays) with maples in front, green or turning; along the far sideline, well back, the elevated train's
  guideway, the low city beyond it. Bags, bottles and a bench on the sideline. A soft coastal light. Every texture
  is drawn by the code (`scripts/view/park.gd`). The same mountains stand quietly behind the stadium in the match.
  A setting draws chalk round the end zone the offence attacks while you defend (off by default).
- **The trees:** each tree's light is worked out from where its neighbours stand (open towards the lawn and the
  beach, the sun's side a little more). Trunks are bare only to where the groundskeepers prune (about 2 to 3.5 m,
  different on each), higher in the shade where the low branches die off; at the edge the low whorls are closer,
  with more branches, longer and flatter towards the open, and the shaded side loses its low ones. The maples fork
  lower and their crowns hang lower in the open.
- **The elevated train:** the city's driverless light metro on its concrete guideway along the far sideline, out of
  the woods beyond the east end and on over the water towards the city. Trains run each way on their own (every one
  to three minutes each way), four cars at about 70 km/h, white with a dark window band and blue and yellow stripes,
  the destination lit amber on each end: WATERFRONT towards the city, KING GEORGE away from it.
- **The players:** lights against darks (T-shirts in light or dark colours, whatever shorts people came in, no
  numbers), women and men, a few of them older. Each squad is drawn from the city's club game as it is, not the
  whole population: about four in five East Asian, some white, a few South and Southeast Asian, the rest rare; the body kit's
  three skins are blended and tinted for the looks it lacks. The match's White is the city's too, almost all East
  Asian; Maroon, a team from away, mostly white with a few East Asian, as the footage showed it.
- **The rules kept:** five a side (as most pickup is), always three women and two men on each line (most of them East
  Asian women; their hair cut so it reads from the front too, not only from behind). Person to
  person by default; a zone of five is a cup of three, a middle and a deep. Self-officiated calls. A game is to 5.
- **Matchups and roles at random** (PO 12-17): each point every player's role is drawn (two handlers, two cutters
  and a deep in five, so you are a handler about two points in five) and so are the matchups on the line (women with
  women, men with men; you mark her, she marks you). During the point the defence switches as pickup players do: a
  "Switch!" when two attackers cross or one runs a pick, help and switch when a defender is beaten, a quick swap of
  near pairs as the disc moves, the nearest player picked up after a turnover or a stoppage (never the thrower's
  mark; a zone stays a zone). About three switches per team per point it defends (vu_sim `pickup_mix.rs`).
- **The computer's throws** (in pickup and in a match): once a thrower has chosen her receiver and the spot, she
  works out every throw that gets there (the throw bundle above, the keys' throws too), put a little out on the
  receiver's far side from the defender nearest her, and picks the one that spends the least time near a defender
  (one who could get to it before the receiver rules it out at once, going round the receiver's body if there is time;
  against a zone, a throw through the cup is out) and the most time where the receiver can catch it; of throws about
  as good, a flat one before an overhead, then the one she has thrown least lately. So the air bounce goes under a
  mark and floats up to the receiver, the high release goes over a mark's shoulder, and the bend away keeps the disc
  from the receiver's defender. With nobody open by her first read she weighs her three best looks together and
  throws the best of them only if it stays clear of defenders; else she looks again. A handler's off-hand flick is as
  quick to throw as the forehand's and, unexpected, harder for the mark to get a hand to. How far a defender reaches at
  each height (low, waist to shoulder, over the shoulder, a jump) and how long her arm takes are game choices, not
  yet measured.
- **The disc physics demo** (Help): the upside-down backhand, rolled all the way over, at half speed, from a thrower
  to a receiver in the end zone past two defenders standing on the straight line between them: it bends outside-in
  round the first, rolls over upside down through flat, bends inside-out round the second, and is caught. The throw
  is the game's own, flown by the disc model; the defenders stand where its solved flight bows round them, and do
  not play it. Any key or button ends it.
- **The rules** (WFDF Rules of Ultimate 2025-2028): a game to 15 with half time at 8 (pickup to 5, half time at 3;
  the second half starts with the first pull's choices switched); the marker counts only within 3 m (beyond it, or a
  new marker: "Stalling one" again) and only while every defender stands legally: disc space (no part of her within a
  disc's diameter of the thrower) or a double team (another defender within 3 m guarding nobody; running across is
  fine) is called for the thrower, and the count goes back to its last number less one once it is put right; after a
  pick the count is at most six. The mark gets a hand only to a throw on her side: to block the force side she must
  have stepped across (her strike stance, or the "Strike!" call). An arced pass coming down by defenders is a jump ball:
  the defenders who can get there run under it and go up for it with the receiver (`RT` is yours on defence); who
  is under it first, reach, the timing of the jump, more defenders and a hanging disc decide it, about half and half
  when they are level; the defence knocks it away four times in five.
- **Scores:** every practice play and every game is scored out of 100, and 100 needs the hardest settings: full
  speed, gusting wind at a high max, and no help (pausing while throwing, Simple controls, a
  practice play's slow motion, the tight view each take some off). The scores kept are the week's: they start again
  every Monday.
- **The defence learns, the offence mixes:** each team remembers the other's last dozen throws. Hammer after hammer
  (or scoobers, blades), its mark steps back more often, ready to jump, reaching higher for them, its defenders play
  closer to their receivers and set off sooner when one goes up; huck after huck, they play deeper. Any throw that
  hangs (1.5 s or more in the air) is contested: every defender who can get there runs for it flat out, and a
  defender near where it comes down sprints there too. Dump after dump,
  the mark crowds the dump's side and the dump's defender fronts the lane; swing after swing, a zone's cup player
  stands out in the swing's lane and a downfield defender cheats to the break side. The computer's thrower sees what
  the defence has come to expect and leans to something else; it can arc a hammer higher over a jumping mark, and
  throw the upside-down backhand when the mark is on its left. A hammer or scoober falls fast at the catch: caught on the run it is dropped now and then (it has
  to be timed exactly), and nobody lets one come on into the end zone.
- **Receivers attack the disc:** a receiver runs through the catch; she waits a step short to read a floating throw,
  or lets one come on into the end zone, only when no defender could get there in time. Led to a spot, she runs to it
  as the thrower winds up; in stride, she takes it along her run rather than braking to meet it early. A well-placed
  throw to a cutter in stride (led, her defender trailing) is seldom lost to the bid from behind.
- **The continuation:** a cutter already on her cut at speed keeps going through a catch, and the next cutter goes
  straight into hers, no fake, so a new thrower has someone in stride at once.
- **Bodies:** heights vary, women about 1.64 m and men about 1.78 m on average with a spread of about 7 cm each,
  so some women are taller than some men. The men throw further (a quicker fastest release; on this disc model
  the longest huck is still only a couple of metres longer), reach higher if tall, jump a little higher and drop
  more. About one player in ten is left-handed: drawn mirrored, her throws mirrored (her backhand bends the way a
  right-hander's forehand does), her forehand breaking a mark set for right-handers. In a zone a tall man most
  often plays the deep, and when not, usually the cup.
- **Informal:** no disc flips: the side and who pulls are chosen at random. Rolling subs: between points everyone
  who sat comes on while their gender has room on the line, then whoever has played the fewest points running
  (squads of four women and three men). Low stakes (nerves settle). After the
  game everyone walks to a circle at midfield and each team says something good about the other: `A` (or `Enter`)
  starts another game.
- **For learning:** in the huddle a team-mate says one thing, about what just happened (a drop, a stall, a
  turnover, a goal) or the point ahead (pulling or receiving). When a call can be made, or is made, a line says
  what it is and what the answers do.
- **Not yet measured:** the men and the pickup players run as the match's women do (the women's speeds come from
  footage); the men's arm, jump and drops are sized by choice. Their own numbers come from pickup or mixed footage
  later.

## Settings

The menu's Settings page (each line shows its value; `A` changes it; all of it is kept between games):

- **Throw on press** (YES at first): YES, one press of a throw (D-pad, arrow key) throws at once. NO: hold the throw
  to see its path and its reach (a target past what that throw reaches is drawn in to it, the marker orange: "MAX
  RANGE"), let go to throw.
- **The target marker** (bullseye-1219, PO 12-19; not a setting): full size while every throw reaches the target,
  smaller in steps as it passes the reach of the scoober, the blade, the cloud, then the flick, backhand and hammer,
  smallest where only the huck reaches: a reminder to choose a long throw. Each throw's reach is the holder's own (her
  arm, the wind). Past the huck's reach the target stops there (orange, "MAX RANGE"); the throw made always comes down
  at the target or, past its own reach, at that reach.
- **Show throw path** (off at first; PO 12-17): while you aim, the throw's flight drawn as a blue ribbon with a ring
  where it comes down: the target the left stick moves freely, a throw button held (Throw on press NO, or Pause while
  throwing), an arrow key held. One setting, the same in a match, in pickup and in the drills; off, no ribbon anywhere
  (before 12-17 the left stick's free target drew it with the setting off, and its shadow lay on the grass as a second,
  black ribbon: overlays now cast no shadow). The throw practice's own preview (L3 or G) and the throw-bundle practice's
  bands are those drills' tools and stay. Not an aid (PO 12-17: "ultimate throw path is not a cheat"): in a network
  game nobody is told you use it and the host's "aids off" leaves it alone; each player's own setting draws their own
  throws' ribbon.
- **Player numbers overhead** (off at first): each player's number floating over her, to study plays. Off, the
  numbers are the ones on the jerseys.
- **Speed on offence** and **Speed on defence:** 100, 75, 50 or 25% each, for every game: the one for the side your
  team is on (slow with the disc, full speed defending, say). `-` on the keyboard steps the one in play. A practice
  play's own slow motion comes on top.
- **Wind:** none, steady or gusting, and **Max wind** 2 to 12 m/s: steady blows at the max all game, gusting rises
  and falls to it, its direction drawn each game (the match and pickup; throw practice keeps its levels' winds).
  With a wind on, the right stick no longer locks the aim: the team-mate that way still cuts, the left stick says
  where the disc should go, and the wind carries it off that line. Your throws are not solved for the wind; the
  computer's throwers still allow for its steady part.
- **Realism:** 0, 25, 50, 75 or 100%. At 0 the other settings stand as they are. Above it, the game never runs
  slower than the realism (the speed setting and a practice play's slow motion both), and with Wind at none a gusting
  wind blows up to that share of Max wind. At 100% the camera is the player's own view: just behind and over her head
  with a wide lens, for peripheral vision; the thrower looks at her aim, a defender at the thrower, anyone else at
  the disc (`C` still cycles the other cameras). Two pads at 100%: the first pad's player's view is the game's
  window, the second's opens full screen on the second monitor.
- **Controls:** Simple or Full.
- **Keyboard** (off at first; on by itself whenever no gamepad is plugged in, the screens then showing the keys,
  not the pad): keyboard mode, the keyboard and the mouse in place of the first pad (below,
  Controls, Keyboard mode).
- **Pause while throwing** (off at first): the game holds still while you make up a throw. In keyboard mode, while
  an arrow is held: the blue band of the throw's flight appears as you press the arrow (whether or not the flight
  path setting is on), changes with each number pad option you add and as the mouse moves the target, and goes when
  you let the arrow go, the disc thrown and the game running again. With a pad, while a throw's button is held (a
  bumper, a trigger, `X`, `Y` or `A`, with the disc), and the D-pad works as the arrows: held, the throw is chosen
  and its band shown, thrown when it is let go. Another arrow pressed while one is held chooses that throw instead,
  and the first let go does nothing (forehand held, hammer pressed, forehand let go: the hammer, thrown when its
  arrow is let go). The clear throw: `B` with an arrow held (keyboard: `0` / Ins) calls it off, nothing thrown.
- **Variety throw challenge** (off at first; each player her own, two players at one computer each choose; saved
  with the settings): use a different throw each time; the list resets after 20 different throws. Many players only
  know one throw: this trains the others. (The reason, PO 12-17: in US football there is exactly one throw, much like
  ultimate's hammer, and a player from North America has to unlearn that one-throw habit.) While your team has the
  disc a panel under the score line lists every throw and fake: made ones crossed out, the rest bright, the one your
  buttons and triggers would make now lit, and "made 7 of 20". A throw or fake already made this round is refused
  ("Already used: choose another throw"): nothing is thrown, the disc stays in your hand and the count runs on. After
  20 different ones the list starts again ("Round complete: all throws are available again"), so the same throw
  cannot come twice until 19 others have been made.
  - The list follows your controller. **A gamepad:** the throw bundle's 27 throws as its practice table counts them,
    a throw a trigger sweeps (RT, LT or both) four throws, one for each quarter of the trigger's travel (the table's
    four boxes): 93 throws, and the 8 fakes, 101 entries (105 with the upside-down backhand on: it counts as another
    throw while that setting is on). Two gauges on the panel show which quarter each trigger is in now, and the row
    you are about to throw shows which of its quarters you have made; a quarter changes only a little past its edge
    (3 % of the travel), so a trigger resting on an edge does not flicker. Simple controls: the 35 throws without
    bumpers, `X` or `Y` (with their quarters) and the fakes, 43. **The keyboard:** the 27 throws the arrows and the
    number pad make, each once (the keys' trigger levels are not separate throws), the keyboard's 8 own throws (the
    top row's numbers: shoulder-high backhand and forehand, bent-back backhand and forehand, blade, scoober, push
    pass, lefty forehand) and the 8 fakes: 43 (44). Change
    device and the throws both lists share (the ones with no trigger, the fakes) stay made.
  - Counted as what it is: the dump is the throw it turns out to be (a floaty dump to a target behind you the
    floater), Simple's `A` and `Y` the backhand or forehand (high on a break) they throw. A throw that is caught or
    dropped still counts; a fake counts when it is made.
  - Never trapped: when no throw you have not made yet would reach the target (range, angle, wind), the repeat is
    allowed and counted, with a note: "No unused throw reaches that target".
  - The round lasts the match (or the practice, or the pickup game) through its points; a new match starts it again.
    Only your own throws: the computer's players are not affected, and the throw bundle practice keeps its own
    table. In a network game it is the host computer's players' (a joined computer's own players are not held to
    it yet).
- **The intro as the game opens** (off at first): the staged universe point before the menu (above).
- **Gamepad bindings:** every control (the face buttons, bumpers, triggers, D-pad, Back, Start, Guide, the stick
  clicks and both sticks) listed with what it is bound to. `A` on one, then press its new button, or push the axis
  for a trigger (a stick: push it right, then down); the control that had that input takes the old one. `Esc` or six
  seconds of nothing cancels. Three profiles to save and load (JSON files in the game's user folder, the path shown
  on the page), and back to the standard pad's bindings. The gamepad test shows the pad through its bindings. For a
  pad laid out differently from the standard one (a Steam Deck, say), bind it here once.

## Controls

You play White.

### Keyboard mode

Settings, Keyboard: ON. The keyboard is then the first pad, key for button, and the mouse its left stick.

- **The arrows are the D-pad.** On offence, hold one to choose the throw (left backhand, right forehand, up hammer,
  down the dump; down with `9` on, the cloud to the target, with `8` on too the high cloud, flying level about a metre
  higher; down with `8` alone, the floater), and let it go to throw. With Show throw path
  on, the flight shows while the arrow is held. `0` (or `Ins`) with an arrow held calls the throw off: its options
  and its band go, and letting the arrow go does nothing. On defence the arrows run your player.
- **The number pad is the pad's buttons**, laid out as a pad: `7` LT, `8` Y, `9` RT above `4` LB, `5` A, `6` RB, with
  `2` X and `3` B under them. On offence the options latch: pressed once on, again off, and a throw (or `0`) clears
  them, so you need not hold them. `4` inside-out, `6` outside-in, `8` the high release, `2` the low one, `7` the
  air bounce (with `4` or `6` on, how high the hook), `9` more (bend, speed, float). The two triggers come on at
  level 3, all the way; `+` and `-` move the last one through 3, 2, 1 and 0, a quarter of its travel each (the throw
  bundle's four quarters). Fakes (PO 12-17): `Shift` with an arrow fakes that throw (either "Throw on press"
  setting; `2` on first: the low fake); `5` on its own is the pivot fake (`2` on: low); `5` with an arrow held (Throw
  on press NO) still fakes that throw too. `3` the play
  calls, then `8` / `3` / `5` / `2` for the Y / B / A / X call. `.` is L3: the target back 12 m upfield (on defence,
  back on the mark).
- **The top row's numbers throw at the target** (PO 12-17; keyboard mode only: with it off the numbers choose the
  mouse click's throw, as before): `1` backhand, `2` forehand, `3` hammer, `4` blade, `5` scoober (the upside-down
  forehand), `6` push pass, `7` the cloud, `8` the lefty forehand (off hand), `9` the upside-down backhand when it is
  on. `H` latches the shoulder-high release for `1` and `2` (`H` again: off); `Shift` held with `1` or `2` bends it
  back (the break). The keyboard's own throws (blade, scoober, push pass, lefty, the shoulder-high and bent-back
  backhand and forehand) are made only this way; the arrows and the number pad make the gamepad's.
- **The mouse is the left stick:** the target is where it points (a click too, and a click never throws).
- **The right mouse button is the right stick:** a right-click locks the target on the cutter nearest the pointer
  (she cuts now if she was not), or in throw practice on the basket (a locked throw goes in unless the glass is in
  the way). Nothing within 6 m of the pointer: the team-mate that way from the thrower. As with the stick, no lock on
  a huck past 32 m or with the wind on (she still cuts). Once locked, the mouse takes the target back only after it
  has moved about 40 pixels, so a nudge of the hand keeps the lock. Number pad `Enter` locks too: the next open cut
  each press, from the left of the field to the right (none open: the next team-mate, who cuts).
- **`Space` is the tight view:** the camera in close on the traffic round the disc (everyone within 12 m of it) and
  the game at 25%, for the quick short throws that beat a zone; `Space` again goes back to the camera and speed you
  had. **`C` changes the camera** (`Back` on a pad), stepping through every camera; `Enter` never touches it. In
  practice offence and defence each keep their own; in pickup and a match the one you choose stays on both sides,
  starting as the Settings' camera (fixed up and down the field, or your own head).
- **On defence** the arrows (or `WASD`) run your player, and each number pad key acts at once: `8` tight and low,
  `2` the strike to the force side, `3` deny high (each puts you on the thrower's mark if you are off it, and again
  turns it off); `4` force backhand, `6` force forehand, `/` straight up, `+` the trap (the mark moves to it); `*`
  zone, `-` man; `0` Up!; `1` Switch!; `5` makes you the defender the mouse points at; `.` back on the mark; `7` a
  layout (the arrows say which way), `9` a jump. Pause while throwing never holds the game on defence.
- **Between points and in a call** the keys are the pad's buttons too: `4` / `6` the line, `8` / `3` zone or person,
  the arrows the force, `2` held a slow breath, `5` ready; in a call `5` no contest, `3` contest.
- **On screen** the arrows and the number pad take the D-pad wheel's place, each key with what it does now, lit while
  held or on, the triggers' levels as four pips. The help window (`?`) heads each column with its key.

### The mouse and keys (keyboard mode off)

- **On offence:** click a spot on the field to throw there.
  - `1` backhand, `2` forehand, `3` hammer, `4` blade, `5` upside-down forehand (scoober), `6` push pass, `9` upside-down backhand (rolled over), `7` cloud (a floater over a
    zone's cup), `8` lefty forehand (the off-hand flick, a quick break round the mark on the backhand side).
    `H` releases backhands and forehands high, over the mark.
  - Hold `Shift` for inside-out, hold `Space` to huck. A throw too long for a flat pass is thrown as a huck by itself
    (more force and a longer wind-up, thrown with the same plain forehand or backhand).
  - **The huck's power grip** (a fist on the backhand, the fingers together on the rim for the forehand): only the
    backhand and forehand, and the only throw that goes past half the field without its end zones (32 m: regular
    throws stop there). It is any backhand or forehand aimed past 32 m (dialled with the left bumper's hyzer, or
    Simple's huck), and the computer's backhands and forehands from 32 m.
    - **Its flight:** released on a hyzer that the grip's twist turns up to flat over the first second, it slices
      low, climbs gently while fast, tops out a little past halfway, then hovers down steadily: no air bounce, never
      back. It reaches about 62 m at the women's top speed (27 m/s). The right trigger starts it on more hyzer, up
      to 45 degrees (flat at the end of the longest).
    - **Outside-in** (the right bumper, past half the field): released allowing for the twist, less the outside-in's
      anhyzer, so after the twist it flies on about the bank a shorter outside-in has, and aimed for its bend: it
      swings 3-5 m out from the straight line and comes back in to the aim (37-45 m, topping 2.5-4.5 m). With a lot
      of right trigger it swings much wider and higher and can come down a little short.
    - **Without the hyzer** (neither bumper, past half the field): the twist turns it over, so it slides off to the
      side and dives short.
    - **Fit to the footage:** the semifinal's 35-45 m hucks (3.5-4.6 s in the air, low early, about 2.5-3 m up at
      2 s). The twist and how fast it levels are as the PO describes them; the disc model alone could not fly it.
    - **Not a precision throw:** half as inaccurate again as another throw that long. Any other throw aimed past
      half the field is thrown that far and comes down short.
  - The thrower holds the disc by its rim, flat, with her knees flexed, and pivots side to side while she looks.
  - A fake is a throw stopped short: at a team-mate cutting, or an imagined one, through a lane out of the mark's
    sight and clear of the cup, the throw that goes that way (backhand or forehand by the side, the hammer over the
    top, a huck deep) wound up and stopped just before the release. Fakes come at irregular times, often just
    after a team-mate starts a cut, never on a beat. A quarter of the throwers' own side fakes are low releases.
  - The mark bites on a fake that sells: one at a real team-mate on a cut, open, where the play sends the disc
    (with the force against a person defence, the hammer over a zone's cup, the dump late in the count), shown low,
    early in the possession, to a mark whose firefighter is up. Sold well, she lunges off the mark at it; a low fake
    sold very well, she lays out at it and is down a second. While she is off the mark there is no hand block and
    no break past her, and the thrower looks again at once. Your own mark bites by her read, as before. The sizes
    are game choices, not measured (to count in footage).
  - Every backhand is drawn back across to the far hip and every forehand cocked out on the throwing side before
    the sweep, so the two come from opposite sides. The hand is on the disc's rim right up to the release: the arm
    is bent onto the release point (the elbow kept under the hand), the body leaning in when it is out of reach,
    and the disc leaves from where it was held. Replays and pulls do the same.
  - The marker counts to ten.
- **On defence:** `WASD` or the arrow keys steer the highlighted player. `Tab` switches to the player
  nearest the disc. `Z` calls your team's defence, zone or person to person, from the next pull.
- **In a match you are one player, all game** (pickup and practice keep control following the disc). You throw only
  when she has the disc: when she catches it, or picks it up after a pull or a turnover by getting to it first (the
  computer's nearest team-mate goes for it otherwise). The rest of the time the left stick (or the arrows) runs her:
  cut, clear, or stand; the computer's thrower throws to her only when its own read finds her open, and once it is
  thrown the game takes her to the catch. On defence she is the same player (Switch! and the right stick's pick are
  off). She pulls only if she is the team's puller. Settings, "Your player in a match": a handler (the default) or a
  cutter who is the team's puller. "Your line in a match": both (every point, the default), the O line (the points
  your team receives) or the D line (the points it pulls); resting, you watch, the computer plays your slot (the other
  line's player in it) and your team's disc is the computer's. The line changes round her when she plays. Two pads:
  one player each.
- **Camera: up and down the field** (Settings, on at first: easier, and it takes a little off the score). Off, pickup
  and a match are seen from just behind your player's head and you turn it: on defence the left stick turns your
  head and the right stick runs you; on offence `L3` switches the left stick between your head and the aim (on
  Windows, where `L3` is the camera, `L3` held half a second); in
  keyboard mode the mouse turns it (the number pad's `.` switching it on offence). A head tracker turns it as your
  own head turns: TrackIR, a DelanClip or the like through opentrack, its output "UDP over network" to 127.0.0.1,
  port 4242. Recentre it with `Home`, both sticks pressed in (on Windows `R3` held a second) or the Head tracker
  page's "Recentre now".
- **The pad's camera:** `Guide`; on Windows `L3` (Windows keeps `Guide` for its own Game Bar), a tap when `L3` has
  nothing else to do (aiming it puts the target back 12 m, on defence you back on the mark). The controls card, the
  help page and the calibration say the same. Turn on **Head tracker** in Settings first (off at first: until then the game opens no network port).
- The default camera in a match and pickup is the upfield camera: it looks the way your team attacks (towards the
  goal on offence, away from your own on defence) and never turns. It follows the play along and across the field and
  zooms out, back and up along its own line of sight, to keep your player (or the dump behind the thrower) in the
  picture. It turns round only when the teams change ends. The player camera (high behind your player, turning with
  her) is still there with `C`, and is the practices' default. Two players choose in the settings (Two players' view): one monitor each, each pad's own
  player camera (the second on the other monitor), or one shared view zoomed out to the play.
- `C` switches the camera: over the thrower's head looking downfield (with the disc in the air it
  follows the disc and settles over the next thrower; it backs off enough to keep the thrower's dump in view); the
  whole field from high up; a tower behind the sideline (high and wide); a lower,
  tighter camera on the sideline that follows the disc; behind the play at head height; or the player's own view
  from just behind her head (the default at 100% realism).
- `I` shows or hides the player card: the disc holder's (or your player's) Self, nerves and whether a protector
  has taken over. The HUD names the moment (the opening, game point, universe point); `--score=14,14` starts at
  universe point; `--stakes=0.5` makes it pool play instead of a final.
- `L` switches the light: a clear midday or a low late-afternoon sun with long shadows (`--light=late` starts
  with it).
- `F1` toggles autoplay.
- `Esc` (or the gamepad's `Start`) opens the menu: Practice, Pickup in the park, Play a match, Replay (a saved
  game), Settings (everything else, Your scores among it), Help (all the commands, the disc physics demo, the
  gamepad test, and the log of what has happened, newest first: it is no longer on the screen), Quit; `B` or `Start` closes it. Beside it, always,
  your scores this session: the practice run's sessions, total and what to work on, and each game's score. Practice lists the
  eight throw practice levels, offence with two whole teams, Defence 1 (a Maroon thrower and receiver against you
  alone: `-- --practice=defence_drill`), the Mark drill (`-- --practice=mark_drill`: you mark a thrower; her open
  side's receiver is guarded by your team-mate, her break side's is free; she holds 2 s before she may throw, time to
  set your mark; a play is held if no break is caught, an
  open-side catch, a block, a drop or a stall), Cuts (`-- --practice=leg_cut`: you throw; a cutter 8-15 m downfield
  runs three legs, planting at each corner: deep looking back, then under at about 45 degrees to the open side, then
  across just in front of you to the break side; throw the leg her defender has not taken: a catch on the under leg
  scores 1, on the deep leg 2, on the break leg 3; nothing thrown by the end of the third leg, a miss; two players:
  the second pad guards the cutter), You cut (`-- --practice=you_cut`: you are the cutter, the computer throws once you cut, never to you standing: start 8-15 m downfield,
  your defender on your under side; cut away looking back, plant and come under to the open side, then across to the
  break side; you are thrown to when you are open, and the catch names the cut; 8 s with no throw is a miss), Deep
  timing (`deep_time`: two cutters downfield; the computer's cuts away, turns under and is thrown to; you come under
  meanwhile and turn to cut away as she catches: she throws you the deep one, on time within half a second), Moving
  receiver (`moving_recv`: you walk, 3-8 m off the thrower; the mark stands between you and the thrower and steps
  across each time you move (about 0.6 times a second); get more than 20 degrees off her line and the pass comes, 25
  once you have caught three), Breakaway (`-- --practice=breakaway`: three on three from midfield, each chaser 4 m
  behind her attacker; you have the disc, and control follows it; your two team-mates run lanes ahead of it, one
  forward, one to the side; each catch with no chaser within 2 m adds one to the chain and you throw on (a ring 2 m round the catcher shows it:
  green, clear; red, a chaser inside) (your two team-mates run it as a stack, vertical or horizontal: one cuts at a
  time while the other holds her place, never within 7 m of each other, shifted to the open side; no catch in 6 s
  and they call the other stack), a goal three; a chaser on the
  catcher, or a turnover, ends it; once you have made a chain of three the chasers start 2 m behind; two players: the
  second pad chases), Swings (`-- --practice=swings`: four handlers across the width, the outside two a few metres
  ahead, no defence; swing it along to the far sideline with forehands and back with backhands, a lap with all six the
  right throw counts; two players take a lap each), Against the cup (`-- --practice=cup_pop`: three handlers, the disc
  on a sideline, a cup of three round it, a popper in a box 10-15 m downfield; get it to her: her catch counts, a
  turnover or 20 s does not; two players: the second pad is in the cup), In the cup (`-- --practice=cup_def`: the same,
  you are in the cup, the thrower's mark, and the computer swings it; its throwers are counted; two players: the
  second pad handles), The wall (`-- --practice=wall`: a thrower, her receiver 10 m off, and three of you in a line
  across between them, you the middle, 3 m apart to start; she goes to any gap; each block spreads the wall half a
  metre, each catch closes it: how far apart can you stand and still stop it; two players: the second pad throws),
  Through the wall (`-- --practice=wall_throw`: you throw; two players: the second pad is the wall's middle), Deep
  defence (`-- --practice=deep_def`: you are the last one back, in front of a cutter a huck's distance downfield; 3 s
  to set up, pushed in towards the thrower as far as you dare, then she goes deep and it goes up: make a play on it;
  the gap as it went up, and your farthest D, are told; two players: the second pad is the cutter), Deep cut
  (`-- --practice=deep_cut`: you are the cutter, her defender pushed in front of you; go deep and the throw comes;
  two players: the second pad defends), Sideline trap (`-- --practice=trap`: three of you against three handlers; with
  the disc near a sideline the two off the mark cut off the line and the inside lane ahead, and the mark forces her to
  the line; the handlers want 8 m of ground, or off the trapped line and across the full width; you hold if they get
  neither in 25 s, or turn it over; their thrower is counted), Out of the trap (`-- --practice=trap_o`: you handle),
  In the lanes (`-- --practice=lanes`: the mark and two in the lanes in front of the disc, a handler who gets ahead
  picked up), Up the line (`-- --practice=lanes_o`: you handle), Peppermill (`-- --practice=pepper`: you throw; two
  cutters 10 m down, 8 m apart; the first cuts clear the space and are not counted; then throw the one coming back
  under to the open side, or the one going away; the under caught, throw on to the one going away) and Triangle cuts
  (`-- --practice=triangle`: you throw; three cutters run the triangle pattern in turns; hit the open one); Gates
  (`-- --practice=gates`: on a small pitch taped out in yellow, two boxes end to end, 18 m by 24 m; you and one other
  defend against three attackers going for the finish line, a third defender waiting outside at halfway comes in once
  the disc is past it; held 40 s, or a turnover, is yours) and Through the gates (`gates_o`: you attack); Three boxes
  (`-- --practice=box3`: two boxes side by side from the start line and one across the field to the finish, a
  defender held in each; your box changes each rep) and Past the boxes (`box3_o`: you attack); the Beginners' game
  (`-- --practice=game4`: pickup with four a side on an 18 m pitch between 6 m end zones, 18 m wide; pull, the scorers
  stay and pull, both change ends; person defence); Cup movement (`-- --practice=cupmove`: seven a side against a zone,
  started with the disc trapped on a sideline; move across as a cup when it gets out, trap it again; the result counts
  the re-traps) and Out of the trap (`cupmove_o`: you attack); and the Whole zone game (`-- --practice=wzone`: seven a
  side, both in the zone; play goes on through turnovers, and after one the new attack stands, the count held, till the
  zone is set; each goal ends it and the other side starts the next). On the small pitches the computer's thrower
  takes an even race to the catch (the game's 0.8 s margin wants about 5 m clear, which a pitch that small almost never
  gives), and its cutters sell one way, plant and cut to the open space. Two
  players in each: the second pad takes the other side (in the cutting patterns, your mark; in the games, the other
  team). And Defence 2 (two whole teams). The play is set again after each goal or
  turnover (each throw, in throw practice; each catch, in Defence 1), fresh: the calls of the last one gone, the
  thrower at one of four spots: midfield or 4 m short of the end zone she attacks, in the middle or 3 m inside a
  sideline. Practice has no stall count when you have the disc; in the drills where you defend (Defence 1 and 2, the
  Mark drill) the computer's thrower is counted, and a stall at ten is your stop. In every practice the
  first two plays are calm; after them a wind blows one play in four, at random (about 4 m/s in the team drills, 3 m/s
  in throw practice, from a new direction each time), and a yellow ring round the wind icon shows it does; gusting, it
  changes in strength and direction. Throws 7 and 8 keep
  their own wind on every throw. In a wind there is no lock-on: the keypad's `Enter` or the right stick pops up "Lock
  on disabled due to wind"; aim with the mouse or the left stick. It counts what scores (baskets and catches in throw practice, goals on
  offence, turnovers forced on defence; misses are not counted): three earn the option of the next session in the menu's
  order (Throws 1, the basket; Offence, Defence 1, Mark, Cuts, the three cutter drills, Breakaway, Swings, the two cup
  drills, the two wall drills, the two deep drills, the trap and lanes drills, Peppermill, Triangle cuts, the gates and
  box drills, the Beginners' game, the cup movement drills, the Whole zone game, Defence 2): `^` on the D-pad (or the up arrow) at the end of any play from
  then on takes it, and you can stay as long as you like. With the menu up, `LB` and `RB` (or `[` and
  `]`) step back and forth through those sessions; the menu stays up until you close it. Every practice is seen from above and behind
  the thrower, as close as keeps the thrower, the target and every player in view.
  In the whole-team practices a receiver at the line leaps for a disc sailing out of bounds and throws it back in
  before she lands (the greatest): she takes off from inside the line, about 0.7 m up, catches it at the top of her
  leap out over the line and throws it back in while still in the air, landing out of bounds.
- **Defence 2 varies:** each play the other team lines up in one of its offences at random (a vertical stack, a
  horizontal stack, an iso, a side stack), and your team starts in a cup half the time, person to person the other
  half; the HUD says which. Your calls still change it during the play.
- **Practice players:** each session draws its players from two rosters modelled on the two teams in the footage
  (how many of each ethnicity the broadcast's close-ups show; the game's own numbers, no real players), so your
  thrower and receiver are East Asian about two times in three and a Maroon mark white about three times in four.
- **Windsocks** on both sidelines at the goal lines and midfield show the wind (hanging in calm air).
- **The throw bundle** (first on the practice menu, or `-- --practice=ttb`): at first just the backhand, the forehand
  and the hammer; **"The throw bundle, advanced"** (next on the menu) has every throw. Always in still air, whatever
  practice's wind. The thrower and a disc golf basket,
  and a table on the right of every throw the gamepad can make that goes into it, as a spreadsheet: a column for each
  D-pad arrow, bumper, trigger and face button, the cells filled where the throw holds that button, a ramp where it
  sweeps the trigger, an outline where another button does the same (`Y` for the high release's triggers); the column
  heads light up as your pad holds them (the triggers fill as you press). Nothing is thrown. As in a game, the D-pad
  is pressed last: hold the buttons, set the trigger, then press the D-pad, and the throw's flight shows as a ribbon
  (from where it is released into the basket) for as long as the D-pad is held, moving as the trigger moves, and goes
  when it is let go. A throw shaped by a trigger has four boxes, one for each quarter of the trigger's travel; the
  D-pad press clears the box of the quarter the trigger is in at that moment (outlined while held), so each quarter
  is its own press. Clear every throw and a new spot and basket follow. Throws that cannot reach this basket are
  greyed out. With no gamepad plugged in the table lists the keyboard's throws and their keys instead. It uses the
  Full controls. In keyboard mode the advanced bundle's goals are the gamepad's rows (the arrows and the number pad
  make them), the keyboard's own throws (the top row's numbers: H on then 1 or 2 the shoulder-high release, Shift +
  1 or 2 bent back, 4 blade, 5 scoober, 6 push pass, 8 lefty forehand) and the eight fakes (Shift + an arrow, 2 then
  Shift + an arrow low, the number pad's 5 the pivot fake), each row with its keys.
- **Throw practice** (from the menu: the basket, Throws 1; the glass-wall levels 2-8 are out of the menu and the
  session list, PO 11-18, kept for `-- --practice=throw --level=N`):
  in the levels with a basket, click the left stick (`L3`) for the preview: each throw draws its flight as a blue
  ribbon (into the chains if it goes in) and the disc stays in your hand, so you can try every button and trigger
  before you throw; the right stick (`R3`) goes back to throwing.
  1 disc golf: throw into the basket; 2 glass walls that a flat throw cannot get past (round, over or under them);
  3 the wall: one fixed pane 1.2 m in front of you, 8 m wide, on a leg at each end, its bottom edge about 0.7 m off
  the turf and its top just over the hammer (about 2.9 m), that stops every throw but an air bounce (`LT` pressed
  most of the way; at under about half it is released too high) and a low release stepped out right or left (`X`);
  half the time it also comes down to the turf on your backhand side (a post where it stops), and then only the
  crouched low forehand (`X` + forehand) gets under it; 4 two walls that move; 5 a moving receiver; 6 a receiver
  with a defender on her, she trying to get open; 7 a steady wind; 8 a gusting wind. Your throws do not allow for the wind: aim off for it. The glass stays on
  the field, and nobody runs through it. Locked on the basket with the right stick, a throw goes in unless the glass
  is in the way. The receiver makes real cuts (in towards the disc, deep, to the dump, the strike up the line, lateral
  across your face), now and then a double move that threatens one way and attacks the other. She reads her defender
  (one sitting in the cut's path is protecting that side, so she goes the other way), waits for you to be ready and
  her defender to be flat-footed, plants hard to change direction sharply instead of rounding the corner, sprints, and
  if the disc does not come she clears out of the lane at once; never the same cut twice running. Whole-team cutters plant the same way coming off a fake, wait for the moment (the thrower ready, her defender not already going her way) and now and then sell a double move. Receivers read the lines: a disc that will curl back in bounds she waits for inside;
  one just past the line she goes for with the greatest, if a team-mate is there to throw it back to; a hopeless one she
  lets go, no chasing it out. Going to the end zone she lets it come, running alongside until it is over the goal
  line, if she can get there in time and no defender is close. She plants a foot inside a line to catch, and the
  first foot down is what counts, in or out and for a goal; a throw to her with the right stick is led to meet her, for the throw you choose. She chases the
  disc as it really flies (a gust, a bounce off the glass) and dives for it more than in a match; a throw she catches
  off the glass does not score. Her defender reads your wind-up and goes for the lane, reaches for a throw going by
  her, and bids from behind as the receiver catches (in every practice).
- **The play caller:** `P` calls your offence (a vertical stack, a horizontal stack, an iso), `F` your force on
  defence (forehand, backhand, middle, straight up). A computer team's offence alternates a horizontal and a vertical stack with each point it
  receives; a horizontal stack's lanes shift with the disc across the field.
- **With a gamepad** (any standard pad Godot knows; a flight stick is passed over). The sticks go the way the screen
  shows, on every camera. One page of it: the gamepad test in the menu draws the pad with each control's job on it, in
  its own window beside the game (play on with it open); its labels follow your side, offence's or defence's.
  Two schemes: **Simple** (the first time the game starts) and **Full** (described below); `Start`, then
  **Controls**, switches between them, and the game remembers the choice.
  - **Simple:** on offence the left stick picks the team-mate that way (she cuts), `A` throws to her (a backhand or
    forehand by her side, a high release on a break), `B` the dump, `X` a fake (`X` held with a D-pad direction: the
    fake of that throw; `X` alone, let go: the pivot fake; `LB` held too: low), `Y` a huck to the deepest cutter. On
    defence the left stick runs, `A` plays the disc (a jump if it is high, a dive at it, or on the thrower's mark a
    read of the open side's throw), `B` takes you to the defender nearest the disc, `X` "Switch!". `Y` (or `R3`)
    makes a call when one lights. The triggers, bumpers and D-pad do nothing in Simple.
  - On offence: left stick the target (a point on the field; your thrower turns to face it; clicking it puts the
    target back 12 m upfield); right stick chooses between the open cuts (each drawn as a blue arrow on the
    field to where she is going, gone once any defender is within 2.5 m of her), else picks the team-mate that way:
    she cuts at once (a fake, the plant, the cut, by her strength); the target locks on her cut, or on one open now or soon (no defender within 2.5 m,
    now or in a second: a dump standing free, a receiver whose defender poached off); it leads her along her cut as she
    will run it (speeding up into it, not at her pace of the moment), further for a throw that hangs (an outside-in,
    more with the hook's loft); a lead that would have her catch it out of bounds turns the target and the band red
    with an OUT OF BOUNDS warning (cancel it, or throw it anyway: a greatest, or a lesson), and the lock goes
    when her cut ends and she is not open, and the target with it: no target is shown, and nothing but the dump is
    thrown, till the left or right stick (in keyboard mode the mouse, a right-click or number pad `Enter`) gives one. No lock for a huck: a team-mate more than 32 m away
    still cuts when picked, but you place the huck with the left stick (and none at all with a wind on), in the
    practices too. In throw practice a touch of
    it locks on the basket or the receiver. The left stick throws anywhere. D-pad throws: right forehand, left backhand, up
    hammer (the disc on its edge), down the dump, thrown for you: she turns to the dump, and if the dump is cutting and open it is a backhand
    or forehand led to her with a little outside-in; otherwise a floater about 3 m into the space she has from her
    defender (or over that defender's back, away from you), for her to run under, never forward of you. Risky, but
    it beats a stall; against a zone with the aim back through the cup it is the cloud. A dump always goes back: only a
    team-mate at least a metre behind you is a dump, and with none the dump does nothing. Held as you throw,
    the left bumper makes it inside-out (hyzer) and the right outside-in (anhyzer), named by the path; with the
    hammer the left releases it short of vertical (a blade) and the right past vertical (the upside-down forehand,
    the scoober: the right trigger its angle off the vertical). `Y` held with D-pad up is the upside-down backhand (a freestyle curiosity, not an ultimate throw: off by
    default, Settings, "The upside-down backhand"; off, `Y` with D-pad up is the hammer, and the computer throws it
    only in pickup, now and then, to rub in a wide-open goal):
    the backhand grip with the forearm turned over, the disc almost upside down on your right, thrown hard at a
    blade angle and a little down: a break with the mark on your left. Seen from above it spins the forehand's way
    (its top face is down). It starts banked to bend right, rolls through flat (its face straight down) and on to
    bank the other way and bend left. The right
    trigger is how far it rolls over: let go, spun hard, it holds its plane; pressed all the way, spun less, it rolls
    through flat in an air bounce (dipping and rising about a metre over 20 m) and comes out on the other plane,
    still upside down. It needs room to roll: over 10 m it barely starts. The roll is the disc model's own; the
    release and the two spins are game choices from a sweep of it, not measured from footage. The left
    trigger is its arc, as with the hammer. The left
    trigger is an air bounce (the further, the more; a light press: touch; with the forehand it is the overhand wrist
    flip: palm down on top of the disc, the forefinger pulling the rim, the arm straight, swung back out to the side,
    up and over, and pushed down, crouching, to a release between knee and waist, followed through across the body;
    pushed down hard against the disc's face and spun hard, it dives to knee height or lower and climbs back up to
    the receiver, a stronger bounce than the backhand's), but with a bumper held it
    is how high the throw hooks: pressed all the way, an inside-out or outside-in of 20 m goes up to about 5 m and 4-6 m out to the
    side, taking 2.5-3 s instead of about 1 s, so the receiver has time to set up and the disc levels out and hovers
    in. With a bumper and `X` held (the low release), the left trigger is the air bounce bent inside-out or
    outside-in. With the hammer (and the blade and the scoober)
    the left trigger is its arc: let go, thrown low; pressed all the way, arced high (a 15 m hammer 9 m up and 2.5 s in
    the air, not 4 m and 1.4 s: over a jumping mark, and longer for the defence to get there); the right trigger is "more": with a
    bumper more bank and more bend (all the way, an 18 m bent throw is released about 6 m wide of its target and
    curves back onto it, around a defender in the straight line; half way, about 4 m), more tilt on the hammer, more speed on a flat throw, more float on the floater; both triggers, the high release
    over the mark, as does `Y` held (the high release, a modifier like `X`). `Y` held with D-pad down the floater (`Guide` too, where the system lets the game see it), the right trigger floating it
    more and, pressed all the way, the cloud (up and level over the cup, to 23 m); `A` held with a D-pad throw fakes that throw now (the forehand's fake to her
    forehand side, the backhand's to her backhand side, the hammer's a high fake, the dump's a look back), nothing
    thrown; `A` alone a pivot fake away from the aim; `X` held the low release, a modifier like the
    triggers: nothing while it is only held; with a throw called she steps far out to the throw's side, crouched,
    under the mark's arm; held with a fake, the fake is a low one (sold well, the computer's mark may lay out at it). `B` the play calls: press it, then a face button: `Y`
    horizontal stack, `B` vertical stack, `A` "Clear!" (the cutters in the lane clear deep if you aim short, else to
    the side), `X` "Dump! Reset!"; within 20 m of the end zone `Y` the ho set, `B` the end zone stack, `A` iso, `X`
    the side stack.
  - Into the wind the thrower tilts the disc into it (its upwind edge down, so the wind goes over it, not under it)
    and adds hyzer into a headwind; the computer's long throws carry more hyzer already.
  - A long throw's force rolls the disc: past 32 m your backhand or forehand leaves the hand rolled towards the
    turnover (more the longer the throw). Thrown flat, it rolls over and slides off, a backhand to her forehand side
    and a forehand to her backhand side, and nothing aims it for you; dial in the hyzer with the left bumper and it
    flies to your aim. (Simple controls put the hyzer on for you.)
  - Your thrower also fakes by herself, but only for a reason: a big huck fake after a break for a big gain (the
    defender arriving), a look to the dump late in the count, over the top against a zone, a pivot away when her mark
    stands on the side you are aiming at. No reason, no fake (faking every count throws a thrower off balance).
  - On defence you play the thrower's mark: each time the disc is caught your control moves to the defender marking
    the new thrower. Left stick runs your player anywhere (part way: jog; let go, she plays her mark). `RB` moves you
    to the next defender further from the disc and `LB` to the next one nearer (round again at the ends), yours till
    you switch again; the right stick picks a particular team-mate (a ring over her; another flick steps on from her)
    and `RB` then switches you to her (switched back to the thrower's mark, you go from mark to mark again). On the
    mark the face buttons are her stance, each pressed again back to her ordinary one: `Y` in tight and scrunched
    down (the throws low and at her waist are hers far more often, but a high release goes over her shoulder where
    she cannot swat it), `X` the strike (ready for the throw to the force side, which a mark otherwise never blocks,
    the break less covered; the thrower cannot see it), `B` deny high (stepped back about a metre, ready to deny a
    catchable hammer or swat away a floater; the low ones get by her). The computer's mark takes these stances too (in a
    zone, not deny high: there the cup's point stays in the cup, and over it is the short deep's), and
    the computer's thrower reads the two it can see: over the shoulder of a tight mark, low round one stepped back,
    and it breaks the mark carefully, if at all. Hand blocks are rare (none is called in the semifinal's full
    commentary): a blocked thrower is shaken, her nerves up, for that point and the next five. Your team-mates call
    to you on the mark when a receiver is open behind your back: "No around!", "Coming up on your left!" or "...on
    your right!" (shown big, with an arrow); the computer's mark shifts at once to the call. The D-pad
    reads the throw it makes on offence (right forehand, left backhand, up hammer, down dump); marking the thrower,
    nothing happens till her next fake or throw: read right, a hand block (a foot block on a low or bounced
    release), though one thrown with a trigger or `X` still gets past 3 times in 4;
    if she fakes first you claw the air, no read for 2 s. A mark only blocks a throw against the force: forcing
    forehand, a backhand (or the lefty forehand) can be blocked and a forehand or hammer never; straight up, any throw,
    but an outside-in gets past 3 times in 4 even read right, and every time unread. `A` "Up!": the disc is in the
    air (a defender running with her back to a throw goes for it only once she sees it or "Up!" is called; it is yours
    to call, else a team-mate calls it late). `B` "Switch!" (you trade marks with the nearest team-mate), `X` "I've
    got deep!" (again: back on her mark), `Y` "Poach!" (defenders on attackers more than 12 m from the disc sag into
    the lanes; again: back on your marks): these three off the mark. `LT` lays out: at a disc in the air in her reach,
    else the way the left stick points; she flies about 2.4 m and is down a moment. `RT` jumps (your player does not
    jump by herself). Clicking the left stick (`L3`) puts you back on the thrower's mark. At a sideline (a thrower within 9 m of
    it) the mark starts on the trap, forcing her to the line; a force called takes over.
  - **Calls (self-officiated: no referee):** when something can be called the HUD lights it ("R3: Foul!" when
    a defender's body was on your receiver as the pass failed; "R3: Pick!" on defence when someone is in your
    player's way) and clicking the right stick (`R3`) calls it. Play stops. A call against your team: `A` no contest
    (her disc where she was fouled), `B` contest (the disc goes back to the thrower); your own call: the other side
    answers in about a second, and `B` before then retracts it (the turnover stands). The computer's players call
    fouls on themselves and answer yours: a calm player accepts plain contact, a nervous one contests. You have 6 s to
    answer theirs, then your player answers by herself. How often real players call, accept and contest is still to
    be counted in the footage. Keyboard: `V` a call, `Y` no contest, `N` contest, `Backspace` retract.
  - **The huddle** (before each point of a match you play): `LB` / `RB` the previous / next line (two lines of
    seven; the other waits on the sideline), `Y` / `B` zone or person (you pull) or horizontal or vertical (you
    receive), the D-pad the force (you pull: left forehand, right backhand, up straight up, down the sideline trap),
    `X` held breathe together (a ring on screen and a rumble pace it, in 2.5 s and out 3.5 s; each full breath
    settles the line's nerves, up to three), `A` ready. Then, pulling, a menu: the distance pull or the rolling pull
    (the D-pad, the left stick or the bumpers choose, `A` pulls; it opens on your last choice). With Settings, "Pull:
    aim it yourself", on, the left stick moves the pull's target instead (its flight shown), anywhere from 20 to 48 m
    out and 3 m inside the sidelines; the D-pad and the bumpers still choose the pull, `A` pulls there (a click on the
    field too), thrown as the pulls are, with the power grip's flight. From there the pull is
    the game's, with no more input: she runs up some 8 m from back in her end zone, plants and lets it go just inside
    her goal line (the pull is the only time you may run with the disc), and your team runs up with her, reaching the
    goal line as the disc goes, then sprints down the field, each player flat out to where she will defend (her
    mark, or her zone spot round where the pull comes down). The distance pull is a backhand on the power grip's
    flight, up high on its hyzer (about 9-11 m), levelling out and hovering down 40-50 m out after about 5 s, never
    drifting back towards her. No two pulls look the same: each goes up to 12 degrees left or right of straight
    down the field, and is launched up to 4 degrees higher or lower (higher: slower, higher, longer in the air). The
    rolling pull goes up on a steep hyzer about as high as the distance pull (8 m), curves hard, comes down past halfway
    (32-36 m out) on its edge and rolls on the way its curve carries it (its receiver waits a few steps along that way
    and fields it), stopping at least 6 m short of the far goal line; a backhand, and a forehand only into a crosswind
    of 2.5 m/s or more that would get under the backhand's (into its cup) and flip it. Neither goes anywhere near the far end zone (this is the women's
    game), and a receiver may stop a rolling disc, which is put into play where it stopped (over a sideline, where it
    crossed). Keyboard: `Enter` ready, `B` held breathe, `[` `]` the line; then the arrows choose the pull and `Enter`
    pulls. The computer pulls the distance pull (from the backhand side four times in five, now and then outside-in),
    rolls one in ten (four in ten into a headwind of 4 m/s or more), and in pickup sometimes some other throw.
    After a pull the computer's offence sets up before its first throw, until every defender is within 4 m of her
    place or 5 s have gone: no free throws before the coverage gets there.
  - `Back` tapped switches the camera; held, it opens the set play menu (iso, give and go, deep shot, dump-swing
    reset; on defence the forces, the trap, "Strike!", "No break!", "Switch!", "Poach!", "No deep!" (each defender 3 m
    more goal side, denying the away cut), "I've got deep!", "Pick!" (play stops while she catches up, if someone was
    in her way), and zone or person from the next point): the left stick chooses, `B` runs it, `Back` or `Guide`
    closes it. `Guide` opens it too (but for the floater, holding the disc) where the system lets the game see that button (some systems keep it, the Steam
    Deck among them). `Start` the menu (it pauses; `LB` / `RB` there the previous / next practice
    session). Keyboard `Z`: zone or person from the next point.
  - Two calls are shouted on the field and shown big at the foot of the screen for 2 s, with the team and number of
    whoever makes them: "I've got deep!" by the defender taking the deep (yours when you call it; a computer zone's
    deep as her zone sets up), and "Poach!" by an attacker whose defender sags off her into a lane (the defence's
    "Poach!" on), telling her thrower she is open (once a possession for her team). A computer team playing person
    defence poaches about a third of its possessions.
- **On screen:** green rings where the disc is aimed and a yellow marker over the team-mate it picks; a minimap
  (bottom left); the count as a ring of ten round the thrower on the field, just outside her own ring, filling as her
  mark counts, red from six, her own ring reddening with it (a match and pickup, and the drills where you defend); the D-pad's throws, the triggers' bars and the throw what you hold makes (bottom right);
  the wind's arrow; the set play menu; GOAL! across the screen on a goal (practice too); throw practice's scores (in
  the basket, caught) a small note at the top; in practice the session's score and its time, and in the practice
  menu each session's last score and time; on defence, your player's strength and freshness and your mark's, and
  the calls on; on offence, the locked team-mate's strength.
- **Throws to a spot or at someone standing** (the left stick, no lock): whoever can get to the flight soonest goes
  for it, a team-mate nearly as soon too, re-chosen in the air; one thrown at (within 3 m of the aim) always plays it.
- **Cuts:** into the open space away from her defender and the other cutters' runs (mostly the open side); a
  continuation cut as each catch is made; out of the lane at once when not thrown to. A receiver bids: a catchable
  disc about to go past out of her reach she lays out for (caught about half the time), rather than watching it go.
  Nobody plays a disc out over a line from out of bounds: the defence lets it go, and the offence takes it with a
  foot inside or with the greatest. Against a zone the poppers crash
  the cup as the disc swings, sit in holes the thrower can see through the cup, and burst to the next when covered.
  Heads turn to the disc (a defender who has not seen a throw keeps looking ahead).
- **Cuts are explosive and keep at it:** out of every plant the cutter pushes off hard (her first step 1.6 times as
  strong for 0.6 s: back to 85% of her speed in about 0.45 s, the final's push-offs 0.35-0.7 s), and a covered cutter
  plants and doubles back up to four times before she clears.
- **Pickup's tactics:** each point the computer side picks how it attacks (mostly the vertical stack, now and then
  the horizontal, seldom a side stack or an isolation) and how it defends (mostly person to person; now and then
  poaching the lanes or a sideline trap; a zone rarely, as in pickup, a little more often in wind),
  and a line at the top names both, each with its idea in a phrase.
- **A covered cutter who went deep** runs the three legs: back under at about 45 degrees to the open side, then
  across just in front of the thrower to the break side, planting at each corner (from the coaching material on
  cutting; the legs' lengths are game choices, unmeasured).
- **Players' strengths:** each has one (a quick first step but little stamina; stamina to cut again and again; repeat
  sprints, 10 m and back till her mark tires; a high leap, a quarter metre over anyone's reach; a low centre of
  gravity, back and forth quickly), and everyone tires running flat out (spent, 80% of her top speed) and gets it
  back jogging or standing. A defender sees her attacker a reaction late and runs to where she would be had she kept
  on: tight on a straight run, fooled by a fake for that long and a little more.
- **Under a hanging throw (in the air 1.5 s or more), boxing out:** once the receiver is waiting under it with a
  defender near, each reads where it will come down to catching height a little off (more in wind, more again in
  gusts), goes there and holds it; the first there keeps the place, and the other is sealed a step behind her along the
  disc's line and must jump round her. As it comes down to them (both settled for the last second), the
  one it reaches first (the one boxing out, where she read it right) gets it 7 times in 10. A receiver running onto
  it in stride is not stopped this way.
- **Cuts, cut defence and the mark, from a final's raw broadcast** (frame counts at 30-60 fps): a cut's plant
  takes about 0.3 s (the final's 0.13-0.30 s, in one or two steps: no gradual slowing); a defender turns with her
  about a quarter of a second after the plant (the final's 0.15-0.45 s) and, sold a fake, overruns first; the mark
  stands about 0.65 m from the thrower, torso to torso (the final's 0.35-1.3 m; tight, at the disc space). Cutters
  plant every 2-3 s.
- **A practice play's end:** play stops where it is for 2.5 s (the defence drill 2 s) with how it ended across the
  screen (a goal and who scored from whom, a block and by whom, a drop, out of bounds, the drill's catch; throw
  practice's misses), then the next play.
- **The cloud over the cup:** against a zone, the dump (D-pad down) with your aim back through the cup throws a cloud
  to where you aim (the swing), or to the dump if that line goes through the cup: released overhead, steeply up with
  the disc nearly flat, it climbs over a jumping mark and cup (above 2.75 m from 1.3 m out), levels off at 3.4-3.9 m
  and floats across, and comes down to her (2 s for 8 m, 3.3 s for 23; up to 23 m). It hangs, so it wants a swing
  that is really open. The computer's throwers use the same cloud over a zone.
- **The practice dialog**, before each session's first play (it stands still) and after every play: Instant
  replay, Next play, Next practice (after 3 wins), Speed (25, 50, 75, 100%), Wind (none, weak 3 m/s, strong 6 m/s,
  gusting), and Offence / defence (the drill's other side where it has one: Sideline trap and Out of the trap, the cup
  drills, the wall drills, the deep drills, the gates, the boxes, cup movement, Offence and Defence 2; greyed where a
  drill has one side). `▲▼` (or the arrows) choose a line, `◀▶` change a switch, `A` (or Enter) does it; `R` the
  replay; a click on a line does it. It opens on Next play, so `A` goes on; nothing is thrown while it is up. Under
  its title, the drill's instructions.
- **Scores** (a teaching tool): each practice play scores 100 times the difficulty when it succeeds, 0 when not, and a
  session's score is the mean of its plays, 0-100; the difficulty is the speed's (25% 0.55 to 100% 1) times the
  wind's (none 0.85, weak 0.92, strong and gusting 1), so a perfect session at full speed in a strong wind is 100,
  in still air 85. Each skill is tallied as you play: your throws by hand (forehand, backhand, overheads, floaters),
  the mark broken, hucks, your catches, and each drill's own skill (cuts, marking, zone defence, beating a zone and so
  on). The menu shows this practice's sessions, the total and what to work on beside it ("Work on your forehand (3
  of 10)"); a match or pickup scores you too at its end (your throws, catches, your team's stops while you defend and
  the result, times the difficulty), with its diagnosis. The throw bundle scores each round once every throw is made:
  100 when each throw's command was made once, less for presses over the 22 (22 over the presses); then the dialog,
  Next play a new basket, Next practice the basket (Throws 1); with Two game pads on, either pad makes its throws.
  Your scores (Settings): each session's best and last, the last
  games and practice runs, kept between runs.
- **Instant replay:** none comes by itself unless Settings, "Instant replays after a goal", is on (off by default);
  `R` (the pad's `R3` when there is no call to make) asks for one at any time. REPLAY stands across the top
  of the screen all through it. It shows the play's last throw, from just before its
  wind-up to a second after it ended, shown again from three cameras as in the 2026 final's broadcast replays: high
  behind the end zone (the whole play), low on the near sideline on a long lens (on the player who made the play),
  and the reverse angle from the far sideline closing in on her; slowed (0.8, 0.55, 0.45), with a dissolve in,
  between the angles and out. About 20-25 s; `R` again ends it, and the choice comes back (another replay, or the next play).
- **After a goal** in a match or pickup, with that setting on, if the point had an outstanding play (a layout catch or D, a catch or a
  block skied for, the greatest, a hand block on the mark, a huck for the goal), the best of them is replayed the
  same way, its name in the corner, the next point waiting; `A`, `B`, `R` or `Esc` ends it.
- **Saved games:** each match or pickup you play is saved, on by default: a replay file (`.vugame`, compressed) and a
  text summary of its stats (the points, each team's numbers, every player's goals, assists, catches, throws,
  turnovers, drops, blocks and big plays) side by side. On the first run the game asks where (your documents folder,
  another folder, or not at all); Settings has "Save each game" and "Saved games folder". A game left before its end
  is saved as unfinished. Start, "Watch a saved game" plays one back on the field: `A` (Space) pause, the D-pad left
  and right (the arrows) 10 s back or on, up and down the speed (half to 4x), `Back` (C) the camera, `B` (Backspace)
  back to the menu.
- **Controller calibration:** the first time the game sees a pad (each by its own id; both, with two pads), it starts
  with a calibration screen: each control asked for by where it is (the top, right, left and bottom face buttons,
  the D-pad's four ways, the shoulder buttons, the triggers, the small middle buttons, Home, L3 and R3, then each
  stick pushed right and then down), bound to whatever the pad sends for it; last, the button marked A, so the
  game's A is the pad's A whichever way its letters run. `Enter` (or 7 s with nothing pressed) skips a control, `Esc`
  keeps the bindings the pad had. Settings, "Calibrate the controllers", runs it again for every pad connected. Each
  pad keeps its own bindings.
- **X and Y (or A and B) the other way round:** on some pads the buttons' letters come to the game the other way
  round (press X and the game reads Y: the throw bundle's column heads show which it reads). Settings, "Face buttons
  X / Y" and "Face buttons A / B" trade them. A pad laid out the Nintendo way (A on the right) is recognised by its
  name: the first time it is seen, each pair still as the pad sends it is traded to the printed letters, and the
  game says so; a pair you have traded or bound yourself is left alone.
- **The throw log:** every throw you make is written to `throw_log.txt` in the game's user folder (on Linux
  `~/.local/share/godot/app_userdata/Vancouver Ultimate/`): what you asked for (the throw, its shape), what was
  thrown, where you aimed, where it was led to (a picked receiver is led along her run) and where it lands, and what
  came of it (caught, or the turnover and the defender nearest it), with anything that changed between the ask and
  the throw. Led past where the throw you chose reaches, the lead is cut back along her run: the throw is never
  swapped for another (a huck, the power grip's).
- **The screen:** the commands are no longer printed along the foot; Start, "Help" (or `?` on the keys) shows them
  all, any button closing it: a spreadsheet of every command (with a gamepad plugged in, the pad's alone), offence (every throw, the fakes and calls) on the left,
  defence, the huddle, the pull and the rest on the right, coded as the throw bundle's table (filled: press or hold;
  ramp: sweep the trigger; outline: any one of these), with the keys' command for each. Simple controls have their own
  short sheet. Every message (a call, a practice play's result and the choice after it,
  GOAL!, the stats at a game's end, the spirit circle's words) is at the foot of the screen, nothing across the
  middle. At pickup's end the spirit circle forms at once (each a step from her place) with the result.
- **Practice speed:** the dialog's Speed switch (the slow-motion ramp is gone: every play at the speed chosen).
- `godot --path . -- --wind=6,90` plays in a 6 m/s wind blowing across the field (degrees: 0 along it). The wind
  gusts; throwers allow for its steady part.

## What's in it

- **Rules (after the rules of ultimate 2025-2028):**
  - the pull, with the brick for an out-of-bounds pull;
  - no running with the disc;
  - the marker's stall count to ten (in pickup a slower count: ten in about 15 s, for the human; the computer's
    throwers keep the match's sense of time, a second a count);
  - turnovers for a drop, a block, an interception, out of bounds or a stall; at a turnover play stops for a second
    (a loose disc falls to the ground), then the other side picks it up where it lies, or the interceptor has it;
  - a goal for a catch in the attacked end zone, then the teams change ends and the scoring team pulls;
  - first to 15.
- **The field:** 100 m by 37 m, 18 m end zones, brick marks 18 m from the goal lines.
- **Disc flight:** a spinning rigid disc, after S. A. Hummel's six-degree-of-freedom flying-disc model (M.S. thesis,
  2003): lift, drag, the pitching moment and its damping, roll damping and spin-down, with the lift,
  drag and pitch coefficients Potts and Crowther (2002) measured in a wind tunnel. The disc's attitude moves in
  flight, so a slowing backhand fades, a fast one turns, and a hyzer release draws an S. The hammer flies upside
  down.
- **Throws:** a throw solver finds the release (speed, direction, nose angle and bank, from a calibrated table of
  a good thrower's releases) that brings the disc past the chosen spot at a catchable height; pulls hang six
  seconds.
- **The AI:**
  - Person to person, each defender reads where her attacker is going (seen a reaction late, carried on a little),
    plays a metre and a half goal side (a metre within 25 m of the disc), shades to the open side where the cut will
    come, chases an under cut from beside her, and runs flat out whenever her attacker does. Against a vertical
    stack the front cutter is fronted. A cutter still covered at the end of her cut cuts straight back the other way
    (up to three times).
  - offence runs a vertical stack (its front 7-10 m off the disc, 3-5 yards apart, as the coaching texts have it) with
    cuts under and deep, a cutter covered at the end of her cut cutting back or clearing out at once, and stragglers
    far behind the thrower running up to the stack rather than cutting from there; on a huck the whole offence
    sprints down the field after it, the receiver to the disc and the rest to the stack round where it comes down; or a horizontal stack: the thrower and two handlers
    across the field, four cutters 10 m downfield, each in her own 9 m lane, cutting deep half the time; as one goes
    under, her neighbour often goes deep into the lane she left (a peppermill). A team quick over short distances
    plays handler-led (a handler who passes it goes at once for it back; cutters look back to the handlers first), a
    tall one cutter-led (the handlers the reset, from stall 5). A deep cut waits for the thrower's first look;
  - the mark takes away one break at a time, inside (through the gap between her and the thrower) or around her,
    by where she stands: square to the thrower's side she has the around, further in front the inside. The
    computer's mark leans to whichever the open break-side receivers threaten, and the thrower throws the one she
    gives; on defence the HUD says which your mark has. Force middle with the disc in the middle forces towards the
    nearest other handler;
  - a marked handler fakes before a break (the marker follows the fake), then breaks over the mark (a high release,
    about 1.5 m) or steps out under it (a low release, about knee height), as in close-ups of a women's university final;
  - the thrower picks the receiver who wins the race to the disc, and holds a throw whose low early stretch a
    defender could cut off, until the count runs late (so hucks are rare: mostly a late-count hail mary);
  - defence is person to person, with a reaction lag, or a zone: a cup of three round the thrower (the mark forces
    the throw to the middle, into the other two, one across and one in front, 3 m off: no double team), a middle,
    two wings and a deep, sliding with the disc and closing on attackers in their area (Maroon plays zone). The
    cup leans into the lane to an attacker crashing it, the middle plays the popper, and the deep takes the deepest
    attacker, close;
  - against a zone, as the coaching texts on beating one have it (around, over and through): the disc moves on
    quickly (a throw after 0.6 s to an open team-mate, a tighter window taken than against a person defence), the
    cagger and the swing round the cup, wide swings now and then over the top (a cloud, a blade, a hammer, a high
    release), hammers and scoobers into the gap behind the cup, and a short pass to a popper inside it. As in a
    semifinal measured against a cup: the swings go flat or a little back (3 m), lanes against the zone are checked
    from a metre out (the cup's off point stops the throw across), and the popper nearer a swing crashes as it is
    thrown, to 8 m upfield of where it will be caught, there for the throw on the catch while the cup is still
    sliding; the other popper waits in the soft spot 14 m up the middle. The poppers live in the middle of the field,
    each choosing her next move about every second (crash, slide across, pop under, now and then set); the deeps cut under for the continuation or go deep, and a deep never
    stands deep near the zone's deep defender (no deep throw is on there): she comes under; after a dump or a swing
    the three cutters with the most room go one after another, half a second apart (the second and third cuts);
  - the defence plays tight: it trails a cut by part of a reaction, reads a throw's wind-up and the flight early,
    reaches for a throw going by, bids from behind as a receiver catches, jumps for a high disc to bat it, and on
    a huck everyone who can get there converges; a defender lays out now and then (more in her own end zone and on a
    big point; more jumps than layouts, as in the women's game). A long huck is less accurate, more so in the wind;
  - only the marker comes within an arm's length of the thrower, and no nearer than a disc's width; nobody else
    stands within 3 m of her unless guarding someone there, and runners go round her;
  - throws like the footage's: routine passes to an open receiver thrown with touch (more spin; the disc slows and
    hovers at her), tight ones bent away from her defender (inside-outs), breaks low round the mark, high over it
    or inside-out, blades, hammers and high releases over a zone's cup, a wide-open swing unloaded at once;
  - a drop has a reason, and the log gives it: her defender on her, a fast disc, a catch overhead or at the knees,
    a stretch or a dive, the wind, nerves; an open catch at the chest is nearly sure;
  - against a zone the offence swings the disc along a line of handlers and looks for the holes;
  - players chase the disc, and catch, block or lay out for it; on a huck the receiver and her defender race
    for where it comes down and the others leave it to her (as in the footage of a women's university semifinal).
- **The players' inner worlds** (after the Internal Family Systems model): each player has her own Self-energy,
  nerves (an exile's fear of failing the team) and two protectors, a careful manager and a firefighter who cannot
  bear the tension. The game is a final: the pressure is highest in the opening points and at universe point,
  lowest mid-game. Nerves shake throws and loosen catches; a blended manager plays it safe; a blended firefighter
  hurries and puts up the huck: most often in the opening points, at a game point and at universe point (hucks
  per point by stage, counted in a semifinal's footage: 1.5 in the opening four, 0.25 in the middle). A mistake stirs her nerves; a completed pass, a goal and the
  huddle between points settle them, and a calm team-mate close by helps her settle. It shows: stirred nerves raise the shoulders and quicken the breath, and after
  her own mistake a player's head drops for a moment.

- **The players:** women athletes with skeletons, in jerseys and shorts tinted to the team (White and Maroon),
  some with dark undershirt sleeves, knee sleeves or headbands, with numbers on their backs. Two observers in
  orange keep level with the play on the sidelines. Substitutes watch from the far sideline, in front of the
  boards, tents and a full stand. The White team is mostly East Asian players, the Maroon team mixed. They sprint
  (a real sprinter's stride, about 4-4.5 steps a second at full speed, as the final's cutters run), run, jog,
  backpedal, shuffle sideways and idle from motion capture; a hard brake from speed (a cut's plant, a sharp stop)
  plays a braking plant, and a hard start from standing a drive off, leaning into the first steps. The plant, the
  drive and the mark's stance are a real cutter's and a real mark's, recovered from a women's final's broadcast (each
  player's 3D pose from the video, retargeted onto the skeleton as the motion capture is): the plant a wide braking
  lunge in a quarter of a second, the drive low and leaning into the new way, the mark low with her arms out, sliding
  with the thrower; mark low with their arms out, reach out with both hands to catch, lay out full length, with their planted feet held still by foot
  locking, blended by each player's speed and direction, face the way they run or the disc, and carry the disc in
  the throwing hand. Each throw winds up before the disc leaves the hand. The backhand, the forehand and the
  extended low forehand are keyed from coaching videos: the backhand side-on, the disc taken back flat to the far
  hip with the knees bent, a step out towards the target into a wide lunge, the elbow leading and the disc trailing behind her
  wrist (a pull, not a push) all the way to the release, her hand on its leading edge, the arm opening at the target; the forehand facing the target, the
  knees bent and the foot out to the side, the wrist bent back and snapped, released out in front of the hip; the
  low forehand lifted beside the head and swung down into a deep lunge to the side, released at the knee. In throw
  practice each comes whole and unhurried (the backhand's wind-up 0.9 s); in a game the same motion is quicker
  (0.3-0.4 s). While she throws one she faces her throw on her pivot foot, and the disc leaves from where the
  motion puts the hand. A hammer is keyed by hand and the lefty forehand is the forehand mirrored. The catches are
  keyed from coaching videos too, by the disc's height against her body: between the shoulders and the waist the
  clap (the arms out to the disc, the top hand palm down over the bottom one palm up, closing on it like a
  crocodile's mouth, then in to the chest); above the shoulders both hands up thumbs down, pinching the rim; below
  the waist bent over it, both hands thumbs up. A layout is mostly one-handed, now and then two-handed thumbs up.

## Layout

- `scripts/sim/`: the game itself, with no rendering: field, disc flight, throw solver, players, match
  rules and AI.
- `scripts/view/`: the 3D view, input and HUD.
- `scenes/main.tscn`: the main scene.
- `assets/players/`: the athletes (GLB: the women's nine body variants, and pickup's men and blended looks) and
  `clips.json`, which describes their clips.
- `tools/athletes/`: how the athletes are built (Blender, MPFB, CMU motion capture).

## Credits

- **Bodies, skins, hair and clothes:** made with MakeHuman / MPFB; models exported from MakeHuman are CC0.
- **Motion:** the CMU Graphics Lab Motion Capture Database (mocap.cs.cmu.edu). "The collection of the data in
  this database was supported by NSF Grant #0196217." Its terms: the data "may be copied, modified, or
  redistributed without permission."

## Licence

Vancouver Ultimate is released under the Mozilla Public License 2.0 (`LICENSE`). Copyright 2026 The Vancouver
Ultimate Authors. Each source file carries the MPL-2.0 header; `tools/license_headers.py` adds it to any file
that lacks one. The third-party material credited above keeps its own terms.
