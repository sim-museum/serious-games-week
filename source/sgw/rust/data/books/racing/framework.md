# Racing analysis framework (period motor-racing simulator, keen-amateur audience)

How to think when you are given laps, sector times, brake and tyre figures, lines and driver inputs. Use it to explain WHY time was lost, not only WHERE.

## 1. First principles

1. **Everything goes through four small patches of rubber.** Braking, turning and accelerating all draw on one grip budget per tyre. Using grip for one job leaves less for another. A driver is fast when the budget is spent fully, smoothly and in the right order, and slow when it is wasted or exceeded.
2. **Grip peaks at a small amount of slip.** A tyre gives most side force at a modest slip angle and most braking or drive force at a modest wheel slip (a locked wheel gives about a third less braking than one that is just short of locking, and sliding also scrubs speed). Below the peak grip is unused; past it the car is slower and hotter. The curve is flat near the peak: one example's last degree of slip gave about 5 percent more side force for much more heat. Squeal and smoke mean over-slip, not speed.
3. **Weight moves, and grip moves with it.** Braking loads the front, acceleration loads the rear, cornering loads the outside. Abrupt control inputs move load abruptly, the suspension overshoots, and grip dips for a moment. Smooth inputs keep the car settled and the full budget available.
4. **Time is made where speed is held for long, so the corner before a long straight matters most.** A small speed deficit at the end of a corner is carried the whole length of the following straight. Slow corners are usually matched by everyone; the big differences are in fast corners and in the braking zones with the largest speed loss.
5. **Lap time = distance and speed.** Sometimes a shorter path at a lower speed wins. Never judge a line by speed at one point; judge it by time over the whole connected section.
6. **Consistency comes first.** A driver who cannot repeat reference points cannot learn from any comparison, and cannot tell whether a change helped. Pace gained by risk that is not repeatable is not pace.
7. **Period cars add three constraints:** limited braking (drums fade with heat; name the fade type: green, pad, or fluid), narrow tyres with little reserve (cross-ply carcases, no downforce), and engines with power that arrives suddenly or only at high revs. These make smoothness, brake management and early planning even more valuable than in a modern car.

## 2. Root-cause method

1. **Fix the question.** Is it pace (the best lap), consistency (the spread of laps), race result, or a failure (spin, fade, tyre wear)? Do not mix them.
2. **Separate decision from outcome.** A lap lost to a traffic delay, a yellow flag or a one-off lock-up is not a technique fault. Ask whether the same loss appears on other laps.
3. **Find the first loss, not the biggest visible one.** Walk the lap in order. A cut in exit speed at corner A shows up as time all the way down the next straight and as a "late brake" at corner B. The first corner where a later input or speed differs is the first suspect.
4. **Locate in the corner phase.** Use this order: braking zone (start point, pedal level, release shape), turn-in and rotation, minimum-speed region, throttle pick-up, exit and following straight. State which phase carries the difference.
5. **Compare the right things.** Compare segment times between named points, not whole laps. Compare speed at the same distance, brake pedal and throttle traces against each other, and the distance travelled. Then ask: is the faster lap faster because of higher speed, or a shorter path, or earlier full throttle?
6. **Name the mechanism.** Say what the car did: front slid, rear stepped out, wheel locked, tyre overheated, engine at a poor rev, throttle lifted mid-corner. Then ask the next "why": why did the driver do this (a wrong reference point, fear, a wrong gear, fade, cold tyres, a car set-up trait)?
7. **Test the competing explanations.** Each symptom in section 4 has more than one cause. Name the evidence that would separate them (for example, throttle trace shape, steering trace, tyre temperatures, speed at the apex).
8. **Rank by lap-time value.** The fix worth a second is not the same as the fix worth a tenth. Give one or two priorities, each with a number, a place on the track and one thing to try next lap.
9. **Say what you cannot know.** If the data lacks pedal traces or tyre temperatures, say what is inferred and how sure you are.

## 3. Cause categories and diagnostic questions

- **Reference and line.** Were turn-in and apex at the same place each lap? Early turn-in leaves a tight arc late in the corner (extra steering needed after the apex); late turn-in leaves unused road at the exit. Did the driver treat linked corners as one section, or optimise each in isolation?
- **Braking.** Where did the pedal go on, how high did it peak, how steady was it, and how did it release? Brake too early and too light loses time everywhere; brake late but with a pedal that drops when downshifting loses it in the zone. Is the car over-slowed at turn-in?
- **Rotation and balance.** Did the car turn smoothly into a steady slide angle, or over-rotate (too much brake release, abrupt lift) or under-rotate (too much speed, front sliding)? Where did the steering angle have to be corrected?
- **Throttle.** Was power applied when the car was ready, then kept on? A very early throttle with much turning still to do causes understeer, then a lift, then a loss. An ideal pick-up is slightly later and then straight to full.
- **Gears and engine.** Was the gear right for the corner (wheelspin in a low gear, bogging in a high gear)? Were shifts quick and rev-matched? Did the driver lift enough on upshifts, or abuse the engine?
- **Tyres.** Were tyres in their working range (a tread-core reading under about 180 F means slow, over about 250 F means trouble, for a modern compound; period tyres lack a verified norm)? A pit reading is only a snapshot of the last load cycle. Do not demand even temperatures across the tread: a bias tyre is usually best a little hotter on the inside. Front and rear roughly equal suggests balance.
- **Brake thermal state.** Did stopping distance or pedal travel grow over a stint? Did the driver follow too close, starving the brakes of cooling air?
- **Car set-up.** Is the balance (understeer or oversteer) the cause, or the driver's technique? Set-up is the last explanation to reach for; check technique and tyres first.
- **Race context.** Traffic, a duel, a drafting run, a defensive line, low fuel versus full fuel.
- **Psychology and concentration.** Lap time that falls after an error, or a driver who tries harder everywhere after a slow lap ("red mist"), points to attention, not skill. Tension shows as sawing at the wheel and abrupt pedals.

## 4. Symptom -> likely root cause

| What the facts look like | Causes to test | Evidence that confirms |
|---|---|---|
| Slower lap loses most time in the minimum-speed region, not at the corner exit | Braking too early or too light; releasing the pedal too soon; over-slowing before turn-in | Brake point earlier in distance; pedal peaks lower or drops at the downshift; speed at turn-in lower than the reference |
| Exit speed almost the same but the following straight is slower | Late full throttle; slow upshift; a lift mid-corner | Throttle reaches 100 percent later; shift takes longer than the reference; a dip in the throttle trace |
| Throttle goes on earlier than the reference but exit is slower | Over-slowed entry; early power causing understeer and a lift | Lower speed at apex; steering unwinds later; throttle falls then rises again |
| Extra steering needed after the apex; car runs wide at the exit | Early turn-in or early apex; too much speed for the arc | Apex reached early; steering angle rises late in the corner |
| Road left at the exit; exit speed lower than potential | Turn-in too late or too cautious; throttle too timid | Line ends well inside the exit edge; throttle not full for a long time |
| Rear steps out on corner entry | Abrupt lift or abrupt brake release at turn-in; too much rear brake; downshift too late in the zone; entry too fast | Steering corrected fast the other way; brake trace falls sharply at turn-in; rear tyre hot |
| Front slides on entry and car runs wide | Entry speed too high; steering turned too quickly; front tyres overworked; too much front brake bias; trail-braking too long | Steering angle high with little turn; front temperatures high; brake still on at large steering angle |
| Wheelspin and slow exit from a slow corner | Gear too low; throttle applied too hard; narrow tyres in a powerful car | Rear speed above road speed; revs jump; a flat then late recovery in the speed trace |
| Lap times fall steadily over a stint with similar lines | Tyre wear or overheating; fuel not the cause (it helps) | Rising tyre temperatures or hot centre; falling minimum speeds in fast corners |
| Braking distances grow and the pedal feels longer or softer over a stint | Brake fade (friction material or fluid), poor cooling, hard late braking each lap, following another car closely | Same brake point gives higher speed at the corner; more pedal travel; the effect grows with each heavy stop |
| Front locks first and the car cannot turn | Brake bias too far forward; pedal too sudden; downhill or crest under braking | Front slip before rear; car goes straight at turn-in |
| Rear locks first and the car spins | Brake bias too far back; heavy downshift transferring drive to the rear wheels; braking while turning | Rear slip first; rotation on entry; the spin follows a gear change |
| Fast on some laps, slow on others, large spread | Inconsistent reference points; mood; traffic; mistakes then over-correction | Variation in brake and turn-in positions; best sectors on different laps |
| Best lap came at the start or end of a session, not mid-session | Over-driving in the middle (too much attempt); fatigue; patience at the end | Mid-session laps show more steering corrections and more wheel slip |
| Overtake gained on the straight but lost again at the next corner | Pass made too early, so the other car used the draft back; or an early-apex pass that gave the line back | Positions swap at consecutive braking zones; the passer exits slowly |
| A driver loses a lot of time after an off-track visit for a few corners | Dirty or unevenly heated tyres; lost confidence | Lower speeds in the next three to five corners, then recovery |

## 5. Situation frameworks

**A braking zone.** Ask: where did braking begin (distance to the turn-in point), how fast did the pedal rise (a short touch, then a firm smooth rise suits a car with soft tyres and drums), how steady was the peak, and how did it release? Reach full pedal quickly but without a stab (a stab bounces the front), hold it level, then release smoothly while the steering comes in. Some braking carried into the entry is normal; the question is how much. A later brake point is worth the risk only where a lot of speed is lost; there it also needs the most precise pedal. Judge early braking by the speed at turn-in: if it is lower than the exit allows, the driver gave away time and then felt "too slow", which tempts an early throttle.

**Corner entry to apex.** Is the car rotating smoothly to a steady angle, then held? Look for one clean steering motion rather than sawing. A late brake release or a lift too sudden makes the rear swing. Too much speed makes the front wash wide. If corrections appear, find which was the first.

**Exit and the following straight.** What is the speed at the point where the wheel is straight, and how quickly did the throttle reach full? A small speed gain at the exit of a corner before a long straight is worth far more than a large gain at an isolated slow corner. Note that exit speed in slow corners is often within a few miles per hour for fast and slow laps alike; the difference then comes from entry and from shifting.

**Compound or linked corners.** Treat them as one section. The driver may give up the first apex to set up the second, because the exit of the last corner decides the speed on the next straight. Compare total time from entry of the first to exit of the last, not the speed at each apex.

**Slow corners and hairpins.** The path length matters more than in fast corners: a tighter entry travels less distance and gets to power sooner, at the cost of a lower entry speed.

**Long fast corners.** Time can be won in the middle: an earlier, lighter braking phase that lets the driver return to power sooner and hold a tighter, shorter line may beat a late-braking, deep entry.

**Straights, drafting and passing.** Following closely gives a speed gain that grows with speed (most engine power at high speed goes to push air). The follower should leave some room entering the straight, build speed without lifting, and move out in time to pull alongside before the braking zone. Overtake under braking only with overlap established and a defined limit beyond which the driver will not brake. Passing too early on a straight gives the other car the draft back. A pass made at the corner entry is only secure if the passer returns to the correct line by the apex, because the car behind cannot accelerate before the car in front does.

**Defending.** One clear move is legitimate; weaving is not. A defender who blocks hard may hold one car back and be caught by others, losing more places than conceding one cleanly.

**A race or long stint.** Ask three questions: did tyre grip rise and fall as it should (cold start, working range, wear), did brakes stay consistent, and did the driver keep a repeatable pace? Fuel burn lightens the car and changes balance; heavy cars need earlier braking and a longer throttle build.

**Consistency versus pace.** Use the spread of lap times and sector times. A narrow spread with a slightly slower best lap is usually better than a fast best lap with large spread. Improvement first comes from repeating reference points; only then should the driver add speed by small steps (about one mile per hour at a time).

## 6. Period-car notes

- **Drum brakes.** They fade as heat builds (drum expansion, friction loss, vapour in the fluid), and they cool less well than discs. Expect pedal travel to grow and stopping distance to lengthen if the driver brakes hard and late every lap, brakes at the end of every short gap, or follows closely. Analysis should look at repeated heavy stops, not one stop. Good technique: start braking earlier and lighter than a modern car would, build pressure progressively, and use the engine for a little help.
- **Narrow cross-ply tyres, no downforce.** There is little reserve, the slide angle at the limit is large and the transition from grip to slide is gradual. Sudden throttle or brake inputs break grip. Cars were overpowered for their tyres, so partial throttle, short shifting and rolling the throttle gently are normal, not timid. [weak evidence for exact period figures; the principle is supported by several sources]
- **Narrow or peaky power.** Where power comes only at high revs, a low gear may bog; where torque is plentiful, a high gear is better to reduce wheelspin. Check that the gear chosen matches the car's useful rev range. [weak evidence]
- **Trail-braking.** One source holds that cars of this age should finish braking in a straight line; a technique guide says drivers have always trailed some brake into the corner, the wish being to ride the edge of the grip circle. Both can be right: without downforce, the rear is light and easily rotates, so trail-braking is risky for the amateur and valuable only in small amounts for tight corners.
- **Fuel load.** A full tank changes balance and braking distance.

## 7. Superficial analysis and how to avoid it

- **Naming the corner, not the cause.** "You lost time at the hairpin" is a location. Say "you braked 20 metres earlier and released the pedal at the downshift, so you entered 7 mph slower and lost 0.3 s".
- **Generic advice.** "Brake later" and "be smoother" are useless. Give the number, the place and the next-lap test.
- **Judging by the result.** A good result with luck, or a bad one with bad luck, hides the technique. Check pace and spread.
- **Blaming the car first.** Technique, tyres and brakes come before set-up.
- **Praising entry speed.** A higher entry speed that costs exit speed is a loss.
- **Ignoring the cost of the fix.** Braking later increases risk and fade; say so. Give at most two priorities.

## 8. Tone and level

Write for a keen amateur: plain international English, concrete and causal, using the facts given. Say what happened, why, what it cost, and one thing to try. Praise real strengths with evidence. Never lecture generally; every sentence should refer to the data.
