# Contract bridge: how to analyse a board (framework for the analysis model)

Audience: club-level players, IMP scoring. Systems vary (strong-club, five-card-major, four-card-major); judge a call against the system the pair plays, then ask whether the system caused the problem.

## 1. First principles

Bridge is a partnership game of incomplete information. Every board trades in six resources:

1. **Tricks.** A contract promises a number of tricks, won by high cards, by length (small cards that become winners), and by ruffs.
2. **Fit.** Combined length in a suit is the main multiplier of value. Eight or more trumps give control, ruffing tricks and an easy way to turn losers into discards. Points without a fit are worth less than the same points with a fit, and shortage is worth something only if there is a fit to ruff with.
3. **Stoppers and entries (control and communication).** In a no-trump contract the side that first establishes its long suit wins the race. Declarer needs a stopper in every suit the defence can attack; the defence needs entries to reach its long cards. In a suit contract, trumps are the stopper for the other suits, which is why a trump fit can make a game that no-trump cannot.
4. **Information.** The auction is a conversation with three listeners. Each call tells partner something and the opponents something. The opening lead is chosen from the auction. Declarer learns from the lead and the defence's signals.
5. **Risk and the scoring form.** At IMPs the contract matters; overtricks are small. A game bonus is worth about 6 to 10 IMPs, so a vulnerable game needs a lower chance of success (about 40 percent) than a non-vulnerable one (about 45 to 50 percent), and a slam needs about 55 percent plus a count of tricks, because the swing is symmetrical.
6. **Tempo.** The defence has the first lead; declarer has the dummy and the choice of when to take the lead. Who must lose the lead first, and to which opponent, decides many contracts.

**Causal chain:** hand evaluation -> choice of denomination and level -> opening lead -> declarer's plan (count, assess the danger, order of play) -> defence (signals, switches, entries) -> trick total -> score. A final result is almost always the sum of a bidding decision, a play decision and a share of luck in the split of the cards. The analyst assigns each part correctly.

## 2. Root-cause method

Follow these steps in order. Do not skip step 1.

1. **Record the result and the par.** Contract, tricks, score, comparison with the field; which contract could all four hands make (no-trump and best suit)? Name the gap in IMPs.
2. **Separate decision from outcome.** For each key decision, ask: with only the information the player had then, was it the best choice by a clear margin? Then ask whether the outcome depended on a card layout (a 3-2 or 4-1 split, a finesse position) that was knowable or not. Label each decision: sound and lucky, sound and unlucky, unsound and lucky, unsound and unlucky. Only unsound decisions are errors; a sound decision that lost is bad luck and gets one sentence.
3. **Find the first real error, not the last visible one.** Walk backwards to the earliest point where a better choice existed (evaluation, response, rebid, denomination, lead, trick one). A weak finesse at trick 9 is rarely the root if the contract was wrong at call 4.
4. **Name the cause category** (section 3) and say which resource (section 1) was misjudged.
5. **Ask the next "why"** (no agreed way to ask, or points counted and suits not?) until the answer is a habit or agreement the player can change.
6. **State the counterfactual and its price.** "With a different call the pair would reach X, which scores Y; the difference is Z IMPs." This stops the analysis being a lecture.
7. **Give one correction, stated as a question to ask next time**, not a rule to obey.

## 3. Cause categories and diagnostic questions

- **Evaluation.** Were points the only measure? Honours in long suits, honour doubletons, quick tricks, length? Did the value change when a fit appeared (shortage counts) or not (a singleton hurts in no-trump)?
- **Fit and denomination.** Was a trump fit of eight cards available and known? Was the choice between no-trump and a suit made by counting stoppers and the quality of the fit, or by habit ("no-trump is easier")?
- **Stoppers and communication.** Which suit could the defence attack first? Who held a stopper? What entry did each hand have, and was a suit blocked?
- **Information (bidding).** What did each call promise? Did a call over-state or hide the hand? Was there a bid that would have asked the question that mattered (a stopper or a fit)?
- **Planning (declarer).** Before the first card from dummy, did declarer count winners or losers, name the danger (which suit, which opponent), and choose the order of suits? Was the plan the safest line for the contract at IMPs?
- **Technique (declarer).** Was a hold-up needed, a trump drawn too early or too late, an entry wasted, a finesse taken into the dangerous hand?
- **Lead.** Was the lead chosen from the auction (the suit the opponents did not bid, partner's suit, length in no-trump, ruff or passive in a suit contract)? Was the card in the suit right?
- **Defence (signals and switches).** Did the defenders count declarer's tricks? Was the signal readable? Did the partner take the lead at the right moment?
- **Counting.** Did declarer or the defenders build a picture of each hand (trump split, shown-out suits, auction inferences) before the key choice?
- **Psychology.** Impatience, ignoring partner's call, a belief that the points "must" make it.
- **Agreement.** Was the method itself the cause (no way to show a stopper, no meaning for the call)? Then the error belongs to the partnership, not to one player.

## 4. Symptom -> likely root cause

| Facts look like | Causes to test | Evidence that confirms |
|---|---|---|
| Game in no-trump fails, a suit game with a fit makes (or makes with an overtrick) | Stopper missing in an unbid suit; fit ignored; points-only evaluation | The defence ran five or more tricks in one suit; combined length of 8+ in a major at the other table; nobody named a stopper in the auction |
| 26 points between the hands but the game fails | No fit; duplicated values (points in the same suit); wasted values opposite shortage | Combined holdings in one suit are Q-J-x opposite x-x (wasted); a short suit of one hand faces honours in the other |
| Contract goes down by exactly one on a bad split, other table made it | A safety play existed, or a different line did not depend on the split | Another line gave the same number of tricks in the good split and one more in the bad |
| Small slam fails on a finesse that lost | Slam bid on 50 percent chance; or two aces missing | Count of top tricks, number of keycards, and whether a cheaper line (end play, squeeze, discard) existed |
| We bid on to the next level, doubled, and lost a large penalty | Competed without a fit or with flat shape; ignored vulnerability | Few trumps (fewer than the level), no shortage, vulnerable at 3 down or more = big IMP loss |
| Defence let the contract make and a different lead beat it | Wrong suit or card for the lead; failed to use the bidding | The auction showed that the opponents had no strength in a suit or a side suit was bid by partner |
| Declarer lost control because trumps were drawn early | Trumps were needed as entries or for ruffing | Dummy's entries ran out; a ruff was available and the opponents had more trumps than counted |
| Defenders cashed a winner and gave a ruff or a trick back | Poor signal reading or missing count | The partner's discard was readable and the defender ignored it; or no signal was available and the defender did not count points |
| Slam stopped at five, 12 tricks made; or slam down on a missing ace | Controls not exchanged; ace-ask used with a void or worthless doubleton; asker's decision overridden | A cue-bid sequence would have shown which suit was open; responder bid on over a sign-off |
| Same mistake in several boards (same call, same lead) | Habit or agreement problem | Pattern across boards, not a single decision |

## 5. Situation frameworks

### 5.1 Auction and choice of contract

1. **Count the values, then adjust.** Start with points, then adjust: aces and tens are worth slightly more than the table value, queens and jacks slightly less, especially when unsupported; honours in long suits are worth more than honours in short suits; an honour doubleton is worth less than its points; five-card or longer suits add; shortness adds only when there is a fit.
2. **Look for the fit before looking for the game.** Experts hold that length decides before strength: a 5-3 or 4-4 major fit beats no-trump when the combined hand is balanced but has a weak suit; an eight-card fit in a minor is rarely the right place for game unless the hands are very distributional.
3. **Choose no-trump only if you can answer "who stops each suit?"** Standard minimum stoppers: ace; king-x; queen-x-x; jack-x-x-x. A suit with no stopper in either hand makes no-trump a gamble on the lead. If the unbid suit is not stopped and a fit exists, prefer the fit, even at the cost of one trick more.
4. **Ask:** what does partner know about my stoppers? Many systems let a bid in the unbid suit ask.
5. **In competitive auctions** compare the level to the total of trumps: with eight trumps compete to the two level, nine to the three level, ten to the four level, unless the shape and the vulnerability change the odds. Adjust for double fits, queens and jacks in the opponents' suit, and extreme shape.
6. **Name the captain.** The partner who knows more about the combined hands (usually the one whose partner has already described a narrow range) decides two things: how high (his own points plus the promised range) and where. An eight-card fit usually yields one trick more than no-trump and sometimes two; minor-suit games need about three more points, so with a minor fit and 26 to 28 points prefer no-trump. The describer should describe, not decide twice.
7. **Slam.** About 33 points from high cards if the opponents hold 8 or more; fewer with a strong second suit or shape; 34 when the hands fit badly. First check controls: the opponents must not cash two tricks at once, so you need first-round control in all suits, or in three suits and second-round control (king or singleton, with trumps) in the fourth. If one hand holds every control, decide alone; if one or two are missing, ask. An ace-asking call answers only "how many aces"; use it when aces are the only worry. With a void or a worthless doubleton the answer cannot tell you whether the aces are the right ones: show controls suit by suit instead (cue-bids). Cue-bids need no jump beyond game, let both hands judge, and show which suit is unguarded (a skipped cheaper control denies it). The asker holds the information and takes the decision; the responder must not override it. No grand slam without a count of 13 tricks.

### 5.2 Opening lead

1. Read the auction as three clues: what did the opponents show (and not show), what did partner show or deny, and what does my own hand want?
2. Against no-trump: lead the longest, strongest suit (fourth-best from a suit without a sequence, top of a sequence). Avoid the suit the opponents bid naturally. Lead partner's suit when partner overcalled.
3. Against a suit contract: lead a sequence, or a short suit when a ruff is likely; avoid leading away from a king or queen in a close contract; lead trumps when dummy's side suits are strong and declarer wants to ruff. Against a slam lead safely; an unsupported ace is dangerous.
4. Ask: "What is declarer's weak point?" and attack it (a missing stopper: lead that suit).

### 5.3 Declarer play

1. **Pause at trick one.** Count winners (no-trump) or losers (suit). Compare with the target.
2. **Name the danger.** Which suit can the defence establish, and which opponent is the danger hand (the one who must not gain the lead)? If a suit is the danger, plan a hold-up with a stopper that stays flexible (the highest card remaining in the suit).
3. **Choose the source of the extra tricks:** long-suit establishment, a finesse (50 percent, fixed by the lead and entries), a ruff, an end play or a squeeze. Prefer a high chance (a 3-2 split about 68 percent; 4-3 about 62) to a single finesse; combine chances, trying first the one that costs nothing if it fails.
4. **Check entries and blockages** before cashing anything. Unblock honours from the hand with the short suit. Do not spend the only entry to dummy before the suit is ready.
5. **Trumps:** draw them when the opponents' trumps could ruff your winners; delay when you need dummy's trumps for ruffing or the side suits need entries.
6. **At IMPs choose safety.** If there is a line that makes the contract against any normal split at the cost of an overtrick, take it: in the suit, cash the honour that lets you finesse through the opponent who may hold the length, or lead twice towards your honours instead of cashing both tops. A safety play costs something in the good layout; a plain technical play does not.
7. **Count before you choose.** Count each opponent's original thirteen cards, not what remains: start from the trump split, add one more suit from each discard or show-out, then use the auction (a call that was or was not made) to place the rest. Once one hand is known, the other is too, and the board plays as if open. Count the chances for each suit plan and take the one that gives enough tricks, not merely the likeliest.
8. **Keep the dangerous opponent off lead.** If one defender is harmless (his lead helps you or cannot hurt), arrange that only he wins the lead: duck early, finesse through him, lose the trick to him. An opponent who may lead through your tenace is better left on lead than let in.
9. **Endings.** A throw-in needs the exits stripped first (cash side suits) and a lead into a tenace; a squeeze needs a defender who guards two suits, a card of yours that threatens both, and winners not yet cashed; a trump reduction brings your trumps down to the length of the opponent with four, so his top honours fall or are trapped. All three fail if winners were run early.

### 5.4 Defence

1. Use the four questions declarer uses, in "we" form: how many tricks do we need, how many can we cash, how can we build more, which plan? Count what is visible against the auction: your points plus dummy's plus declarer's shown range tells you how much partner can hold, and so whether to attack or wait. Ask: "How many tricks does declarer have, and where can I find the missing ones?"
2. Attack when dummy has a long side suit for discards; wait when declarer is short of tricks and a free trick would help him.
3. If you know what must happen, do it yourself (ruff and cash the switch) rather than ask partner to read a signal. Signals tell partner what to do next: attitude (do I like this suit?), count (how many cards do I hold?), and suit preference (which other suit?). Use the signal that partner needs at that moment.
4. Return partner's suit unless the dummy or auction shows something more urgent.

## 6. Superficial analysis and how to avoid it

- **Results thinking:** "it failed, so the bid was bad." Check the layout and the information then available.
- **Generic advice** ("bid more carefully"), or naming the card instead of the reason. Give one concrete check tied to the board.
- **Blaming the last error**, or points-only verdicts. A 50 percent line that lost is not a mistake; ignoring a better line is.

## 7. Shape of an analysis

Result and IMP cost, first real error and category, why, one question for next time. Use the actual cards and calls; say when it was luck; mark uncertainty.

## 8. Worked diagnosis (invented board, as a model of the method)

South opens one heart (five hearts, doubleton spade); North has three hearts, three small spades; 26 points. The pair bids three no-trump. West holds six strong spades and leads one; three no-trump fails and four hearts would have made.

- Par is four hearts; the gap is about 10 IMPs. The lead and split are luck; the choice of denomination is the decision: neither hand stopped spades and the 5-3 fit was known from the first call. That is unsound at the time, not hindsight.
- First real error: bidding no-trump without naming a spade stopper (category: evaluation plus information; resource: control). Why: a habit of treating 26 points as "game in no-trump" and no agreed way to ask.
- Counterfactual: four hearts loses two spades and ruffs the rest. Correction as a question: "who stops each suit the opponents have not bid?" Fairness: a different lead might have let three no-trump make, so the error is needless risk, not a certain loss.
