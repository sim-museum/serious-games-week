# Playing together: one way for all seven games (draft, 2026-11-30)

PO 2026-11-30: the Thanksgiving test (Vancouver Ultimate over Tailscale) connected, but "it wasn't intuitive for my
family members to get connected, and once connected it wasn't clear how to choose and control a player."
Goal: the same steps, words, keys and cues in every game, so that learning one teaches all seven.
Users are family members, not developers: nothing may need an environment variable, a terminal or a typed port.

## 1. Connecting: the suite's lobby, before the game starts
The week window gets one button per game. Pressing it opens the **same lobby for every game** (sgwplay's
`Lobby`, today used inside the four Qt games). It asks three things, always in this order:

1. **Who is playing here?** Your name. Then "press A on your pad to join" for anyone else at this computer;
   each pad that presses A gets the next free place and its colour. The keyboard player is always place 1.
2. **With whom?**
   - **Just us, here** (no network),
   - **Host a game**: the lobby shows, in large type, what to read out to the others:
     "Join <name>'s game at **192.168.1.20**" (LAN) and "**100.64.0.7**" (Tailscale), and fills the
     places as they join, with their names,
   - **Join a game**: a list of the games already hosted on this network (found automatically), each line
     "Kramnik chess, hosted by Dan, 1 place free"; or a box for the address the host read out
     (needed over Tailscale). A wrong address, a different version, a full game: said in plain words.
3. **Who plays what?** The places (seats, teams, cars, aircraft) with the name in each; the host can move
   people and give empty places to the computer. **Start** is the host's; the others see "waiting for Dan to start".

The lobby then starts the game with the plan already made (`SGW_PLAN`; for Vancouver Ultimate, the racer and Battle of
Britain the launcher translates it into their own settings). In-game menus that duplicate this go away or open the
same lobby.

## 2. In the game: "you are" and "your controls", the same everywhere
- **At the start**, for 8 seconds: a card in your colour: "**You are: Black** (Kramnik chess)" / "**You are: #7, the
  light team**" / "**You are: the Lotus 49, car 2**" / "**You are: Red 2, 610 Squadron**", and under it **your
  controls**, for the device you play with (keyboard or pad), drawn the same way in every game.
- **Always**: a small label in your colour at the top of your view: your name and what you play. In team games,
  every player's marker carries their name and colour; your own is the brightest.
- **The same keys in every game:**

  | | Keyboard | Pad |
  |---|---|---|
  | Your controls card (show / hide) | F1 | View (Back) |
  | Who is playing (players, places, connection) | Tab (hold) | hold LB+RB |
  | Game menu: leave, settings | Esc | Menu (Start) |
  | Chat / say something | Enter | |

  Game-specific controls are listed on the controls card; they do not reuse these keys.

## 3. Leaving and losing a connection
- Leaving says so to everyone ("Ann left; the computer plays White"), in every game.
- A dropped connection: "Lost Dan's game. Trying again..." for 30 s, then back to the lobby.
- Everyone runs the same build: the lobby refuses a different version and says what to do ("Dan has a newer version").

## 4. What each game needs (first pass)
| Game | Lobby today | Work |
|---|---|---|
| pokerIQ, bridgeIQ, Kramnik chess, KaTrain | sgwplay lobby inside the game | start from the suite lobby (SGW_PLAN); "you are" card + label; common keys |
| Vancouver Ultimate | ULTIMATE-71 local lobby; host/join by env or join.txt | suite lobby -> ULT_HOST / ULT_JOIN + seat; "you are #7, light team" card; controls card for keyboard and pads |
| julia racer | launcher's own host/join (JM_NET*) | suite lobby -> JM_NET*; car + colour card; controls card |
| Battle of Britain | in-game Multiplayer screens; join only with BOB_DPLAY_HOST, no discovery | suite lobby -> BOB_DPLAY_HOST + a beacon on the host's behalf; "you are" card in the game is the hard part |

## 5. Order of work
1. The suite lobby as the one way in, for the four Qt games (they already speak SGW_PLAN) plus the "you are" card and
   common keys, shared code in sgwplay.
2. Vancouver Ultimate (the game the family has played).
3. The racer, then Battle of Britain.
4. Then the PO's two-machine test with one AppImage on both.
