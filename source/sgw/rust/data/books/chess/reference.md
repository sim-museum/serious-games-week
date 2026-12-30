# Chess reference for post-game analysis (club level)

Retrieve sections as needed. Each rule says when it holds and when it breaks. Examples are invented.

## A. Reading engine numbers

- An evaluation of 0.00 to +0.30 means equal; +0.30 to +0.80 a small edge that needs good technique; +0.80 to +1.50 a clear advantage; above +2.00 usually winning. A club player cannot usually convert +0.5 against a similar opponent, so do not call a loss of 0.5 a disaster; call a loss of 1.5 or more a real error.
- Evaluation swings below 0.3 are usually noise for a human. Report swings of about 1.0 and above. Between 0.3 and 1.0, report only if they repeat and show a pattern.
- A mate score means a forced mate exists. Ask whether the line is short (a miss of a mate in 2 to 4 is a tactical-vision issue) or long (not a human-level miss).
- Engines differ: some count material and activity as pawn-equivalents, others estimate win chances. A jump from +0.4 to +0.9 may mean "the opponent now has a clear plan" more than a measured material gain. Explain in terms of plans and features.
- An engine's first choice is often one of several moves of near-equal value. If the player's move is within 0.2 of the top, it is not an error. Do not say "the best move was X" if three moves are close; say "X, Y and Z were all playable; the move played was worse because ...".
- An engine sees through long forcing lines that a human cannot. If the refutation takes more than about 5 moves of quiet moves, treat the move as understandable, and the lesson as a practical one (for example, "avoid positions where one slip loses").
- Engines look at the position as it is; they do not know the clock. When time pressure is part of the story, say that the choice was reasonable given the clock, but the clock use was not.
- When engine evaluation falls steadily without a tactical reason, ask which positional factor changes (see section C).
- Compare the engine's recommended plan with the player's: the engine often shows a plan, such as trading the opponent's best piece, improving a bad piece, or opening a line. State the plan in words.

## B. Material

**Piece values.** Pawn 1, knight 3, bishop 3 (slightly more in open positions, the bishop pair about half a pawn extra), rook 5, queen 9. These are averages.
- Holds: for counting simple exchanges and trades in the middlegame.
- Breaks: a knight on a good outpost may be worth more than a bad bishop; two rooks against a queen is about equal and depends on activity; a passed pawn on the 6th or 7th rank is worth more than a pawn; in the endgame a rook pawn is worth less than a central pawn; a king that is exposed makes material count for less.
- A piece sacrificed for two pawns and a strong attack can be sound when the opponent's king has no shelter. The question is concrete: how many moves does the attack need, and can the defender escape by giving back material?

**Material up: how to convert.**
1. Remove loose ends: undefended pieces, back-rank issues, king in the centre.
2. Finish development; bring the rooks to open files.
3. Trade pieces, especially the opponent's most active ones, and avoid trading your own best-placed piece.
4. Keep the pawns on the board until the endgame is clearly won; extra pawns make it easy to create a passed pawn.
5. Do not rush an attack with only a few pieces while the rest sleep.
6. Watch for stalemate and perpetual check ideas of the opponent.
- Common failure: after winning a piece the player takes a second pawn with the queen, loses a tempo, and the opponent gets an attack. Diagnose as tempo plus evaluation: the player counted material only.
- Another failure: a player with an extra knight avoids all trades because "I like my pieces" and the opponent builds a fortress. Diagnose as planning: no simplification plan.

**Material down: practical defence.**
- Look for the dynamic compensation: lead in development, open files toward the king, a bishop pair, a strong passed pawn, pins.
- Avoid passive defence; look for a way to trade the opponent's active pieces.
- Offer the opponent more problems to solve: complex positions favour the side with more initiative if the extra material is still undeveloped.
- If there is no compensation, steer to the most drawish structure: opposite-colour bishops, rook endings, pawn-poor endings.

## C. Positional factors (what an engine usually means by "better")

### C1. Development, tempo, initiative
- Development means getting pieces off the first rank to squares where they have scope. Count undeveloped pieces for both sides at move 10: a difference of two pieces is serious when lines open.
- The initiative is the ability to make threats the opponent must answer. A player with the initiative can keep making useful moves while the opponent only reacts.
- Losing the initiative usually follows: a non-forcing move that does not improve the position, a capture that uses two moves, an unnecessary retreat.
- Rule of thumb: in the opening, develop knights before bishops (knights have fewer good squares to choose), castle early, and avoid moving the same piece twice. This holds unless a concrete tactic or a clear threat requires it.
- A gambit pawn is justified only if the lead in development turns into a lasting attack; ask what the piece placement shows after ten moves, not after three.
- If a player plays the committal move before the choice is clear (for example places a bishop before knowing where it is best), flag it as an opening-timing issue.

### C2. Centre and space
- Central pawns control central squares and stop enemy pieces from using them. A pawn centre is not a goal; it is a means to restrict enemy pieces and open lines.
- Space gives pieces room, but a space advantage can also become a target if the pieces are cramped behind it, or if the pawns can be undermined.
- A closed centre favours knights and a pawn storm on the wings; an open centre favours bishops, rooks and an exposed king being hit.
- The best answer to a wing attack by the opponent is often a central counter-push. This holds when the player's centre is at least equal; if the centre is closed the counter has to come on the wings.

### C3. Pawn structure
- **Isolated pawn:** no friendly pawn on neighbouring files. Strengths: open lines and piece activity; weakness: the square in front is a hole for an enemy piece, and the pawn needs piece protection. Typical plan for the owner: attack early in the middlegame before trades. Typical plan against: trade pieces, blockade the square in front, aim for the endgame.
- **Doubled pawns:** strengths: an open file, central control; weaknesses: they cannot protect each other, are slow, and one is often a target. Not always bad: if they gave an open file for a rook or the bishop pair, the cost may be worth it. Judge by what the owner received.
- **Backward pawn:** cannot be supported by a pawn and the square in front is controlled by an enemy pawn. The square in front is a permanent outpost for the opponent. Attack it with rooks on the open file.
- **Passed pawn:** worth more as pieces come off. Block it with a piece directly in front (a knight is ideal). A protected passed pawn is a long-term asset; an outside passed pawn is a decoy that pulls the enemy king away.
- **Pawn majority:** useful in the endgame to create a passed pawn; the majority on the side away from the kings is the most valuable. Do not give up a majority for a small gain unless the position is going to remain complex.
- **Pawn chain:** attack at its base. The pawn at the base cannot be supported by other pawns.
- **Pawn breaks:** a pawn move that changes the structure. Before making one ask: who benefits from the opened lines, are my pieces ready, and what weakness do I leave behind. Pawns do not go back, so every push gives up control of the squares it passes.
- **Holes:** a hole is a square that no enemy pawn can ever control again. A hole near the king or on an open file is a strategic debt.

### C4. Minor pieces
- **Bishop versus knight:** bishop better in open positions and when pawns are on both wings; knight better in closed positions, with a safe outpost, and when pawns are on one wing only. Bishop pair is a long-term asset in open positions; trading a bishop for a knight with no compensation concedes it.
- **Bad bishop:** a bishop whose own pawns sit on its colour. Fix by moving it outside the pawn chain, or trade it for the opponent's active piece. Sometimes a "bad" bishop defends the pawns well and is fine.
- **Outpost:** an advanced square protected by a pawn and not attackable by an enemy pawn. A knight there can be worth more than a rook. The opponent's plan is to trade it or chase it with a pawn.
- **Good piece, better square:** if a piece is already well placed, ask whether there is a still better square; do not freeze it because it looks fine.
- **Piece coordination:** the most important thing is for the pieces to work together on the same area, not for any one piece to look impressive.
- **Trapped piece:** a piece with no safe square. Check this before capturing a pawn on the edge or advancing a piece far into enemy territory.
- **Pieces with few moves:** compare the number of safe squares of each side's worst piece. The side with the worse worst-piece usually has a plan to fix and an opponent with a plan to attack.

### C5. Rooks and queens
- A rook belongs on an open file, a half-open file with a target, or the seventh rank. Doubling rooks on a file strengthens the pressure.
- Do not put rooks on closed files without a pawn break planned.
- The queen is powerful but is a bad piece to attack with early, because it can be chased; use it with other pieces together.
- A queen alone rarely wins; a queen and a knight is a dangerous attacking pair, queen and bishop on a diagonal as well.
- A rook behind a passed pawn (own or enemy) is the standard placement.
- Queen trades: the side with the better structure or the safer king wants them; the side with the attack avoids them. In defence against a king attack, exchanging queens is often the simplest remedy.

### C6. Weak squares and colour complexes
- If one side's pawns are on dark squares and the dark-squared bishop is gone, dark squares near the king become weak. That is a colour-complex weakness. Check this before agreeing to trade a defender bishop.
- The weak squares matter only if the opponent can bring pieces to them.

## D. King safety and attack

- A king in the centre is safe only while the centre is closed and the opponent has no open lines. Open the centre with the opponent's king in it, and pieces count for more than pawns.
- **Castling:** moving the king to the wing early costs a tempo but removes many tactical problems. Late castling often loses a tempo twice (once to castle, once to defend).
- **Attack needs three things:** enough attackers (usually at least three pieces), an open line or target, and either a weak king shelter or something to open it. If one is missing, a sacrifice is usually unsound.
- **Pawn storm:** pushing the pawns in front of the opponent's castled king opens lines. It works best when the kings are on opposite sides (the attacker loses little by weakening his own side) and when the centre is stable. If the centre is open, the storm leaves your own king exposed to a counter in the middle.
- **Rook-pawn push:** an advanced rook pawn next to the castled king takes squares away from the king, threatens snap mates and gives a path for a rook. It holds when the defender's rook pawn cannot be stopped and the defender cannot trade off the attackers. It breaks if the player's own king is exposed. A neural engine often pushes the rook pawn very early; the human lesson is that it is a way to restrict the king before a decisive blow, not a reckless move.
- **Sacrifices for time and space:** a sacrifice need not win material back at once. Engines show that giving a pawn to open lines and cut off defenders can be justified if the opponent's pieces remain badly placed afterwards. For club players the check is concrete: do I have a continuing threat each move, and what does the opponent have if I run out of threats?
- **Defence when attacked:**
  1. Find the opponent's strongest threat (the move he would play if it were his turn).
  2. Remove attackers by trade, especially the queen.
  3. Bring defenders, especially a knight to the weak square near the king.
  4. Do not push the pawns that shelter the king unless it is a calculated gain.
  5. Prepare a counter-strike in the centre or on the other wing.
- **Counting attackers and defenders on a square** before a capture: if the number of attackers is at least the number of defenders, check the order, because the cheapest attacker goes first.
- **Exposed king as a target:** a king that has lost its pawn cover is a king that gives forks, discovered checks and perpetual checks; also check whether it can run to safety, for example toward the centre in an endgame.

## E. Tactics and blunder-check

**Typical motifs:** fork (double attack), pin (relative and absolute), skewer, discovered attack, deflection, decoy, removal of the defender, overloaded piece, back-rank mate, X-ray, zwischenzug (an in-between move), clearance, interference.

**Why club players miss tactics:**
- They check only their own ideas and not the opponent's last move.
- They stop calculating at the first good-looking capture.
- They do not look at quiet moves; the winning move is often a quiet move that creates a double threat.
- They believe in a safe-looking piece without counting defenders.

**Blunder-check habit (to recommend).** Before each move: (1) what did the opponent's last move threaten, (2) what are all his checks, captures and threats after my move, (3) is every piece I own defended or safe, (4) does my move leave a back rank or king problem. This takes seconds and removes most one-move blunders.

**Loose pieces drop off.** A piece that is neither defended nor on a safe square is a target for forks. Pieces defended only by one overloaded piece fall as soon as that piece is deflected.

**Zwischenzug:** before recapturing automatically, ask if there is a check or a bigger threat to play first; also ask whether the opponent has one.

**Tactics that occur after a pawn move:** the pawn move removes a defender or opens a diagonal or file. When a tactic follows a quiet pawn move, the cause is the pawn move, not the tactic.

**Combination preconditions:** a combination needs a reason in the position, normally a loose piece, an exposed king, or pieces on the same line. When a combination "appears from nowhere", check what weakness made it possible one or two moves earlier.

**Double attack with a pawn:** a pawn move that attacks two pieces at once is the most common fork. Pawns fork knights and bishops regularly at club level.

**Trap play:** a trap that fails against the natural reply is a risk, not a plan. Set traps only when the main line also gives a good position.

## F. Evaluation of trades and exchanges

Ask four questions before a trade:
1. What remains: which pieces stay, and does the remaining set favour me (bishop pair, good knight, rook activity)?
2. What structure results: does the recapture create a weakness (doubled or isolated pawns) or remove one?
3. Whose king is more exposed after the trade?
4. Is the endgame after all trades won, drawn or lost? If it is clearly won, simplify; if drawn, only trade if you cannot do better.

Trades are best made when ahead in material, when the opponent's pieces are more active than yours, and when you are defending against an attack. Avoid trading when you have the attack, when you hold the space advantage and your pieces need room, or when you have the bishop pair in an open position.

A common mistake is a trade made "because the piece was attacked" that removes the player's best defender.

## G. Prophylaxis and defence by prevention

- Prevention means stopping the opponent's plan before it starts: controlling a key square, keeping a piece from becoming active, removing a pawn break.
- A useful question each move: "What does the opponent want to do next?" If the answer is a strong plan or a tactic, a quiet preventive move may be best.
- Overprotecting a key pawn or square gives the pieces freedom to move elsewhere.
- Good defenders wait and improve instead of reacting to every threat.
- A common sign of prophylaxis missing: the opponent achieves a thematic break (a pawn push, a knight to an outpost) that the player could have stopped one or two moves earlier. Name the stop-move.
- Preventing the opponent's idea is often the real reason for a move that the engine ranks high but that looks "passive". Explain the prevented idea in the analysis.
- Annotations by winners can hide what the loser planned; look also at what the loser wanted and why it failed.

## H. Plans and planning

- A plan has a goal and the sequence of moves that serve it: improve the worst piece, attack a weak pawn, open a file, create a passed pawn, trade the opponent's strongest piece.
- Choose the plan from the structure: open files and targets (pawn weaknesses) tell where to work; king position tells where to attack; open or closed centre tells which pieces are good.
- Typical plans by structure:
  - Isolated pawn on the opponent's side: blockade, trade pieces, attack it with rooks.
  - Your own isolated pawn: use the activity before trades; consider the pawn push to open lines.
  - Closed centre: pawn break on a wing; knights go to outposts.
  - Open centre: develop quickly, put rooks on central files, attack the king.
  - Pawn majority on one side: advance it to create a passed pawn, supported by pieces.
  - Opposite-side castling: race, with pawn storms; the speed of the first breakthrough matters more than material.
  - Equal and symmetrical: take space or improve the worst piece; do not make a draw by default if there is a plan.
- A poor plan still beats none; but a plan that ignores the opponent's threats loses. Look at both players' plans each move.
- Changing plan: an event (a trade, a pawn break) can make the old plan useless. Check whether the player kept an outdated plan.
- Do not mistake a wish for a plan. "Attack the king" is a wish; "bring the knight to g5, push h4, open the h-file" is a plan. A plan also fails as a dream if it assumes the opponent will not defend: test it against his best reply.
- Four-step planning process (coaching sources agree): (1) picture the position you want, with the pieces placed where you would like them, without calculating yet; (2) decide whether and how it can be reached; (3) ask how the opponent would stop it; (4) look for his counterplay. Only then list the candidate moves that lead toward the picture, and calculate those.
- Where to play: only where a favourable difference (imbalance) exists or can be created. With a locked centre play in the direction the pawn chains point and use pawns; with an open centre the middle matters most and central play usually beats wing play. Attack the king only when the position supports it: a locked centre with your pawns pointing there, a large lead in development against a weakened king, or a real piece difference aimed that way. A player who always goes for the king because he likes it is following a wish.
- Never develop "to have moves": find the plan first, then arrange the pieces around it. Mindless development with no goal is a common reason for a drift.

## I. Conversion and the "advantage must suit the position" principle

- A static advantage (structure, pawn majority, better minor piece) is long-lasting; a dynamic one (lead in development, exposed king) fades with time. Use a dynamic advantage quickly; do not rush with a static one.
- Make the position match the advantage: with a bishop pair, open the position; with a pawn majority, trade pieces toward the endgame; with space, avoid trades that free the opponent.
- Do not exchange the pieces that enable your plan.
- When ahead, do not take unnecessary risks: ask whether a simple safe move keeps the advantage. When equal, ask what the safest improvement is.
- Overconfidence after an advantage is a common cause of a collapse: a loosening pawn push or an attack that is not yet ready. See section K.

## J. Endgames

### J1. Principles
- Activate the king: in the endgame the king is a fighting piece, worth about four points in a pawn ending. Head for the centre, toward the pawns.
- Count: pawn races, opposition, king distance to the pawn's queening square. A simple "square" test shows whether a king catches a passed pawn.
- Passed pawns: push them when supported; keep the rook behind them.
- Outside passed pawn: draws the enemy king away from the other wing, allowing the winning side to win pawns on the other side.
- Do not rush into a pawn ending: count it exactly. Equal-looking ones are decided by one tempo.
- Avoid placing pawns on the colour of your bishop in a one-bishop ending; with opposite-colour bishops the defender often draws even a pawn or two down.

### J2. King and pawn
- **Opposition:** the kings face each other with one square between; the side not to move holds the opposition and usually wins the key squares. Triangulation changes who is to move.
- **Key squares:** squares which, if the attacking king reaches them, win the pawn's advance. For a pawn on the 5th rank or lower, they are the three squares two ranks ahead of the pawn (the middle one and its neighbours). Rook pawns are special: the defender often draws by reaching the corner.
- **King in front of the pawn** wins if the king is on a key square or the opposition is held; a king behind the pawn is much worse.
- **Zugzwang:** in pawn endings, being on move is often a disadvantage. Many losing mistakes are one-tempo errors.

### J3. Rook endings
- Rook behind the passed pawn.
- The active rook is more important than a pawn: sometimes giving a pawn to activate the rook is correct.
- The defender's best setup with a pawn down: the king in front of the pawn and the rook on the side or behind to check from a distance. A known drawing method puts the rook on the third rank and then moves it to the far side for checks from behind.
- The attacker's method: build a bridge (use the rook to shield the king from checks) when the king reaches the queening square.
- Cutting off the enemy king along a file or rank by the rook helps the pawn advance.
- A rook on the seventh rank, with the enemy king cut off on the back rank, usually wins pawns.
- Common errors: passive rook, king far from the action, trading the wrong pawns.

### J4. Minor-piece endings
- Same-colour bishops: the side with the better king and pawns wins; place pawns on the opposite colour from the bishop, or on the same colour only if the bishop protects them.
- Opposite-colour bishops: strongly drawish; the stronger side needs two clear extra pawns or an attack on a second front.
- Knight endings are like pawn endings: king activity and tempo matter, and knights are slow so passed pawns on far wings are strong.
- Bishop against knight: bishop better with pawns on both sides; knight better with pawns on one side and when the pawns are fixed on the knight's colour.
- Two knights cannot force mate alone. The basic mates (queen, rook, two bishops, bishop and knight) are knowledge items; a player who cannot do queen or rook mates risks drawing won games by stalemate or the fifty-move rule.

### J5. Material tables for the endgame
- Queen against rook with pawns: usually the queen wins, though a rook behind a far-advanced pawn can draw.
- Rook against minor piece (no pawns): drawn; with pawns it depends on the position.
- Two rooks against queen: roughly equal.
- Extra pawn rook ending: many are drawn due to the defender's activity; do not call a rook ending won just because of one pawn.
- Extra pawn queen ending: perpetual check is the usual drawing resource; the winner wants to centralise the queen and shelter the king.

### J6. Why endgames go wrong at club level
- King kept at home while the opponent's king advances.
- Rook passive behind its own pawns.
- Wrong trade of the pawns (the one that removes the outside passed pawn).
- Mis-counting a pawn race by one move.
- Playing quickly because the position "looks simple".

## K. Psychology and time

- **Fear:** against a higher-rated opponent a player may avoid a good plan, accept a draw in a better position, or reject a correct move because it feels risky. Signs: retreating a piece without a threat, repeating moves from a better position. Fear tends to give the opponent the initiative.
- **Overconfidence:** after winning material or in a good position, a player plays a loosening attack or wishful move. Signs: a pawn push in front of the own king, an attack with too few pieces.
- **Anger or tilt:** after a mistake or an unfair-looking loss, the player plays faster and riskier. Signs: a rapid sequence of weaker moves after an error. Note the move number of the first error and the clock difference afterwards.
- **Wishful thinking:** playing a move that works only if the opponent errs. Distinguish from a well-judged practical risk: the practical risk has a safe fallback; wishful thinking does not.
- **Reaction mode:** once a player only reacts to threats, they forget their own plan; they lose the initiative and then the game.
- **Playing the board and not the player:** the best move depends on the position, not the opponent's rating or reputation. Choose the move that is strongest, not the one that would "show" something.
- **Expectation blindness:** a position labelled "double-edged" or "equal" in the head hides an unusual winning shot, because evaluation works from general features. Strong players also miss simple wins this way. Tactics override evaluation, so scan for forcing moves even when the evaluation feels settled.
- **Fear of a ghost:** spending a tempo on stopping something the opponent never intended (for example a pin that would only double pawns, with no cost). Look at a worry closely and ask whether it is worth a move.
- **Intuition:** a hunch is pattern memory (and "the position reminds me of something" is a legitimate candidate source). Treat it as a candidate to check by calculation, not as a decision. Hunches are good at selecting candidates and poor at proving them.
- **Time use:** the clock is a resource. Spend time at the critical moments (sharp positions, before irreversible pawn moves, when a sacrifice is possible), and play standard moves quickly. A common club pattern is to spend 10 minutes on move 8 in a known opening and have 30 seconds left at move 35.
- Spotting the critical moment is a skill: a position with a few forcing options, a pawn break, a possible sacrifice, a trade decision, a king in danger.
- **Resilience:** the game is not over until it ends; when lost, do not set one last cheap trap and wait. Play the move you would least like to face if you were the opponent; a stubborn defender makes the winner work, tires him, and often draws a blunder. An opponent who must still prove a win can crack under it.  many games are decided by the last mistake of the player who thought it was over. Resigning early or relaxing too early both cost points.
- **Learning from loss:** after a loss, the useful question is "what first went wrong and what habit would have prevented it", not "who was lucky".

## L. Opening errors at club level

- Moving the queen out early (it loses time when chased).
- Moving the same piece repeatedly while others sit at home.
- Not castling, or castling late, then having the king attacked in the centre.
- Grabbing a pawn with a developed piece far from home and falling behind.
- Edge-pawn moves with no purpose (rook pawns, early flank pawns), unless there is a specific idea.
- Leaving a piece undefended after developing it.
- Playing for a quick mate against basic defence (the "trap-first" opening): the natural reply refutes it and the player is a tempo behind.
- Ignoring the opponent's threats (a pin, a developing move that attacks a pawn).
- Opening mistakes tend to be punished only when lines open; if the opponent did not punish them, the same mistakes will cost more against stronger players.
- When analysing the opening, avoid theory names; say what each side's first ten moves did in terms of development, centre, king safety.

## M. Learning from the style of a self-taught neural engine

A neural engine trained only by playing itself, with no human opening or endgame knowledge, showed several consistent themes. For analysis, the human-usable lessons are:
- It values piece activity and restriction of the opponent's pieces above material counts. It will give a pawn, or exchange to leave the opponent a passive piece, if the opponent's pieces then have few good squares.
- It often builds an advantage from a position that looks equal, by repeatedly improving its worst piece and trading the opponent's best one. The practical translation: when the engine prefers a "quiet" move, ask which piece improves or which opponent piece is restricted.
- It regroups with retreating moves; a retreat can be a plan step, not a mistake.
- It sets the rook pawn in motion against the castled king more often than humans do, to restrict the king and prepare a rook lift or piece sacrifice.
- It sacrifices material for time, space and damage to the king's cover, and often the sacrificed material is not returned at once.
- It evaluates by the expected score over many likely continuations, so a position can be valued highly because many plausible lines are good for one side even if no single forced line wins. Human analysis can say "the position is easy to play" or "hard to hold".
- It can undervalue some endgame wins, since it prefers to keep attacking. When a human endgame technique decision appears, prefer clear technique to speculative play.
- Where the engine's evaluation and the human explanation disagree, check the tactics with the engine, and take the plan from the human explanation.

## N. Worked examples (invented)

**Example 1: slow decline.** White's evaluation goes from +0.2 at move 12 to -1.4 at move 24, no swing larger than 0.4. White's moves: knight back and forth between f3 and d2, queen to e2 then d1, rook to e1 on a closed file. Black meanwhile plays a pawn break on the queenside, opens a file and doubles rooks. Analysis: first real error at about move 14 (the knight retreat that gave up control of the break square). Cause category: planning (no plan against Black's break) and prophylaxis. Next why: White did not ask what Black wanted next. Repair: each move ask "what does he want to do next, can I stop it with a useful move?"

**Example 2: material won, game lost.** Player wins a bishop for a pawn on move 9 but has only two pieces developed and the king in the centre. Move 10, the player takes another pawn with the queen. Opponent opens the centre and attacks. Engine falls from +3.0 to equal over four moves and then to -2.0. First error: move 10 (the second pawn). Cause: tempo and evaluation. Explanation: material gain made the player count material only; the right plan was to consolidate (develop, castle, trade pieces), because the advantage is only real when the army is mobilised. Repair: after winning material, list undeveloped pieces and finish them first.

**Example 3: blunder after a quiet move.** Evaluation 0.0 until move 21, then the player loses a rook to a knight fork on move 22. Look at move 21 of the opponent: a quiet pawn move that attacked the defender of the fork square. Cause: information (ignored the last move). Check for earlier similar misses in the player's games. Repair: ask "what changed after his last move" before every reply.

**Example 4: a sacrifice that was reasonable.** The player sacrifices a knight for three pawns and an attack, with the king in the centre of the opponent. The opponent finds a single quiet reply and wins. Engine says the sacrifice was -1.5. Decision quality: the attack had open lines and three attackers, and the refutation needed a quiet only-move seven plies deep. Say: the risk was reasonable at club level, but note that the sacrificed knight was needed as a defender, and the player had no follow-up if the quiet move came. Do not call it a blunder, but explain the weakness: no second wave of threats.

**Example 5: wrong trade.** In a closed position the player trades a knight on an outpost for a bishop to "get rid of the annoying piece". After the trade the remaining bishop is behind its own pawns and the opponent's knight reaches the vacated square next move. Cause: evaluation (piece-structure match). The opponent's remaining piece was better. Repair: before a trade ask which piece is better on this structure, and trade the one that is worse.

**Example 6: won endgame drawn.** Rook and four pawns against rook and three pawns, all on one side with an extra pawn for the player. The player puts his king on the first rank, the rook passive in front of the pawn, and the opponent's king approaches. Draw by giving up pawns and checking from behind. Cause: technique and king activity. Repair: rook behind pawns, king to the centre, trade pawns when ahead only if the resulting ending is won.

**Example 7: fear.** The player has a better position against a higher-rated opponent and retreats a well-placed knight on move 18 without a threat. Next three moves also retreat. Evaluation falls from +0.8 to +0.1 and then the opponent takes the initiative. Cause: psychology (fear of the higher-rated opponent) but only because the moves do not improve the position and the engine shows an active plan. Repair: choose moves by the position, not the opponent.

**Example 8: counter-strike in the centre.** White begins a pawn storm on the kingside while the centre is open. Black responds with a central pawn push and opens lines toward White's king; White's storm has not yet created threats. White's attack lost by two tempi. First error: the first pawn push (the move that started the storm), because the centre was not closed. Cause: risk and timing. Repair: attack on the wing only after the centre is closed or controlled.

## O. Self-capture variant: what is known

- Capturing one's own pieces adds options mostly for sacrifice. In large self-play tests of this rule, about half of the games contained at least one self-capture, yet self-captures were fewer than one in a hundred moves. Of those, the great majority sacrificed a pawn (about 87 percent), then a bishop or a knight (about 5 percent each), and rarely a rook.
- Uses seen: open a file or diagonal toward the opponent's king; break a locked pawn chain; remove a blockader; give the attacked king an escape square by capturing its own neighbour; create new mating threats; turn a fortress-like ending into a win for the stronger side or a lost ending into a draw by an unexpected escape.
- Defence in this variant: a king attacked can often escape through its own pieces by capturing one, so a "mate" that relies on the king's own pieces blocking squares may not be mate. Check for this on every mating pattern, especially the back-rank mate and the smothered mate.
- Opening play was nearly the same as in standard chess in the tests; the balance of results was about the same. So most analysis stays standard; add a check each time for self-capture ideas for either side near kings and in endgames.
- The evaluation of positions with an available self-capture is not always visible from standard-chess intuition; if an engine for the variant is available, use its numbers for these moves.
- Practical advice for club players: do not give up material by self-capture unless it opens a line to the king or an immediate gain follows; self-capture of the least valuable piece is usually the correct one when it is needed; avoid self-capture as a random "extra move".
- Analysis questions in this variant: Was a self-capture available that gave a strong attack? Did the defender miss a self-capture escape? Did the player waste a piece by self-capture that was not needed? Did the player allow a position where an opponent self-capture sacrifice would open the king?

## P. Coaching tone patterns (for output)

- Start with what the player did well, in one line, and be concrete.
- State the turning point: move number, what changed, and the evaluation change in words ("the position went from equal to clearly worse").
- State the cause in plain words and in a few lines: "the knight left the outpost, so the break on c5 could not be stopped".
- Give one repair habit, phrased as an action before a move.
- Do not list more than three points per game. If there are many errors, rank by cost and group by cause.
- Do not use theory names. Describe the idea ("a plan to attack the weak pawn on d6").
- Avoid vague words ("better", "worse") without saying what is better.
- Be fair to the opponent's play: say when the opponent made a strong move that was hard to find.
- Where the player's idea was good but the timing wrong, say that.

## Q. Quick checklists

**Per move (for the player):** What did he threaten? What are my candidate moves, including checks and captures? What is the opponent's best reply to each? Is every piece safe? Does the move fit my plan?

**Per position (for the analyst):** Material count; king safety each side; development; pawn structure and targets; piece activity (worst piece each side); open files and lines; whose move; what each side wants next; what is the tactical situation (loose pieces, checks).

**Per error (for the analyst):** Move number; how many centipawns lost; was the position forcing; which resource was lost (material, time, activity, structure, king); cause category; earlier warning sign; repair habit.


## R. Move selection (how a player should choose a move, and what goes wrong)

**Candidate sources (five cues).** Experienced players find candidates through: (a) tactics: captures, checks, threats, forks and pins for both sides; (b) general principles; (c) positional desirability (which square or structure feature is wanted); (d) consistency with the plan; (e) problem pieces (the worst piece needs a better square). Tactical vision matters most and is partly a gift; but a missing candidate is usually a habit gap. Test: after a game, count how many better moves were never candidates. A high share means too few candidates are considered; remedy: always find one more candidate before moving.

**Triggers in the opponent's last move.** Ask what the last move weakened, what it unguarded, and what it changed in piece placement. A piece that has been rearranged invites a plan against the new setup (a retreat square removed, a pawn storm now stronger). Every defensive move has a drawback; the initiative is a cycle of threat, defence, new weakness, until the defender runs out of resources. A position that resembles an earlier known game can supply the idea; the resemblance should rest on the few features that matter (the strong heavy-piece pressure, the weak point), not on the whole picture.

**Four ways to decide.** (1) Priority: fall in love with one move and test it until it fails; efficient with little time or in clear positions, but wasteful when the first few ideas all fail. (2) Systematic tree: list all reasonable candidates, analyse each against all sensible replies, visit each branch once, then compare. Best when no move stands out. (3) Elimination: drop candidates that fail a quick test. (4) Back-and-forth: switch between candidates as new facts appear. A player who rejects three candidates one after another in a critical moment should switch to the systematic method; the losing move was often the fourth, chosen out of fatigue.

**Calculate only when needed.** Many positions need no calculation: a single clear improving move (taking the only open file, trading the bad bishop for the opponent's good defender). Calculation is for checking the tactical worth of a move that already answers the position's needs. A combination needs at least one of: an exposed king, an undefended piece, or an inadequately defended piece. Do not hunt combinations on every move; look for these three signs and, if present, aim to drag a key defender away rather than trying moves at random.

**Habits and traps.**
- Before every move ask: is anything hanging, and does he have checks? It costs seconds and saves points.
- The "showy" combination: a flashy sequence that only forces an equal trade, played for how it looks. Always assume the opponent finds the best defence; if one of four defences holds, the sacrifice is not sound.
- When behind in development do not open the position; when ahead, do.
- When you can choose between making a plan and "just developing", plan.
- A mistake usually follows a long think that ended in a hope. If thinking is long and the move is still a hope, keep looking for a more solid candidate rather than hurrying to save the clock.

**Plan rules worth checking against a player's moves.** The side with less space should trade pieces; the side with more space should avoid trades. If the opponent is mounting an attack and you cannot counter, trade his attacking pieces. The best reply to a wing attack is often a counter-strike in the centre. Queen plus knight is usually a better pair than queen plus bishop. A knight tends to beat a bishop when pawns are on one wing only. An isolated pawn is most vulnerable when only rooks (or queen and rook) remain; if it can be advanced and traded, it was never really weak. A passed pawn is usually best exploited by trading minor pieces. Doubled pawns, backward pawns and isolated pawns are not always weak: ask whether the owner has active play in return, and whether the weak pawn stands on an open file. With a lead in development, strike; with a static edge, first stop the opponent's counterplay, then proceed.

**After winning material (four rules).** (1) Use it: choose a plan that uses the extra material to overpower him, or trade into a winning endgame. (2) After a successful raid, pull the army back and reorganise; a scattered army rarely finishes the job. (3) The side that took material puts pressure on the other to justify the sacrifice: if offered an unclear sacrifice while worse, accept, stay calm, and make him prove it. (4) When ahead in material you can give some back to stop an attack, and use his regaining time to improve. The side that is down is often afraid to enter the endgame, so its middlegame options narrow.

**Endgame tactics.** Endings hold tactics too: surprise mates, stalemate resources, zugzwang, a pawn sacrifice that cuts a king off, and giving up the last pawn to imprison the opposing king. Players do not expect mate in an ending, so they miss both the chance and the danger. In a "technical" ending a move that looks only like technique should still be checked for a forcing reply. A draw is easier with pawns on one wing only; two connected passed pawns almost always win in a rook ending. Bring the king to the centre.

**Coaching guidelines that recur (use as advice rows).** Look at what remains on the board after a trade, not at what leaves. Do not hold a pawn at all costs; give it for activity. Anticipate trouble: fix small problems early. Prefer forcing sequences when they are clear. Do not follow a principle blindly. Capture toward the centre to avoid pawn islands. Choose which rook goes to a file from the plan. Attack on the side where you have more space and more pieces. A locked centre makes pawn moves in front of your king safer; a fluid centre makes them dangerous. A bad bishop is one locked inside its own pawns. Hold a rook on the third rank when it should swing to another sector. Keep two pawns abreast on the fourth rank where possible; they control space. Connect the rooks to finish development. Study your own games, not only others.
