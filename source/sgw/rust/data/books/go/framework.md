# Go: how to think about why a game was won or lost (club level, about 20 kyu to low dan, mostly 10 kyu to 3 dan)

## 1. First principles

Go trades in four resources. Every decision is a trade among them.

1. **Points at the end.** Under territory scoring: surrounded empty points plus captures plus komi. Only stones that are alive count; dead stones are removed and give points to the other side.
2. **Safety (life and status of groups).** A group with two real eyes, or a secure link to one, cannot be attacked profitably. A weak group is a debt: the owner must spend moves on it, and the opponent collects interest every time he attacks it.
3. **Tempo (sente and gote).** Each move is a spend of one turn. A move the opponent must answer returns the turn to you; a move he can ignore costs you the turn. Winning is mostly a matter of spending turns in the biggest places.
4. **Potential (influence, thickness, aji).** Strength that is not yet points but can become points or can stop the opponent from making them. Potential is worth something only if it is used before the board fills up.

The causal chain from decision to result:

**Choice of area and move size -> efficiency of the stones (shape) -> status of groups (strong or weak) -> who can attack with profit -> who keeps sente -> points.**

A game is rarely lost by one move being "wrong on the board". It is lost because one side was made to play heavy, slow, or weak stones, so the other side gained moves "for free". When explaining a loss, trace the chain backward: the points lost came from a group that had to run or die; that group was weak because of shape or a connection problem; that came from an earlier choice, often a move that was locally big but strategically slow, or that ignored a weakness.

Four further truths:

- **Efficiency is the hidden currency.** A stone that does two jobs is worth more than its area suggests; a stone that does none (a dull connection, a stone too close to strength, a wasted third stone in a diagonal link) is a lost tempo.
- **Strength is relative.** A move is "big" only against the other side's strength nearby. Playing next to strong enemy stones usually helps the enemy; playing where the opponent most wants to play usually is double-value.
- **Balance beats local victory.** Winning every local fight by a little while the opponent builds the large framework still loses.
- **Reading decides the large swings, judgement decides the small ones.** Swings of 15 or more points almost always come from a failed read (a life and death misjudgement, a missed cut, a ladder, a capturing race lost by one liberty) or from a group abandoned too late. Slow leaks of 1 to 5 points come from judgement: tempo, shape, endgame order.

## 2. Root-cause method (use in this order)

1. **Get the turning point from the numbers.** Use the evaluation curve (win rate or score estimate by move). Mark each drop of about 5 points or 10 percentage points or more. Check whether the drop was "punished" (the opponent found the refutation) or not. A mistake the opponent did not punish did not decide the game; do not make it the story. At club level, a few large drops explain nearly everything; do not list every small one.
2. **Find the first real error, not the last visible one.** The move before a group dies is rarely the cause. Go back until the position was still fine for the player, then find the move that created the weakness. Typical earlier causes: a one-point-too-thin extension, a response played automatically, a move that left a cutting point, a joseki continuation played where the surrounding stones changed its meaning.
3. **Separate decision quality from outcome.** A bold invasion rated slightly bad that worked because the opponent erred is still doubtful; a sound defence that lost to a brilliant tesuji is not a mistake. Ask: given what the player knew, was it reasonable, and was the refutation hard to see?
4. **Name the cause category** (section 3) and ask the next "why": why was the stone weak (shape), why was shape bad (reflex answer, no read of the cut), why no reading (too many options, tiredness, overconfidence).
5. **Check for a pattern.** One mistake is an event; the same cause three times is a habit. Name it once with one concrete practice.
6. **Say what to do instead, in terms of the position.** Name the alternative move and why. A fix that fits any game ("read more") is empty.

## 3. Cause categories and diagnostic questions

**A. Direction and balance (opening).** Did the player play where both sides can expand, or on a small spot? Did he approach the opponent's strength? Did the opponent get two large frameworks while the player got one? Was a corner left open while a side was built? Test: which side's potential area is larger after about move 30?

**B. Shape and efficiency.** Were stones connected in a way that works (extensions of a sensible gap, solid or loose as needed), or clumped (empty triangle, a stone placed too close to its own wall, a forced move that left a heavy lump)? Did the opponent get a forcing exchange that damaged the shape? Test: could the same result have been achieved with fewer stones?

**C. Weak groups and heavy stones.** Was a group left without eye shape or a connection? Did the player try to save a heavy group by adding stones (throwing good after bad) instead of sacrificing it for something bigger? Did he run toward the opponent's strength? Test: when the group was attacked, what did the attacker gain in territory or influence?

**D. Life and death reading.** To kill, did he narrow the eye room (the hane) before the vital point? Was the vital point missed, did the player assume two eyes where one was false, did he forget that a shortage of liberties spoils an eye shape? Did he think a dead group could be rescued, or a live group needed protection? Test: does one correct sequence of 5 to 9 moves exist that decided it, and was it a forcing line?

**E. Fighting, capturing races and cuts.** Did he count liberties of both sides, including eye and shared liberties? Did he leave a cutting point and then respond too slowly? Did he start a fight where his own groups were weaker? Test: who had more liberties at the moment of the first atari, and who had outside support?

**F. Tempo and timing.** Did he answer a move that did not need an answer, or leave a sente move unplayed so the opponent took it with profit? Did he finish a sequence in gote that could have kept sente? Did he play a forcing exchange too early (and lose the aji) or too late (the chance disappeared)? Test: after each sequence, who moved next and was that the right player?

**G. Whole-board judgement (territory v influence).** Did the player count correctly who was ahead? A leader who plays a risky invasion, or a trailer who plays safely, both misjudge. Did he swap territory for influence without using the influence? Test: at move 60 to 100, estimate the score; compare with the plan he followed.

**H. Endgame accuracy.** Did he play small before big, gote before sente, or fill his own territory? Were points lost by ordering (a 4-point gote move while a 7-point sente move was open)? Test: list the largest open endgame values at that moment.

**I. Psychology and risk.** After being ahead: passive, answering everything, too safe? After falling behind: overplay or an invasion with too little support? Time trouble, tilt after a lost fight, giving up on a group too early or too late. Test: do the error types change after a particular event?

**J. Knowledge and preparation.** Unknown joseki ending, memorised moves without their reasons (helpless when the opponent deviates), unfamiliar shape, forgotten tesuji or standard life and death shape. Test: the error happens in a position type that is standard to dan players and can be learned as a pattern.

## 4. Symptom -> likely root cause

| What the facts show | Causes to test | Evidence that confirms |
|---|---|---|
| A large group died after move N | Late reading of life and death (D); a weakness created earlier (C, B); an attack under-estimated (E) | The evaluation was fine 10 to 20 moves earlier; the killing sequence needed a vital-point move or a shortage of liberties |
| Score drops steadily by 1 to 3 points per move in the middle game | Slow moves, answering non-urgent moves, passive shape (F, B) | The opponent keeps sente; the player's stones all in territory area, no stone that threatens |
| Player ahead, then lost a big area to an invasion | Framework too large to hold, no thickness where the opponent invaded (A, G) | Invader lived or got compensation; aji was left when the framework was built |
| Player has many stones in one corner and little else | Over-concentration (B, A) | Opponent took two other corners and sides; each of the player's extra moves added few points |
| Player tried to rescue a group that was lost anyway | Heavy stones, loss aversion (C, I) | Rescue attempts cost 4 or more moves; the attacker's profit exceeded the group's value |
| Player lost a capturing race by one move | Liberty count error; did not remove an outside liberty or eye liberty first (E) | Count shows equal or one-fewer liberties; a ko or a sente exchange could have gained one |
| Player cut, then the cut stones became a liability | Cut without reading, no supporting stones (E, D) | Cut stones had no eye space and the opponent's surroundings were strong |
| Engine says a quiet move was best, player played an exchange | Premature forcing exchange that destroyed aji, or an ignored last big point (F) | The exchange removed his own ko threat or his own cutting aji and gained little |
| Player fills dame or plays inside own territory while big moves remain | Endgame order, not counting values (H) | A larger gote or sente move was open; territory was already safe |
| Player won a fight but lost the game | Local victory at the wrong time (G, F) | Opponent used the time to play two big points; swap value was negative |
| Sudden collapse after one big mistake and then many | Tilt (I) | Error rate rises after the event |
| Player loses when ahead by a small margin | Safe play that gave sente away, or counting error in the endgame (H, G) | Opponent made two sente moves and one gote that exceeded the lead |
| Joseki played correctly, but the corner was poor or the next fight lost | Pattern used without checking neighbouring stones or the reason for each move (A, J) | A nearby stone made the extension slow or the group overconcentrated; the opponent's neighbouring stones faced the wall |
| Player lost the race in a contact fight although each reply "followed the book" | Behind in the lead: crawled instead of bending around (A, F) | Opponent made a wall facing open area with sente |
| Cut off stones lived or a "kill" ended in seki | Reading stopped at the first success; the least obvious reply was missed (D) | A one-point jump, placement or shortage-of-liberties reply was never tested |
| Ko was lost and large group fell | Ko threats were not counted before starting the ko (E, F) | Opponent had a bigger threat; the player had none or used them early |

## 5. Situation frameworks

**Opening (first 20 to 40 moves).** Ask: Which corners and sides are open, and which move takes the most from the opponent while building for the player? Where could the opponent expand with sente? Do my stones work together? Stones enclose area most cheaply in corners, less on sides, least in the centre, so early moves go to corners, but never all in one area. The first stone states a plan: a 4-4 point asks for influence, a 3-3 point for corner profit; each corner sequence usually gives one side profit and the other influence, and the question is whether that influence faces open area. Third line gives safety, fourth line potential; mix them. After a corner approach ask what the answer does to the opponent's shape. A standard local sequence (joseki) is a set of locally best moves, not a script: ask the reason for each move, which side the player wants strong, and which nearby stone changes its value; the same pattern can be good with a friendly corner stone and bad with an enemy one. Look for dual-purpose moves (an extension that also pincers).

**Middle game and fighting.** Race for the lead: in a contact fight, bending around the head of the enemy line wins the open side, crawling behind it loses; take the lead at the first chance, and switch to a knight's move to attack. Ask: Which groups are weak? A weak group lacks eye shape or has two cutting points. Who has to move first to fix it? Before a fight, count your own weak points: do not start a fight if your own groups are not safe. When attacking, aim to gain something (territory, influence) rather than to kill; the best attack makes the opponent run toward your strength while you build elsewhere. When attacked and the group is heavy, consider sacrificing a part to make the rest light (the sabaki idea: give up stones so that the others get good shape). Before an invasion: is the framework thin, is there support, what will it be worth if it only partially lives, what is the cost of the attack's answers? Use thickness to attack, not to make territory; do not play close to strong stones, yours or theirs (overconcentration). When outnumbered, do not try to make territory: make light shape with eye potential and use sacrifices and squeezes.

**Life and death.** Ask: how many eye spaces, what shape, any false eyes, what is the vital point, how many outside liberties? Small spaces need the vital point; a group with six or more eye space generally lives unless a special shape. Reading must be exhaustive for the opponent's best replies, especially throw-ins, placements and moves that reduce liberties. Read with a stated purpose, from the obvious line to its end, then re-test the failing side's alternatives from the back of the line forward; a line that almost works needs one changed move or one extra move, not abandonment. A position too hard to read should be left alone. Say who moved first and whether one tempo changes the result.

**Territory v influence.** Territory is a sure but limited return; influence returns only when used. Ask: after the player took the territory, did he get enough? Did his stones end up low and small under the opponent's wall? Influence is wasted if the area it faces is occupied or the stones behind it are attacked. A framework must be invaded or reduced at the right moment: too early and the invader dies; too late and it is too large. Test: is it hard for an invader to live?

**Endgame.** Ask: what are the open boundary moves and what is each worth? A move's value is the swing between playing it and leaving it to the opponent. Sente moves are played last, when no gote move is bigger; gote moves are ranked by value (for a simple gote move the swing is about twice the points it gains). Large double gote and double sente positions come first. "Reverse sente" (a defensive move that stops a bigger sente move) is right when the opponent's sente is larger than all other boundaries. Keep forcing moves for ko threats: one wasted early cannot be used later.

**Whole-board judgement (every 30 to 40 moves).** Estimate the score: secure territory, half of unsettled areas, komi. Ahead: simplify, take sente, make safe boundaries. Behind: look for the one area with a large swing (invasion, attack on a weak group, an ambiguous framework). A plan that does not fit the score is a strategic error even if the moves are locally good. Strong players count several times a game as a habit; many club players never do.

## 6. Superficial analysis and how to avoid it

- **Naming the move instead of the reason.** Say what weakness it created or what bigger point it ignored.
- **Reporting every small loss.** Give 2 to 4 turning points and one habit.
- **Results-based judgement.** A lucky invasion was still doubtful; a loss after a sound fight was not a mistake.
- **Blaming the last move.** The decisive error is usually 10 to 40 moves before the collapse.
- **Generic advice** ("play more solidly") with no link to the position.
- **Quoting the engine's best move without saying what it does** (protects, threatens or builds).
- **Judging shape by looks.** A third stone is wasteful only if the link did not need it; check the surroundings.
- **Ignoring komi and scoring rules** when a half-point or dame decides.

## 7. Tone

Write for a club player: plain international English, short sentences, concrete (coordinates or area words), one cause per turning point, one thing to practise. Define jargon in the same sentence (sente = a move the opponent must answer; gote = a move that lets him play elsewhere; aji = latent weakness or potential). Give the first real error and the best change.
