# The board-log format `.sgw` (version 0.5)

The Bridge game writes a log of every finished board to `log-NNN.sgw` (in `~/sgw/Bridge` or the folder chosen in
Preferences). This is the game's own format: plain text that a person can read, and that the game reads back
exactly. It replaces the earlier `log-NNN.bdl` files. Those imitated an older format but carried a whole-deal code
that format does not have, so they were not compatible with it anyway.

The game reads `.sgw`, `.bdl` and `.pbn` files (File > Open Deal File, Match control's deal file, Previous Log Files).
The converter turns any of the three into any other (see "Converting" at the end).

The code is in `rust/biq_core/src/sgw.rs` (model, reader, writers, converters) and `rust/biq_core/src/board_log.rs` (the log
file of a run).

## The file

- UTF-8 text, lines end with a newline.
- The first line is `DOCTYPE: SGW 0.5`. A reader checks only the `DOCTYPE: SGW` part.
- A line that starts with `#` is a comment and is ignored. Every file starts with a short "How to read this file"
  comment.
- Then the file header, then one block per board. Each board block starts with a line of `=` signs.
- Indented lines (starting with a space) belong to the heading above them. Headings start in the first column.

Suits are written as symbols everywhere: `♠` spades, `♥` hearts, `♦` diamonds, `♣` clubs, `NT` notrump.
Cards are the suit, then the rank: `♠A`, `♥10`, `♣2` (a reader also accepts `T` for the ten, and the letters
`S H D C` for the suits). Calls are `1♣` to `7NT`, `Pass`, `X` (double) and `XX` (redouble).

## The file header

```
Description: log file from Dec/07/2026
Scoring: Teams, scored in IMPs

Agreements
  North-South system:  Precision
  North-South leads:   against a suit contract: the ace from ace-king, the king from king-queen, fourth best from length; against notrump: the ace from ace-king, fourth best from length
  North-South signals: attitude: a high card encourages; count: high-low shows an even number
  East-West system:    Precision
  East-West leads:     ...
  East-West signals:   ...
```

- `Scoring`: `Teams, scored in IMPs` or `Pairs, scored in matchpoints` (any other text is kept as it is).
- `Agreements`: each pair's bidding system by name, its opening leads and its defensive signals, in plain words. The
  game writes what it plays with (Preferences and the Lead / Signals dialogs). A file converted from an old `.bdl`
  log says "the game's own system (not named in the old file)" where that file had the short code `biq`, and gives
  the lead and signal codes of the old file in words when they are the game's defaults (otherwise it keeps them as
  "old file codes: ...").

## A board

```
================================================================================
Board 947
  Title: closed room: the computer at all four seats
  Room: Closed
  Dealer: South
  Vulnerable: East-West
  Deal code: xiRSEGKC15Lu9Zt
  North player: Computer
  East player: Computer
  South player: You
  West player: Computer
```

- `Board`: the board number.
- `Title`: free text about the board (optional).
- `Room`: `Open` or `Closed` when the board was played in two rooms (optional). The game writes `Open` for the table
  the person plays at when a closed room is played for comparison.
- `Dealer`: `North`, `East`, `South` or `West`.
- `Vulnerable`: `None`, `North-South`, `East-West` or `Both`.
- `Deal code`: the whole deal as one number (see "The deal code" below), or `-` when Preferences say not to write it.
- `<Seat> player`: who sat there, when known: a name from the score sheet or the network table, `You` for the person
  at this computer, `Computer` for a seat the computer played.

### Hands

```
Hands (high-card points after each seat)
                      North 10
                      ♠ A K J 10 7 2
                      ♥ -
                      ♦ 7 6 4 2
                      ♣ Q 10 9
  West 12                                 East 3
  ♠ 8 5 3                                 ♠ 9 6 4
  ...
                      South 15
                      ...
```

The hands as dealt, with the high-card points (ace 4, king 3, queen 2, jack 1) after each seat's name. `-` is a void.
On the West / East lines the first suit symbol starts West's holding and the second starts East's.

### Auction

```
Auction (* = alerted call)
  West    North   East    South
  -       -       -       1♥
  Pass    1♠      Pass    2♥*
  Pass    4♠      Pass    Pass
  Pass
  Notes on the calls (call number, seat, call: meaning)
    1. South 1♥: five or more hearts, 11-15 points
    5. South 2♥ (alert): six or more hearts, minimum
```

One row per round, columns West, North, East, South; `-` fills the places before the dealer. `*` marks an alerted
call. The notes give the meaning the game had for a call (the computer's calls carry one; a person's calls do not):
the number of the call in the auction (1 is the dealer's first call), the seat, the call, `(alert)` when it was
alerted, then the meaning. A board without a recorded auction (for example one converted from `.bdl`) has no Auction
section.

### Contract, play, result, score

```
Contract: 4♠ by North
  Dummy: South; opening lead: East

Play (cards in the order played; + marks the card that won the trick)
  Trick  Leader  Cards                 Winner  Declarer  Defence
      1  East    ♣6   ♣A+  ♣2   ♣9     South   1         0
      2  South   ♠Q+  ♠3   ♠2   ♠4     South   2         0
  ...
     11  South   ♦Q   ♦K+  ♦7   ♥9     West    10        1
  The last 2 tricks were claimed: declarer 12 in all, the defence 1.

Result: 12 tricks, 4♠ made with 2 overtricks
Score: North-South +480
```

- `Contract`: level, strain, `X` / `XX`, `by` the declarer; or `Contract: passed out`. The indented line under it is
  only for the reader.
- `Play`: one line per trick: its number, who led, the four cards in the order they were played (the leader's first),
  `+` after the card that won, the winner, and the running count of tricks for declarer's side and for the defence.
  When the play stopped early (a claim) a line says how many tricks were claimed.
- `Result`: declarer's tricks (the first number on the line is what a reader takes), then the result in words.
- `Score`: North-South's score for the board (`+480`, `-50`), by the duplicate scoring table.

### The coach's sections

```
Commentary
  Coach - Board 947, open room (your table): 4♠ by North, 12 tricks, N/S +480. ...

  The deal: N/S have 25 points, ...

Analysis
  ...

Verdict
  ...

Double dummy
  ...
```

Each section is a heading line (a word or two, no colon) and indented paragraphs; a blank line separates paragraphs.
The game uses `Commentary` (the coach's commentary), `Analysis`, `Verdict` and `Double dummy`; a reader keeps any other
label too. The game's own log does not write these sections yet: they come from annotated board files and from
conversions.

## The deal code

The deal code is the deal as one whole number, written in base 72. It is enough to deal the board again exactly.

**Digits.** The 72 digits, in order of value 0 to 71, are

```
0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz!@#$%^&*()
```

The first character is the most significant digit. (A reader also accepts older codes in base 62, `A-Z a-z 0-9`, and
in hexadecimal, when the base-72 reading is not a valid number.)

**Cards.** Each card has a number from 0 to 51: suit times 13 plus rank, with spades 0, hearts 1, diamonds 2,
clubs 3, and the ranks ace 0, king 1, queen 2, jack 3, ten 4, nine 5 ... two 12. So `♠A` is 0, `♠2` is 12, `♥A` is 13
and `♣2` is 51.

**The number.** Let C(n, k) be the binomial coefficient. North's hand is numbered among all 52 cards, then East's among
the 39 cards left, then South's among the 26 left; West has the rest:

```
number = (north_index * C(39,13) + east_index) * C(26,13) + south_index
```

A hand's index among the cards still available (`available`, in ascending card number) is found by giving each of its
13 cards its position `p` in `available` (0-based), sorting the positions to `p1 < p2 < ... < p13`, and adding
`C(p1,1) + C(p2,2) + ... + C(p13,13)`.

**Decoding.** Read the number from the base-72 digits. Then

```
south_index = number mod C(26,13)
east_index  = (number div C(26,13)) mod C(39,13)
north_index = (number div C(26,13)) div C(39,13)
```

and turn each index back into 13 positions, largest first: for k = 13 down to 1, take the largest position p
(p from n-1 down to k-1, n = cards available) with C(p, k) <= the remaining index, keep p, and subtract C(p, k).
Deal North's cards from the 52, take them away, deal East's from the 39 left, then South's from the 26 left; West
holds the last 13. The number is always less than C(52,13) * C(39,13) * C(26,13) (about 5.36 * 10^28).

The deal-number module of `biq_core` has both directions (`deal_id`, `parse_deal_number`, `number_to_deal`). When a file
has both the hand diagram and the deal code the reader takes the diagram; with only the code it decodes the code.

## Reading rules

- Unknown header lines and unknown indented lines are ignored, so a later version can add lines.
- A board must have its four hands (from the diagram or the deal code) to be played from the file. One with an
  auction is bid again when it is opened as a deal file; one without an auction is played from its contract.
- `Result` and `Score` are optional; without them the board is a deal only.

## Converting

The library API is `biq_core::sgw` (`parse_sgw`, `parse_bdl`, `parse_pbn`, `write_sgw`, `write_bdl`, `write_pbn`,
`convert_text`, `convert_file`, `held_by`). The command-line tool is the `sgw_convert` program of `biq_core`:

```
cargo run -p biq_core --bin sgw_convert -- INPUT OUTPUT [--force]   # formats by the extensions .sgw .bdl .pbn
cargo run -p biq_core --bin sgw_convert -- INPUT --to sgw|bdl|pbn    # OUTPUT is INPUT with the new extension
```

An existing output is replaced only with `--force`, and the input is never written.

In the game, File > Import a board log (.bdl, .pbn) turns a `.bdl` or `.pbn` file into `.sgw` (next to it, or where the
file browser is pointed; a file that is there is replaced only after a question, and the result can be opened at once),
and File > Export a board log (.bdl, .pbn) writes the current log, or another one chosen, as `.pbn` or `.bdl`.

**`.bdl` to `.sgw`.** The deal code, card block, contract, tricks (with the winner of each), result and score
(the old score is the declarer side's; `.sgw` gives North-South's) and the Commentary are kept; the lead and signal
codes are written in words. Calls and cards in the commentary are given suit symbols (`4S` becomes `4♠`, `c6` becomes
`♣6`). The old format wraps the commentary without blank lines, so a reader starts a new paragraph where a line starts
with a label (`The deal:`, `Bidding (...):`, `Lead:`, `Play:`, `Score:`, `Takeaways:`, `Why not ...?` and similar), or
where the line before it had room for the next word.

**`.sgw` to `.bdl`.** For the original program's viewer. The auction and the player names are dropped (the format has
no place for them). The room and title go into the `Deal-text` line (`Board #947 (closed room: ...)`). All the
coach's sections go into the one `Commentary` block, a section after the first named at its first paragraph
(`Analysis: ...`), so that reading the file back gives the sections again. Suit symbols in the text become letters.

**`.pbn` and `.sgw`.** Both ways, everything is kept. Standard tags: `Event` (the description), `Board`, `West`
`North` `East` `South` (players), `Dealer`, `Vulnerable`, `Deal`, `Scoring`, `Room`, `Description` (the title),
`BidSystemNS` / `BidSystemEW`, `Declarer`, `Contract`, `Result`, `Score` (`NS 480` or `EW 50`), `Auction` (with `=n=`
note references, `[Note "n:..."]`, and `!` after an alerted call) and `Play` (the PBN layout: one line per trick, the
cards in seat order from the opening leader). The deal code goes in `DealId`; a file without it gets the code worked
out from its deal. The leads and signals go in the first game's `LeadsNS`, `LeadsEW`, `SignalsNS`, `SignalsEW` tags.
Each paragraph of a section is one commentary block, `{Label: text}`, with `\S \H \D \C` for the suit symbols.

**Round trips.** `.sgw` to `.pbn` and back gives the same file. `.sgw` to `.bdl` and back gives the same file without
the auction and the player names. One limit: a suit symbol in commentary that is not part of a call or a card (a lone
`♠`) comes back from `.bdl` as a letter.
