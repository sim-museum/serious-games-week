# Go reference: concepts, rules of thumb, numbers, worked examples

All examples are invented. Coordinates use columns A to T (no I) and rows 1 to 19 from the bottom; "corner" and "side" are used where exact points are not needed.

## 1. Vocabulary an analyst needs (defined by idea)

- **Sente / gote.** Sente: a move that threatens something large enough that the opponent should answer, so you move next elsewhere. Gote: the opponent need not answer. A move may be sente in one position and gote in another because the threat only exists if the nearby stones are weak.
- **Miai.** Two points of nearly equal worth where, if the opponent takes one, you take the other. It means a group or a link is safe without spending a move now. Typical uses: two ways to make the second eye; two ways to connect. Practical effect: do not spend a move on a miai pair until a reason appears; spend it elsewhere. Danger: a miai that you have counted on is destroyed by a forcing move that attacks both at once.
- **Aji (latent potential or weakness).** The lingering possibilities in a position: a cutting point, a possible ko, a possible escape, a possible eye. Good aji is your own option; bad aji is a weakness you must eventually fix. Rule: do not cash in aji early. Using it at once "erases" it and loses the pressure it gave. Use aji when it gains the most, or leave it as a threat that makes the opponent play more cautiously. Analyst's use: a later large swing that "came from nowhere" usually came from aji left in a position moves earlier.
- **Forcing move (kikashi).** A move the opponent must answer, usually in one way, played for a side effect: to strengthen your shape, to remove an opponent's option, to gain a ko threat, or to take a point before the area is settled. Timing matters: such moves are only forcing while the threat is real; later the same move may be answered with a tenuki. Rules: play a forcing move when it has a lasting effect; do not play it when it helps the opponent settle (it can turn a weakness into a strength for him) or when it uses up a ko threat you will need.
- **Thickness.** Strength: a group with no weak points that can be used to attack. Thickness is not territory; its value is what you can build or capture with it. Rules: use thickness to attack and to build a framework on the side it faces, not to make territory close to it; do not play next to the opponent's thickness; thickness facing an empty area is worth far more than thickness facing a wall of enemy stones.
- **Heavy and light.** A heavy group has many stones but little eye shape and cannot be abandoned without large loss; a light play keeps stones few and flexible and gives up some to save the rest. Heavy: adds stones to escape and stays under attack. Light: moves out with the minimum, sacrifices where needed.
- **Sabaki.** A way of playing: develop stones in a quick, flexible way in a dangerous situation, often by giving up a few stones in exchange for sente or for safe eye shape. It is the skill that prevents a group from becoming heavy.
- **Over-concentration (frozen shape).** Stones packed so closely that they do not add territory or strength proportional to their number. Typical signs: stones forced into a clump by an attachment, a wall with a stone too close to it. The opponent profits by forcing the clump to form.
- **Exchange (furikawari).** Both players take something from each other; the question is whose gain is larger and who ends in sente. A good exchange gives up what you do not need (a corner you will not use) for what you do (a side that supports another group).
- **Probe (yosu-miru).** A move that makes the opponent show his plan before you decide yours. It is good when the answer reveals which of your options is best, and bad when any answer helps him.
- **Shortage of liberties.** A group with few liberties cannot use its eye shape or connect safely; it is a key reason that shapes look alive but die.
- **Vital point.** The point inside an eye space that decides whether two eyes can be made.
- **Dame.** A neutral point worth nothing to either side.

## 2. Shape reference

Good shape is shape that does its job with the fewest stones and leaves few cutting points. It matters most in fights and when groups are weak.

- **Efficient extensions.** From a single stone on the second line, a two-space gap is hard to split. From a two-stone wall, a three-space gap is efficient; from a three-stone wall, four. The more stones behind, the wider the safe extension. With fewer stones the extension should be narrower. A narrow extension is slower but stronger; a wide one is faster but can be cut.
- **Empty triangle.** Three stones in an L shape waste liberties and offer no eye shape. It is usually a sign of poor shape. Exception: when it is a forced result of a sequence and the surrounding stones make it useful, or when it saves a move that would otherwise be needed.
- **Bamboo shape (two pairs side by side).** Cannot be cut; it is solid without being slow. Use to remove a cutting point while keeping some space.
- **Tiger's mouth shape.** Three stones around a point make a half eye; the vital point inside (the "tooth") completes eye shape. A group with the mouth shape needs the inside point; if it is left, the attacker plays there. Analyst check: has the owner secured the vital point, or left it so the opponent can play it first?
- **Ponnuki (four stones around a captured point).** A capture that leaves a diamond shape. It radiates influence and is a good reason for a sacrifice that ends in a ponnuki facing open space.
- **Diagonal links.** A diagonal connection is not solid, but cannot be cut if each side can answer: the opponent's attempt to cut gets a response. It becomes a weakness only if there is a second weakness nearby (a double threat).
- **Heavy shape examples.** Stones forced into a line against a wall (the player keeps connecting at the bottom of a squeeze); two stones joined to an already weak group; a stone adjacent to an enemy stone that makes both groups heavy. Analyst test: if the next move by the opponent gains more than the group is worth, abandon the group.

When shape is "bad" it must be tied to the consequence: what the opponent gets, and how many points or moves it costs.

### 2b. Shape: further rules from the second reading

- **Empty triangle, exactly.** Two diagonal stones are already linked because the two cutting points are miai (if the opponent takes one, you take the other). A third stone that makes an L adds nothing to that link, so it is a wasted move; the same stone is fine if it fills a hole the link needed. A "filled" triangle (the third stone was required to hold the connection) is efficient. Check whether the stone was needed, not how it looks.
- **Four standard links.** Solid connection (safest, slowest, sometimes poor shape because it fills an eye point), tiger's mouth (flexible, keeps an eye point), bamboo joint (uncuttable, keeps space), diagonal (light, but check both cutting points). Knight's move: links across a gap that looks cuttable if the surrounding ladders or liberties work; a long knight's move near the edge also links. A one-space jump is the most common extension: quick, light and flexible, normally not worth cutting unless the enemy is strong around it; a two-space jump from one stone is frail and invites a cut; from a two-stone wall it is firm. A jump that was uncuttable becomes cuttable when the enemy gets a stone nearby, so recheck after every nearby move.
- **Vital points are shared.** The point that would give you good shape is usually the point the opponent wants; when both sides want the same point, whoever has sente or can play it with tempo wins the area. A move that "looks like" good shape but lets the opponent take that point first is slow.
- **Light v heavy.** A light stone can be sacrificed without loss of the plan; a heavy stone must be saved and so costs more moves. When strong enemy stones outnumber yours in an area, do not try to make territory: make shape with eye potential and use sacrifices and squeezes so the surviving stones are light and the enemy's attack helps you. Connecting a lost stone "to be safe" often turns a light stone heavy and reverses who is the attacker.
- **Thick but clumsy.** Too many stones near your own strength take too little area (one source gives about eight points between close stones against a much larger area for the opponent's two stones elsewhere). Thickness is a means to attack and to restrain, not an end.
- **Ponnuki value.** A rule of thumb says a centre ponnuki is worth about thirty points: roughly three moves' worth (the stones that formed it, plus the capture) at about ten points a move; in the corner or on the edge, where eyes are easy anyway, it is worth far less. Allowing a free ponnuki in open space is a real loss.
- **Learned shape is not the same as strong shape.** Copying the look of good shape without the content (attack, base, eye potential) gives a game that lacks power. Some "bad shape" moves are right when they win the key point or the lead.

### 2c. Thickness: four working rules

1. Do not play close to strong stones, yours or the enemy's: an approach to the enemy's strength helps him; stones close to your own strength are overconcentrated.
2. Do not use thickness to make territory directly; make the area it faces larger instead.
3. Use thickness to attack: choose the attack that drives the enemy stones toward your wall, then take the open area while he runs.
4. Make the opponent's stones weak first, then move your thickness to where they are heading.
Test: after the sequence, did the thick stones gain area at the frame edge, or did they end up as a row of extra stones inside already safe area?

## 3. Opening principles with conditions

| Principle | Holds when | Breaks when |
|---|---|---|
| Secure stones against attack first | You have a weak stone that can be hit with profit. | The attack costs the opponent more than he gains, or you have a sacrifice that returns tempo. |
| Attack the opponent's weak stones | Your own stones are safe, and the attack builds your area. | You attack alone while your own group is weak. |
| Expand a framework at the cost of the opponent's | Both sides have competing frameworks; the point is on the boundary. | The point is already shared by another strong group. |
| Keep the opponent low (press from above) | The pressing stones form a wall facing open space. | The wall faces another of the opponent's walls, so the influence is wasted. |
| Keep stones linked | Isolated stones will be cut and weak groups give the opponent profit. | The isolated stone has an escape route and its sacrifice gives you sente. |
| Do not approach thickness | The thickness is your opponent's strong group. | The invasion is part of a larger plan; if the opponent's thickness is facing a small area, a close approach is safer than it looks. |
| Play where the opponent wants to play | The point is mutual: big for both. | A weak group of your own needs attention first. |
| Corners first, then sides, then centre | The board is empty and corners offer the most points per move. | An early centre stone is intended for early influence with a plan to use it. |

Further opening notes:

- Third line stones are safer and take more sure territory; fourth line stones are more ambitious and give more potential. Most club losses in the opening come from one-sided choices: only third line (small, no potential) or only fourth line (large but with holes).
- The usual corner order: a stone in each corner, then approach or pincer. An approach leaves the approaching stone to be attacked; the best answer often attaches or blocks in a way that makes the approacher heavy.
- A local sequence is "balanced" when both sides are satisfied; it is chosen according to the whole board. Ask which side of the sequence is more valuable for the player: choose the direction of the sequence so that his strong side faces open board.
- A four-corner opening is dominated by the question of the "direction of play": which side of the corner should I develop toward, and does it work with a stone I already have there?
- Common error: a framework is built on a side where the opponent already has a stone; the "moyo" is already reduced.

### 3b. Opening: direction, point meaning and joseki use

- **Stone efficiency by place.** About six stones enclose nine points in a corner, nine on a side, twelve in the centre: first moves go to corners, then sides, then centre. Do not put all early stones in one area; two corners each is usually better than three for one side.
- **What the first stone says.** A 4-4 stone asks for influence and gives some profit away; a 3-3 stone asks for corner territory and gives outside influence; a 5-3 or 5-4 stone stresses the side or the centre; a 3-4 stone takes corner profit and looks toward one side only (weak toward the other). Typical result of a corner sequence: one side gets profit, the other gets outside influence. Neither is right in itself: it is right if the influence faces open area that can still be turned into points, and wrong if the influence faces the opponent's strength.
- **Enclosures and approaches.** A corner enclosure of three stones holds a lot of points but can be attacked on its open sides and does little outside. After an enclosure, extending at right angles to it is usually the strategic point, especially against an enemy enclosure in the neighbouring corner. An approach move stops the opponent from enclosing and builds a position on the side; a pincer squeezes the approaching stone against the corner and often doubles as an extension of your own stones. Choose the pincer or counter-pincer that suits the stones already in the neighbouring corner.
- **Joseki are not a script.** Each joseki move is locally best for both sides, but the whole-board result can be the worst for one side. Study the reason for every move (what it protects, what it threatens, what shape it avoids), not the order. Checks before playing a pattern: which side of it do I want strong; is there a stone nearby that changes the value of the extension, pincer or exchange; does the end of the sequence help my weakest group or the opponent's? The same local pattern is good with a friendly corner enclosure and bad with an enemy one.
- **When the opponent leaves the book.** A deviation from joseki is usually a mistake that the book-learner can punish, but only a player who understands the pattern can find the punishment. Players who learn only moves become confused, play a slack move and lose the corner; players who ignore patterns are strong in the unfamiliar but weak where theory matters. Symptom: strong when the opponent follows the book, helpless when he does not.
- **Dual-purpose moves.** In the opening look for a stone that extends from one corner and also pincers or attacks in another. A joseki played without this question wastes the choice.
- **Which local choice fits the board.** A quiet attach-and-extend pattern is good where a wide side framework is wanted but gives little in the corner; played when the player is weak on a neighbouring side, it settles him only slowly and gives the opponent the key point on the other side. A solid connection that looks timid is often the right quiet move because it cannot turn sour; the player can then fight at the opponent's thin place.
- **Professional time use.** More than half of a top-level game's thinking time goes on the opening, because every local choice changes the whole board.

### 3c. The lead (who gets ahead) and shoulder-to-shoulder positions

- Two lines of stones side by side are a race for the lead. The player who bends around the head of the opponent's line (hane at the head of two stones) gets the open side; the player who crawls on the second line only follows. Moves that stay "behind" give the other player sente and a wall.
- Get ahead at the earliest chance; a later answer usually makes it too late. If the leader gets a strong cut for the pressing move to work, read the cut first (the pressing move needs the cut to fail).
- A pressing sequence works only if the reply is bad for the other side. If the opponent can turn the tables with a hane that makes the presser's stones low, the sequence was a misjudgement about timing.
- When pushing along a wall, change to the knight's move at the first opportunity to attack: the jump keeps your base and takes his away.
- Entering an enemy framework: expect to fight on unequal ground; a small sacrifice nearby can turn the odds, so enter with light stones. The amateur habit is to be glad to live at all; the sharper aim is to live light or to leave the group with the next move still in the entering player's hands.
- Estimating the score is a habit to build: a few honest counts in a game, each followed by a plan that fits the result.

## 4. Territory v influence

- Territory gives sure points, influence needs to be turned into points. A rough exchange rate: influence stones that face large open areas are worth about as much as the territory they replace; influence facing nothing is worth almost nothing.
- Player with the territory should aim to play simply and keep sente; the player with influence should aim for a large framework and the chance to attack.
- Common failure of influence players: wall facing the wrong direction, or too little left to reduce.
- Common failure of territory players: boundary is closed but no weakness is left, so the opponent's lead in influence converts into a framework invasion.
- Test for a framework's size: where would the invader be able to make a living group of at least 6 to 8 points? If everywhere the invader can only live small, the framework is real.
- When the opponent invades a framework, the best response is usually to attack while building: take the side that matters, and give up a few stones if the invader is unable to live.
- Reduction is gentler than invasion: place a stone at the edge, not in the middle, and aim at a modest gain without killing.

## 5. Weak groups, attack and defence

- Weak groups are the main resource of the attacker: attacking lets the attacker build influence or territory. The aim is not usually to kill, but to profit.
- To judge weakness count: eye space, eye potential, outside liberties, cutting points, and the number of stronger enemy stones nearby.
- If you must defend a weak group, prefer a move that also builds something (a move that makes shape and a framework).
- If a group is weak and the opponent is thick on all sides, give up and use the stones as a sacrifice: use the exchanges to gain sente or a forcing move.
- Do not make the group heavier by adding stones that do not make life: each added stone is another stone to be lost.
- An attack on two weak groups at once usually works; look for the move that threatens both.
- Counter-attack: when your own group is attacked, look for the opponent's weakest group nearby; a counter often changes the status.
- Sacrifice criteria: give up a stone or group when the opponent's capture gives you (a) sente, (b) a strong wall facing open space, (c) a ponnuki or eyes elsewhere, or (d) time to secure a bigger area. A sacrifice that gives none of these is a loss.

## 6. Life and death reference

Shapes (eye space with no outside help, empty inside):

- Straight three points: alive only if the owner plays the middle first; if the opponent plays the middle first, dead.
- Bent three: same idea, vital point in the corner of the bend.
- Straight four: alive. Bent four in a line: alive. Square four: dead (one inside move kills).
- Five points: usually alive; the vital point is the middle of the shape; some five-point shapes die if the opponent plays the right inside point and the owner cannot reply.
- Six points: most shapes live; some rectangular shapes with no outside liberties are dead; one irregular six-point shape ("a flower") can die with the middle point.
- Two eyes require both eyes to be real. A false eye is one where an opponent stone can capture the diagonal stones because they are not connected. Check the diagonals around each eye.
- Seki (mutual life): neither side can play inside without losing; points inside are not counted. Typical cause: both groups have shared liberties and neither side can fill them safely. Often arises when a capturing race ends with equal liberties and the eyes are of the wrong kind. Analyst note: a seki is a drawn local result; check whether the player could have won the race with a prior outside liberty or sacrificed to reach a favourable shape.
- Killing methods: reduce eye space with two hane moves, then place a stone at the vital point (placement); throw in a stone to cause a shortage of liberties; take away an outside liberty first; make one eye false.
- Living methods: make the larger eye space, take the vital point first, force the opponent to waste a move, use a ko when no other way exists.
- Corner life is easier than side life: the edge and corner provide natural eye space. A group on the edge with an opening to the centre has extra chances to escape. Use "the corner makes a shape that cannot be killed with a straight attack" as a heuristic, but check by reading.
- A group inside the opponent's thickness should not be added to; try to live small, or sacrifice for tempo.

Reading discipline for life and death:

1. List the opponent's best replies at each step (not only the first).
2. Check forcing moves that change liberties.
3. Count outside liberties and cut points.
4. If more than one line works, choose the one that keeps sente.
5. Verify that a "kill" does not fail to a ko, a snapback, or a seki.

## 7. Capturing races and tactics

- Count liberties for both sides. The side that moves first with equal liberties wins the race. Shared liberties (liberties of both groups) belong to neither; they count for the side that fills them last.
- Eyes in a group in the race: a group with an eye normally has two extra liberties' worth against an eyeless group; it almost always wins.
- Remove an outside liberty before filling an inside liberty when the race is close.
- Ladder: a chain of ataries along a diagonal, ending at an edge or at a stone of the escaping side. A ladder works only if no stone of the defender is in its path. Many club games lose when a ladder is started without checking the far end, or when a player overlooks a ladder-breaker stone placed earlier. A loose ladder or net can capture a stone without ataris. Check the whole path to the edge before extending or playing atari.
- Net: surround at a distance so the stone cannot escape, without chasing it.
- Snapback: a sacrifice so that the opponent's capture leaves his stones in atari. Look for it when the opponent has a stone or chain with one liberty and your sacrificed stone has none.
- Double atari: threatens two groups at once; often decisive.
- Throw-in: a sacrificial stone used to cause a shortage of liberties or to destroy an eye.
- Connect and cut: a stone that cannot be cut makes surroundings safe; a stone that can be cut is a target. Check each diagonal.
- Tesuji by purpose (a tesuji is a standard tactical move; know the purpose, then the move):
  - Link: knight's move, clamp, large knight's move or monkey jump at the edge, tiger's mouth, bamboo joint.
  - Cut: wedge into a gap in a wall (works when the enemy cannot connect because of shortage of liberties or a snapback), cross-cut, cut into a knight's move.
  - Capture a small group: snapback, throw-in (devours liberties), squeeze with a sacrifice of one or two stones (the opponent must spend three stones to capture, giving three forcing moves outside), approach-move counting, descent to the edge.
  - Attack: eye-stealing move (a hane that makes the enemy's potential eye false because of shortage of liberties), hane at the head, placement, belly move.
  - Escape: wedge, one-point jump, cross-cut, belly move, ko as a last resort.
  - Tempo: sacrifice a stone that must be answered so that you can connect in sente; cutting to gain tempo.
  - Shape: squeeze, counter-hane, attachment that threatens a driving move; ignoring an atari that would only help the enemy connect.
  - Double threat: a move that aims at two follow-ups, for example a hane that threatens both an escape and a corner capture.
  - Ko starters: double hane, clamp, a placement that makes a one-sided ko where the starter risks little and the opponent risks the whole group.
- Not every atari is good. An atari that forces the opponent to connect in the right way (or kills a stone of yours with an exchange that leaves you in gote) is often worse than a quiet attachment or a jump. If the opponent ignores the atari, check that you have a ladder or a net; if not, it may only help him.
- Capturing races, extra rules: with equal liberties the side to move wins; fill outside liberties first and keep the inside liberty for last (starting inside loses a liberty for both and can flip the result). A group needing several approach moves before it can give atari counts those as extra liberties for the other side. Throw-ins can remove several of the enemy's liberties at once; check whether a stone placed in the enemy's eye space makes him capture and lose a liberty. An empty triangle in the fight costs a liberty.
- Defence by sacrifice: give up the weakest stones to make the others safe; the aim is to reach a position where the opponent has to use two moves to capture what you gave up.

## 8. Ko and seki

- A ko cannot be retaken at once. The player to retake must first play a move that the opponent must answer (a ko threat). The opponent answers or ignores; if he ignores, he loses what the threat gained. The threat must be larger than the ko, or the opponent ignores it and wins the ko.
- Value of a ko: the size of what the winner gets. In the ko fight the value of the threats falls as threats are used; the side with more big threats wins.
- Before starting a ko, count threats of both sides. Starting a ko without threats is the common error.
- Do not use up a useful forcing move early; it may be the one you need for the ko later.
- A ko for life (life or death of a group) is more serious than a ko over points; the loser of a ko for life loses the group.
- "Two-step ko" (a ko that needs two moves to settle in a position) allows the player to make a threat each time; the opponent may give up one step and gain elsewhere.
- Engine view: engines often prefer a ko only when the alternative loses; a human who takes a ko at the wrong moment loses tempo and threats.

## 9. Endgame values

- Value of a move = how many points it gains for the player, counted as the difference between the board if he plays first and if the opponent plays first. For gote the swing is two times the area gained in the simple case where the boundary moves 1 point per exchange; for sente, if the opponent must answer, the sente move's value is the swing minus nothing: it is played, answered, and the player moves again.
- Traditional approximations: count gote by half the swing as the "value for ordering" and sente by its full swing; double sente is counted as twice. Double gote positions (either side playing first ends in gote) should be played when they are larger than the next-largest gote.
- Four types:
  1. Double gote: first player ends in gote, so does the second.
  2. Double sente: whoever plays first keeps sente; so the first is a free gain and urgent if the follow-up is large.
  3. One-sided sente: one side can play it in sente; the other would end in gote.
  4. Reverse sente: a defensive move that stops a larger sente move from the opponent; it is correct when the opponent's sente is larger than any other boundary on the board.
- Order: first large double sente and one-sided sente moves in order of value, then big gote, then small sente, then small gote. Sente moves are normally kept as late as possible unless they keep the opponent from making a bigger one; many sente moves are better saved as ko threats.
- Typical small tesuji: hane with a throw-in, squeeze, connecting under, cutting with a ladder. A hane at the edge usually gains one point and may be sente; the response is often to cut off with a ladder check.
- Example of a counted move (invented): if Black plays a boundary move first, Black ends with 6 points there and White with 2; if White plays first, White gets 6 and Black 2. The difference between the two outcomes is (6-2) + (6-2) = 8 points. If the move is gote, its ordering value is about half of that, 4 points; if it is sente, count the full 8.
- Count example: if the player leads by 3 points and the largest open boundary has a swing of 7 in gote, the opponent can overtake with that one move unless the player plays it first. This is why "playing the biggest move" is decisive and why any 7-point move missed by the leader is an upset.
- Invasion in the endgame: only when the territory has a hole and a stone can live or draw a ko; otherwise reduce rather than invade. Reading life and death must be accurate.
- Endgame counting before the end: count territory, prisoners (if Japanese rules), and komi. Under territory scoring a seki and dame add no score; under area scoring each stone counts, so filling own territory does not lose points. Misunderstanding the scoring rule produces "mistakes" such as passing too early (area) or filling own territory (territory). Whenever the final margin is within 2 points, check whether the rule was applied correctly.

## 10. Whole-board judgement

- Count after the opening (move 40 to 60) and again at 100: count secure points for each side, add half of the contested areas, add komi.
- If behind: the strategy is to create complications; look for a large invasion or an attack; do not play slow moves that cannot change the result.
- If ahead: simplify, play sente, defend weaknesses, avoid fights where your own groups are weak.
- Typical mistakes: the leader is greedy and answers a probe with an unnecessary fight; the trailer plays safe and loses by a small margin; the leader gives up the last big point.
- Balance test: if one side has all the territory and the other all the influence, the winner is decided by whether the influence can be made into points, and by who moves next in the contested area.
- A handicap game: the stronger player must attack weak groups and expect resistance; the weaker player's profit is to keep stones linked and answer cuts; a typical handicap error is to attack an opponent's weak group too early without supporting stones. The weaker player in handicap should play simply and not follow the stronger player's ideas unless he can read them.

## 11. Reading discipline and calculation

- Reading is a decision-tree: list the candidate moves for both sides (forcing moves first), and read to the end of each line; stop only when the position is settled (alive, dead, captured, or ko).
- Typical failure: stopping at a good move for yourself, ignoring a better reply. Test: read the opponent's best reply, not his most natural one.
- Skip nothing for forcing moves: atari, cut, and move that reduce liberties.
- Overlooked tactics are the main cause of large swings; engine analysis often shows that the "mistake" move was the move before the missed tesuji.
- Time management: use time when the position is critical (a group lives or dies, a large fight begins), not on small endgame moves. In a fast game, simplify the position by making groups safe.
- **Reading method that works.** (1) Fix a purpose before looking for moves (cut off, link, kill, escape, make shape); aimless "what if" reading wastes time. (2) Build the tree from the obvious move and the obvious reply to the end, then go back to the last move of the failing side and try its alternatives, working from the back of the line to the front so nothing is left out. (3) When a line almost works, change one move, change the order, or read one move further before giving up. (4) Include the least obvious replies (a one-point jump to the edge, a placement, a ladder-breaker); the strongest defence is often the least natural one. (5) Cut-off stones that can still live are the usual hidden last answer: check "can the cut-off group make life or a ko?" before declaring a cut successful. (6) A sequence that nearly works or works only locally is a ko threat; do not play it early. A position too hard to read is best left alone: if the opponent defends, you gain two moves elsewhere; a failed sequence has no compensation. Strong players read in the opponent's waiting time and re-check earlier readings; weak players keep playing in positions they cannot read.
- **Life and death basics for the analyst.** To live: widen your own eye room, then take the central vital point. To kill: narrow the enemy room (the hane first), then take the vital point. Random shots at "vital points" fail against a wider eye room; a seki is a form of life, so a "kill" that ends in seki is a failure; memorised patterns fail when a small part of the surroundings differs.
- Common blind spots: ladders, nets, the vital point of a side eye shape, shortage of liberties, shared liberties, ko threats, and the moves that look like a connection but are not.

## 12. Using engine evaluation in analysis

- Win rate is not points: near an even game a small point loss gives a big win-rate change; far ahead or behind, a large point loss gives a tiny change. Use point loss to compare size of mistakes, win rate to decide whether the mistake changed the outcome.
- A move with a large point loss that the opponent did not punish has no real effect on the game. Look at what followed.
- Engines rate "safe, local, solid" moves higher than humans expect; they also prefer light play and moves that make shape in two directions. They are not a source of reasons: explain the reason in terms of shape, tempo, and potential.
- Score estimates before the endgame are not reliable; use them for ranking mistakes, not for stating the exact score.
- The early moves (first 10 to 20) have large margin for equal alternatives; do not invent reasons to say one is a mistake unless the loss is large.
- A first-line recommendation by an engine may be a move the player could not have read; say "the engine's move works because ..." and give the idea, or say it is too deep for the club level and give a simpler alternative.
- Show 3 to 5 key turning points, not every move. Sort by point loss times how much it changed the result.

## 13. Common club-level error profiles and what to say

- **Kyu player, 15 to 10 kyu:** loses groups by missing atari, ladders, and false eyes; runs with weak groups; adds stones to dead groups. Say: count liberties; check the diagonal; count eyes.
- **Kyu player, 9 to 5 kyu:** weak groups through thin extensions; invades too soon; plays slow moves in the middle game; answers every move. Say: which move is bigger, yours or the answer? Which group is weaker?
- **Kyu player, 4 to 1 kyu:** gets a good opening but loses at the whole-board level: misjudges the score, attacks without profit, or pushes a fight in the wrong place. Say: where is the biggest move on the board?
- **Dan player, 1 to 3 dan:** errors in tempo, timing of forcing moves, aji erased too soon, and misjudged exchanges. Say: what option did the forcing move erase?
- **Joseki memoriser (any kyu level):** knows long sequences, but plays them without checking neighbouring stones, and loses the corner or the whole-board balance when the opponent deviates. Say: which stone nearby changes this pattern, and what is the reason for the last move?
- **Contact-fight player:** pushes along the opponent's wall on the second or third line, or answers every hane with a crawl. Say: who is ahead after this exchange, and who has sente? Bend around the head, or jump instead.
- **Territory-loving player:** values secure points more than the area the opponent's wall faces; refuses to enter a framework until it is too large. Say: invade or reduce while it is still the right size, with light stones.
- **Automatic-atari player:** gives atari whenever possible and runs from every atari. Say: does the atari make his shape better, or does it help him connect? Does the sacrificed stone give you tempo?

## Rules of thumb used by strong players (paraphrased; each holds only while its condition holds)

- Hane at the head of two enemy stones is almost always correct, if the cut has been read.
- A one-space jump is rarely bad; a two-space jump from one stone is thin.
- Pushing along the second line is the line of defeat; the player who crawls is following.
- A hane that narrows the enemy's eye room is the first move to kill; a hane that widens your own room is the first to live.
- Do not approach thickness; do not make territory with thickness; attack with it.
- When the opponent plays the vital point of your shape, he usually plays a move you also needed: read which point is shared.
- Capture the cutting stone only after checking the ladder; if the ladder fails, a block that makes the ladder work (a ladder-breaker or block) comes first.
- A stone that must be answered and can be sacrificed is a tempo tool; do not spend it early if a ko is likely later.

## 14. Worked examples (invented)

**Example A: an over-large moyo.** Black has stones at the lower-right star point, the lower side, and the right side. He has a wall facing the centre and plays a large knight-move extension to make a framework 14 points wide. White plays a shoulder hit from above, Black blocks, White extends, and White's stones on the upper-right gain the centre. Black's framework now has a weak boundary. The evaluation drops from 52 to 44 percent, then slowly to 35 as White makes a living group inside. Root cause: A (direction and balance), G (judgement): the framework size was beyond what Black could hold with three stones. Missing check: at the time of the extension, where could White live inside with 6 or more points? One more solid stone on the right of the framework would have limited the invader.

**Example B: heavy stones.** White has five stones in the lower left, hit by a pincer and a cut. White adds three more stones to keep them alive. Black uses each White move to build a wall facing the centre, ending with a large framework on the left and bottom. Eventually the White group lives small. Result: White gained 8 points inside, Black about 40 points of area. Root cause: C (heavy stones). Alternative: after the cut, give up two stones and play on the top, where a move makes shape and threatens the pincer stone.

**Example C: a lost capturing race by one liberty.** Two groups, each with three liberties and no eyes, are cut from each other; Black plays first and wins by one. White started the race by filling a Black liberty, but his group had two outside liberties that were not counted as shared. If he had played a forcing move to gain an extra liberty first, he would have won by one. Root cause: E (liberty count). Fix: before the first atari, list liberties and shared points, find one move that adds a liberty or removes one by force.

**Example D: endgame order.** Black leads by 2.5 points with two open moves: a gote move worth 7 (swing) at the top, and a move at the left that is sente for Black but, if White plays first, is a reverse-sente defence worth 5 to White. Black plays the top gote first; White then plays the left point in reverse sente and Black's lead shrinks by the left value. Black wins by about 2 points less than he could. Better: play the left sente first only if the top is not larger for White; compare the top's value for both players before choosing. Principle: rank open moves by their swing for whoever plays first, and take the largest, not the one that feels forcing. Root cause: H.

**Example E: leader loses to a probe.** Black leads by 8 points. White plays a probing attachment at the edge of Black's area; Black answers by pushing and cutting; the fight spreads and Black loses a group. Root cause: I (psychology: the leader was greedy) and E. A solid answer would have kept the lead and the cut point closed.

**Example F: territory v influence.** Black takes a corner and a side with a few moves, giving White a wall facing the centre. White uses the wall to attack a weak Black group, makes the centre large, and wins. Root cause: Black took territory but left a weak group; the exchange was not balanced. Fix: take the territory only if the weak group is safe, or choose a variation that gives a less strong wall.

**Example G: a missed vital point.** A White corner group has a mouth shape and White plays elsewhere. Black plays the vital point inside; White has only one eye and dies. Root cause: D (life and death) and F (tempo): an apparently safe group was one move from death. Check: for every group, ask "what is my two-eye source, and can the opponent move there first?"
