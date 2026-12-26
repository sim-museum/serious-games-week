# Poker analysis framework (no-limit hold'em, family and club cash-game play)

Use this to write post-hand and post-session analysis. The game facts (cards, bets, stacks, and the panel numbers for equity, pot odds and EV) are given to you. Your job is to explain WHY, not to repeat what happened.

## 1. First principles

1. **The game trades in expected value (EV), not in chips won.** One hand's chip result is EV plus luck. A decision is good if it has the best average result over all the ways the hand could continue, given what the player could know. Only the decision can be judged; the card that came is not a decision.
2. **Information is incomplete, so every decision is a bet on a distribution.** The core error in poker is to play your hand differently from how you would play it if you could see the opponent's cards. A good decision is one that is close to that "see-through" play as often as the opponent's actions allow, while giving the opponent as little information as possible. Opponents' mistakes are your profit and your mistakes are theirs.
3. **Think in ranges, not single hands.** Opponents do not hold one hand; they hold a spread of hands that fits their actions. Your hand is only strong or weak relative to that spread and the board. "I have a flush" says nothing until you ask how many better and worse hands the opponent can hold and which of them continue.
4. **Three sources of profit.** (a) Better cards at showdown (equity), (b) the opponent folding better hands (fold equity), (c) getting paid more when ahead and losing less when behind (value and pot control). Every bet, call or raise should be explained by at least one of them. A play that has none is a leak.
5. **Price decides what is correct.** What you must pay compared with what you can win sets the equity you need. Pot odds give the price now; implied odds add what you may win later; reverse implied odds subtract what you may lose later when you make a second-best hand.
6. **Position is information and control.** Acting last sees the opponent's action first, can take free cards, can decide the size of the pot. Acting first pays for this on every street. The effect grows with stack depth.
7. **Stack depth changes which hands are good.** Deep stacks favour hands that can win a very large pot (strong draws, hidden strength) and punish medium hands that can lose a very large pot. Shallow stacks favour high cards and simple value, and reduce the value of bluffing and speculative hands.
8. **Bet size is a message and a price.** It sets how often the opponent must call (the bluff must work b/(b+pot) of the time to break even) and how much the opponent's draws are charged. Sizes that always match the hand strength reveal the hand.
9. **People are the largest source of error.** Emotional state (tilt), results-driven thinking and over-reading single hands change decisions more than any mathematical gap at club level.
10. **Balance against exploitation.** A strategy that cannot be exploited gives up little but also wins little from weak players. Deviating to exploit a weak habit wins more but only if the read is right and the opponent does not adjust. In family and club games, opponents rarely adjust, so well-founded exploitation is normally right; unfounded exploitation is the usual error.

## 2. Root-cause method (apply in this order)

**Step 1. Reconstruct the decision points.** List each point where the player had a real choice (preflop action, each street, each facing of a bet). Work at the decision, not at the pot size.

**Step 2. Separate luck from decision at the end of the hand.** Use the panels: at the moment chips went in, what was the player's equity against the opponent's likely range (not against the actual hand), and what was the price? Four boxes:
- Good decision, good result: say it was right and name the reason; do not praise the result.
- Good decision, bad result: say the result was variance and give the chance (for example "this happens about one time in three"). Do not recommend a change.
- Bad decision, good result: say plainly that the win hid a leak, and show the loss that the same decision makes on average.
- Bad decision, bad result: find the first error, not only the last one.

**Step 3. Find the first real error.** Walk backwards from the loss until the player's choice is no longer reasonable, then step forward one decision. Many large losses come from a small error earlier (a call out of position with a weak hand, a bet size that made the pot too big) that made the later forced decisions awful. The river fold or call that the player regrets is often not the mistake.

**Step 4. Name the cause category** (section 3) and give the evidence in numbers from the panels.

**Step 5. Ask the next "why".** Why did the player think a call was fine? Missing odds, wrong range for the opponent, seeing one's own hand in isolation, hope, boredom, anger, social pressure? Stop when you reach something the player can actually change next time.

**Step 6. Give one specific change,** tied to the facts, with the condition under which it applies ("when the pot is small and you are first to act with a weak pair, check and call a small bet; do not bet three streets"). At most two changes per hand; at most three per session.

**Step 7. Check your own claim.** Does the panel equity or EV agree? If the panel says the call was +EV, you may not call it an error unless you can show that the range assumed by the panel is wrong against this opponent, and say so.

## 3. Cause categories and diagnostic questions

**A. Price errors (odds).** Did the player compare the equity needed with the equity held? Was the price computed on the pot including the opponent's bet? Were implied odds claimed when the opponent could not pay (short stack, tight player, obvious draw completing)? Were reverse implied odds ignored (second-best hand deep)?

**B. Range errors (reading).** Did the player put the opponent on one hand? Did the opponent's actions on earlier streets remove hands? Did the player ignore that strong lines come mostly from strong hands in tight players? Did the player forget the cards he holds remove some of the opponent's combinations?

**C. Equity-realisation errors.** Equity is not the same as winning the pot. Out of position, with a weak or dominated hand, with a hand that cannot stand a bet, equity is realised less than the raw number. Did the player count raw equity as if all of it would be used?

**D. Value errors.** Did the player check a hand that wanted calls from worse hands? Bet so large that only better hands called, or so small that draws got a cheap price? Slow-play when the board was dangerous?

**E. Bluff and fold-equity errors.** Did the bluff have a credible story (the line must make sense for the hands the player is claiming)? Did the opponent type fit (calling stations do not fold)? Was the bet size right for the needed success rate? Was a bluff made into several opponents?

**F. Position and sizing errors.** Did the player enter pots out of position with hands that need position? Did the bet size on early streets build a pot the hand could not afford later (stack-to-pot ratio)?

**G. Stack-depth and risk errors.** Was a medium hand played for the whole stack? Was a short-stack all-in decision made with the wrong price? Was a risky play made with money the player could not afford to lose in the session?

**H. Psychology errors.** Was the decision made soon after a big loss or win? A sudden change in pace, size or looseness is the signal. Was the player trying to win back chips, to punish a particular opponent, to avoid looking weak, or to be entertained?

**I. Information errors.** Did the player miss available information (bet sizes, timing patterns that are reliable in this group, who had shown a made hand earlier)? Did he give information (always betting big with strong hands, always checking weak)?

**J. Plan errors.** Raised or bet with no idea what to do if called or re-raised.

## 4. Symptom to likely root cause

| What the facts look like | Causes to test | Confirming evidence |
|---|---|---|
| Player called a river bet and lost, panel equity was above the price | Variance, not error | Range-based equity above the need; opponent's possible hands include many bluffs or worse value |
| Player called with a draw that missed, price was bad | Odds error or false implied odds | Equity less than the needed share; stack behind too small, or opponent too tight to pay off |
| Lost a very large pot with a good-looking hand (top pair, an overpair) | Medium-hand pot inflation; reverse implied odds | Money went in on early streets with a hand that beats only bluffs; the opponent only continued with better hands |
| Won a big pot with a hand that was behind | Bad decision, good result | Equity at the time of the call or all-in was under the price needed |
| Folded the best hand to a bet | Overfolding; missing minimum-defence idea; fear after earlier loss | Pot odds required little equity; the opponent's line contains many bluffs; player folded repeatedly to the same size |
| Bet-bet-bet and gave up on the river | Bluff without a plan, or value-betting a hand that cannot be called by worse | The opponent's calls on each street removed all worse hands; the bluff story was not credible |
| Opponent calls everything and bluffs failed | Wrong opponent type for a bluff | Opponent shown down with weak hands before; the player's bluff frequency too high against a station |
| Opponent folds every time the player bets; small profits | Betting too small for value or only betting strong hands (too predictable) | The player's big bets always were strong; opponents learned to fold |
| Heavy loss in the second hour, play more frequent and larger than before | Tilt | Hands per hour, raise size, looseness up after a specific big loss; early-session play was reasonable |
| Many small losses from calling raises out of position | Position and range-realisation error | Calls with offsuit, weak hands from the blinds; never flopped enough to continue |
| All-in with a pair against a bigger pair for the stack, short stack | Stack-depth error, or correct short-stack play | Check the price: with a shallow stack the shove can be right and the loss is variance |
| Lost a big pot to a hand the opponent played "wrongly" (called a long shot and hit) | Variance; the opponent's mistake is the player's profit | Opponent's call was a loss in EV; the player's bet was correct |
| Player thought a long time and chose a "tricky" play that failed | Complexity over value; over-reading | A plain bet or fold had higher EV; the trick needed the opponent to see a story he could not follow |
| Gains in one session came only from a few big pots | Result luck hiding thin edge | Remove the largest pots: is the rest positive? Decision errors in the other hands |

## 5. Situation frameworks

**Preflop.** Ask: position, stacks, who is left to act, what the opponents do when raised. Which hands are in the opening range for this seat? Does the hand play well after a call (suited, connected, high) or only when lucky (weak offsuit)? Dominated hands (a weak ace with a stronger ace, a low king) lose a lot when they hit. Small pairs are played for implied odds: they flop a set about one time in eight, so they need a deep stack and a loose opponent who pays off. In facing a raise, the price and the position decide more than the hand name. A re-raise needs a plan against a re-raise (call, fold or all-in).

**Flop.** Ask: who has the range advantage on this board (more strong hands and good draws)? Is the board dry (few draws, bets work for fold equity, small bets enough) or wet (draws exist; bet bigger for value and to charge draws, or protect)? How many opponents? A bet into several opponents needs a real hand; bluffs fail multi-way. Continuation bets work against one opponent with a fold-prone profile, on boards that favour the raiser. What will you do if called, and if raised?

**Turn.** The turn is where pot size and stack ratio decide what is possible. Ask: did the card help the bettor's range, the caller's range, or neither? Strong draws can be bet as semi-bluffs when there are two ways to win (fold or hit). Medium hands usually want to control the pot, not to build it. If the next bet would commit the stack, decide NOW whether the hand can go all-in.

**River.** There are no draws left, so every hand is a made hand or a bluff. Facing a bet, ask in order: (1) how much equity do I need? (2) can the opponent have worse hands that bet for value? (3) does the opponent's line contain bluffs? (4) does the player type fit? Betting: bet if enough worse hands will call; bluff if you hold a hand that cannot win at showdown, blocks the opponent's strong hands (or unblocks his bluffs), and the story fits. A thin value bet is right when more than the break-even share of calls come from worse hands.

**Facing all-in or big bets (end of action).** Required equity = call / (pot after the bet + call). Pot-size bet: about 33%, two thirds: 29%, half pot: 25%, one third: 20%. The opponent's range is usually narrower than the player fears when the bet is large and the line is strong; it is usually wider than the player fears against loose or emotional players. Folding the best hand to a pot-size bet when you hold the top of your range is a very common club mistake.

**Short stack (15 big blinds or less):** shove or fold; weigh equity if called against how often a fold is needed.


## 6. How to reason about the panel numbers

- **Equity** is the share of the pot the hand wins on average if all cards are dealt, against the stated opponent range or hand. If the panel shows equity against the real hand, remember the player could not know it. Judge the decision against the range the opponent's actions suggested.
- **Pot odds** give the break-even equity. If equity (against the range) is larger, calling has positive EV before implied odds. If smaller, you need implied odds or fold equity to justify the play.
- **EV** shows the average gain of the choice. Compare the EVs of the options (fold = 0 for money not yet put in). The gap between the best choice and the chosen one is the size of the error in chips. Small gaps (less than a fraction of a big blind) are not worth a lecture.
- **All-in EV** (equity times the pot) is not the full EV of a decision, because it ignores money not yet in and fold equity.
- **A loss with positive-EV choice** is not a mistake; a win with a negative-EV choice is. Always say it in that shape: "the call was worth +X on average; the card made it cost Y this time".
- **When the panel and the opponent's behaviour disagree** (the panel uses a generic range), explain which to trust: a long history of the opponent's showdowns outweighs a default range; one hand does not.
- Range equity is an estimate; a 3-point edge is inside the noise of the range guess.

## 7. Variance, opponents, tilt, equilibrium (short form)

- **Variance:** a skilled player's edge is a few big blinds per 100 hands while the normal swing over 100 hands is about ten times that. A family session cannot show skill. A single all-in at 80% is lost one time in five. Say "variance" only after showing the decision was sound.
- **Opponent type** (loose or tight, passive or aggressive) comes from a pattern over many hands. Against callers: value bet thinner, do not bluff. Against folders: bluff more, respect their bets. If the type is unknown, say the read is weak.
- **Tilt** shows as a change in pace, bet size and looseness after a big loss, a big win or boredom. Name the trigger and suggest a rule fixed before play (stop-loss, break).
- **Equilibrium versus exploitation:** a defender should continue about pot/(pot+bet) of the time, so a bluff does not profit automatically. Use this when there is no read; leave it only for a pattern with evidence, and say what the leak is.

## 8. Superficial analysis and how to avoid it

- **Results thinking:** "bad call because you lost". Always give the decision's EV.
- **Naming the action not the reason:** "you should have folded". Give the price, the range and the street where the plan went wrong.
- **Blaming the last decision** when the damage was done earlier.
- **One-hand read** when the range had many hands.
- **Generic advice:** "play tighter" without saying which hands, in which seat, against whom.
- **Excusing luck or accusing skill** without numbers.
- **Long lists of errors.** Give the main one, the cause, one change.
- **Tone:** plain, specific, kind to the person but exact about the decision. For a club player, one clear idea is worth more than five.
