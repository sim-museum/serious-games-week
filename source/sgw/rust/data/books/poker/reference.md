# Poker reference (no-limit hold'em, cash-game style, family and club level)

Parts can be given to the model selectively. Every rule says when it holds and when it breaks. Examples are invented.

## 1. Basic odds and numbers

### 1.1 Required equity from a bet
Call amount C, pot before your call P (including the bet you face): required equity = C / (P + C).
- Bet of one third of the pot faced: you need about 20%.
- Half pot: 25%. Two thirds: 29%. Full pot: 33%. Twice the pot: 40%.
- Example: pot 60, opponent bets 40 (pot now 100), you pay 40: 40/140 = 29%.
- Common mistake: leaving the opponent's bet out of the pot. Also forgetting the blinds and earlier bets.
- "Odds" and "percent" are two ways to say it: needing 25% means 3-to-1 against is the break-even.

### 1.2 Counting outs and drawing odds (about 47 unseen cards on the flop, 46 on the turn)
| Draw | Outs | Hit on next card | Hit by river from flop |
|---|---|---|---|
| Flush draw | 9 | 19% | 35% |
| Open-ended straight draw | 8 | 17% | 31% |
| Gutshot | 4 | 9% | 17% |
| Two overcards | 6 | 13% | 24% |
| Flush draw plus open-ended | 15 | 32% | 54% |
| Pair to trips or two pair (one card) | 5 | 11% | 20% |
- Quick rule: multiply the outs by 2 for one card and by 4 for two cards (a little high for large numbers of outs).
- Break: outs that also complete the opponent's better hand are not clean outs. A flush draw on a paired board may have fewer real outs. Deduct outs that give the opponent a bigger hand.
- Two cards to come only count if you can see both without paying again; if the opponent bets the turn, the river price counts separately. In no-limit, a flop all-in is the case where "by river" numbers apply fully.

### 1.3 Combinations (combos)
- A specific pair: 6 combos. A specific unsuited pair of ranks, unpaired: 16 (4 suited, 12 offsuit).
- If you hold one card of a rank, the opponent has fewer combos with that rank. Holding an ace cuts the opponent's ace-ace combos from 6 to 3, and ace-x combos by a quarter.
- Count combos of value hands against bluffs to estimate how often a bet is a bluff.
- Example: board shows a possible flush and straight. The opponent's line shows strength. Strong hands: 6 combos of a set, 4 of a flush; bluffs: 8 combos of missed draws. If you beat only the bluffs, you win about 8 of 18, 44%.

### 1.4 Preflop equity landmarks (rough)
- A pair against two lower cards: about 55% to 45% (a "coin flip").
- A pair against one higher and one lower card: about 70% to 30%.
- Higher card with a kicker against a dominated hand: about 70% to 30% (the dominated hand has few outs).
- A pair against a lower pair: about 80% to 20%.
- Suited cards add about 2 to 3 points; connected cards add about 1 to 2.
- Use: a hand with 40% equity all-in is worth 40% of the pot; the panels give exact numbers.

### 1.5 Chance of flopping
- A pocket pair becomes a set on the flop about 12% of the time (about 1 in 8).
- Two suited cards give a flush draw on the flop about 11%; a made flush about 1%.
- Two unpaired cards pair at least one card on the flop about one time in three.

## 2. Pot odds, implied odds, reverse implied odds

### 2.1 Implied odds
Implied odds mean the extra money you win on later streets when you complete a hand. Immediate pot odds are the price now; implied odds ask: what is the total win when the card comes, compared with the cost now?
- Holds best when: stacks behind are deep (at least ten times the call), the hand when made is hidden (a set, a hidden flush that the opponent does not fear), the opponent pays off (loose, passive, curious), and the card that helps you does not warn the opponent.
- Breaks when: the opponent has a short stack; the opponent is tight and folds to big bets; your draw is obvious (the third suited card is on board); the draw gives you a hand that is not the best (a low flush against a higher flush, a straight on a flush board).
- Rule of thumb for a small pair: the call should be less than about one-tenth to one-twentieth of the effective stack. Calls larger than that need much more than hope.
- Example: you hold a small pair, call 10 into a pot of 25 with 200 left behind. You flop a set one time in eight. You must win about 70 more from the opponent when you hit, on average, to make up for the 7 times of 8 in which you lose 10. Against a tight opponent who gives up when you hit, you will not.

### 2.2 Reverse implied odds
You lose extra money when you make a hand that is good but second best.
- Typical cases: medium pair against an opponent who shows great strength on a deep stack, weak ace against a stronger ace, the lower end of a straight, a low flush, a hand out of position that is forced to pay a bet on every street.
- The deeper the stacks, the larger the loss. Play second-best hands cheaply and the loss is small.
- Example: you flop top pair with a weak kicker out of position and bet the flop; the opponent raises. Folding costs the flop bet. Calling and then paying turn and river could cost four times as much when the opponent's range is mostly better.

### 2.3 Effective odds
Calling a bet on the flop with a draw means you must be willing to pay the turn bet too if the card does not come. If the opponent will bet the turn whether or not you hit, the effective price is higher than the pot odds of the first bet suggest. If you will be all-in on the flop anyway, there is no extra cost.

### 2.4 The "free card" and the price of a card
- A free card is a card the opponent sees without paying. It is cheap for the opponent when he has a draw and expensive for you if it completes. When you act last, a bet can deny a free card; when first, a bet can be right so the opponent has to pay.
- Giving a free card is usually costly when the pot is big and the opponent has many outs.
- In position you can check behind a medium hand to take a free card; you gain it on later streets.

## 3. Equity, ranges, and equity realisation

### 3.1 Ranges
- Start from the opponent's position and action (open, call, raise). Remove hands that would not take the action. At each street remove hands that would not continue or bet that way.
- Prefer a wide-to-narrow picture: "ten percent of hands, mostly pairs and strong aces" is more useful than a single guess.
- Better players have narrower, more consistent ranges and are easier to read, but they bluff too and mix; weaker players are less predictable but also reveal more about their type.
- Do not decide on the most likely single hand. Find the best play against each possible hand, then choose the play that is right most often or loses least when wrong. (If the opponent has one of three hands with chances 40, 35, 25, and two of them call for the same play, that play is right 60% of the time.)

### 3.2 Equity realisation
Equity on the panel is the raw share if all cards come. A player does not always get to see all cards. Factors:
- **Realise more:** in position, with strong draws (they can bet or raise), with hands that rarely fold correctly, with hands that make the nuts.
- **Realise less:** out of position, with hands that are often forced to fold to a bet, with dominated hands, with weak pairs that cannot stand heavy betting.
- Raw 45% for a pair against a range in position is worth more than 45% for a low suited hand out of position.

### 3.3 Hand strength is relative
A hand has absolute strength (a straight is strong) and relative strength (compared with the hands the opponent will continue with on this board). A made flush can be a nut hand, or it can be a bluff-catcher that should fold to a big raise. Ask: against the hands that call my bet, am I ahead? Against the hands that raise, am I behind?

### 3.4 Blockers
A card you hold removes combinations from the opponent.
- Holding the top card of a possible flush makes it less likely the opponent has the best flush. That helps a bluff that claims the flush, and it also means a call with a lower flush is less often beaten by the top one.
- Holding a card of a missed draw makes it less likely the opponent has that draw, so he has fewer bluffs. Then a bluff-catching call is a little worse.
- Blockers decide close river decisions, not obvious ones.

## 4. Position

- Last to act has more information, can control the size of the pot, can take free cards and can bluff at the end more often because the opponent has already shown weakness (a check).
- Position matters most with stacks that are deep and with hands that make medium strength.
- Entering the pot first from the early seats needs a stronger range; from the last seats a wider range, because fewer opponents are left to wake up with a hand.
- Calling out of position (from the blinds) works with hands that flop well and can bluff-raise, but loses money with offsuit hands of low value.
- Practical test: if the player would not want to play the hand if it had to be played in the other seat, check what the extra decision costs.

## 5. Bet sizing

### 5.1 Why size matters
- Bet size sets the price: a half-pot bet gives the opponent 3-to-1 for a call; a full pot, 2-to-1.
- It sets the bluff success needed: bet / (bet + pot): one third pot 25%, half pot 33%, two thirds pot 40%, full pot 50%.
- Bluff-to-value ratio on the last street for a balanced bettor: about one bluff for each two value hands with a pot bet; one to three with a half-pot bet. A smaller bet needs fewer bluffs.

### 5.2 How to choose
- **Value bet:** the largest bet that worse hands still call. Against stations, large; against tight players, medium.
- **Bluff:** the smallest size that still folds the hands you want folded (smaller means a lower risk for the same result).
- **Protect against draws:** wet boards need a larger bet; dry boards, smaller.
- **Dry, high-card boards** favour small bets for the raiser (the range is stronger). **Connected, suited boards** favour larger bets and more caution for the player without the nuts.
- **Preflop:** a raise of about 2.5 to 3 big blinds from late positions, more from early positions, and add one big blind per caller. A larger raise out of position.
- A bet with the same size for strong and weak hands hides information. A habit (big with strong, small with weak) gives the opponent a free read.
- A raise (re-raise) against a bet needs a strong hand or a strong draw; raises are small in number but large in cost. A raise as a bluff needs a reason (the opponent's bet looks weak, the board favours your range).

### 5.3 Stack-to-pot ratio (SPR)
SPR = effective stack divided by the pot at the flop.
- SPR under about 3: top pair and overpairs can go all-in; draws should be careful with price.
- SPR about 4 to 8: strong hands and strong draws play for the stack; one pair is a pot-control hand.
- SPR over about 10: only the strongest hands and the biggest draws belong in a large pot; the common loss is a one-pair hand building a very large pot.
- Use SPR before the first flop bet: if a three-street plan reaches all-in, ask whether the hand can pay that.

## 6. Fold equity, bluffs, semi-bluffs

### 6.1 Break-even rules
- A pure bluff profits if it works more often than bet/(bet+pot).
- A semi-bluff (a draw bet) has three ways to win: opponent folds now, the draw comes, or a scare card makes the opponent fold later. It beats checking when the combined value is higher; with a very loose opponent who never folds, only the second route stays and the play is a draw only.
- Total EV of a bet = (fold chance times the pot) + (call chance times the equity-based result including later streets). Show the pieces when explaining.

### 6.2 What makes a bluff credible
- The line must tell a story: the bets on each street must be what a strong hand would do on those cards. A bet on a card that helps nothing and was checked before looks weak.
- The opponent must be able to fold. Check the opponent's fold history.
- Fewer opponents; the last bettor; a board that favours your range.
- A bluff that has no equity and no story is the most expensive play for a club player.

### 6.3 Defending against bluffs
- The defender must continue often enough: with a half-pot bet, about two thirds of the range; with a pot bet, half. Players who fold more than that to every bet can be bluffed at a profit.
- Defence is a range matter; do not call with a hand that beats only a bluff if there are no bluffs in the range.
- Use the four questions: Do worse hands bet for value? Does the opponent reach here with air? Does the line credibly show better hands? What does the opponent's type say?

## 7. Value betting and pot control

- **Value bet** when more than half of the hands that call are worse than yours (after allowing for the raises).
- **Thin value:** a bet with a hand that is ahead of only a small share of the calling range; right if the share of worse calls beats the share of better calls plus the risk of a raise.
- **Check for pot control** when the hand is medium, the opponent's call range is only better, and the stacks are deep.
- **Slowplay** only when: the hand is very strong, the board is safe (few draws), the opponent will bet when checked (so you win extra), and worse hands will not call a bet. Do not slowplay on wet boards, where a free card costs a lot.
- **Check-raise** is the weapon of the player out of position with a strong hand or good draw; it works against opponents who bet often.
- **Overvalue** is a big error: calling off the stack with top pair after heavy action on a wet board, or an overpair against a tight player's re-raise on deep stacks.

## 8. Preflop notes for family and club play

- Play fewer hands from early seats, more from late seats; the hands should be strong, suited and connected at the lower end, pairs and high cards at the upper end.
- A raise from the first seats usually means a strong hand in tight groups; a raise from the last seat, much wider.
- Limping into the pot invites raises and multi-way hands; the first raise taken with a clear hand is generally better than limp-calling.
- When several players have limped, a raise for isolation needs position and a hand that plays well heads-up.
- A re-raise from a player who rarely raises is usually the top of the range; do not call with a hand that only beats a bluff.
- The blinds are already in the pot; defending a wide range from them is right only with hands that play well post-flop.
- Short stacks: shove or fold.

## 9. Opponent types

| Type | Habits | What to do |
|---|---|---|
| Loose-passive (calls many hands, seldom raises) | Pays off draws and pairs; rarely bluffs | Value bet more and larger; do not bluff; fold to a raise unless strong |
| Tight-passive | Few hands, bets when strong | Steal when it checks; fold medium hands to its bets |
| Loose-aggressive | Many bets and raises, bluffs often | Call lighter with hands that beat bluffs; trap with strong hands; avoid bluffing into it |
| Tight-aggressive | Strong, hard to read | Respect; use position; avoid thin spots without information |
| Tilted or emotional | Looser, bigger bets, revenge plays | Value bet more, bluff less, avoid the ego battle |
| Short-stacked | Shoves wide or folds | Use price; call with hands that have equity against the shove range |
- A type is a pattern; one hand is not a pattern. Say how many hands support the claim.
- Against good observers, change habits; against weak or inattentive opponents, a stable plan is enough.
- Loose tables: tighten up semi-bluffs (no one folds) but loosen the value hands. Tight tables: bluff and steal more.

## 10. Reading hands (method)
1. Write the possible hands from preflop action.
2. After each action, remove hands that would not play that way.
3. Compare board cards with the remaining hands: which made hands, which draws, which missed?
4. Weigh the player's type: does he bluff? Slowplay? Raise draws?
5. Use timing, size and table talk only as weak evidence unless there is a long history.
- A tell is a pattern with a repeated result, not a feeling. [weak evidence: physical tells matter most when the player is unskilled; do not build a hand reading on them alone.]
- Betting patterns over the hand (size changes, checks, raises) carry more information than single actions.

## 11. Variance, sample size, and expectations

- Standard deviation in no-limit cash play is about 80 to 100 big blinds per 100 hands in typical 6-player games. Over N hundred hands the standard deviation of the total grows with the square root of N.
- Example: a player with a 5 big blind per 100 hands edge plays 10 000 hands (100 units of 100). Expected win: 500 big blinds. Standard deviation of the total: about 900 big blinds. So even a good player is below zero after 10 000 hands about one time in three. The result shows nothing about skill. Tens of thousands of hands are needed for a clear view.
- Many family games have fewer than 200 hands per session. A single session is only noise.
- An all-in at 80% loses 1 time in 5; at 65%, 1 in 3. Ten such spots: losing three is normal.
- Correct play can lose for long periods; "downswings" of many buy-ins can occur for sound players with a modest edge.
- Better test than money: compare chosen actions with the best action, and count the decisions where the choice cost more than a small amount.
- Cash games versus tournaments: in a cash game a chip is worth its face value, so a loss early or late is the same. In tournaments the value of chips changes with the stage and the payouts, which adds variance and changes correct play near the end. This reference is for cash games.

## 12. Risk, stack depth, bankroll

- A stack of 100 big blinds is a standard depth; at 40 or less the game becomes shove-and-call; at 200 or more, medium hands become costly.
- Risk of ruin falls quickly when the bankroll rises in relation to the standard deviation: for a modest edge, tens of buy-ins are needed to be safe; for a break-even player, any bankroll is eventually lost.
- Playing for money that matters to the player changes decisions (fear). Use stakes where a full stack loss does not change the player's mood. For family play, the same logic applies to rank and pride.
- Re-buying after a loss is a new decision at the same odds: lost chips do not owe the player anything.
- Table selection: the easiest profit comes from sitting with weaker players; leaving a table with several stronger players is a skill.

## 13. Tilt and mindset
- Tilt types: anger (revenge at an opponent), frustration (after repeated losses), over-confidence (after a win), boredom (play for action), fear (playing too tight and folding good hands), desperation (to get even).
- Triggers: a big pot lost with a hand that was ahead, a long series of bad beats, a loss to an opponent the player dislikes, comments by others, fatigue and hunger.
- Signs: changed pace, larger and more frequent bets, many hands, talk of "getting back".
- Remedies: fix a stop rule before the game; a short break after a big loss; think of a bad beat as the cost of an opponent's mistake (the opponent paid you less than he should have on average); keep a log of decisions, not of results.
- The attitude levels from poor to good: (1) anger at the money lost and at the opponent; (2) calm outside but resentful inside, still a risk; (3) acceptance: variance is part of the game; the decision was right and the cost was bearable; (4) indifference to individual results, rare and not needed for strong play.
- Playing for the long run means choosing the highest-EV action each time, and being satisfied when you did, win or lose. A good loss is the sign of a sound player.
- Winning also changes play: a player who is ahead for the session may become too loose or too tight; judge each hand on its own price.
- The same player can read badly after a loss: errors in reading are frequently emotional, not technical.

## 14. Game theory and exploitation

### 14.1 Terms
- An **equilibrium (game-theory optimal) strategy** cannot be exploited; against it the opponent cannot gain by changing his play. It does not win extra from weak play unless the opponent makes mistakes.
- A **maximally exploitative strategy** is the best answer to a known opponent habit; it is risky if the read is wrong or the opponent adjusts, because the deviation itself can be exploited.
- A **minimally exploitative** adjustment moves a little from equilibrium in the direction of the leak.
- The weak player "self-exploits": the equilibrium player gains without doing anything special when the weak player errs.

### 14.2 Useful formulas
- Minimum defence frequency = pot/(pot+bet): how often the defender must continue so a pure bluff cannot make money.
- Bluff break-even (alpha) = bet/(bet+pot) = 1 minus the minimum defence frequency.
- Balanced river betting: bluffs = bet/(pot+2·bet) of the betting range. Pot-size bet: one third of the bets are bluffs.
- Indifference idea: a player who mixes between two actions with a hand does so only if both have the same EV; so a defender's calling frequency is set to make the bluffer indifferent.
- A hand that always bluffs or always value bets, depending on the size, is easy to read; mixing prevents it.

### 14.3 When to use which
- No information about the opponent, strong or adaptive opponent: stay near equilibrium.
- A clear, repeated leak: exploit, in steps, and check the result. For a club player who does not adapt, exploitation is the main source of profit.
- Large deviations only for strong evidence (many hands).
- A rule from equilibrium does not show a mistake when the opponent is clearly not balanced: against a player who never bluffs, folding to his big river bet is correct even though the "defence frequency" says otherwise.
- Experts disagree on how soon and how far to leave equilibrium; the safe position is: close to it when unsure, far from it only with evidence.

## 15. Common leaks (club level) and what they cost
1. Calling too much with weak pairs and weak aces (dominated hands).
2. Paying off big river bets with one pair after strong action.
3. Folding too much to bets in small pots (gives the aggressor free profit).
4. Bluffing the player who does not fold.
5. Betting small with strong hands on wet boards (giving cheap draws).
6. Building a large pot with a medium hand out of position.
7. Chasing draws without the price or the stack behind.
8. Limping, then calling raises out of position.
9. Playing too many hands from early seats.
10. Playing differently after a loss.
11. Checking strong hands too often and giving free cards.
12. Same bet size for all hands, so the opponents know.
13. No plan for the next street.
14. Judging decisions by the card that came.

## 16. Invented worked examples

### Example A: a good call that lost
Pot 80 on the river. The opponent, who bluffs with missed draws about one time in three, bets 60 (pot 140, call 60, need 60/200 = 30%). The player has top pair, which beats the bluffs and some thin value. Estimated equity against the range: about 55%. The call has a profit of about 0.55 × 200 − 60 = +50 on average. The opponent shows a better hand and the player loses 60. Verdict: right decision, bad result; do not change. The review should say the call wins about 55 times in 100.

### Example B: a bad decision that won
The player holds a weak ace and calls a raise out of position with 150 behind. The flop brings a pair of the weak card, the player bets, the opponent folds a better ace. Win of 40. Verdict: the preflop call was a leak (dominated hand out of position); the win came from the opponent's fold. Show what the same call loses on average (for example about 3 big blinds each time).

### Example C: the first error was earlier
The player raises preflop with a medium pair, is called in position, bets the flop and turn, and is raised on the river and loses 200. The final fold or call is the visible choice, but the first error is the turn bet: after the flop call, the opponent's range had mostly stronger hands or draws, so the bet was called by better and folded by worse. Cause category: value error with pot inflation. Change: check the turn with a medium pair when the opponent has shown no weakness.

### Example D: price versus implied odds
Flush draw, pot 50, opponent bets 25, stacks 400. Required equity = 25/100 = 25%. Equity of a flush draw by the river: 35%. The call is profitable even before implied odds, and implied odds add a profit if the opponent pays when you hit. Same draw: the opponent bets 100 into a pot of 50. Required = 100/250 = 40%; the draw has 35% by river, but you will not see both cards for the price. Fold, unless fold equity (raise) or large implied odds exist.

### Example E: tilt
First hour: the player folds half of the hands. After losing a large pot with a pair against a flush, the next hour: raises 70% of hands, calls three raises with weak hands, loses 6 big blinds in 15 minutes. Cause: tilt after a bad beat (the earlier call was fine). Advice: set a stop rule after a big loss: a ten-minute break.

### Example F: bad read from one hand
The opponent raised twice in one hour and showed a bluff once. The player decides "he always bluffs" and calls a river shove with a weak pair; the opponent has a set. The sample was two raises. The type is unknown. Treat as unknown: use required equity and a default range.

## 17. Checklist for writing the analysis
1. State the result and then immediately state the decision quality with the numbers.
2. Name the key decision point (the first mistake or the key good play).
3. Give the price, the range assumed, and the equity.
4. Say whether the result was luck.
5. Name the cause category.
6. Give one change with a condition.
7. If the hand was a mistake that won, say so and show the cost over many hands.
8. If the decision was correct, say it clearly and do not invent a fault.
