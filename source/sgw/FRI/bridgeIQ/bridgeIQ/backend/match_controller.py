# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
import copy
import threading
from typing import Optional, Dict, List
from dataclasses import dataclass

from PyQt6.QtCore import QThread, pyqtSignal, QEventLoop, QTimer

from .models import (
    BoardState, Seat, Bid, Card, Contract, Trick, Hand,
    BenTable, BenBoardRun, BenTeamsMatch
)
from .pavlicek import deal_to_number, format_deal_base72


class ClosedRoomWorker(QThread):

    finished = pyqtSignal(object)
    progress = pyqtSignal(str)
    error = pyqtSignal(str)

    def __init__(self, engine, board: BoardState, ns_system: str = "BEN-NN",
                 ew_system: str = "BEN-NN", parent=None):
        super().__init__(parent)
        self.engine = engine
        self.board = board
        self.ns_system = ns_system
        self.ew_system = ew_system
        self._stop_requested = False

    def stop(self):
        self._stop_requested = True

    def run(self):
        try:
            result = self._play_board()
            if not self._stop_requested:
                self.finished.emit(result)
        except Exception as e:
            self.error.emit(str(e))

    def _play_board(self) -> BenBoardRun:
        board = copy.deepcopy(self.board)

        original_hands = {}
        for seat, hand in board.hands.items():
            original_hands[seat] = Hand(cards=list(hand.cards))

        pavlicek_id = format_deal_base72(deal_to_number(original_hands))

        result = BenBoardRun(
            table=BenTable.CLOSED,
            board_number=board.board_number,
            pavlicek_id=pavlicek_id,
            original_hands=original_hands,
            ns_bidding_system=self.ns_system,
            ew_bidding_system=self.ew_system,
            vulnerability=board.vulnerability,
        )

        self.progress.emit("Closed Room: Bidding...")
        current_bidder = board.dealer
        consecutive_passes = 0
        first_bid_made = False

        bidder = self.engine
        side_bidders = None
        try:
            from .config import get_config_manager
            prefs = get_config_manager().config.preferences
            if getattr(prefs, 'bidding_engine', 'BEN') == 'native':
                from .native_bidder import NativeBiddingEngine
                from . import side_systems
                names = side_systems.set_from_prefs(prefs)
                side_bidders = {k: NativeBiddingEngine(system=v) for k, v in names.items()}
                bidder = side_bidders["NS"]
        except Exception:
            bidder = self.engine
            side_bidders = None

        while not self._stop_requested:
            if side_bidders is not None:
                bidder = side_bidders["NS" if current_bidder.is_ns() else "EW"]
            response = bidder.get_bid(board, current_bidder)
            bid = response.action

            board.auction.append(bid)
            result.auction.append(bid)

            if bid.is_pass:
                consecutive_passes += 1
                if consecutive_passes >= 4 and not first_bid_made:
                    result.played = True
                    result.ns_score = 0
                    result.ew_score = 0
                    return result
                if consecutive_passes >= 3 and first_bid_made:
                    break
            else:
                consecutive_passes = 0
                first_bid_made = True

            current_bidder = current_bidder.next()

        if self._stop_requested:
            return result

        contract = self._determine_contract(board)
        if contract is None:
            result.played = True
            return result

        board.contract = contract
        result.contract = contract

        self.progress.emit(f"Closed Room: Playing {contract.to_str()}...")

        declarer = contract.declarer
        dummy = declarer.partner()
        current_player = declarer.next()

        trump = contract.suit if contract.suit.value < 4 else None

        use_nopeek = True
        try:
            from .config import get_config_manager
            _prefs = get_config_manager().config.preferences
            use_nopeek = getattr(_prefs, 'use_nopeek_play', True)
            from . import bid_sim
            bid_sim.set_table_system_from_prefs(_prefs)
        except Exception:
            pass

        for trick_num in range(13):
            if self._stop_requested:
                break

            trick = Trick(leader=current_player)
            board.current_trick = trick

            for card_num in range(4):
                if self._stop_requested:
                    break

                trick_cards = trick.cards if trick.cards else []

                card = None
                if use_nopeek:
                    try:
                        from . import nopeek
                        card = nopeek.decide(board, current_player,
                                             list(trick_cards))
                    except Exception:
                        card = None
                if card is None:
                    if card_num == 0 and trick_num == 0:
                        response = self.engine.get_opening_lead(board)
                    else:
                        response = self.engine.get_mc_card_play(
                            board, current_player, trick_cards
                        )
                    card = response.action
                if card is None:
                    hand = board.hands.get(current_player)
                    if hand and hand.cards:
                        lead_suit = trick.cards[0].suit if trick.cards else None
                        if lead_suit:
                            suit_cards = [c for c in hand.cards if c.suit == lead_suit]
                            card = suit_cards[0] if suit_cards else hand.cards[0]
                        else:
                            card = hand.cards[0]

                if card:
                    board.hands[current_player].remove_card(card)
                    trick.add_card(card, trump)
                    current_player = current_player.next()

            if trick.is_complete():
                winner = trick.winner
                board.tricks.append(trick)
                result.tricks.append(trick)

                if winner.is_ns() == declarer.is_ns():
                    board.declarer_tricks += 1
                else:
                    board.defense_tricks += 1

                current_player = winner
                board.current_trick = None

        result.declarer_tricks = board.declarer_tricks
        vulnerable = board.vulnerability.is_vulnerable(declarer)
        score = self.engine.calculate_score(contract, board.declarer_tricks, vulnerable)

        if declarer.is_ns():
            result.ns_score = score
            result.ew_score = -score
        else:
            result.ns_score = -score
            result.ew_score = score

        result.played = True
        return result

    def _determine_contract(self, board: BoardState) -> Optional[Contract]:
        auction = board.auction
        if not auction:
            return None

        level = 0
        suit = None
        declarer = None
        doubled = False
        redoubled = False

        for i, bid in enumerate(auction):
            if not bid.is_pass and not bid.is_double and not bid.is_redouble:
                level = bid.level
                suit = bid.suit
                bidder_seat = Seat((board.dealer.value + i) % 4)

                side_ns = bidder_seat.is_ns()
                for j, b in enumerate(auction[:i+1]):
                    if not b.is_pass and not b.is_double and not b.is_redouble:
                        if b.suit == suit:
                            b_seat = Seat((board.dealer.value + j) % 4)
                            if b_seat.is_ns() == side_ns:
                                declarer = b_seat
                                break
                doubled = False
                redoubled = False
            elif bid.is_double:
                doubled = True
                redoubled = False
            elif bid.is_redouble:
                redoubled = True

        if level == 0 or declarer is None:
            return None

        return Contract(
            level=level,
            suit=suit,
            doubled=doubled,
            redoubled=redoubled,
            declarer=declarer
        )


class TeamsMatchController:

    def __init__(self, engine, match: BenTeamsMatch):
        self.engine = engine
        self.match = match
        self._workers: Dict[int, 'ClosedRoomWorker'] = {}
        self._closed_room_callbacks: Dict[int, callable] = {}
        self._runs_lock = threading.RLock()

    def start_board(self, board_num: int, board: BoardState) -> BenBoardRun:
        original_hands = {}
        for seat, hand in board.hands.items():
            original_hands[seat] = Hand(cards=list(hand.cards))

        pavlicek_id = format_deal_base72(deal_to_number(original_hands))

        open_run = BenBoardRun(
            table=BenTable.OPEN,
            board_number=board_num,
            pavlicek_id=pavlicek_id,
            original_hands=original_hands,
            ns_bidding_system=self.match.ns_bidding_system,
            ew_bidding_system=self.match.ew_bidding_system,
            vulnerability=getattr(board, "vulnerability", None),
        )

        if board_num not in self.match.board_runs:
            self.match.board_runs[board_num] = {}
        self.match.board_runs[board_num][BenTable.OPEN] = open_run

        return open_run

    def complete_open_room(self, board_num: int, board: BoardState):
        if board_num not in self.match.board_runs:
            return

        open_run = self.match.board_runs[board_num].get(BenTable.OPEN)
        if not open_run:
            return

        open_run.auction = list(board.auction)
        open_run.tricks = list(board.tricks)
        open_run.contract = board.contract
        open_run.declarer_tricks = board.declarer_tricks

        if board.contract:
            vulnerable = board.vulnerability.is_vulnerable(board.contract.declarer)
            score = self.engine.calculate_score(
                board.contract, board.declarer_tricks, vulnerable
            )
            if board.contract.declarer.is_ns():
                open_run.ns_score = score
                open_run.ew_score = -score
            else:
                open_run.ns_score = -score
                open_run.ew_score = score
        else:
            open_run.ns_score = 0
            open_run.ew_score = 0

        open_run.played = True

    @property
    def closed_room_worker(self):
        with self._runs_lock:
            for w in reversed(list(self._workers.values())):
                if w.isRunning():
                    return w
            return None

    def start_closed_room_async(self, board_num: int, callback: callable = None):
        with self._runs_lock:
            if board_num not in self.match.board_runs:
                return
            open_run = self.match.board_runs[board_num].get(BenTable.OPEN)
            if not open_run:
                return

            existing = self._workers.get(board_num)
            if existing is not None and existing.isRunning():
                if callback is not None:
                    chain = self._closed_room_callbacks.get(board_num)
                    if chain is None:
                        self._closed_room_callbacks[board_num] = callback
                    else:
                        def _both(result, a=chain, b=callback):
                            try:
                                a(result)
                            except Exception:
                                pass
                            try:
                                b(result)
                            except Exception:
                                pass
                        self._closed_room_callbacks[board_num] = _both
                return

        from .models import BoardState
        board = BoardState(
            board_number=board_num,
            hands=copy.deepcopy(open_run.original_hands)
        )
        dealer, vuln = BoardState._board_dealer_vuln(board_num)
        board.dealer = dealer
        board.vulnerability = vuln

        if callback:
            self._closed_room_callbacks[board_num] = callback

        worker = ClosedRoomWorker(
            self.engine, board,
            self.match.ns_bidding_system,
            self.match.ew_bidding_system,
        )
        with self._runs_lock:
            self._workers[board_num] = worker
        worker.finished.connect(
            lambda result, bn=board_num: self._on_closed_room_complete(
                bn, result)
        )
        worker.error.connect(
            lambda _msg, bn=board_num: self._on_closed_room_error(bn))
        worker.start()

    def _on_closed_room_complete(self, board_num: int, result: BenBoardRun):
        with self._runs_lock:
            if board_num not in self.match.board_runs:
                self.match.board_runs[board_num] = {}
            self.match.board_runs[board_num][BenTable.CLOSED] = result
            callback = self._closed_room_callbacks.pop(board_num, None)
            self._workers.pop(board_num, None)
        if callback:
            try:
                callback(result)
            except Exception:
                pass

    def _on_closed_room_error(self, board_num: int):
        with self._runs_lock:
            self._workers.pop(board_num, None)
            self._closed_room_callbacks.pop(board_num, None)

    def wait_for_closed_room(self, board_num: int,
                              timeout_ms: int = 60000) -> bool:
        if self.is_board_complete(board_num):
            return True
        loop = QEventLoop()
        timer = QTimer()
        timer.setSingleShot(True)

        def _stop_loop(_result=None):
            if loop.isRunning():
                loop.quit()

        with self._runs_lock:
            worker = self._workers.get(board_num)
            prev_cb = self._closed_room_callbacks.get(board_num)
        if worker is not None and worker.isRunning():
            worker.finished.connect(_stop_loop)
            worker.error.connect(_stop_loop)
        else:
            def _new_cb(result, prev=prev_cb):
                if prev is not None:
                    try:
                        prev(result)
                    except Exception:
                        pass
                _stop_loop()
            with self._runs_lock:
                self._closed_room_callbacks[board_num] = _new_cb
        timer.timeout.connect(_stop_loop)
        timer.start(max(1, int(timeout_ms)))
        loop.exec()
        timer.stop()
        return self.is_board_complete(board_num)

    def get_closed_room_result(self, board_num: int) -> Optional[BenBoardRun]:
        with self._runs_lock:
            if board_num not in self.match.board_runs:
                return None
            return self.match.board_runs[board_num].get(BenTable.CLOSED)

    def get_open_room_result(self, board_num: int) -> Optional[BenBoardRun]:
        with self._runs_lock:
            if board_num not in self.match.board_runs:
                return None
            return self.match.board_runs[board_num].get(BenTable.OPEN)

    def stop_closed_room(self):
        with self._runs_lock:
            snapshot = list(self._workers.values())
        for w in snapshot:
            try:
                if w.isRunning():
                    w.stop()
                    w.wait(2000)
            except RuntimeError:
                pass

    def is_board_complete(self, board_num: int) -> bool:
        with self._runs_lock:
            if board_num not in self.match.board_runs:
                return False
            runs = self.match.board_runs[board_num]
            open_run = runs.get(BenTable.OPEN)
            closed_run = runs.get(BenTable.CLOSED)
        return (open_run is not None and open_run.played and
                closed_run is not None and closed_run.played)

    def get_all_results(self) -> List[Dict]:
        results = []
        for board_num in sorted(self.match.board_runs.keys()):
            runs = self.match.board_runs[board_num]
            open_run = runs.get(BenTable.OPEN)
            closed_run = runs.get(BenTable.CLOSED)

            result = {
                'board_num': board_num,
                'open': open_run,
                'closed': closed_run,
                'imp_swing': self.match.get_imp_swing(board_num) if self.is_board_complete(board_num) else None
            }
            results.append(result)

        return results
