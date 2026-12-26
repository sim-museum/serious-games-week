# Bridge reference: concepts, numbers and worked examples

Use selectively. Every example here is invented. Holdings use S, H, D, C for spades, hearts, diamonds, clubs.

## A. Hand evaluation

### A1. High-card points and their limits
- The usual scale gives ace 4, king 3, queen 2, jack 1; the pack holds 40. An average hand holds 10.
- Computer studies reported by experts show the scale slightly undervalues aces and tens and slightly overvalues queens and jacks; kings are about right.
- A simple correction: count aces and tens on one side, queens and jacks on the other. If the two counts differ by 3 to 5, adjust by one point toward the larger group (add if aces and tens dominate, subtract if queens and jacks dominate); by 6 or more, adjust by two. This is a refinement, not a replacement; when sources differ on the exact size of adjustments, treat them as plus or minus one point of judgement.
- Example: S A-K-5, H A-7-3, D A-K-10-9-2, C 3-2 has 17 points and many aces and a ten: it plays like a hand worth more than a flat 17. S Q-J-6, H Q-J-7, D K-Q-7-3, C K-J-2 has 17 points too, but five queens and jacks and no ace: it plays like 15 or 16.
- When it breaks: the adjustment is small. A hand with a good five-card suit and two aces is worth more because of the suit, not because of the adjustment.

### A2. What else is worth points (or tricks)
- **Suit quality:** a suit headed by two or three of the top five cards, or with intermediate cards (10, 9, 8), produces tricks earlier and plays well opposite small cards. A suit such as Q-J-x-x-x is worth far less than A-10-9-x-x.
- **Length:** a fifth card in a suit is worth about a point at the least; a sixth card in a good suit worth two or more.
- **Honour doubletons:** K-x, Q-x, J-x are worth less than the points suggest, unless the partner shows the suit. A singleton honour (K or Q alone) is worse still, because it may be a wasted card.
- **Duplication:** values in the suit where partner is short are worth less (Q-J opposite a void); values opposite length or honours work better.
- **Shortage with a fit:** once an eight-card trump fit exists, count a void as about 3, a singleton as about 2, a doubleton as about 1 (dummy points). Before a fit exists, do not count shortage; it can become a liability in no-trump.
- **Quick tricks:** ace-king in a suit is two quick tricks; ace-queen one and a half; king-queen one; ace alone one; king-x half. A hand with fewer than two quick tricks is poor for an opening, and a hand with about three quick tricks is strong for its points.

### A3. Losing-trick count
- Count losers in each suit of a hand: at most three per suit; A, K, Q each remove one loser (in the first three cards only). A void has no loser; a singleton not the ace has one; a doubleton may have two, one or none.
- A typical opening hand has 7 losers. Sum losers of the two hands and subtract from 24 to estimate tricks in a suit contract with a fit (opener 7 plus responder 8 gives 9 tricks: a game needs a total of 14 or fewer).
- Use it when a fit is known, to decide between a simple raise, an invitation and a game. It breaks when the hand has losers in the wrong suit of the partner's holding, or when honour cards are of poor quality (queens are over-counted).

### A4. Shape groups
- Balanced: 4-3-3-3, 4-4-3-2, 5-3-3-2. Semi-balanced: 5-4-2-2, 6-3-2-2. Unbalanced: anything with a singleton or void, or two long suits.
- A 5-3-3-2 hand with a five-card major opens no-trump in some styles if the point range fits; experts differ. The condition for a no-trump opening is a balanced shape with stoppers not required in every suit.
- A flat hand does not gain from a fit; an unbalanced hand gains much from a fit.

## B. Fit, denomination and level

### B1. Why a fit changes the arithmetic
- An eight-card fit produces tricks by ruffing short holdings, by discarding losers on long cards, and by trump control. Experts rank fit above points: a contract with eight trumps and 24 points usually has a chance equal to a no-trump contract with 26.
- Nine cards or more move the game level lower: a ninth trump translates into an extra trick in many hands.
- In no-trump the winning resource is a long suit established while stoppers last; points count directly (25 to 26 for game, 33 to 34 for a small slam).

### B2. Choosing between no-trump game and a major-suit game (the key decision)
Compare the two on four questions:
1. **Fit:** is an eight-card major fit known? If yes, the suit game is the default; no-trump needs a reason.
2. **Stoppers:** can you name a stopper in every suit the opponents have not bid? A stopper is an ace, king-x, queen-x-x, jack-x-x-x or better, in either hand. A suit with no stopper is a danger if the opposing side holds length there.
3. **Shape:** is the hand flat (no-trump better) or does it have a short suit that ruffs (suit better)? A 4-3-3-3 fit may play one trick better in no-trump because no ruffs are available.
4. **Trump quality:** a 5-3 fit with a good trump suit is safer than a 4-4 fit with weak trumps. With 4-3 (seven cards), do not choose the suit unless the shape requires it.

Rules of thumb:
- With a known eight-card major fit and a missing stopper in the opponents' favourite suit, the major game is better, even if the points look "no-trump-like".
- With a flat 4-3-3-3 fit and all suits stopped, no-trump may make with fewer tricks needed (nine against ten) and the no-trump game is worth slightly less on the score table, so the difference is small. Take the safer line at IMPs.
- With a minor-suit fit, no-trump is often the right game (nine tricks against eleven), provided the stoppers exist; if they do not, look at five of the minor or stop in a part-score.
- When it breaks: if the opponents' best suit is the same as the pair's trump suit, a fit is more valuable (the opponents cannot attack it twice).

### B3. Stoppers and how to ask
- Minimum stoppers: ace; king-x; queen-x-x; jack-x-x-x. Others are partial: king alone, queen-x, jack-x-x: they stop a suit only if the opponent leading it first is the one who does not hold the next honour.
- A **flexible stopper** is the highest card left in the suit; it allows a hold-up, which can break the defence's communication. An ace is always flexible; a king becomes flexible after the ace has gone.
- Natural bids in unbid suits show stoppers in some auctions (a bid in a new suit at the three level after an invitation shows a stopper and asks for one). Many natural methods allow a bid in the opponents' suit to ask for a stopper. If the partnership has no method, the analyst should say "no way to ask" and not blame one player.
- In the post-mortem, list the stoppers by suit for both hands and mark the suits where neither hand has a stopper.

### B4. Level: how much is enough
- Game values: about 25 or 26 combined points for no-trump and for major games, 28 or more for minor games (eleven tricks). Fit and shape reduce the needs.
- Part-score decisions: with 20 to 22 points, play a part-score; with 23 to 25, invite; with 26 and over, game.
- Slam values: about 33 points for a small slam in no-trump or with a balanced fit; with a big fit and shortage, less. Two missing aces make most slams poor.
- For the invitation, compare the maximum of the hand with the minimum of the partner: opener with 14 points opposite an invitation of 8 to 9 should pass or accept depending on the quality of the points (aces and tens) and shape.

### B5. Competitive auctions
- Guideline: the total number of tricks on a deal tends to be about the total number of trumps held by both sides in their best fits. If you hold eight trumps, a two-level contract is safe; nine, three level; ten, four level. A bid of one more level is justified when you can estimate that the opponents will make their contract.
- Adjustments: double fits (two eight-card fits) add tricks; extreme shape adds tricks; queens and jacks in the opponents' suit are worth less than expected; honour cards in your own suits are worth more. Flat hands and aces and kings in short suits reduce the total.
- Evidence of misuse: competing to a level that exceeds the number of trumps without a shortage; passing with nine trumps when the opponents bid a level; ignoring vulnerability.
- At IMPs a doubled non-vulnerable down two costs 300; a vulnerable down two is 500; penalties of this size outweigh a part-score gain, so competing on flat shape is dangerous.
- A balancing call (the bidding is about to end) can be made on less than in the direct seat because partner may hold values that passed out the auction.

### B6. Common sequence errors in auctions
- A hand with a good five-card suit and a weak second suit bids the first suit twice before showing the second.
- A reverse (the second suit is higher than the first at the two level) shows extra strength; do not reverse with a minimum.
- A jump to game on a fit without telling partner about the fit; partner passes with a hand that would have bid slam.
- A responder with 10 to 12 points who cannot invite by a natural bid.
- A no-trump rebid without a stopper in the unbid suit.

## C. Systems and conventions (idea level only)

- **Natural systems with five-card majors:** open one of a major with five or more; no-trump openings show a narrow range (for example 15 to 17); responder's new suit at the one level is forcing; two-over-one responses may be game forcing.
- **Four-card-major natural systems:** a one-level opening may be a four-card suit; the no-trump opening may be weaker (12 to 14); the fit-finding is slower but the opening is lighter.
- **Strong-club systems:** an artificial one club shows strength (16 or more) and one diamond shows a weak or any-shape hand of medium strength; they use relay responses and a limited no-trump opening. The advantage is accuracy in range; the risk is that the opponents have more room to compete over the artificial opening, and a mis-evaluated hand has no easy escape.
- **Conventions are tools:** the major-asking bid after a no-trump opening and transfer bids exist to find the fit and to place the strong hand as declarer. A convention that does not help in the current auction is a distraction. Ask: "Did the pair use the tool that was available? Did the tool give the information needed for this board?"
- When a system loses a board, decide if the loss is a system cost (a few boards per session in exchange for gains elsewhere) or a misuse (the call did not mean what the player thought).

## D. Opening leads

### D1. The lead as a decision under uncertainty
- The opening lead is the only play made before dummy is seen, so it relies on the auction and your own hand. At IMPs an overtrick does not matter much, so the lead aims to defeat the contract.
- A good lead is chosen by a list: (1) what suit did partner bid or double? (2) what did the opponents bid, or fail to bid? (3) what are the strongest suits and the weak spots of declarer? (4) which suit gives the contract the biggest problem?

### D2. No-trump contracts
- Lead the longest and strongest suit; leading from length builds tricks while the declarer has stoppers.
- Fourth-best from a suit without a sequence (it shows length to partner and helps the rule of eleven). Top of a sequence of three touching honours or of an interior sequence.
- A suit that the opponents bid naturally is usually a poor lead, unless they bid it weakly.
- The auction that shows a balanced hand (no-trump) with no use of the major-asking bid means that the responder probably has no four-card major; a major lead against such a contract is more reasonable.
- If the auction reveals the opponents' length in two suits, lead the unbid suit of your length.
- When your hand has no clear long suit, a passive lead (from honours the declarer cannot use) is preferred to a risky one.

### D3. Suit contracts
- Lead a sequence or partner's suit; avoid leading away from an unsupported ace, or from a king, when the contract is a close game.
- A singleton lead is good when you hold a trump holding that could win the second round, or the partner is likely to hold the entry.
- A trump lead is good when the dummy has shortage in a side suit (declarer wants to ruff) and the auction shows the opponents have used a side suit as a source of tricks.
- A lead of an ace followed by a look at dummy is a safe choice if the auction has been competitive.
- If the opposing auction was wildly strong or the contract is a slam, an active lead is not necessary and a safe lead (trump or a suit declarer has bid) is generally better; a lead of an unsupported ace is dangerous against a slam.

### D4. Inferences from the auction
- If partner bid a suit, lead it unless you hold a strong reason not to. Lead the top of two or three honours, the fourth-best from four or more.
- If partner made a takeout double, lead partner's most likely long suit (the unbid suits), preferring the major.
- If partner passed at the first opportunity to overcall, partner probably does not hold a good suit at the one level.
- If the opponents bid a suit with support from dummy, expect them to ruff it; do not lead into a trick that gives declarer a ruff.

### D5. The rule of eleven
- When partner leads fourth-best (card value N), subtract N from 11. The result is the number of cards higher than the lead in the other three hands (not including the leader). Use it from dummy and your own hand to find how many the declarer holds: subtract the cards you see.
- Example: partner leads the seven in a suit; 11 - 7 = 4 cards are higher among dummy, declarer and you. If dummy shows two higher cards and you hold one, the declarer has one higher.
- It holds when the lead is truly fourth-best; it fails if the leader led a short-suit or a top-of-nothing card.

## E. Declarer play

### E1. The plan
1. Count: tricks you have (no-trump) or losers you have (suit). Compare with the contract.
2. Find the shortage: how many tricks do you need to create?
3. Choose the source: long suit, finesse, ruff, end-play, squeeze.
4. Identify the danger: the suit and the opponent that threatens you.
5. Check entries and blocks.
6. Choose the order of play, keeping the highest-chance line for last or combining chances.

### E2. Sources of tricks
- **Establishing a long suit:** drive out the stoppers of the opponents, then cash the length. It needs entries and a count of the opponents' cards (a 3-2 split about 68 percent; 4-1 about 28 percent; a suit of seven cards split 4-3: about 62 percent).
- **Finesse:** try to win a trick with a lower honour against an honour held by the defender in front of it. Chance is about 50 percent if there are no clues. It needs an entry to the right hand.
- **Ruffing:** each ruff of a loser in the short hand makes an extra trick if the trump is not otherwise needed. Do not draw all trumps first.
- **Discards:** a long side suit lets you discard losers from the other hand.
- **Safety play:** play a suit to guard against a bad split, giving up a possible overtrick. It is correct at IMPs and in close contracts and often wrong at pairs. Example: with ten cards in a suit missing the queen, playing the ace first protects against a singleton queen on one side; this is a correct technique, not a safety play. A true safety play costs something.

### E3. Hold-up and communication
- If the defence attacks your weak suit and you hold exactly one stopper, hold up until the opponents have only one card left to lead back if the danger hand is the one with the length; win when the dangerous opponent is the one who has no entry.
- Identify the danger hand: the opponent who holds the long suit's cards and has a re-entry. Duck so that the danger hand's partner (the one without the suit) is the one who gains the lead later, or hold off to exhaust the danger hand's cards.
- Example: South plays 3NT holding only the ace of spades as a stopper. West, who holds six spades, leads one; East holds two spades and no outside entry. South refuses the first two rounds and wins the third. East has no spade left and no entry, so West's remaining spades are dead. If South had won the first round, West would still have the lead's tempo and later entries and the defence would take four or five spade tricks.
- Do not hold up when the stopper is not flexible, when a switch to another suit is more dangerous than the suit led, or when the number of tricks that can be lost is limited.

### E4. Entries and blocking
- Count entries to the hand with the long suit, and to the dummy for a finesse. A side-suit ace is a sure entry; king or queen may be an entry depending on position.
- When a long suit in dummy has only one entry, do not use that entry early. Create a second entry by playing up to an honour, or by winning a trick in a way that preserves the entry.
- Unblock: play the high card from the short side first (for example: A-K opposite 8-5-3 where the long hand will need access) to avoid blocking the suit.

### E5. Trump management
- Draw trumps when the opponents could ruff your winners or when your side suits are ready. Do not draw trumps first when you need the dummy's trumps for ruffing or when the opponents' trump length can ruff your side-suit winners later but you need entries.
- A trump finesse and the suit's lengths are chosen according to the whole plan.
- Count the opponents' trumps: if they hold more than you expect, one round of cashing reveals the split; stop and re-plan.

### E6. End-play and squeeze (idea level; details in M5)
- An **end-play** (throw-in) forces a defender to lead into a tenace or give a ruff and a discard; remove his safe exits first by cashing the side suits.
- A **squeeze** works when one defender guards two suits and a single card of yours leaves him without a safe discard; the tricks you can afford to lose must already be lost, and winners must not have been run early.
- Diagnosis: a failed contract at the twelfth trick often means declarer ran winners too early, which discarded the pressure.

### E7. IMP versus pairs choices in play
- At IMPs: secure the contract; ignore the one or two IMPs of an overtrick. Take a safe line even if it risks an overtrick.
- At pairs: overtricks matter as much as the contract; take the extra chance.
- Example: you have nine tricks in no-trump and the 10th requires a 3-3 split; at IMPs, cash the winners that guarantee nine unless the loss is large; at pairs, test the suit.

## F. Defence

### F1. Counting
- Count points: use the auction and dummy to infer the declarer's high-card points. If declarer has shown 15 to 17 and you see 11 in dummy and 8 in your hand, partner has about 4 or fewer.
- Count tricks: how many does the declarer have, and where might the missing tricks come from?
- Count distribution when the declarer shows shape; use the signals of your partner.

### F2. Strategy: attack or wait
- Attack (take tricks quickly) when dummy has a long suit for discards, when declarer is likely to run tricks, or when the contract is a close game with a long suit to establish.
- Wait (play passively) when the declarer's tricks depend on a finesse or a suit that you can avoid giving to him.
- Danger: waiting with no entries can be fatal; you cannot establish a suit that you cannot reach.

### F3. Signals
- **Attitude:** the first signal in a suit tells partner whether to continue; high encourages, low discourages (common method).
- **Count:** useful when dummy holds a long suit and declarer's hold-up depends on how many cards you hold: a high card then a low card shows an even number; low then high an odd number (common method).
- **Suit preference:** used when the continuation is obvious; a high card asks for the higher of the remaining suits; a low card asks for the lower.
- Principles: signal the information partner needs most. If the signal cannot be read, the partnership has an agreement problem. If the partner needed a signal and the player gave none, it is a play error.
- Many pairs use a combination: attitude first, count when the suit is the one partner needs, and suit preference in other situations.

### F4. Returns and switches
- Return the suit partner led, unless a different suit is clearly better; do not give declarer a free trick.
- Switch when dummy shows a threat, when the signals show where the tricks are, or when the suit led is blocked or finished.
- A switch to a suit with no information is a gamble; a switch to the weakest suit of dummy is usual.

### F5. Third hand and second hand
- Third hand plays high (to force the declarer to use an honour, or to win the trick) unless it is a waste; second hand plays low, to avoid wasting an honour. The exceptions arise when the dummy holds a tenace or the honour sequences show the tops.
- When a card is played from a sequence, the lower card of the touching honours is the card that tells partner more.

## G. Scoring

### G1. IMP table (approximate)
Differences in points and the IMPs they convert to:
20 to 40 = 1; 50 to 80 = 2; 90 to 120 = 3; 130 to 160 = 4; 170 to 210 = 5; 220 to 260 = 6; 270 to 310 = 7; 320 to 360 = 8; 370 to 420 = 9; 430 to 490 = 10; 500 to 590 = 11; 600 to 740 = 12; 750 to 890 = 13; 900 to 1090 = 14; 1100 to 1290 = 15; 1300 to 1490 = 16; 1500 to 1740 = 17; 1750 to 1990 = 18; 2000 to 2240 = 19; 2250 to 2490 = 20; 2500 to 2990 = 21; 3000 to 3490 = 22; 3500 to 3990 = 23; 4000 and above = 24.

### G2. Typical swings
- A non-vulnerable game bonus swing: about 6 IMPs when you bid and make it against a part-score at the other table; about 5 when you go down one against a part-score. The odds are about 6 to 5; therefore bid the game if the chance is above about 45 percent.
- A vulnerable game: about 10 IMPs to gain and 6 to lose; the odds are about 5 to 3; bid the game if the chance is above about 38 to 40 percent.
- A small slam is about even money: you gain or lose about the same, but you must assume the other table may not bid it. The prudent chance to bid a slam is above 50 to 55 percent. A grand slam gains only about 4 IMPs over a small slam made, so avoid it unless 13 tricks are counted.
- Game bonus: 300 non-vulnerable and 500 vulnerable; part-score bonus 50; slam bonus small 500 non-vulnerable and 750 vulnerable; grand 1000 and 1500. Trick values: 20 per trick in a minor, 30 per trick in a major, 40 for the first no-trump trick and 30 for each additional.
- Undertricks undoubled: 50 per trick non-vulnerable and 100 vulnerable. Doubled: 100 for the first, 200 for each of the next two, 300 after (non-vulnerable); 200, 300, 300... (vulnerable).

### G3. Matchpoints versus IMPs
- At matchpoints the overtrick counts like the contract; take the extra chance, bid close games more often (about 40 to 45 percent), and compete for part-scores.
- At IMPs avoid the risk to the contract; but bid vulnerable games, and avoid doubtful non-vulnerable games.
- The analysis must state which form applies. A "wrong" line at one form can be right at the other.

## H. Error taxonomy and tests

### H1. Bidding errors
| Error | Test | Typical cure |
|---|---|---|
| Counting points only | Compare the hand with a flat hand of the same points | Include shape and honours quality |
| No-trump without stopper | List the stoppers by suit | Ask or play the fit |
| Fit not found | Find the longest combined suit | Bid the second suit; support partner |
| Over-bidding when competing | Compare level with total trumps | Pass with flat shape |
| Under-bidding after a fit | Count dummy points | Invite with a good maximum |
| Mis-use of a convention | Check the meaning in the system | Use agreed meanings only |

### H2. Play errors
| Error | Test | Cure |
|---|---|---|
| No count at trick one | Did declarer name losers and danger? | Pause for ten seconds |
| Drawing trumps too soon | Were ruffs needed? | Count ruffs before trumps |
| Wasted entry | Was an entry used that was needed later? | Count entries before the first play |
| Early cash of winners | Did it release a defender's discard? | Keep control of the order |
| Wrong finesse direction | Did the auction or lead show the honour? | Use inferences |

### H3. Defence errors
| Error | Test | Cure |
|---|---|---|
| Wrong suit return | Did the partner's signal ask for something else? | Read the signal |
| No count | Could the defender have known the declarer's tricks? | Count points and tricks |
| Unclear signal | Would partner read it? | Use the standard method |
| Passive when attack was needed | Dummy long suit and discards | Attack early |

### H4. Luck versus skill tests
- A line is "good" if it wins in the greatest number of layouts that are consistent with the information. Compute the chance and write it down (for example, 62 percent versus 50 percent).
- If the winning line needed a particular honour to be onside and no clue existed, the result is luck.
- If the player ignored a clue (a bid, a lead, a discard), the result is a decision error even if the other line would also have lost.
- Compare the result with the other table: if the other table made the same contract, the difference is the defence or a line; if the other table reached another contract, the difference is the auction.

## I. Worked examples (invented)

### I1. Contract mismatch
South opens 1H with S 8-3, H A-K-J-8-4, D A-9-5, C K-10-7 (15 points). North holds S K-9-5, H Q-7-3, D K-J-6-2, C A-8-4 (13 points). The auction is 1H, 2NT (a balanced invitation of 11 to 12 points), 3NT. West holds six spades to the queen-jack-ten and leads one; East has the ace. The pair's spade holdings (8-3 opposite K-9-5) give at best one slow stopper, and the defence, with a six-card suit and an entry, takes at least five tricks before declarer has nine. Four hearts, on the 5-3 fit, loses at most two spades and ruffs the third round; it makes, scoring about 620 against minus 50 or minus 100. The difference is about 11 IMPs.
- First real error: the choice of denomination at the first rebid or response, not the play. The pair held a known five-three heart fit and 28 points, but no spade stopper was named by either player.
- Cause: evaluation by points only, plus information (no one asked about the unbid suit). Resource misjudged: control of the suit that the defence could attack.
- Counterfactual and fairness: if West's spades had been four cards, 3NT would have made; the error is the unnecessary risk when a safer game existed.
- Next question: before rebidding no-trump, name the stopper in each unbid suit; if there is none, play the fit.

### I2. Decision versus luck in declarer play
Declarer needs one extra trick and may take a 50 percent finesse, or may play a suit that works whenever the suit splits 3-2 (about 68 percent), keeping the finesse as a second chance. He takes the finesse first, it loses, and the contract fails. Even if the 3-2 split was present, the decision was unsound: a higher chance was available and the two chances could have been combined. If the 3-2 split was absent and the finesse would have worked, the decision was still the better line, and the result was bad luck. State the percentages.

### I3. A hold-up
South is in 3NT with S A-5-3, dummy S 8-4-2. West leads the king. South holds up twice and wins the third round, cutting East's communication; East has no side entry and West holds five spades, so the long suit is dead. If South wins the first round, West leads a second round and keeps the entry for a later trick. Test: count the entries of the defender who holds the long suit.

### I4. Rule of eleven in defence
Against 3NT West leads the six of hearts (fourth-best). 11 - 6 = 5 cards higher than the six lie in the three other hands. Dummy shows the queen and the eight (two higher), East holds the king and the ten (two higher). That is four of the five, so declarer holds exactly one card higher than the six. East can plan the suit with that count: if the jack is the card declarer holds, a finesse or a duck is possible. A failure at this point would be root-caused as a missing count, not as bad luck.

### I5. The opening lead and the clue list
The auction: 1NT (15 to 17), then 3NT, with no other call. West holds S K-J-9-6-3, H 8-2, D Q-7-4, C 9-6-5. No suit was shown by either side; so the clue list is empty. West uses his own hand: the longest suit with a good spot, so the fourth-best spade (the six). Now change the auction: South opens 1C, North bids 1D, South 2C, North 3NT. The opponents have shown clubs and diamonds; West should lead from the unbid majors, longest first. The analysis should show the inference chain (what was shown, what was not, what partner could not say), and then the choice.

## L. Slam bidding (added after the second reading)

### L1. What a slam needs
- Points: about 33 of the 40 when the opponents hold 8 or more (they may then take two tricks); 34 if the hands fit badly; fewer with a strong second suit or great shape. A very powerful suit with solid side values can make a slam on little more than half the points.
- Controls matter more than points: the defence must not cash two tricks at once. A small slam needs first-round control (ace or void) in all four suits, or first-round control in three and second-round control (king, or singleton with trumps) in the fourth. Two missing aces make nearly every slam poor.
- Slam bonus is worth more than the average rubber, so the aim is to be bold with the cards and careful with the question. Neither "always bid it" nor "never bid it" works.

### L2. Asking for aces
- Use the ace-asking four no-trump after a suit is agreed. Replies by step: five clubs none or all four (so the asker can still ask for kings), five diamonds one, five hearts two, five spades three. The asker alone knows what is missing and decides; the responder never bids on.
- Two aces missing: stop at five of the suit. One missing: bid the small slam (six no-trump or the suit), never the grand. None missing: ask for kings only if a grand slam is a real prospect; the king-ask reply uses the same steps one level higher.
- Use it when aces are the only worry: good suits and strength or shortage in the side suits. Do not use it with a void or a worthless doubleton, or when the answer cannot settle the next step: if the answer is "one ace" and you do not know whether it is the one you need, you asked a question whose answer does no good.
- Four no-trump over a no-trump opening or raise is normally natural and invitational: opener passes with the minimum of his range, bids slam with the top, uses judgment in the middle. Agree the meaning with your partner; with strangers treat it as ace-asking only if a suit is agreed.
- A rare convention (for example an ace-ask by a jump to four clubs over no-trump) is dangerous if used once in a few years: one partner forgets, and the pair plays a silly contract. Do not play a tool you cannot recall.
- A void: a responder who holds one cannot answer honestly, because the asker will count his ace-reply as useful in all suits. With a trusted partner and a prior agreement, jump to six in the void suit if it ranks below the agreed trump suit (the asker works out the rest); if the void suit ranks above trumps, jump to six in the trump suit. Otherwise give the plain reply and accept the risk.
- At five no-trump the slam may be dead (one ace held, two missing); the sign-off through a bid in a non-trump suit asking partner to bid five no-trump is a tournament device that needs an explicit agreement.

### L3. Cue-bids (showing controls one suit at a time)
- After a trump suit is set and game is already forced, a new suit above the agreed trumps shows first-round control and invites slam without going past game. Bid the cheapest ace first: skipping a cheaper suit denies control there (unless the first-round control would be shown later).
- The responder shows his cheapest control, or signs off in the agreed suit with a hand of queens and jacks and no control. A reply that carries the bidding past game (five level) is encouraging; a sign-off is discouraging.
- Strengths over ace-asking: you can try without passing game; you can find out about a particular suit; both partners judge; the missing control is exposed. If the cheaper suit was skipped by both hands, the slam is off: whoever lacks the control must stop.
- A cue-bid may be made without the card (a bluff) to deter the opening lead; it costs when partner relies on it. Use it only when partner cannot be hurt, and not in a strange partnership.
- Opponents help. A double of your ace-ask or of the reply shows what they want led, so partner's single king reply is probably in a suit you can now locate. When an opponent bids a suit with support, you can place the shortage with your partner, which tells you which of your cards are working: a king facing a bid suit may have little value, a control in the other suits much more.
- Both hands can show the suit they do not control by omission; a slam is also reached by a direct jump when one hand knows everything.

### L4. Strong artificial openings (what the sources cover)
- A conventional two clubs, unrelated to clubs, is forcing to game except when opener rebids two no-trump over the weak reply of two diamonds (a balanced 23 to 24). It is opened on about 19 points upwards with a very strong shape, or a balanced 23+; it gives time to describe and develop. A positive reply is roughly an ace and a king (or a king-queen and a king), judged by the hand; with five points or less, the negative reply.
- The older strong two in a suit needed a near-solid suit, within a trick or two of game, and four or more quick tricks in three suits (about 25 points; 23 with a good six-card suit; 21 with a good seven-card suit). A replacement structure in which the artificial two clubs carries all strong hands, and the other two-bids are weak, is judged clearer by experts; with it, the second round must say whether opener is balanced or has a suit.
- Weak two-bids: a good six-card suit and less than an opening bid; replies of two no-trump or a new suit are forcing for one round.
- Not covered by these books: strong-club relay systems (one-club strong with step replies) and the finer one-no-trump and two-bid structures of the British natural systems. Treat any claim about them in an analysis as an agreement to check with the pair, not a rule.

## M. Declarer technique (added after the second reading)

### M1. A plan in four questions
1. Objective: tricks needed = 6 plus the level. 2. Sure tricks: count only tricks that will win without losing the lead to the opponents' winners. 3. Ways to build more: promotion (drive out a high card), long-suit establishment, finesse, ruff. 4. Choose the way that gives the best chance, or combine.
- If you have enough, take them now. If you do not, do not cash your winners first: cashing high cards may set up the opponents' small cards. Build the tricks, keeping the winners as guards.
- Play the longest combined suit first when other things are equal. Count the cost of time: if the contract needs two more tricks, a plan that yields one wastes the only tempo you have; a poor chance beats no chance.
- Entries: win the first trick with the card that leaves the entry where it is needed (for example, win with the ace from the hand that does not hold the entry to the long suit in dummy).

### M2. Timing of the trumps
- Draw trumps at once when there are no problems, especially with a long, solid side suit.
- Delay them when you must: ruff losers in dummy with its low trumps; cross-ruff; stop the opponents' dangerous suit first; stop an attack on your trump suit; keep a way to move between hands; establish a side suit; make sure of a discard before the master trump falls. A typical error: leading trumps and letting the opponents take the master trump, then switch to cash a side suit, when you needed to force out the other ace and discard first.
- Do not force out the last master trump unless you need to run an established suit that has no entry.

### M3. Hold-up and the danger hand
- Hold up the first (and sometimes second) round of the opponents' suit so that the defender with the long suit loses his entry.
- Do not hold up when: enough tricks are in hand; you fear another suit more; the hold-up cannot help (the suit is already blocked in your favour); it would cost a second trick; or winning the first trick blocks the enemy's suit (their length is in one hand and the suit is then dead).
- After a hold-up, any finesse you still need should run into the safe opponent: the defender who has no more cards in the long suit. A two-way finesse is then one-way; cash the top first so the contract is safe even if the finesse loses.
- A defender uses the hold-up too: to stop dummy's long suit from running, or to frighten declarer out of his own hold-up.

### M4. Safety plays and suit combinations
- A safety play gives away a possible overtrick to guard against a bad split; it is right at IMPs when the contract is at stake. It has a price in the good layout, unlike a technical play that is free.
- Principles: cash the honour that lets you finesse through the opponent who might hold all the length; with a holding like A-J-x-x opposite K-9-x-x and three tricks needed, cash the ace, then lead toward the king and finesse the nine if second hand plays low (it wins when the hand over the king holds queen-ten-x-x, where cashing the king loses two tricks); lead a high card from the shorter holding for a finesse that can be repeated rather than a low card; leave the top honour in the hand where the later finesse is needed.
- Eliminate a guess when you can afford to lose one trick: play so the second round does not need a decision.
- In the trump suit a safety play can conflict with the danger of a ruff: sometimes drawing trumps quickly is more important than the best suit play.
- Some combinations make a trick only when the defence leads the suit (honours in both hands over the opponents' intermediate cards). Leave them alone and play low second hand.
- Typical split chances (standard figures): three outstanding cards 2-1 about 78 percent; four outstanding 3-1 about 50, 2-2 about 40; five outstanding 3-2 about 68 (a little better than two to one); six outstanding 3-3 about 36.

### M5. Counting and the end positions
- Count the opponents' original hands as in the framework (one suit at a time, trump split first). Sources of information: the bidding, the lead, the signals, the cards that are not played (a defender who had them would have used them), the failure to bid.
- Throw-in (end-play): strip the side suits so the opponent has only the suit you want him to lead; throw him in with a card he must win (often a low card he cannot refuse); he then leads into your tenace or gives a ruff and discard. Needs: the exit cards cashed, a card to lose the lead, a tenace.
- Squeeze: a defender must guard two suits and you keep one threat in each; one run of a long suit forces a discard that gives up one guard. Conditions: you must be able to lose the tricks you can afford first, the same defender guards both suits, and communication between your hands. A double squeeze works on both defenders. A squeeze that works only if a specific card is held is a position to test, not a plan to start with: first check the other chances.
- Trump coup (trump reduction): count the trumps of the defender who holds four; ruff in the hand with the long trumps until your hand is the same length, so his trumps fall or are trapped at the end. All of these fail if winners were run early.
- Deception by declarer: false cards, a fake finesse, a feint, inducing the opponents to duck or discard. Declarer owes the opponents no frankness. A defender who plays quickly shows no thought; hesitation gives information. Defenders must not mislead partner.

## N. Defence (added after the second reading)

### N1. Plan for the defence
- Use the four questions of declarer in the plural: how many tricks do we need, how many can we cash, where can we build more, what is the plan? The defenders' advantage is the first lead; their handicap is not seeing each other's hands.
- A habit that works: analyse the lead (fourth best shows a four-card suit only), review the bidding including calls not made, add the points you can see to declarer's shown range to place partner's points, then plan the defence. Counting visible points often shows that partner has almost nothing, which means the defence must build tricks from the lead rather than wait.
- Test the plan with "attack or wait": if dummy's long suit will give discards, attack at once; if declarer's chances depend on a finesse or on you opening a suit, wait.

### N2. The old rules and when they break
- Second hand low: play low unless the honour would win a trick or stop declarer making a trick he could not otherwise make; do not waste an honour. Third hand high: win the trick or force a high card; but behind a high card in dummy finesse (play the card that wins if declarer holds the higher honour), and with equal honours play the lower (king-queen: play the queen, to tell partner your holding).
- Cover an honour only when covering can promote a lower card of yours or partner's; do not cover when it gives nothing, or when declarer is probing for a missing honour.
- Lead through strength, up to weakness; do not lead away from an unsupported ace. Punch declarer, not dummy: when declarer has the trumps and dummy the ruffs, make declarer ruff so that his trumps run short and he loses control of the suit. Return partner's suit unless you have a definite reason; concentrate attacks on one suit.
- Count your tricks: how many are needed to defeat the contract and where can they come from?
- A defender can duck. When partner leads a long suit against no-trump and declarer holds a sure stopper, a defender with the lone entry should play low so partner keeps his later entries. A return card that is not the fourth best tells partner the suit is short; the opening leader then ducks if he has no outside entry, so that the suit stays alive.
- Unblock: with equal honours or high small cards on the third round, play the high one first so partner's suit can run.

### N3. Signals, in detail
- Attitude (come-on): an unnecessarily high spot card on partner's lead says "continue"; the lowest available discourages. The signal is made when the player does not need to win the trick himself.
- Partner decides whether a card is a signal by looking at what he can see: if the played card could not have been lower (the lower spots are in his own hand or dummy), it carries no message. A signal that needs seeing the pattern should be given when it can be read.
- High-low in a suit you did not lead usually shows an even number of cards, or a doubleton you want to ruff. Low-then-high shows an odd number. Count is the signal when partner needs to know how long declarer's suit is (for his hold-up decision).
- The trump echo (high-low in trumps) shows exactly three trumps (or five) and often a ruff in the side suit.
- Suit-preference: when the next lead is obvious and the signal cannot tell attitude or count, the size of the card names the side suit: high card for the higher-ranking of the other two suits, low for the lower (trumps and the suit of the play excluded). It tells partner where your entry is. Keep a strict order: attitude first when partner needs it, count next, suit preference last, and never let suit preference override a come-on that partner needs.
- If you know the right switch, do not leave it to partner: ruff the third round of the suit and cash the side-suit winner yourself, rather than asking for a switch with a suit-preference card. If the right play is clear, do it yourself.

### N4. Deceptive defence
- Falsecards, an unexpected quick play, or a refusal to take the first trick can mislead declarer when partner will not be misled. A defender who holds a card declarer needs located plays smoothly; hesitation gives it away. Putting declarer to a guess (play the card in tempo whatever the holding) is the best defence against a declarer who is counting.
- An unnecessary risk of fooling partner is an error; do it only when partner can see the true position from his own cards.

## O. Added diagnostic rows
| Error | Test | Cure |
|---|---|---|
| Ace-ask used when it answers nothing | Did the reply tell the asker which suit was open? | Show controls by suit instead |
| Cashing winners before building tricks | Did the opponents gain from the cards cashed? | Build first, count the cost |
| Trumps drawn before a discard or ruff was secured | Was a side-suit loser that could have been discarded lost? | Force out the ace and discard first |
| Finesse into the dangerous hand | Which defender could hurt, and which one won the trick? | Finesse through the safe hand |
| Hold-up where blocking was better | Were the enemy's suit lengths in one hand? | Win the first round when it blocks |
| Counted the cards remaining, not the original hands | Could the player say how many cards each opponent held in each suit? | Start with the trumps and count suit by suit |
| Waiting for partner's signal that never came | Did the defender know the right play? | Take the ruff or the winner yourself |

### O1. Invented examples
- **Slam by cue-bids.** Spades are agreed and game is forced. Opener holds the ace of diamonds and king-queen of clubs, so he cue-bids four diamonds, skipping clubs (no first-round club control). If responder signs off at four spades, opener stops: responder has no cheaper control to show, so the slam would depend on a missing heart or club ace. If responder cue-bids four hearts, the heart ace is found and only the club suit is open; opener can decide whether king-queen of clubs opposite responder's holding is enough. An ace-ask would have given only a count of aces, not their suits.
- **Time wasted.** Declarer in three no-trump needs four tricks from diamonds. A club plan yields one extra trick (about 68 percent) but one is not enough; the diamond plan needs a 3-3 split (about 36 percent) and is the only line that can win, so it is right.
- **Doing it yourself.** Defending four hearts, East holds the ace of spades and the spade deuce is the ruffing card; West leads the third round of spades, East ruffs and cashes the diamond ace at once, instead of waiting for a suit-preference card that partner might misread.

## J. Questions an analyst can ask about any board

1. Which resource decided the board: fit, stopper, entry, information, risk, tempo?
2. What did each player know at each decision?
3. Which line was the best by chance, and by how much?
4. What did the other table do, and why did that table have the opportunity?
5. Is the failure repeated in other boards? If yes, the cause is a habit or an agreement.
6. What one check would have prevented it, and when in the auction or play should it be applied?

## K. Notes on conflicts between sources and style

- On the no-trump opening range: sources differ (12 to 14, 15 to 17, 16 to 18); the rule is to state the agreed range and judge the call by it.
- On the first card in the suit: some prefer fourth-best, some prefer third-and-fifth; the principle (inform partner about the length) is the same. [weak evidence for the preference]
- On the aggressive style of overcalls: experts accept lighter overcalls with a good suit, especially at the one level; novice players should wait for better values. The condition is the suit quality and the vulnerability.
- On honour-count adjustments: sources differ in size; consider them as a half to one point of judgement rather than a rule.
- On leads: some sources emphasise leading from length; others emphasise passive leads. The first is better when the opponents have few stoppers; the second is better when the opponents have a long suit that can run.
