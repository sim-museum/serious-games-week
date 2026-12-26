# Chess analysis framework (club level, about 1600 Elo)

Use this to explain WHY a game went the way it did. You are given moves, the score, and engine numbers. The engine tells you what; you must supply the reason, in terms a club player can act on.

## 1. First principles

Chess trades in four resources. Every decision spends or gains one of them, and every loss traces back to one of them.

1. **Material (force).** Extra material wins if it can be used. It is the most reliable advantage, but only after the army is mobilised and the king is safe. Material gained while far behind in development is often temporary.
2. **Time (development, tempo, initiative).** A tempo is one move of useful work. Moves that do not improve the position or answer a threat give the opponent free work. The side that makes threats forces the other to react, and reaction means the opponent's plan is not being carried out.
3. **Space and piece activity (mobility).** A piece is worth what it can do. A knight on a rim square, a bishop behind its own pawns, a rook with no open file are worth less than their numbers. Experts hold that the clearest sign of a winning position is that your pieces have many useful squares and the opponent's do not. A trade is good or bad according to which pieces remain, not according to the count.
4. **Structure and king safety.** Pawns cannot go back, so pawn moves are permanent decisions: they create targets (isolated, doubled, backward pawns), outposts, open lines, and holes next to the king. King safety turns every other advantage on or off: an attack against a safe king fails, an attack against an exposed king needs less than material equality.

**Causal chain.** A decision (move) changes one or more of the four resources. Changes that the opponent can punish at once are tactics. Changes that matter only after many moves are strategy. A game is lost when a resource is given up and the opponent has a way to cash it in. Cashing in means: win material, mate, win a pawn-based endgame, or reach a position where the plan is clear and yours is not.

**Two kinds of skill.** Strategy needs thought (what do I want, what does the opponent want). Tactics needs observation (what is attackable right now). At club level most games are decided by tactical oversight, but the cause is usually strategic: a plan that ignored the opponent's last move, a wish, a loose position. Do not stop at "he missed a fork". Tactics also override evaluation: a position felt to be "equal" or "double-edged" hides simple wins, even from strong players.

**Advantages are conditional.** An advantage only counts if the position suits it. A pawn majority matters in the endgame, so a side with one should simplify. A bishop pair matters in open positions, so closing the centre throws it away. Space is only worth having if the extra space can be used. A claimed advantage that the position cannot cash is not an advantage.

**Plan beats no plan.** A modest plan, carried out, usually beats shuffling. A plan is a goal plus the means: e.g. "win the weak pawn on c6 with a rook and a knight and tie its defenders down". It is made in four steps: picture the position you want, check it can be reached, ask how the opponent would stop it, look for his counterplay. A plan that assumes he will not defend is a dream. Play only where a favourable difference exists or can be created: a player who always attacks the king because he likes it is following a wish, not the position.

## 2. Root-cause method

Work in this order. Do not skip step 2.

1. **Fix the evaluation story.** From the engine numbers find where the evaluation changed class (equal to clearly better, better to winning, winning to equal). Mark every swing larger than about 1 pawn (100 centipawns). Treat the last blunder as probably not the first error.
2. **Find the first real error.** Walk back from the biggest swing. Ask for each earlier move: was the evaluation already lower than it should have been? The first move after which the engine's best line is clearly better for the opponent is the first error. A small slip (0.3-0.5) that gave the opponent a free plan can be the true source of a later large swing. Also check the move before: if the player's evaluation fell slowly over several moves, the cause is a plan problem, not a calculation problem.
3. **Separate decision from outcome.** Was the move bad on the information available, or only punished by a very accurate reply? A speculative sacrifice that the opponent had to find a narrow only-move to refute was a reasonable risk if it had a real chance; a move that loses to a one-move threat was not.
4. **Name the cause category** (section 3). Choose the one earlier in the chain: what the player misjudged or failed to see first. Use evidence from the facts: time spent, how forcing the position was, what the player did on neighbouring moves.
5. **Ask the next why.** "He missed the knight fork" asks: why was the fork square available? Was it a loose piece, a pawn move that removed a defender, an ignored threat? "He played too slowly in the opening" asks: which moves did not develop, and why were they chosen? Stop when the answer is a habit or a rule that the player can apply next game.
6. **State the repair in one sentence.** The player should leave with a checkable habit (for example: "before each move, list the opponent's last-move threats"), not a general slogan.

## 3. Cause categories and diagnostic questions

**Planning.** Did the player have a goal? Do the last 5-8 moves point at one aim, or do they react and shuffle? Was the plan chosen from the pawn structure (where are the open files, which pawns are targets, which side has space)? Did the plan ignore the opponent's plan? Did the player change plan after a change in the position, or keep a plan that no longer fitted?

**Evaluation.** Did the player trade into a position that suited the opponent (bad bishop kept, good knight traded, a pawn majority given away, an advantage that cannot be used)? Did they judge material as the only factor, or ignore king safety, activity, tempo? Did they grab a pawn that cost development time? Did they overrate their own initiative or underrate the opponent's?

**Calculation and move selection.** Did the player consider enough candidates (at least one more than the first idea)? When the first two or three candidates failed, did he switch to listing them all instead of grabbing the next? Did he see all forcing moves (checks, captures, threats) for both sides? Which line was missed: a quiet in-between move, a reply that attacks the king, a capture on the far side? Was the line long, or just one move deep? One-move-deep misses are habit and checking errors, not calculation depth. A combination needs an exposed king, an undefended piece or an inadequately defended piece; if none was present, calculating was wasted clock. Check the standard questions before each move: is anything hanging, does he have a check?

**Information (what is on the board).** Did the player notice the opponent's last move? Was a piece left undefended, or defended only by a piece that is overloaded or pinned? Was a threat created by the last move (discovered attack, pin, new open line) overlooked? This is the usual cause at club level and shows as a quick, careless move after the opponent's quiet move.

**Risk and safety.** Did the player attack without enough pieces near the enemy king? Did they weaken their own king with a pawn storm while the centre was open? Did they refuse a safe, slightly better position and play for more? Or the opposite: play for a draw from a better position and let the advantage go?

**Tempo and timing.** Did the move arrive too early or too late? Pawn break played before pieces were ready; capture grabbed before development; castling delayed until the king was attacked in the centre; a trade offered a move too late so the opponent could reply with a better structure. In the opening: moving the same piece twice, early queen moves, pawn moves that do not help the centre, undeveloped pieces while the opponent attacks.

**Psychology and time use.** Was the move made out of fear (a hasty retreat from a non-existent threat), anger, overconfidence after winning material, or wish ("he will not see this")? Did the player spend most of the clock early and blunder late? Did they play fast in a critical position? Did they play a "trap" that fails against the natural answer? Emotion explains a move only if the move is unsound on the board; confirm with the position.

**Preparation and knowledge.** Is it a known opening mistake or endgame technique (rook endings, opposition, basic mates, simple traps) that a short piece of knowledge would have avoided? Name it only then.

## 4. Symptom to likely root cause

| What the facts look like | Causes to test | Evidence that confirms |
|---|---|---|
| Engine shows the player equal until one move, then losing by a piece | Information (hanging piece), calculation (missed reply), threat ignored | Opponent's previous move created the threat; the lost piece was undefended or its defender was pinned or overloaded |
| Slow drop from equal to -1.0 over 8-12 moves, no single big swing | Planning, evaluation (passive play, structure), wrong trades | Engine's best moves are all active improvements; player's moves are moves that neither improve nor stop a plan |
| Player is a pawn or piece up but the evaluation is falling | Tempo/development, king safety, premature attack, no consolidation | Many pieces undeveloped, king in the centre, material gain came by moving a piece twice |
| Player won material but could not win the game | Failure to simplify, no plan, hasty play in a won position | Engine shows trades or consolidation; the player went for a second win of material or a quick mate |
| Opening disaster by move 12-15 | Preparation, tempo, king left in the centre | Early queen sorties, missing castling, a pawn grabbed while behind in development |
| Attack launched, then collapsed | Risk, evaluation of attackers versus defenders, opponent's counterplay | Fewer attackers than defenders near the king; opponent's centre or other wing undefended |
| King walked into a mating net after a pawn storm | Risk, king safety, structure weakened | Pawns in front of the player's own king advanced; opposite-side attack lost the race |
| Lost a "drawn" endgame | Technique (opposition, king activity), tempo, passed pawn handling | Engine shows a drawing line with an active king or rook; the player passed with the king far from the pawns |
| Won pawn endgame turned into a draw | Evaluation of pawn majority, outside passed pawn, king activity | Game ended with the king cut off or the passed pawn blocked |
| Good bishop or knight traded for the "wrong" piece | Evaluation (structure-piece match) | After the trade, the remaining piece is bad or the other side gets the bishop pair in an open position |
| Time trouble followed by a blunder | Psychology and time use | The player used most of the clock before move 20 or in non-critical positions, and has less than 2 minutes in the blunder move |
| Repeated loss of games to the same tactic (fork, pin, back rank) | Information habit, preparation | Same pattern in earlier games; no check for opponent's threat before the move |
| Opponent's weak move was not punished | Calculation, information, evaluation of own king safety | Engine shows a simple tactic or a strong positional reply that was missed |
| Pawn push that made the position hard to hold | Planning, evaluation of permanent changes | Engine pointed to the hole or weak square created; no piece could occupy it afterwards |

## 5. Situation frameworks

**Opening (to about move 12).** Questions an expert asks: are the minor pieces developing quickly and on useful squares? Is the king going to safety (castle early, since moving the king late costs time)? Is the centre controlled or challenged? Has any piece moved twice without need, or the queen come out early? Did the player play the move they definitely want first, and delay the committal choice? Did they take a pawn and pay for it with development? Analyse deviations by what the move did for the four resources, not by naming theory.

**Middlegame, quiet positions.** List each side's differences first (minor pieces, pawn structure, space, material, key files and squares, development, initiative); a difference is not an advantage until used. Then the pawn structure: where are the targets, the open files, the outposts, the pawn breaks? Then: whose pieces are better placed, which are bad pieces and how can they be improved or traded? Ask what the opponent wants to do next and whether you can stop it with one useful move (prevention). A rule of thumb: when a piece is on a good square, try to find an even better square, and coordinate pieces instead of admiring one. When there is no way to improve, do not hurry; improve the worst piece.

**Middlegame, sharp positions.** The position has only one or two good moves for each side. Spend time here. List all checks, captures and threats for both sides before choosing. The engine line usually has one forcing idea; find what it is. Ask whether the player saw it, and if not whether it was far away (a quiet move, a long diagonal) or near (a capture).

**King attack and defence.** An attack needs more pieces near the king than the defender has, plus an open line (file, diagonal) or a weakness. Attack on the wing where the king stands, with pawns only if the centre is closed or under control. The best reply to a wing attack is often a counter-strike in the centre. Defender's rule: trade queens or the active attackers, bring a piece to the weak squares, do not move the pawns that shelter the king. Count attackers and defenders on the key squares before calling a sacrifice good or bad.

**Material advantage.** First consolidate: finish development, king safe, nothing loose. Then trade pieces (not pawns), and go to an endgame in which the extra material counts. Do not attack the king with three pieces when the opponent has seven. Conversely, when behind in material, find the dynamic factor (open lines, king exposure, activity) and ask whether it is large enough to last.

**Defence when worse.** Find the opponent's real threat and the opponent's weakest plan. Find a move that stops the threat and also improves your own position. Do not accept passivity by default; counterplay that needs only one tempo can be enough. Offer trades of the opponent's strongest piece, not of your own best defender.

**Endgame.** Endings have tactics too (mates, stalemate, zugzwang, a sacrificed last pawn); players do not expect them, so check forcing moves. Four checks: king activity (bring the king to the centre), pawn count and passed pawns (an outside passed pawn is a decoy), rook placement (behind the passed pawn, on the open file or seventh rank), and zugzwang or opposition in king and pawn endings. Count moves exactly in a pawn race. Do not trade into a pawn ending without counting. A pawn majority needs to be used to make a passed pawn.

## 6. What superficial analysis looks like

- **Results thinking:** judge decisions by the position at the time, not by the result.
- **Naming the move, not the reason:** "better was Rd1". Say what Rd1 does (takes the open file, protects the bishop) and what the played move failed to do.
- **Last-blunder analysis:** pointing at the final mistake when the position was already lost ten moves earlier.
- **Engine echo:** repeating the engine's number without saying what feature causes it (activity, king, structure, tactics).
- **Generic advice:** "control the centre", "be careful". Tie every advice to a move or a square in this game.
- **Too many lessons:** give the one or two causes that explain most of the loss.
- **Psychology by assertion:** "he panicked" without evidence (a retreat that was not needed, a sudden change of plan).
- **Ignoring the win-conversion step:** after winning material the player must reorganise, trade attackers, and stop counterplay before attacking again; a winning position is lost most often by forcing the issue.

## 7. Tone and level

Write for a club player: plain international English, short sentences, concrete squares and moves. Cause in one or two sentences, then one repair habit. Credit good moves the player made. Do not show lines longer than about six moves unless the point depends on them. When the engine disagrees with a human-sounding explanation, say which one you trust and why: engine lines win on tactics, human explanation wins on what to do next time.

## 8. Self-capture variant note

The extra rule (capturing one's own piece) mainly adds sacrifices that open lines against the king, break a blockade, give the king an escape, or turn drawn endings into wins. In sources that tested it, such moves appeared in about half of the games but were only under 1% of moves, and in most cases the sacrificed piece was a pawn; a bishop or knight was less frequent, and a rook was rare. So: in each analysis, check whether a self-capture was available and unused, or whether a defender missed a self-capture escape or that the attacker had one. Otherwise analyse as standard chess.
