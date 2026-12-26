% Poker

# rules | Rules
Poker here is no-limit Texas hold'em: up to six players at one table, each with a stack of chips. You win chips by
having the best hand at the end, or by betting so that everyone else folds.

## rules.deal | The deal and the blinds
Each player gets two cards face down (hole cards). Before the cards, the two players left of the dealer button put in
the small blind and the big blind, so there is always something to win.

- The button moves one seat to the left after every hand.
- The blinds go up every 10 hands (a tournament structure).
- A player with no chips left is out; File > Buy More Chips puts you back in between hands.

## rules.streets | The four betting rounds
There are four rounds of betting (streets):

- Preflop: after the hole cards; the player left of the big blind acts first.
- Flop: three shared cards are dealt face up in the middle (the board).
- Turn: a fourth shared card.
- River: a fifth and last shared card.

On each street every player still in the hand may fold, check (when nothing has been bet), call (match the bet),
bet or raise. A street ends when everyone still in has put in the same amount.

## rules.actions | Fold, check, call, bet and raise
- Fold: give up the hand and the chips you put in.
- Check: pass the turn without betting (only when there is nothing to call).
- Call: put in as much as the last bet.
- Bet or raise: put in more; the others must call, raise again or fold.
- All in: put in every chip you have. You can win only as much from each player as you put in; the rest goes to a
  side pot for the others.

## rules.showdown | The showdown and the hand ranks
If two or more players are still in after the river, they show their cards. Each makes the best five-card hand from
their two cards and the five on the board. From the best down:

- Straight flush, four of a kind, full house, flush, straight.
- Three of a kind, two pair, one pair, high card.

Equal hands split the pot.

## rules.categories | Starting hand categories
A guide to which two cards are worth playing:

- Tier 1: AA, KK, QQ, JJ, AK: raise and re-raise from any seat.
- Tier 2: TT-99, AQ, AJs, KQs: raise; call a re-raise with care.
- Tier 3: 88-66, ATs-A2s, KJs, QJs, suited connectors: it depends on your seat.
- Tier 4: small pairs, weak suited hands: play them only when the price is right (hoping to hit three of a kind).
- Fold: unsuited low cards. Patience pays.

"s" means both cards of one suit (suited); "o" means two suits (offsuit).

# howto | How to play
Press N (or New Hand) to deal. When it is your turn the action buttons light up: Fold, Check, Call and Raise. The
computer players act on their own; the hand's log at the bottom says what everyone did.

## howto.hand | Playing a hand
- F folds, K checks, C calls, Space checks when it is free and calls when it is not.
- R or B opens the raise box: choose the amount, then Enter.
- With a pad: A checks or calls, X opens the raise box, LT folds; the D-pad frames a button and A presses it.
- The pot, the board and every stack are on the table; the player to act has a lit frame.

## howto.raise | The raise box
The raise box sets how much you bet or raise.

- Type the amount with the digits; Backspace rubs out one.
- Up or Right: one big blind more; Down or Left: one less. Page Up / Page Down: five big blinds.
- Home or M: the least raise; End or A: all in.
- The presets: Q T H W E P for 1/4, 1/3, 1/2, 2/3, 3/4 of the pot and the whole pot; F2 F3 F4 F5 F10 for 2, 3, 4, 5
  and 10 big blinds.
- Enter bets the amount, Esc cancels.

A large call or raise (more than half your stack) asks you to confirm it first.

## howto.between | Between hands
When a hand ends the winner is shown and the chips move. Press N or New Hand for the next hand, H for the Hand Summary
of the hand just played, or open a trainer from the Train menu.

## howto.watch | Watching after you fold
After you fold you may watch the rest of the hand with every card shown. Left and Right step back and on through the
streets; Close View (Esc) goes back to the table. Watching is for learning: you are out of the hand, so it is not an aid
and the Hand Summary does not list it.

## howto.concepts | Key ideas
- Rule of 4 and 2: your outs times 4 on the flop, times 2 on the turn, is roughly your chance in percent.
- Position is power: the button acts last with the most information and is the best seat.
- Aggression wins: a bet wins two ways, when the others fold or at the showdown.
- Big hand, big pot: with the best hand build the pot; with a middling hand keep it small.
- Against tight players: steal their blinds and believe their bets.
- Against loose players: bet for value again and again, and do not bluff.
- Against aggressive players: trap with strong hands and let them bluff.

## howto.train | Trainers
The Train menu has four short drills, each in its own window over the table:

- AKQ Toy Game: a three-card game that shows when to bet, bluff and call.
- Jam-or-Fold Trainer: push all in or fold from the small blind, heads-up.
- Indifference / Bluff-Frequency: how often a bet must be a bluff to make calling break even.
- MTT Bubble Drill: chips against prize money near the end of a tournament.

### howto.train.akq | AKQ Toy Game
A deck of three cards: ace, king and queen. You and the computer each get one. Bet or check; call or fold. Deal starts
a new round; the score keeps how you do against the best play.

### howto.train.jam | Jam-or-Fold Trainer
You are in the small blind, heads-up, with the stack shown. Push (all in) or fold; the trainer says whether the
equilibrium play agrees and shows the next hand.

### howto.train.indiff | Indifference / Bluff-Frequency
Move the two sliders: the size of the bet and how often it is a bluff. Find the bluff share that makes calling and
folding worth the same (pot / (pot + bet)).

### howto.train.mtt | MTT Bubble Drill
Four players are left and three are paid. A big stack pushes all in on you. Call or fold: a call that wins chips on
average may still lose prize money.

## howto.review | Reviews of your play
The Review menu looks back at the session:

- Variance / Edge / Bankroll: your results, how much luck there was, and the bankroll you need.
- Hand-class P&L: what each kind of starting hand won or lost (big blinds per 100 hands).
- Mindset Coach: a check of your mood; write a short note for the journal.
- Calibration score: how well your guesses of your chances matched what happened.
- Range narrowing: how each action of the last hand narrowed an opponent's possible hands.
- Tilt Anatomy: signs that losses changed how you play.

# screens | Screens
The table fills the window. The top bar has the aids (God Mode, Show Tells, Theory of Mind), Help, About, Prefs, Hand
Summary and New Hand; the menus (File, Network, Bots, View, Help, Train, Review) are above it.

## screens.table | The table
Six seats around an oval table: you sit at the top. Each seat shows the name, the stack, the bet in front of it and
the cards. The board and the pot are in the middle; the action buttons and the hand's log are at the bottom. The log
keeps the newest entry on show; the wheel over it, Page Up / Page Down and Home scroll back, End returns to the newest.

## screens.tom | The Theory of Mind view
Two boards of nine panes, laid out like the table: you at the top, seats 1 and 2 down the right, seats 3 and 4 up the
left, seat 5 top left. Each player keeps the same key on both boards.

- Board 1 (Table): each opponent's range grid and the headline of the read; your cards, made hand, outs and scare
  cards; the board, pot, equity and odds; your decision; odds and sizing.
- Board 2 (Reads): each opponent's whole read and betting history; your outs grid and commitment; every action of
  this hand and the range estimate; the advisor's whole script; the dashboard.
- Numpad 1-9 magnifies a pane (the same key, Esc or Numpad Enter returns). Numpad 0 switches the board.
- O changes the range estimate: weak, neutral, strong.

## screens.zoom | A magnified part of the window
Numpad 1-9 magnifies that ninth of the window (7 8 9 the top row, 1 2 3 the bottom). The arrows, the wheel or a drag
scroll it; the same key, Esc or Numpad Enter returns.

## screens.summary | The Hand Summary
What happened in the last hand, street by street: who bet what, the cards shown and who won.

- S opens the Stats view (the session's numbers); Esc goes back to the summary.
- P saves the match as a PDF; O opens its folder.
- X (in the Stats view) analyses the hand.
- Up / Down and Page Up / Page Down scroll; + and - change the text size.

## screens.history | The betting history
Y shows every bet of the opponent whose pane is magnified, hand by hand. Esc or Enter closes it.

## screens.menu | The game menu and the menus
Esc (with nothing else open) or the pad's Start opens the game menu: every command of every menu in one list. Type a
part of a name to find it; Up / Down choose, Enter runs it.

The menu bar opens with Alt and a heading's underlined letter (Alt+F File, Alt+N Network, Alt+B Bots, Alt+V View,
Alt+H Help, Alt+A Train, Alt+R Review); then the item's letter runs it.

## screens.dialogs | Boxes and windows
The trainers, the reviews, Save and Load, Buy More Chips, chat and About open as a box over the table.

- Enter: the box's first button (OK, Save, New game, Log now; About: Close).
- Esc: Cancel or Close.
- 1-9: a numbered button of a trainer or review.
- Left / Right: move between the buttons; Up / Down: change a slider.

## screens.files | Opening and saving games
Save Game (Ctrl+S) and Load Game (Ctrl+O) open the file browser on your Poker games folder. Up / Down choose a file,
Enter opens a folder or the file, Backspace goes up a folder; the places on the left are your folders and recent ones.
Saving over a file asks first (Enter or Y replaces it, Esc or N keeps it).

## screens.about | About Poker
Help > About shows the version, what the program does and where the session logs are kept. Enter or Esc closes it.

## screens.pass | Pass the screen
On a shared screen (several players at one window) each player's cards are hidden until they take the seat. The screen
says whose turn it is; that player presses A, Enter or clicks to see their cards. The cards hide again after acting.

# commands | Commands
What every key, button and click does, screen by screen: one topic for each screen below, then every key in one list
and every command of the window by place. Page 2 of this help draws the ones that work on the screen you are on.

# settings | Settings
Preferences (Prefs, Alt+P) and the View menu hold the settings; they are kept for the next time.

## settings.prefs | Preferences
- Use only the cards you can see: the Theory of Mind reads ignore hidden cards.
- Red diamonds and black clubs (four-colour deck off).
- Randomise the computer players at the start.
- A computer player for each seat (Left / Right changes it).
- Save the match PDF automatically.
- The seats at the table (2 to 6).

Up / Down choose a row, Space ticks it, Left / Right change a choice, Enter saves, Esc cancels.

## settings.bots | The computer players
Each seat has a computer player with a style: tight or loose, passive or aggressive. Bots > Reset Bots to Default
Lineup puts the first line-up back (between hands).

The adaptive opponent learns from the game: it tracks your style and changes its play, and its range estimates follow
how aggressive you have been. The log says whether its guesses matched the cards shown.

## settings.view | Text size and window
- Ctrl + / Ctrl - / Ctrl 0: larger, smaller and normal text (View menu too).
- F11: full screen and back; View > Window size steps through the sizes.

## settings.device | Keyboard or gamepad
Every command works from the keyboard, the mouse and a gamepad. The buttons show the keys of the device you used last.
Several players at one computer each use their own pad (or the keyboard) in their own window.

# aids | Aids
The three tick boxes at the top help you learn. God Mode and Show Tells are aids: they use cards and figures the other
players cannot see. Both go off at the end of every hand: turn one on again for the next hand if you want it. Nobody
is told during a hand who uses an aid; after the hand the Hand Summary and the match PDF say who had which one on, and
from which street. So even against a beginner, a good player has to allow for an opponent who might be seeing more.
The host may turn the aids off for the whole table. Theory of Mind is not an aid: it works only from what every player
can see, so nobody is told and the host's rule leaves it on. Watching the rest of a hand after you fold is not an aid
either (you are out of the hand); with no aid used the Hand Summary has no aids banner.

## aids.god | God Mode
Shows every player's hole cards. Use it to understand why the computer players act as they do.

## aids.tells | Show Tells
As if you could read body language: each player still in has a line from 0 to 100 % with a ring at how strong they
believe their hand is, worked out only from their own cards, the board and the betting (a computer player's ring is the
figure its own decisions use, mistakes and all). The tick marks what a random hand would have. Their habits (speed,
bet sizes) stand beside their name. It reads minds, not cards: it never shows who is really ahead, and two players can
both be wrong. After you fold, the watching view uses the same line and adds the dot: how strong each hand really is.

- Ring: what the player believes their chance to be.
- Tick: a random hand's chance against the players still in.
- The title: the price the pot offers you for a call.

## aids.tom | Theory of Mind
The study view: each opponent's possible hands (the range) on a grid, with advice for your decision. It reads only the
board, the betting and your own cards, as a careful player would: analytical play, not an aid, never shown to the others.

- Range estimate: Loose takes the opponents to be weaker (wider ranges), when you want to call more; Neutral follows
  each player's style; Tight takes them to be stronger, when facing aggression.

## aids.grid | The hand range grid
- Rows and columns are the ranks, ace to two.
- Above the diagonal: suited hands (AKs). On the diagonal: pairs (AA, KK). Below: offsuit hands (AKo).
- Brighter means more likely in the opponent's range.

## aids.odds | Pot odds, implied odds and board texture
- Pot odds: the call divided by (the pot plus the call); the plain price now.
- Implied odds: counts the bets you may win later too; what makes drawing hands worth a call.
- Green equity is a profitable call, red a losing one.
- A wet board (flush and straight draws possible) needs bigger bets to protect a hand; a dry board (unconnected, three
  suits) allows more bluffs and thin value bets.

# multiplayer | Multiplayer: Host and Join
Play with others at this computer or over the local network. One player hosts the table; the others join it. The
computer players fill the seats nobody takes.

## multiplayer.setup | Who is playing
Network > Host a game or Join a game first asks who plays: row 1 is you (your name and colour from last time are filled
in; your colour too when it is free: every player is given a colour nobody else has); "+ Add another player on this PC (not common)" adds a player here (a name, a game pad or the keyboard, a monitor; Remove takes it away again); "+ Players over the
network" adds one row with how many may join, on the local network or over Tailscale. Next goes on to Join or Host.

## multiplayer.host | Hosting a table
Host seats everyone on this PC and opens the network seats; choose the port and a password if you like, then Open the
lobby. With nobody over the network, Start deals at once.

## multiplayer.join | Joining a table
Join lists the tables on the local network and the addresses typed before; pick one or type the address. Everyone on
this PC joins together, each in a window of their own, and takes a free seat in the host's waiting room.

## multiplayer.room | The waiting room
Everyone who joined is listed with their seat and colour. The host starts the game (Enter) when all are ready; Esc
cancels (the host) or leaves the table (a guest).

## multiplayer.table | At a network table
The host deals and runs the computer players; each player sees their own cards. Enter opens the table chat. A new
hand starts when every player has voted for it (N or New Hand); the line at the top shows the votes.

- Network > Status says who is connected.
- Network > Disconnect leaves the table.
- The host's Network menu can turn the aids off for everyone.

## multiplayer.left | A player leaves
When a guest leaves, their hand is folded (their chips stay in the pot) and their seat opens for another player; the
table and the chat say who left. When the host leaves, the guests' game ends and the window says so.

## multiplayer.couch | Several players at one computer
Up to four people can play at one computer (add them on the Who is playing screen), each with a window and a monitor of their own, or on one shared screen
where the cards stay hidden until each player takes the seat. Each player's window takes only their own pad (or the
keyboard).

# reports | Reports and PDF
The game keeps a log of every session and can write the match as a PDF.

## reports.pdf | The match PDF
File > Save match PDF (Ctrl+E, or P in the Hand Summary) writes the match: the story of the session, the key hands
with diagrams and what each player did. File > Open match PDF folder shows where it went. Preferences can save it
automatically at the end.

## reports.save | Saving and loading a game
Ctrl+S saves the game (the stacks, the hand number and the bots) to a file; Ctrl+O loads one. Not during a network
game.

## reports.logs | Session logs
Each session writes a log file (poker_log_*.txt); Help > About says in which folder.

# troubleshooting | Troubleshooting
If something does not answer, these are the usual reasons.

## troubleshooting.keys | Keys do nothing
- A box may be open over the table: Esc closes it.
- With several players at one computer, a window whose player uses a pad takes no keys; use that player's pad.
- The action keys work only on your turn; New Hand only between hands.

## troubleshooting.pad | The gamepad does nothing
- Plug the pad in before you start, or press a button on it in the lobby.
- Each window takes only its own player's pad.
- R3 opens the point grid on your screen to reach any button: the D-pad chooses a square, A shows its points, the D-pad chooses one, A clicks; L3 gives a finer grid; B goes back one level. The sticks are not used.

## troubleshooting.network | Cannot see or join a table
- The host must start hosting first; both computers must be on the same local network.
- Type the host's address if the table is not listed.
- A password, if the host set one, must match.

## troubleshooting.chips | Out of chips
When your stack is empty the game is over for you: File > Buy More Chips (between hands), or File > New Game.

@context start | The table before the first hand -> howto
The table is set and nobody has cards yet. You sit at the top; the computer players sit around the table with their
stacks.

- Press N or New Hand to deal the first hand.
- The tick boxes at the top turn on the learning aids; Prefs sets up the seats.
- Esc opens the game menu with every command.

@context table.turn | Your turn -> howto.hand
It is your turn to act: the action buttons are lit and the advisor's line says what it would do.

- F fold, K check, C call, Space check or call, R or B raise (the raise box opens).
- The pot, your cards and the board are in the middle; the tick boxes at the top show more.
- H opens the Hand Summary, T the Theory of Mind view.

@context table.wait | Waiting for the others -> howto.hand
A hand is on and another player is acting. The lit frame shows who; the hand's log at the bottom says what each did.

- Your action keys wake up when it is your turn.
- Meanwhile the aids, the Theory of Mind view (T) and the summaries work as usual.

@context table.between | Between hands -> howto.between
The hand is over: the winner is shown and the chips have moved.

- N or New Hand deals the next hand.
- H opens the Hand Summary of the hand just played.
- The Train and Review menus open the trainers and the reviews of your play.

@context watch | Watching the hand after you folded -> howto.watch
You folded and watch the rest of the hand with every card shown.

- Left / Right: the previous and next street.
- Esc or Close View: back to the table.

@context tom | The Theory of Mind view -> screens.tom
The study view: each opponent's possible hands and the advice for your decision, on two boards of nine panes.

- Alt+1 / Alt+2 (or Left / Right, or 0): the other board.
- Numpad 1-9 magnifies a pane; O changes the range estimate.
- T or Esc goes back to the table. The action keys still work.

@context zoom | A magnified part of the window -> screens.zoom
One ninth of the window (or a pane of the Theory of Mind view) is magnified to fill it.

- The arrows, Page Up / Page Down, the wheel or a drag scroll it.
- The same numpad key, Esc or Numpad Enter goes back.

@context raise | The raise box -> howto.raise
Choose how much to bet or raise, then Enter.

- Type the amount, or step it: Up / Down one big blind, Page Up / Page Down five.
- Home or M the least, End or A all in; Q T H W E P the pot presets, F2 to F10 the big-blind presets.
- Esc cancels and goes back to the table.

@context confirm | Confirm a large bet -> howto.raise
This call or raise puts in more than half your stack. The box asks whether you mean it.

- Enter goes ahead; Esc goes back to choose again.

@context over | The game is over -> troubleshooting.chips
You have no chips left (or the table has a winner). The box says what happened.

- Enter: a new game.
- Esc: close the box and look at the table; File > Buy More Chips puts you back in.

@context summary | The Hand Summary -> screens.summary
The last hand, street by street: every bet, the cards shown and who won.

- S the Stats view, P save the match PDF, O open its folder, N a new hand.
- Up / Down and Page Up / Page Down scroll; + and - change the text size.
- Esc or Enter closes it.

@context summary.stats | The Stats view -> screens.summary
The session's numbers: hands played, how often you put money in and raised, your results and the opponents' styles.

- X analyses the hand.
- Up / Down and Page Up / Page Down scroll; + and - change the text size.
- Esc goes back to the Hand Summary.

@context history | The betting history -> screens.history
Every bet of one opponent, hand by hand, to see how they play.

- Esc or Enter closes it.

@context prefs | Preferences -> settings.prefs
The table's settings: which cards the reads use, the card colours, the computer players and the seats.

- Up / Down choose a row, Space ticks it, Left / Right change a seat's player or the number of seats.
- Enter saves, Esc cancels.

@context menu | The game menu -> screens.menu
Every command of every menu in one list.

- Type a part of a command's name to find it.
- Up / Down choose, Enter runs it, Esc closes the menu.

@context files | Choosing a file -> screens.files
The file browser: pick the game to load, or the name and folder to save to.

- Up / Down choose, Enter opens the folder or takes the file, Backspace goes up.
- Esc cancels.

@context file | Save or load a game -> reports.save
The Save or Load box: the file's path and what happened. In a network game it says why saving is not possible now.

- Enter: the box's button; Esc closes it.

@context buy | Buy more chips -> rules.deal
Add chips to your stack, at the price the box shows for the blinds now. During a hand it waits until the hand is over.

- Enter buys; Esc closes the box.

@context chat | Table chat -> multiplayer.table
The chat of a network table: everyone at the table sees what you write.

- Type a line and press Enter to send it; Esc closes the chat.

@context about | About Poker -> screens.about
The version of the game, what it does, and the folder of the session logs.

- Enter or Esc closes it.

@context helpbox | The guide window -> howto
The game's guide: the aids, the keys, the Theory of Mind view and key ideas, then every command and its keys.

- Enter or Esc closes it; the wheel scrolls. The same texts are in this help's tree.

@context train.akq | AKQ Toy Game -> howto.train.akq
A three-card game (ace, king, queen) that shows when to bet, bluff, call and fold against the best play.

- Deal starts a round; Bet / Check and Call / Fold are the numbered buttons (1-9).
- Esc closes the trainer.

@context train.jam | Jam-or-Fold Trainer -> howto.train.jam
Heads-up in the small blind with the stack shown: push all in or fold?

- Push and Fold are buttons 1 and 2; the verdict shows, then the next hand.
- Esc closes the trainer.

@context train.indiff | Indifference / Bluff-Frequency -> howto.train.indiff
Two sliders: the bet's size and how often it is a bluff. Find where calling and folding are worth the same.

- Up / Down change the slider; Esc closes.

@context train.mtt | MTT Bubble Drill -> howto.train.mtt
Near the money in a tournament, a big stack pushes on you. Call or fold, and see chips against prize money.

- CALL and FOLD are the numbered buttons; Esc closes.

@context review.variance | Variance, edge and bankroll -> howto.review
Your results this session, how much was luck, and the bankroll your game needs.

- Enter: the first button; Left / Right choose a button; Up / Down change a number; Esc closes.

@context review.handclass | Hand-class results -> howto.review
What each kind of starting hand won or lost, in big blinds per 100 hands.

- Enter or Esc closes it; the wheel scrolls.

@context review.mindset | Mindset Coach -> howto.review
A look at your mood and focus. Set how you feel and write a short note for the journal.

- Up / Down change the mood; Enter logs it now; Esc closes.

@context review.calibration | Calibration score -> howto.review
How well your guesses of your chances matched what happened.

- Enter or Esc closes it; the wheel scrolls.

@context review.range | Range narrowing -> howto.review
Each action of the last hand and how it narrowed an opponent's possible hands.

- Enter or Esc closes it; the wheel scrolls.

@context review.tilt | Tilt Anatomy -> howto.review
Signs that losses changed your play: faster decisions, looser calls, bigger bets.

- Enter or Esc closes it; the wheel scrolls.

@context lobby | The lobby -> multiplayer.setup
First who plays: you, the players at this computer (names, colours, devices) and how many may join over the network;
then Join or Host.

- Up / Down choose a row, Left / Right change it, Enter goes on, Esc cancels; Back returns to the players.
- A pad's Y types the name on the letter board; B on a row takes that row away.

@context room | The waiting room -> multiplayer.room
The players who joined, with their seats and colours. The game starts when the host says so.

- Enter: Start Game (the host).
- Esc: cancel the table (the host) or leave it.

@context net | At a network table -> multiplayer.table
You play with others over the network. The host deals; each player sees their own cards and acts in turn.

- The action keys work on your turn as at any table.
- Enter opens the chat. New Hand is a vote: the hand starts when everyone has voted.
- Who used an aid (God Mode, Show Tells) is told only after the hand, in the Hand Summary.

@context left | A player left -> multiplayer.left
A player left the table. Their hand was folded and their seat is open again (or the computer plays it). If the host
left, this game is over; join another table or play alone.

- The game goes on: N or New Hand for the next hand.
- Network > Host or Join starts a new network game.

@context pass | Pass the screen -> screens.pass
A shared screen: the cards are hidden until the next player takes the seat.

- That player presses Enter (or A, or clicks) to see their cards.

@context analog | The table camera (real cards) -> screens.table
A real table and cards under a camera: the game reads the cards it sees. Its window shows the table; this window waits
behind it.

- The pad works the table camera's window while it is open.
- Close the analog window to come back here.
