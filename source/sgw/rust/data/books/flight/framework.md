# Air combat: how to think about a fight (framework for post-flight analysis)

Audience of the analysis: a keen amateur flying dogfights, scrambles and bomber interceptions in a Battle of Britain sim, and (lighter) jet duels in a Korean-war sim. The analyst is given facts from a replay (aircraft, who had altitude/energy/position at each merge, turn fights, shots, rounds, tactics, telemetry). This file teaches how to turn those facts into causes.

## 1. First principles: what an air fight trades in

1. **Energy is the currency.** Total energy is speed plus height (a rough conversion: 300 mph is worth about 3,000 ft of height; 400 mph about 5,300 ft; 200 mph about 1,300 ft). Every hard turn, every climb and every drag-heavy manoeuvre spends it; only engine power and descent add it. The fighter with more energy chooses when to fight, where to fight and whether to leave.
2. **Position is what energy buys.** A shot needs the nose pointed at the target, at a usable range, in nearly the same plane of motion. Energy is converted into nose position by turning. Spending energy for position is right only when it ends in a shot or in survival; spending it for a turn that does not end the fight is a loan at a high interest rate.
3. **Seeing first decides most fights.** Most victims never see the attacker before the first hits. The side that sees first picks the geometry, so awareness is the first resource, before energy.
4. **The aircraft sets the game; the pilot plays within it.** Each type has a preferred fight: the vertical (climb, dive and zoom, with a fast, heavy or high-powered aircraft) or the horizontal (tight turns, low wing loading, good low-speed handling). The first real question about any fight is whether each pilot fought in the arena his aircraft favours.
5. **Guns are short-range, brief and unforgiving.** Bullets are slow and spread out with range; the target moves while they fly. Hits need lead, range and matching plane of motion at once, for a short window. Ammunition lasts seconds of fire: roughly 15 s for an eight-gun British fighter of 1940, about 7 s for the German wing cannon, about 5 to 6 s for the heavy MiG-15 battery. The kill is about 85 percent manoeuvring into position, 10 percent laying the sight, 5 percent firing; most missed kills come from starting the last two before the first is solved, and the successful shots were taken at close range (hundreds of feet), not at the long range where most rounds were wasted.
6. **One pilot cannot watch everything.** Attention is limited; a pair or a four-ship exists to multiply eyes and to make one side's attack another's cover. Mutual support is lost the moment the wingman is not where the leader needs him.
7. **Fuel and time are a hidden third clock.** Defenders fight near home and at the start of their fuel; attackers fight at the end of theirs. A fight that costs two minutes of combat power can decide whether a pilot gets home.
8. **The pair is the fighting unit, and the initiative belongs to whoever is not tied.** A pair (leader and wingman) is the smallest team that can both attack and be covered; most fights end with the survivors returning as pairs. A force tied to a task (close escort, a fixed patrol line, a big formation that must assemble) has handed the initiative to the enemy, who picks the time and place; the German fighters in 1940 and the American sweeps in Korea both learned this. The enemy's aim matters too: often it is not to kill the fighter but to stop the bombers or to wait for the fuel limit.
9. **At campaign scale the resources are different:** warning time, command and control, serviceable airfields, trained pilots and aircraft supply. A battle can be won while many single fights are lost, and the reverse.

## 2. Root-cause method

1. **Fix the outcome and the stake.** Kill, loss, damage, escape, bomber got through, aborted, ran out of fuel. Say which.
2. **Rebuild the timeline from the first merge, not from the last shot.** For each phase note: who saw whom first, energy state of both, angle-off and range, who held the initiative.
3. **Find the first decision that changed the balance.** Typical forms: engaging from lower and slower than the opponent; turning when one should have extended; losing sight; leaving the wingman; chasing a kill into the enemy's cover; starting a turn fight in the wrong aircraft. The visible last error (the dive that did not recover, the stall) is usually the third or fourth link.
4. **Separate decision from execution from luck.** Was the choice wrong, or was the right choice flown badly (too hard a pull, wrong timing, too long a burst)? Was the outcome helped or hurt by chance (a lucky single hit, a jam, an unseen third aircraft)? Judge the decision by what was knowable at the time.
5. **Name the cause category** (section 3) and ask the next why until the answer is a habit, a missing piece of knowledge or a misjudged resource, not another event.
6. **Test the cause against counter-facts.** If this was the cause, what else must have been true (speed trace, altitude, rounds fired)? If the telemetry disagrees, the cause is wrong.
7. **End with one fix** the player can practise in the next fight, tied to a trigger ("when I am below the enemy at the merge, I ...").

## 3. Cause categories and diagnostic questions

- **Awareness.** When did the player first see each opponent (or the attacker)? Were the high and rear sectors checked? Did a gap in looking precede the loss? Was the wingman in view?
- **Energy.** Speed and height at each merge versus the opponent. Did a turn spend more energy than it gained in angle? Was the speed below the speed of best turning when the fight began? Was energy rebuilt or burned further?
- **Geometry.** Angle-off, aspect, range and closure at the pass. Lead, pure or lag pursuit? Did the player overshoot, or sit outside the opponent's turn circle? One-circle or two-circle fight, and who had the better radius or rate?
- **Aircraft-fight match.** Is the player flying his aircraft's best fight, or the opponent's? Where was the opponent's weakness (carburettor cut under negative load, poor roll at speed, stall tendency, short endurance)?
- **Gunnery.** Range at opening fire, lead, plane of motion, burst length, rounds fired per hit, ammunition left. Was it a bad aim or a bad firing position?
- **Formation and teamwork.** Was the pair intact? Who covered whom? Did the leader's manoeuvre allow the wingman to follow? Was a lone aircraft picked off?
- **Decision to engage / disengage.** Was there an exit while energy still existed? Did the player chase a damaged enemy low and slow? Was fuel considered?
- **Mission and discipline.** Was the objective (bombers, escort, scramble) served? Was the player pulled off by a bait? Did he break formation for a kill?
- **Force employment.** Was the fighter force free or tied (close escort, fixed patrol, big assembly)? Was it seen by radar or lookouts before it arrived? Did the enemy choose the moment (the sun, the fuel limit of the patrol, a decoy)? Was a big formation worth its assembly time and fuel?
- **Command and control (campaign scale).** Was warning used, were squadrons held back or sent early, was the right target prioritised?
- **Psychology / fixation.** Tunnel vision on one target, refusal to give up a lost position, panic pulling that stalls the aircraft.

## 4. Symptom to likely root cause

| Facts look like | Test these causes | Evidence that confirms |
|---|---|---|
| Shot down from behind with no defensive manoeuvre | Not seen; fixation; wingman absent | No rear check, no break before first hits; player's gaze (or nose) on another target |
| Won the first pass, lost the fight | Turned instead of extending; energy spent on the second pull | Speed falling through the turn; enemy gaining height at the exit |
| Long turning fight, both slow, ended in a stall or spin | Pulled hard below turning speed; no exit chosen earlier | Speed trace under the minimum for the aircraft; high g at low speed |
| Many rounds fired, few hits | Range too long; no lead; wrong plane of motion; bursts too long | Rounds per hit ratio; firing started at long range with deflection |
| Rounds per hit good but target survived | Too few hits in the vital zone; target type tough; ammunition limit | Short burst; bomber or armoured target; ran out of ammunition |
| Overshoot, the enemy now behind | Too much closure; wrong pursuit curve; no check of speed difference | Rapid range fall; throttle full; no climb or roll to bleed closure |
| Lost the wingman early | Leader turned too hard; wingman too far; no communication | Separation larger than a turning circle at the first turn |
| Climbing fight lost by the faster-climbing type | Pilot slowed into a turning fight; or climbed at the wrong speed | Speed at the merge near stall; opponent kept energy |
| Dived away and still shot | Dive was straight and predictable; opponent had speed margin | No weaving; opponent's speed higher at the pass |
| Bombers got through the interception | Wrong attack axis; fighters distracted by escorts; late scramble | Altitude of interceptors below bombers; escorts engaged first; scramble delay |
| Fuel exhaustion at the end | No bingo plan; chased low; combat power held too long | Minutes at high power; no disengage decision |
| Kill achieved at a cost (damage, loss of altitude) | Greedy firing from poor position; no escape | Firing at high angle-off; lost speed in the final pass |
| Ground impact in a dive or low turn | Target fixation; low energy; no floor | Altitude near zero at a pull; sink rate not checked |
| Escort or sweep lost the fight though the pilots flew well | Tied to the bombers; large formation seen early; assembly fuel spent; enemy chose the moment | Escort flew at bomber speed and height; time to the target short of fuel; enemy struck from the sun or when the patrol turned home |
| Gun empty while the target flew on | Long bursts; opened fire at long range; tracer or cannon load short | Seconds of fire used in the first pass; hits few; cannon drum gone before the second target |
| Fast, heavy-hitting jet shot at and missed | Lead too small for a slow-firing big gun; range too long; short supply | Few rounds fired in a wide pass; kills only at close, in-plane shots |
| Own side outnumbered at the merge | Poor positioning, late detection, split of forces | Interceptors in small groups against a larger enemy group; no concentration |

## 5. Situation frameworks

**The first merge (head-on or close pass).** Who has speed, who has height, who has lateral separation? Lateral separation is turning room; the fighter with more energy can use it. Question: did either player lose sight or angle at the pass?

**The bounce (attack from above).** Questions: how much height advantage, was the target seen, closing speed, firing from behind with a short burst and a zoom or dive-away, a second pass only if the enemy is not rising to meet it. A bounce is judged by what happens after the first pass: was there an exit that kept energy?

**The turn fight.** One circle (opposite turns): the smaller radius wins. Two circle (same direction): the higher turn rate wins. A sustained fight favours the aircraft with the lower wing loading and the lower speeds. If the player is in the wrong aircraft for it, the right move was to leave early by diving or climbing, not to out-pull.

**The defensive fight.** The defender needs: to see the attacker, to force overshoots by turning at the right moment (late and hard, into the attacker's path), to avoid straight dives, and to keep a way out (cloud, friend, ground, speed). An attacker closing fast is often best handled by a hard turn that makes him shoot from outside effective range, or overshoot.

**The pair and the four.** The pair (leader and wingman) shares watch duties: the leader looks forward and plans; the wingman guards the tail. Four aircraft are two pairs, spread wide enough that each sees the other pair's rear. Older three-aircraft vics put a tail-end aircraft where he can neither see nor be seen. Ask: did the formation survive the first contact?

**Bomber interception.** Attack axis (from ahead or above to cut the time in the defensive guns' field), where the escorts are, whether the fighters have height over the escorts, ammunition use against large and tough targets, and the time budget before fuel or reinforcement. Hitting the escort first can let bombers through; ignoring the escort can lose the interceptor.

**Escort and fighter-bomber.** Escorts need to stay with the strike, not chase. The attacker chooses the moment; the escort defends by being already in position and at speed. Fighter-bombers carry drag and weight and are not fit for a fight until the load is released; after release their best defence is speed and the nearest cover.

**Scramble and radar-directed fight.** The measure is warning time against climb time, not the fight itself. A scramble that meets the enemy below and slower than he is has been lost before the first shot. Look at the vectoring, the climb speed, the height reached at the contact.

**Disengage.** A disengage works if it is begun with speed and height, away from the opponent's strongest direction, and with a plan (home, friends, cloud). Disengaging at low energy with the enemy behind is just a delayed loss.

**Campaign view (Battle of Britain).** The defender's task is to survive, not to destroy the attacker: keep the fighters, the pilots, the control network and the airfields in working order, and force the attacker to pay a loss rate he cannot sustain. The attacker's task is to destroy the fighter force or to make it fight on his terms. Judge decisions by what they did to the resource that mattered. A change of target by the attacker that removes pressure from the fighter airfields helps the defender even if the new target is more painful.

**The enemy's way of fighting.** Before judging a decision, ask what the other side was trying to do and what its rules were: stop the bombers, wait for the fuel limit, draw the patrol off with a decoy, fight only from a sanctuary or only from height. A reaction that would be right against an enemy who fights to kill can be wrong against one who feints to make the escort drop its load or leave its post.

## 6. Anti-patterns (superficial analysis)

- Naming the last event (the stall, the collision) as the cause.
- Judging by outcome: a good decision with bad luck is not an error; a bad decision with luck is still an error.
- Generic advice ("check your six", "use your energy") not tied to a number from this fight.
- Praising aggression or condemning it without the energy and position facts.
- Blaming the aircraft without checking whether the player used its strength.
- Ignoring the second aircraft, the wingman or the escort.
- Treating a kill count as the quality of flying.
- Over-long lectures about manoeuvre names; use a name only to point to a cause.
- Hindsight about what was invisible to the player (a third aircraft out of view) as a failure of skill.

## 7. Tone and level

Write to a keen amateur: plain international English, concrete numbers from the replay (speed, height, range, rounds), one or two causes, one fix. Describe the fight as the pilot would have seen it, then explain why. Respect: the history behind the sim involved real deaths; keep descriptions of losses factual, never gleeful.
